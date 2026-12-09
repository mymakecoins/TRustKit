// Autonomous Multi-Wave Execution Orchestrator (TASK-003).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::path::Path;
use trustkit_core::auto_progress_entities::{
    AutoExecutionEvent, AutoProgressObserverPort, TaskExecutionStage,
};
use trustkit_core::entities::{
    CodeReviewEffortLevel, GateStage, GateVerdict, SemanticReviewFinding, TddPhase,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::{
    AsyncExecutionSupervisorPort, BuilderAgentDispatcherPort, CycleEvidenceRepositoryPort,
    SemanticCodeReviewerPort, WorktreeIsolationPort,
};
use trustkit_core::special_cases::WorktreeAllocation;
use trustkit_core::use_cases::complete_task::{self, CompleteTaskRequest};
use trustkit_core::use_cases::record_tdd_phase::{self, RecordTddPhaseRequest};
use trustkit_core::use_cases::review_task_code::{self, ReviewTaskCodeRequest};

#[derive(Debug, Default, Clone)]
pub struct DefaultSemanticCodeReviewer;

impl DefaultSemanticCodeReviewer {
    pub fn new() -> Self {
        Self
    }
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultiWaveExecutionRequest<'a> {
    pub cycle_id: &'a str,
    pub wave_indices: &'a [u32],
    pub target_branch: &'a str,
    pub now_iso: &'a str,
}

pub struct MultiWaveDependencies<'a> {
    pub repo: &'a dyn CycleEvidenceRepositoryPort,
    pub worktree_port: &'a dyn WorktreeIsolationPort,
    pub supervisor: &'a dyn AsyncExecutionSupervisorPort,
    pub reviewer: &'a dyn SemanticCodeReviewerPort,
    pub builder_dispatcher: Option<&'a dyn BuilderAgentDispatcherPort>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskExecutionSummary {
    pub task_id: String,
    pub red_verified: bool,
    pub green_verified: bool,
    pub review_passed: bool,
    pub completed: bool,
    pub commit_sha: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultiWaveExecutionOutcome {
    pub cycle_id: String,
    pub waves_executed: Vec<u32>,
    pub tasks_executed: Vec<TaskExecutionSummary>,
    pub overall_verdict: GateVerdict,
}

#[derive(Debug, Default, Clone)]
pub struct AutonomousWaveOrchestrator;

impl AutonomousWaveOrchestrator {
    pub fn new() -> Self {
        Self
    }

    /// Rejects incompatible test runner and target test file combinations before RED execution.
    pub fn validate_test_runner_compatibility(
        task_id: &str,
        test_command: &str,
        target_test_file: &str,
    ) -> Result<(), DomainViolation> {
        let lower_file = target_test_file.trim().to_ascii_lowercase();
        if lower_file.is_empty() {
            return Ok(());
        }
        let runner_bin = Path::new(test_command.trim())
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(test_command.trim())
            .to_ascii_lowercase();

        let is_js_runner = matches!(
            runner_bin.as_str(),
            "node" | "npm" | "pnpm" | "npx" | "yarn" | "bun" | "vitest" | "jest" | "tsx"
        );
        let is_rust_runner = matches!(runner_bin.as_str(), "cargo" | "rustc");
        let is_python_runner = matches!(runner_bin.as_str(), "pytest" | "python" | "python3");
        let is_go_runner = runner_bin == "go";

        let incompatible = if lower_file.ends_with(".rs") {
            is_js_runner || is_python_runner || is_go_runner
        } else if lower_file.ends_with(".ts")
            || lower_file.ends_with(".tsx")
            || lower_file.ends_with(".js")
            || lower_file.ends_with(".mjs")
        {
            is_rust_runner || is_python_runner || is_go_runner
        } else if lower_file.ends_with(".py") {
            is_rust_runner || is_js_runner || is_go_runner
        } else if lower_file.ends_with(".go") {
            is_rust_runner || is_js_runner || is_python_runner
        } else {
            false
        };

        if incompatible {
            return Err(DomainViolation::TddLifecycleViolation {
                task_id: task_id.to_string(),
                reason: format!(
                    "Incompatible test runner '{test_command}' for target test file '{target_test_file}'"
                ),
            });
        }
        Ok(())
    }

    /// Captures a deterministic fingerprint of git HEAD and working-tree file contents.
    pub fn capture_worktree_change_fingerprint(worktree_root: &Path) -> Option<String> {
        let inside = std::process::Command::new("git")
            .args(["rev-parse", "--is-inside-work-tree"])
            .current_dir(worktree_root)
            .output()
            .ok()?;
        if !inside.status.success() {
            return None;
        }

        let head = std::process::Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(worktree_root)
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();

        let status = std::process::Command::new("git")
            .args(["status", "--porcelain", "--untracked-files=all"])
            .current_dir(worktree_root)
            .output()
            .ok()?;
        if !status.status.success() {
            return None;
        }

        let mut fp = format!("HEAD:{head}\n");
        let status_text = String::from_utf8_lossy(&status.stdout);
        for line in status_text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let rel = line.get(3..).unwrap_or("").trim();
            let rel_clean = rel.split(" -> ").last().unwrap_or(rel).trim_matches('"');
            if rel_clean.starts_with(".trustkit/")
                || rel_clean == ".trustkit"
                || rel_clean.starts_with("target/")
                || rel_clean == "target"
                || rel_clean.starts_with("node_modules/")
                || rel_clean == "node_modules"
            {
                continue;
            }
            let full = worktree_root.join(rel_clean);
            let content_hash = if full.is_file() {
                let bytes = std::fs::read(&full).unwrap_or_default();
                let mut h: u64 = 0xcbf29ce484222325;
                for b in &bytes {
                    h ^= u64::from(*b);
                    h = h.wrapping_mul(0x100000001b3);
                }
                format!("{}:{h:016x}", bytes.len())
            } else {
                "missing".to_string()
            };
            fp.push_str(&format!("{line}|{content_hash}\n"));
        }
        Some(fp)
    }

    pub fn resolve_test_invocation(
        worktree_root: &Path,
        target_test_file: &str,
        task_id: &str,
    ) -> (String, Vec<String>) {
        if let Ok(raw) = std::fs::read_to_string(worktree_root.join("trustkit.toml"))
            .or_else(|_| std::fs::read_to_string("trustkit.toml"))
            && let Ok(cfg) = trustkit_core::entities::parse_harness_execution_policy(&raw)
            && !cfg.test_command.trim().is_empty()
        {
            let mut parts: Vec<String> = cfg
                .test_command
                .split_whitespace()
                .map(|s| s.to_string())
                .collect();
            if !parts.is_empty() {
                let cmd = parts.remove(0);
                if !target_test_file.is_empty() {
                    parts.push(target_test_file.to_string());
                }
                return (cmd, parts);
            }
        }

        let lower = target_test_file.to_ascii_lowercase();
        if lower.ends_with(".ts")
            || lower.ends_with(".tsx")
            || lower.ends_with(".js")
            || lower.ends_with(".mjs")
            || (worktree_root.join("package.json").exists()
                && !worktree_root.join("Cargo.toml").exists())
        {
            let pkg_raw =
                std::fs::read_to_string(worktree_root.join("package.json")).unwrap_or_default();
            let is_pnpm = worktree_root.join("pnpm-lock.yaml").exists()
                || worktree_root.join("pnpm-workspace.yaml").exists();
            if pkg_raw.contains("\"vitest\"") {
                return if is_pnpm {
                    (
                        "pnpm".to_string(),
                        vec![
                            "exec".to_string(),
                            "vitest".to_string(),
                            "run".to_string(),
                            target_test_file.to_string(),
                        ],
                    )
                } else {
                    (
                        "npx".to_string(),
                        vec![
                            "vitest".to_string(),
                            "run".to_string(),
                            target_test_file.to_string(),
                        ],
                    )
                };
            }
            if pkg_raw.contains("\"jest\"") {
                return if is_pnpm {
                    (
                        "pnpm".to_string(),
                        vec![
                            "exec".to_string(),
                            "jest".to_string(),
                            target_test_file.to_string(),
                        ],
                    )
                } else {
                    (
                        "npx".to_string(),
                        vec!["jest".to_string(), target_test_file.to_string()],
                    )
                };
            }
            return (
                "node".to_string(),
                vec!["--test".to_string(), target_test_file.to_string()],
            );
        }

        if lower.ends_with(".py") {
            return ("pytest".to_string(), vec![target_test_file.to_string()]);
        }

        if lower.ends_with(".go") {
            return (
                "go".to_string(),
                vec!["test".to_string(), "./...".to_string()],
            );
        }

        (
            "cargo".to_string(),
            Self::resolve_test_args_in_dir(worktree_root, target_test_file, task_id),
        )
    }

    fn resolve_test_args_in_dir(
        repo_root: &Path,
        target_test_file: &str,
        task_id: &str,
    ) -> Vec<String> {
        if !target_test_file.is_empty() {
            let path = Path::new(target_test_file);
            let pkg = Self::resolve_cargo_package_name(repo_root, path).or_else(|| {
                if target_test_file.starts_with("crates/") {
                    path.iter()
                        .nth(1)
                        .and_then(|s| s.to_str())
                        .map(str::to_string)
                } else {
                    None
                }
            });
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                let mut args = vec!["test".to_string()];
                if let Some(p) = pkg {
                    args.push("-p".to_string());
                    args.push(p);
                }
                if target_test_file.contains("/tests/") || target_test_file.starts_with("tests/") {
                    args.push("--test".to_string());
                    args.push(stem.to_string());
                } else if target_test_file.contains("/src/") || target_test_file.starts_with("src/")
                {
                    args.push("--lib".to_string());
                    let filter = stem
                        .trim_end_matches("_tests")
                        .trim_end_matches("_test")
                        .replace('-', "_");
                    args.push(if filter.is_empty() {
                        stem.replace('-', "_")
                    } else {
                        filter
                    });
                } else {
                    args.push("--".to_string());
                    args.push(stem.replace('-', "_"));
                }
                return args;
            }
        }
        vec![
            "test".to_string(),
            "--".to_string(),
            task_id.to_lowercase().replace('-', "_"),
        ]
    }

    /// Walks ancestor directories of `rel_test_path` strictly below `repo_root` to find a member `[package]` name.
    fn resolve_cargo_package_name(repo_root: &Path, rel_test_path: &Path) -> Option<String> {
        let mut cursor = repo_root.join(rel_test_path);
        while cursor.pop() {
            if cursor == repo_root {
                break;
            }
            let manifest = cursor.join("Cargo.toml");
            if let Ok(content) = std::fs::read_to_string(&manifest)
                && let Some(name) = Self::extract_cargo_package_name(&content)
            {
                return Some(name);
            }
        }
        None
    }

    fn extract_cargo_package_name(manifest: &str) -> Option<String> {
        let mut in_package = false;
        for line in manifest.lines() {
            let trimmed = line.split('#').next().unwrap_or("").trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.starts_with('[') {
                in_package = trimmed == "[package]";
                continue;
            }
            if in_package
                && let Some((lhs, rhs)) = trimmed.split_once('=')
                && lhs.trim() == "name"
            {
                let value = rhs.trim().trim_matches('"').trim_matches('\'').trim();
                if !value.is_empty() {
                    return Some(value.to_string());
                }
            }
        }
        None
    }

    pub fn execute_wave_loop(
        &self,
        req: &MultiWaveExecutionRequest<'_>,
        deps: &MultiWaveDependencies<'_>,
    ) -> Result<MultiWaveExecutionOutcome, DomainViolation> {
        self.execute_wave_loop_with_observer(req, deps, req.cycle_id, None)
    }

    pub fn execute_wave_loop_with_observer(
        &self,
        req: &MultiWaveExecutionRequest<'_>,
        deps: &MultiWaveDependencies<'_>,
        scope_label: &str,
        observer: Option<&dyn AutoProgressObserverPort>,
    ) -> Result<MultiWaveExecutionOutcome, DomainViolation> {
        let emit = |event: AutoExecutionEvent| {
            if let Some(obs) = observer {
                obs.on_event(&event);
            }
        };

        if req.wave_indices.is_empty() {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "autonomous_wave_orchestrator".to_string(),
                details: "No wave indices specified for execution".to_string(),
            });
        }

        let all_tasks = deps.repo.list_atomic_tasks(req.cycle_id)?;
        let mut executed_summaries = Vec::new();
        let total_waves = req.wave_indices.len();

        for wave_idx in req.wave_indices {
            let wave_tasks: Vec<_> = all_tasks
                .iter()
                .filter(|t| t.wave_index == *wave_idx)
                .cloned()
                .collect();

            if wave_tasks.is_empty() {
                return Err(DomainViolation::InfrastructureBoundaryFault {
                    subsystem: "autonomous_wave_orchestrator".to_string(),
                    details: format!(
                        "No tasks found for wave index {wave_idx} in cycle '{}'",
                        req.cycle_id
                    ),
                });
            }

            emit(AutoExecutionEvent::WaveStarted {
                wave_index: *wave_idx,
                total_waves,
            });

            for task in wave_tasks {
                if task.tdd_lifecycle_state.is_committed() {
                    continue;
                }
                emit(AutoExecutionEvent::TaskStarted {
                    scope_label: scope_label.to_string(),
                    task_id: task.task_id.clone(),
                    title: task.title.clone(),
                    wave_index: *wave_idx,
                });

                let allocation = deps.worktree_port.provision_worktree(
                    req.cycle_id,
                    &task.task_id,
                    req.target_branch,
                )?;
                emit(AutoExecutionEvent::TaskStageUpdated {
                    scope_label: scope_label.to_string(),
                    task_id: task.task_id.clone(),
                    stage: TaskExecutionStage::WorktreeProvisioned,
                });
                let worktree_path = match allocation {
                    WorktreeAllocation::Provisioned { worktree_path, .. } => worktree_path,
                    _ => format!(".trustkit/worktrees/{}", task.task_id),
                };

                let (test_command, test_args) = Self::resolve_test_invocation(
                    Path::new(&worktree_path),
                    &task.target_test_file,
                    &task.task_id,
                );
                Self::validate_test_runner_compatibility(
                    &task.task_id,
                    &test_command,
                    &task.target_test_file,
                )?;

                // Step 1: Ensure RED phase is verified
                let current_task = deps
                    .repo
                    .find_atomic_task(req.cycle_id, &task.task_id)?
                    .unwrap_or(task.clone());

                if !current_task.tdd_lifecycle_state.is_red_verified() {
                    let target = trustkit_ast::ScaffoldingTarget {
                        task_id: task.task_id.clone(),
                        target_test_file: task.target_test_file.clone(),
                        criteria_summary: task.title.clone(),
                    };
                    let _ = trustkit_ast::RedTestScaffolder::scaffold(
                        Path::new(&worktree_path),
                        &target,
                    );

                    let red_req = RecordTddPhaseRequest {
                        cycle_id: req.cycle_id.to_string(),
                        task_id: task.task_id.clone(),
                        phase: TddPhase::Red,
                        test_command: test_command.clone(),
                        test_args: test_args.clone(),
                        working_dir: worktree_path.clone(),
                        timeout_ms: 60_000,
                        now_iso: req.now_iso.to_string(),
                    };
                    if let Err(err) =
                        record_tdd_phase::execute(red_req.clone(), deps.repo, deps.supervisor)
                    {
                        if matches!(
                            err,
                            DomainViolation::TddLifecycleViolation { .. }
                                | DomainViolation::ZeroFilteredTestsFault { .. }
                        ) && trustkit_ast::RedTestScaffolder::append_scoped_red_contract_if_missing(
                            Path::new(&worktree_path),
                            &target,
                            req.cycle_id,
                        )? {
                            record_tdd_phase::execute(red_req, deps.repo, deps.supervisor)?;
                        } else {
                            return Err(err);
                        }
                    }
                    emit(AutoExecutionEvent::TaskStageUpdated {
                        scope_label: scope_label.to_string(),
                        task_id: task.task_id.clone(),
                        stage: TaskExecutionStage::RedVerified,
                    });
                }

                // Step 1.5: Dispatch Builder Agent between RED and GREEN (TASK-007 / RF-007)
                if let Some(dispatcher) = deps.builder_dispatcher {
                    let pre_builder_fp =
                        Self::capture_worktree_change_fingerprint(Path::new(&worktree_path));
                    dispatcher.dispatch_builder_in_worktree(
                        req.cycle_id,
                        &task.task_id,
                        &worktree_path,
                        &task.target_test_file,
                        &task.expected_files,
                    )?;
                    let post_builder_fp =
                        Self::capture_worktree_change_fingerprint(Path::new(&worktree_path));
                    if let (Some(before), Some(after)) = (pre_builder_fp, post_builder_fp)
                        && before == after
                    {
                        return Err(DomainViolation::InfrastructureBoundaryFault {
                            subsystem: "builder_agent_dispatcher".to_string(),
                            details: format!(
                                "Builder agent exited with code 0 for {} in '{}' without modifying or creating any files.",
                                task.task_id, worktree_path
                            ),
                        });
                    }
                    emit(AutoExecutionEvent::TaskStageUpdated {
                        scope_label: scope_label.to_string(),
                        task_id: task.task_id.clone(),
                        stage: TaskExecutionStage::BuilderDispatched,
                    });
                }

                // Step 2: GREEN phase
                let green_req = RecordTddPhaseRequest {
                    cycle_id: req.cycle_id.to_string(),
                    task_id: task.task_id.clone(),
                    phase: TddPhase::Green,
                    test_command,
                    test_args,
                    working_dir: worktree_path.clone(),
                    timeout_ms: 60_000,
                    now_iso: req.now_iso.to_string(),
                };
                record_tdd_phase::execute(green_req, deps.repo, deps.supervisor)?;
                emit(AutoExecutionEvent::TaskStageUpdated {
                    scope_label: scope_label.to_string(),
                    task_id: task.task_id.clone(),
                    stage: TaskExecutionStage::GreenVerified,
                });

                // Step 3: Code Review
                let review_req = ReviewTaskCodeRequest {
                    cycle_id: req.cycle_id.to_string(),
                    task_id: task.task_id.clone(),
                    effort_level: CodeReviewEffortLevel::Medium,
                    max_findings_override: 0,
                    now_iso: req.now_iso.to_string(),
                };
                review_task_code::execute(review_req, deps.repo, deps.reviewer)?;
                emit(AutoExecutionEvent::TaskStageUpdated {
                    scope_label: scope_label.to_string(),
                    task_id: task.task_id.clone(),
                    stage: TaskExecutionStage::CodeReviewed,
                });

                // Step 3.5: Commit verified task changes in worktree before merge (RN-001/RN-002)
                let status_out = std::process::Command::new("git")
                    .args(["status", "--porcelain"])
                    .current_dir(&worktree_path)
                    .output();
                if let Ok(out) = status_out {
                    let s = String::from_utf8_lossy(&out.stdout);
                    let has_changes =
                        s.lines()
                            .map(|l| l.trim())
                            .filter(|l| !l.is_empty())
                            .any(|l| {
                                let p = l.split_whitespace().last().unwrap_or("");
                                p != "target" && p != "node_modules"
                            });
                    if has_changes {
                        let _ = std::process::Command::new("git")
                            .args(["add", "."])
                            .current_dir(&worktree_path)
                            .output();
                        let issue_num = req.cycle_id.split('-').nth(1).unwrap_or("0");
                        let msg = format!("feat: #{issue_num} implement {}", task.task_id);
                        let _ = std::process::Command::new("git")
                            .args(["commit", "-m", &msg])
                            .current_dir(&worktree_path)
                            .output();
                    }
                }

                // Step 4: Merge and Complete
                let merged_sha = deps.worktree_port.merge_and_prune_worktree(
                    &task.task_id,
                    &worktree_path,
                    req.target_branch,
                )?;

                let complete_req = CompleteTaskRequest {
                    cycle_id: req.cycle_id.to_string(),
                    task_id: task.task_id.clone(),
                    commit_sha: merged_sha.clone(),
                    now_iso: req.now_iso.to_string(),
                };
                complete_task::execute(complete_req, deps.repo)?;

                emit(AutoExecutionEvent::TaskStageUpdated {
                    scope_label: scope_label.to_string(),
                    task_id: task.task_id.clone(),
                    stage: TaskExecutionStage::CommittedAndMerged,
                });
                emit(AutoExecutionEvent::TaskCompleted {
                    scope_label: scope_label.to_string(),
                    task_id: task.task_id.clone(),
                    commit_sha: merged_sha.clone(),
                });

                executed_summaries.push(TaskExecutionSummary {
                    task_id: task.task_id,
                    red_verified: true,
                    green_verified: true,
                    review_passed: true,
                    completed: true,
                    commit_sha: merged_sha,
                });
            }
        }

        deps.repo
            .advance_cycle_gate(req.cycle_id, GateStage::Gate4TasksImplemented)?;

        Ok(MultiWaveExecutionOutcome {
            cycle_id: req.cycle_id.to_string(),
            waves_executed: req.wave_indices.to_vec(),
            tasks_executed: executed_summaries,
            overall_verdict: GateVerdict::Pass,
        })
    }
}
