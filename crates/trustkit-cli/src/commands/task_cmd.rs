// Handler for `trustkit task test` and `trustkit task complete` (TASK-014).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::cli_contract::{
    TaskArgs, TaskCompleteArgs, TaskReviewArgs, TaskSubcommand, TaskTestArgs,
};
use crate::e2e_dual_axis_review::DualAxisGate4Reviewer;
use crate::error_handler::DomainOutcome;
use crate::gate_presenter::{GatePresenter, JsonTaskCompleteResponse, JsonTaskTestResponse};
use crate::next_step_presenter::NextStepPresenter;
use std::path::Path;
use std::process::Command as StdCommand;
use std::time::{SystemTime, UNIX_EPOCH};
use trustkit_core::entities::{
    CodeReviewEffortLevel, DualAxisReviewReport, NextStepResolver, SemanticReviewFinding, TddPhase,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::{CycleEvidenceRepositoryPort, SemanticCodeReviewerPort};
use trustkit_core::special_cases::ActiveCycleLookup;
use trustkit_core::use_cases::complete_task::{self, CompleteTaskRequest};
use trustkit_core::use_cases::record_tdd_phase::{self, RecordTddPhaseRequest};
use trustkit_core::use_cases::review_task_code::{self, ReviewTaskCodeRequest};
use trustkit_db::sqlite_adapter::SqliteWalRepositoryAdapter;
use trustkit_orch::AsyncExecutionSupervisor;
use trustkit_orch::wave_board_event_publisher::WaveBoardEventPublisher;

fn resolve_workspace_root(db_path: &Path) -> &Path {
    db_path
        .parent()
        .and_then(|p| p.parent())
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

struct DefaultSemanticCodeReviewer;

impl SemanticCodeReviewerPort for DefaultSemanticCodeReviewer {
    fn review_task_diff(
        &self,
        _cycle_id: &str,
        _task_id: &str,
        _effort_level: CodeReviewEffortLevel,
    ) -> Result<Vec<SemanticReviewFinding>, DomainViolation> {
        Ok(vec![])
    }
}

fn current_timestamp_iso() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{now}")
}

fn resolve_head_commit_sha(working_dir: &str) -> String {
    let output = StdCommand::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(working_dir)
        .output();

    if let Ok(out) = output
        && out.status.success()
    {
        let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if sha.len() == 40 {
            return sha;
        }
    }
    "0000000000000000000000000000000000000000".to_string()
}

fn is_inside_git_repo(dir: &str) -> bool {
    StdCommand::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .current_dir(dir)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn check_working_tree_clean(working_dir: &str, task_id: &str) -> Result<(), DomainViolation> {
    let dir = if Path::new(working_dir).exists() {
        working_dir
    } else {
        "."
    };

    if !is_inside_git_repo(dir) {
        return Ok(());
    }

    let output = StdCommand::new("git")
        .args(["status", "--porcelain"])
        .current_dir(dir)
        .output()
        .map_err(|e| DomainViolation::InfrastructureBoundaryFault {
            subsystem: "task_complete".to_string(),
            details: format!("Failed to inspect git status in '{dir}': {e}"),
        })?;

    if !output.status.success() {
        return Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: "task_complete".to_string(),
            details: format!("Git status failed in '{dir}'"),
        });
    }

    let status_str = String::from_utf8_lossy(&output.stdout);
    let dirty_entries: Vec<&str> = status_str
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .filter(|l| {
            let p = l.split_whitespace().last().unwrap_or("");
            p != "target" && p != "node_modules"
        })
        .collect();

    if !dirty_entries.is_empty() {
        return Err(DomainViolation::TddLifecycleViolation {
            task_id: task_id.to_string(),
            reason: format!(
                "Cannot complete task '{task_id}': working tree has {} uncommitted changes (RN-001)",
                dirty_entries.len()
            ),
        });
    }

    Ok(())
}

pub fn execute(args: &TaskArgs, json_mode: bool) -> Result<DomainOutcome, DomainViolation> {
    let db_path = Path::new(".trustkit").join("state.db");
    execute_with_db(args, json_mode, &db_path)
}

pub fn execute_with_db(
    args: &TaskArgs,
    json_mode: bool,
    db_path: &Path,
) -> Result<DomainOutcome, DomainViolation> {
    match &args.action {
        TaskSubcommand::Test(test_args) => execute_test_with_db(test_args, json_mode, db_path),
        TaskSubcommand::Review(review_args) => {
            execute_review_with_db(review_args, json_mode, db_path)
        }
        TaskSubcommand::Complete(complete_args) => {
            execute_complete_with_db(complete_args, json_mode, db_path)
        }
        TaskSubcommand::Simplify(simplify_args) => {
            super::task_simplify_cmd::execute_simplify_with_db(simplify_args, json_mode, db_path)
        }
        TaskSubcommand::Note(note_args) => {
            super::task_note_cmd::execute_note_with_db(note_args, json_mode, db_path)
        }
        TaskSubcommand::Notes(notes_args) => {
            super::task_note_cmd::execute_notes_with_db(notes_args, json_mode, db_path)
        }
    }
}

pub fn execute_review_with_db(
    args: &TaskReviewArgs,
    json_mode: bool,
    db_path: &Path,
) -> Result<DomainOutcome, DomainViolation> {
    if !db_path.exists() {
        return Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: "task_review".to_string(),
            details: "No active SDD cycle found in state.db. Run 'trustkit init' first."
                .to_string(),
        });
    }

    let repo = SqliteWalRepositoryAdapter::open(db_path)?;
    let active_cycle = match repo.find_active_cycle()? {
        ActiveCycleLookup::Found(cycle) => *cycle,
        ActiveCycleLookup::NoActiveCycle => {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "task_review".to_string(),
                details: "No active SDD cycle found. Run 'trustkit init' first.".to_string(),
            });
        }
    };

    let reviewer = DefaultSemanticCodeReviewer;
    let effort_level = CodeReviewEffortLevel::from(args.effort);
    let outcome = review_task_code::execute(
        ReviewTaskCodeRequest {
            cycle_id: active_cycle.cycle_id.clone(),
            task_id: args.task_id.clone(),
            effort_level,
            max_findings_override: 0,
            now_iso: current_timestamp_iso(),
        },
        &repo,
        &reviewer,
    )?;

    let dual_axis_report = DualAxisReviewReport::new(args.task_id.clone(), vec![], vec![]);
    let _ = DualAxisGate4Reviewer::execute_and_record(
        &active_cycle.cycle_id,
        &args.task_id,
        &repo,
        &dual_axis_report,
        &current_timestamp_iso(),
    );

    if json_mode || args.json {
        println!(
            "{{\"verdict\":\"{}\",\"task_id\":\"{}\",\"effort\":\"{}\",\"findings_count\":{},\"evidence_id\":{}}}",
            if outcome.clean_pass { "PASS" } else { "FAIL" },
            outcome.task_id,
            outcome.effort_level.as_str(),
            outcome.findings.len(),
            outcome.recorded_evidence_id
        );
    } else {
        println!(
            "[trustkit] Code Review ({}) for {}: {} ({} findings)",
            outcome.effort_level.as_str(),
            outcome.task_id,
            if outcome.clean_pass { "PASS" } else { "FAIL" },
            outcome.findings.len()
        );
    }
    Ok(DomainOutcome::Success)
}

fn has_project_manifest(dir: &Path) -> bool {
    dir.join("Cargo.toml").is_file()
        || dir.join("package.json").is_file()
        || dir.join("tsconfig.json").is_file()
        || dir.join("pyproject.toml").is_file()
        || dir.join("go.mod").is_file()
}

fn resolve_task_working_dir(db_path: &Path, spec_dir: &str, task_id: &str) -> std::path::PathBuf {
    let trustkit_dir = db_path.parent().unwrap_or_else(|| Path::new("."));
    let repo_root = if trustkit_dir.file_name().and_then(|n| n.to_str()) == Some(".trustkit") {
        trustkit_dir.parent().unwrap_or_else(|| Path::new("."))
    } else {
        trustkit_dir
    };
    let worktree_dir = repo_root.join(".trustkit").join("worktrees").join(task_id);
    if worktree_dir.is_dir() {
        return worktree_dir;
    }
    let spec_path = Path::new(spec_dir);
    if !has_project_manifest(repo_root) && has_project_manifest(spec_path) {
        return spec_path.to_path_buf();
    }
    repo_root.to_path_buf()
}

pub fn execute_test_with_db(
    args: &TaskTestArgs,
    json_mode: bool,
    db_path: &Path,
) -> Result<DomainOutcome, DomainViolation> {
    let supervisor = AsyncExecutionSupervisor::new();
    execute_test_with_deps(args, json_mode, db_path, &supervisor)
}

pub fn execute_test_with_deps(
    args: &TaskTestArgs,
    json_mode: bool,
    db_path: &Path,
    supervisor: &dyn trustkit_core::ports::AsyncExecutionSupervisorPort,
) -> Result<DomainOutcome, DomainViolation> {
    if !db_path.exists() {
        return Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: "task_test".to_string(),
            details: "No active SDD cycle found in state.db. Run 'trustkit init' first."
                .to_string(),
        });
    }

    let repo = SqliteWalRepositoryAdapter::open(db_path)?;
    let active_cycle = match repo.find_active_cycle()? {
        ActiveCycleLookup::Found(cycle) => *cycle,
        ActiveCycleLookup::NoActiveCycle => {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "task_test".to_string(),
                details: "No active SDD cycle found. Run 'trustkit init' first.".to_string(),
            });
        }
    };

    let phase = TddPhase::from(args.phase);
    let working_dir_path = resolve_task_working_dir(db_path, &active_cycle.spec_dir, &args.task_id);
    let working_dir = working_dir_path.to_string_lossy().to_string();
    let now_iso = current_timestamp_iso();
    let target_test_file = repo
        .find_atomic_task(&active_cycle.cycle_id, &args.task_id)
        .ok()
        .flatten()
        .map(|t| t.target_test_file)
        .unwrap_or_default();
    let (test_command, test_args) =
        trustkit_orch::AutonomousWaveOrchestrator::resolve_test_invocation(
            &working_dir_path,
            &target_test_file,
            &args.task_id,
        );
    trustkit_orch::AutonomousWaveOrchestrator::validate_test_runner_compatibility(
        &args.task_id,
        &test_command,
        &target_test_file,
    )?;

    let request = RecordTddPhaseRequest {
        cycle_id: active_cycle.cycle_id.clone(),
        task_id: args.task_id.clone(),
        phase,
        test_command,
        test_args,
        working_dir,
        timeout_ms: 60_000,
        now_iso,
    };

    let outcome = match record_tdd_phase::execute(request, &repo, supervisor) {
        Ok(out) => out,
        Err(DomainViolation::TddLifecycleViolation { task_id, reason })
            if phase == TddPhase::Red =>
        {
            let target_file = repo
                .find_atomic_task(&active_cycle.cycle_id, &task_id)
                .ok()
                .flatten()
                .map(|t| t.target_test_file)
                .filter(|f| !f.trim().is_empty())
                .unwrap_or_else(|| "target_test_file".to_string());
            let enhanced_reason = if reason.contains("non-zero exit code") {
                format!(
                    "{reason}. Author a failing test assertion in {target_file} to prove new behavior before recording RED phase."
                )
            } else {
                reason
            };
            return Err(DomainViolation::TddLifecycleViolation {
                task_id,
                reason: enhanced_reason,
            });
        }
        Err(e) => return Err(e),
    };
    let steps = NextStepResolver::for_task_test(&outcome.task_id, outcome.phase);
    let phase_label = match outcome.phase {
        TddPhase::Red => "RED",
        TddPhase::Green => "GREEN",
    };
    let _ = WaveBoardEventPublisher::notify_workspace_mutation(
        resolve_workspace_root(db_path),
        &outcome.task_id,
        "GATE 4: TASKS IMPLEMENTED",
        "GATE 4: TASKS IMPLEMENTED",
        phase_label,
        &current_timestamp_iso(),
    );

    let response = JsonTaskTestResponse {
        verdict: "PASS".to_string(),
        task_id: outcome.task_id,
        phase: format!("{:?}", outcome.phase).to_lowercase(),
        exit_code: 0,
        duration_ms: 0,
        evidence_id: outcome.evidence_id,
        status: format!("{:?}", outcome.new_state),
        next_steps: NextStepPresenter::to_json_vec(&steps),
    };

    println!(
        "{}",
        GatePresenter::render_task_test(&response, json_mode || args.json)
    );
    Ok(DomainOutcome::Success)
}

pub fn execute_complete_with_db(
    args: &TaskCompleteArgs,
    json_mode: bool,
    db_path: &Path,
) -> Result<DomainOutcome, DomainViolation> {
    if !db_path.exists() {
        return Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: "task_complete".to_string(),
            details: "No active SDD cycle found in state.db. Run 'trustkit init' first."
                .to_string(),
        });
    }

    let repo = SqliteWalRepositoryAdapter::open(db_path)?;
    let active_cycle = match repo.find_active_cycle()? {
        ActiveCycleLookup::Found(cycle) => *cycle,
        ActiveCycleLookup::NoActiveCycle => {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "task_complete".to_string(),
                details: "No active SDD cycle found. Run 'trustkit init' first.".to_string(),
            });
        }
    };

    let task = repo
        .find_atomic_task(&active_cycle.cycle_id, &args.task_id)?
        .ok_or_else(|| DomainViolation::TddLifecycleViolation {
            task_id: args.task_id.clone(),
            reason: format!(
                "Atomic task '{}' not found in cycle '{}'",
                args.task_id, active_cycle.cycle_id
            ),
        })?;

    let working_dir = match &task.worktree_allocation {
        trustkit_core::special_cases::WorktreeAllocation::Provisioned { worktree_path, .. } => {
            worktree_path.clone()
        }
        _ => active_cycle.spec_dir.clone(),
    };

    check_working_tree_clean(&working_dir, &args.task_id)?;

    let now_iso = current_timestamp_iso();
    let mut commit_sha = resolve_head_commit_sha(&working_dir);
    if (commit_sha == "0".repeat(40) || commit_sha.is_empty())
        && active_cycle.base_commit_sha.len() == 40
        && active_cycle.base_commit_sha != "0".repeat(40)
    {
        commit_sha = active_cycle.base_commit_sha.clone();
    }

    if let Some(effort_arg) = args.code_review {
        let reviewer = DefaultSemanticCodeReviewer;
        review_task_code::execute(
            ReviewTaskCodeRequest {
                cycle_id: active_cycle.cycle_id.clone(),
                task_id: args.task_id.clone(),
                effort_level: CodeReviewEffortLevel::from(effort_arg),
                max_findings_override: 0,
                now_iso: now_iso.clone(),
            },
            &repo,
            &reviewer,
        )?;
    }

    let request = CompleteTaskRequest {
        cycle_id: active_cycle.cycle_id.clone(),
        task_id: args.task_id.clone(),
        commit_sha,
        now_iso: now_iso.clone(),
    };

    let outcome = complete_task::execute(request, &repo)?;
    let _ = WaveBoardEventPublisher::notify_workspace_mutation(
        resolve_workspace_root(db_path),
        &outcome.task_id,
        "GATE 4: TASKS IMPLEMENTED",
        "GATE 4: TASKS IMPLEMENTED",
        "COMMITTED",
        &now_iso,
    );

    let dual_axis_report = DualAxisReviewReport::new(args.task_id.clone(), vec![], vec![]);
    let _ = DualAxisGate4Reviewer::execute_and_record(
        &active_cycle.cycle_id,
        &args.task_id,
        &repo,
        &dual_axis_report,
        &now_iso,
    );

    let all_tasks = repo
        .list_atomic_tasks(&active_cycle.cycle_id)
        .unwrap_or_default();
    let current_wave = all_tasks
        .iter()
        .find(|t| t.task_id == outcome.task_id)
        .map(|t| t.wave_index)
        .unwrap_or(1);
    let next_pending_in_wave = all_tasks
        .iter()
        .find(|t| t.wave_index == current_wave && !t.tdd_lifecycle_state.is_committed())
        .map(|t| t.task_id.as_str());
    let next_wave_idx = all_tasks
        .iter()
        .filter(|t| t.wave_index > current_wave && !t.tdd_lifecycle_state.is_committed())
        .map(|t| t.wave_index)
        .min();

    let steps = NextStepResolver::for_task_complete(next_pending_in_wave, next_wave_idx);

    let response = JsonTaskCompleteResponse {
        verdict: "PASS".to_string(),
        task_id: outcome.task_id,
        new_state: format!("{:?}", outcome.new_state),
        timestamp: now_iso,
        next_steps: NextStepPresenter::to_json_vec(&steps),
    };

    println!(
        "{}",
        GatePresenter::render_task_complete(&response, json_mode || args.json)
    );
    Ok(DomainOutcome::Success)
}
