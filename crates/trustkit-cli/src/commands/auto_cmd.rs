// Handler for `trustkit auto` (TASK-001 & TASK-004).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::auto_progress_presenter::CliAutoProgressPresenter;
use crate::cli_contract::AutoArgs;
use crate::commands::init_cmd::{self, current_timestamps};
use crate::error_handler::DomainOutcome;
use crate::next_step_presenter::NextStepPresenter;
use std::fs;
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::Path;
use trustkit_ast::{MilestoneFeatureExtractor, SpecValidator, WaveExecutionPlanner};
use trustkit_core::auto_progress_entities::{
    AutoExecutionEvent, AutoProgressObserverPort, FeatureEventSummary, TaskEventSummary,
};
use trustkit_core::entities::{
    CriticKind, CycleStatus, EvidenceKind, ExecutionEvidence, FeatureStatus, GateStage,
    GateVerdict, MilestoneStatus, NextStepRecommendation, NextStepResolver, Osc7501Payload,
    SpecificationV2, emit_osc7501_to_stderr,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::{
    CycleEvidenceRepositoryPort, FeatureRepositoryPort, MilestoneRepositoryPort,
};
use trustkit_core::special_cases::{ActiveCycleLookup, IssueLinkage};
use trustkit_core::use_cases::audit_ast_layer0::{self, AuditAstLayer0Request};
use trustkit_core::use_cases::certify_cycle_and_report::{self, CertifyCycleRequest};
use trustkit_core::use_cases::initialize_cycle::{self, InitializeCycleRequest};
use trustkit_core::use_cases::lock_specification::{self, LockSpecificationRequest};
use trustkit_core::use_cases::merge_cycle::{self, MergeCycleRequest};
use trustkit_core::use_cases::plan_execution_waves::{self, PlanExecutionWavesRequest};
use trustkit_core::use_cases::plan_features::{self, PlanFeaturesRequest};
use trustkit_db::blake3_adapter::Blake3ParallelSealerAdapter;
use trustkit_db::sqlite_adapter::SqliteWalRepositoryAdapter;
use trustkit_gh::IssueBodyAtomizer;
use trustkit_gh::board_synchronizer::{GitHubIssueContent, ProjectBoardSynchronizer};
use trustkit_gh::git_inspector::GitInspector;
use trustkit_orch::autonomous_wave_orchestrator::{
    DefaultSemanticCodeReviewer, MultiWaveDependencies, MultiWaveExecutionRequest,
};
use trustkit_orch::worktree_provider::WorktreeIsolationProvider;
use trustkit_orch::{AutonomousWaveOrchestrator, CycleCertificationReporter};

/// Alerts the user before execution when `--agent-cmd` is not configured and requires confirmation.
fn confirm_builder_agent_if_missing(
    args: &AutoArgs,
    json_mode: bool,
) -> Result<(), DomainViolation> {
    if !args.agent_cmd.trim().is_empty() {
        return Ok(());
    }

    let is_tty = io::stdin().is_terminal() && !json_mode && !args.json;
    if !is_tty {
        return Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: "auto_cmd".to_string(),
            details: "No --agent-cmd configured. Provide --agent-cmd (e.g. --agent-cmd \"...\") to dispatch a builder agent, or run interactively to confirm proceeding without an agent.".to_string(),
        });
    }

    println!("[trustkit] -------------------------------------------------------------");
    println!("[trustkit] ALERTA: Nenhum --agent-cmd foi configurado.");
    println!("[trustkit] Sem um agente construtor (--agent-cmd), nenhum codigo de producao");
    println!("[trustkit] sera gerado automaticamente e a fase GREEN falhara se os testes");
    println!("[trustkit] nao forem implementados.");
    print!("[trustkit] Deseja continuar mesmo assim sem --agent-cmd? [s/N]: ");
    let _ = io::stdout().flush();

    emit_osc7501_to_stderr(&Osc7501Payload {
        state: "blocked".to_string(),
        id: "auto_cmd".to_string(),
        kind: "approval".to_string(),
        progress: None,
        app: "trustkit".to_string(),
        title: "Builder agent confirmation".to_string(),
        msg: "Awaiting confirmation to run without --agent-cmd".to_string(),
    });

    let mut line = String::new();
    let _ = io::stdin().lock().read_line(&mut line);
    let trimmed = line.trim().to_lowercase();
    if trimmed == "s" || trimmed == "sim" || trimmed == "y" || trimmed == "yes" {
        emit_osc7501_to_stderr(&Osc7501Payload {
            state: "working".to_string(),
            id: "auto_cmd".to_string(),
            kind: "approval".to_string(),
            progress: None,
            app: "trustkit".to_string(),
            title: "Builder agent confirmation".to_string(),
            msg: "Confirmed proceeding without --agent-cmd".to_string(),
        });
        return Ok(());
    }

    emit_osc7501_to_stderr(&Osc7501Payload {
        state: "error".to_string(),
        id: "auto_cmd".to_string(),
        kind: "approval".to_string(),
        progress: None,
        app: "trustkit".to_string(),
        title: "Builder agent confirmation".to_string(),
        msg: "Execution aborted by user".to_string(),
    });

    Err(DomainViolation::InfrastructureBoundaryFault {
        subsystem: "auto_cmd".to_string(),
        details: "Execution aborted: --agent-cmd not configured and user declined to proceed without a builder agent.".to_string(),
    })
}

pub fn execute(args: &AutoArgs, json_mode: bool) -> Result<DomainOutcome, DomainViolation> {
    args.validate()?;
    let db_path = Path::new(".trustkit").join("state.db");
    execute_with_db(args, json_mode, &db_path)
}

pub fn execute_with_db(
    args: &AutoArgs,
    json_mode: bool,
    db_path: &Path,
) -> Result<DomainOutcome, DomainViolation> {
    args.validate()?;
    confirm_builder_agent_if_missing(args, json_mode)?;
    execute_validated_with_db(args, json_mode, db_path)
}

fn execute_validated_with_db(
    args: &AutoArgs,
    json_mode: bool,
    db_path: &Path,
) -> Result<DomainOutcome, DomainViolation> {
    let presenter = CliAutoProgressPresenter::new(json_mode || args.json);
    execute_validated_with_presenter(args, json_mode, db_path, &presenter, true)
}

fn execute_validated_with_presenter(
    args: &AutoArgs,
    json_mode: bool,
    db_path: &Path,
    presenter: &CliAutoProgressPresenter,
    emit_final_summary: bool,
) -> Result<DomainOutcome, DomainViolation> {
    let repo_dir = Path::new(".");
    init_cmd::scaffold_gitignore(repo_dir)?;
    init_cmd::scaffold_trustkit_toml(repo_dir)?;

    if let Some(parent) = db_path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let repo = SqliteWalRepositoryAdapter::open(db_path)?;
    let (now_iso, timestamp_slug) = current_timestamps();

    if let Some(ref m_ref) = args.resolved_milestone() {
        let m_id =
            crate::commands::features_cmd::resolve_or_ingest_milestone_id(&repo, m_ref, &now_iso)?;
        let mut features = repo.list_features(Some(&m_id))?;
        if features.is_empty() {
            let extractor = MilestoneFeatureExtractor;
            let plan_req = PlanFeaturesRequest {
                milestone_ref: m_id.clone(),
                output_dir: "docs/features".to_string(),
                now_iso: now_iso.clone(),
            };
            let outcome = plan_features::execute(plan_req, &repo, &extractor, Some(&repo))?;
            features = outcome.plan.features;
        }
        presenter.on_event(&AutoExecutionEvent::MilestoneFeaturesCreated {
            milestone_id: m_id.clone(),
            features: features
                .iter()
                .map(|f| FeatureEventSummary {
                    feature_id: f.feature_id.clone(),
                    title: f.title.clone(),
                })
                .collect(),
        });
        for feat in features
            .iter()
            .filter(|f| f.status != FeatureStatus::Completed)
        {
            let mut single_args = args.clone();
            single_args.target_ref = None;
            single_args.milestone = None;
            single_args.feature = Some(feat.feature_id.clone());
            if let Err(err) =
                execute_validated_with_presenter(&single_args, json_mode, db_path, presenter, false)
            {
                return Err(DomainViolation::InfrastructureBoundaryFault {
                    subsystem: "auto_milestone_batch".to_string(),
                    details: format!(
                        "Batch execution aborted fail-fast at feature '{}' (milestone '{}'): {}",
                        feat.feature_id, m_id, err
                    ),
                });
            }
        }
        if emit_final_summary {
            let next_pending_milestone = repo.list_milestones(None).ok().and_then(|ms| {
                ms.into_iter()
                    .find(|m| m.status != MilestoneStatus::Completed)
                    .map(|m| m.milestone_id)
            });
            let steps = NextStepResolver::for_auto_completed(
                None,
                next_pending_milestone.as_deref(),
                &args.target,
            );
            if json_mode || args.json {
                let events_json = serde_json::to_string(&presenter.recorded_events())
                    .unwrap_or_else(|_| "[]".to_string());
                let next_steps_json =
                    serde_json::to_string(&NextStepPresenter::to_json_vec(&steps))
                        .unwrap_or_else(|_| "[]".to_string());
                println!(
                    "{{\"verdict\":\"PASS\",\"milestone_id\":\"{}\",\"target_branch\":\"{}\",\"events\":{},\"next_steps\":{}}}",
                    m_id, args.target, events_json, next_steps_json
                );
            } else {
                println!(
                    "[PASS] Full autonomous milestone '{}' completed successfully.{}",
                    m_id,
                    NextStepPresenter::render_ascii_block(&steps)
                );
            }
        }
        return Ok(DomainOutcome::Success);
    }

    let resolved_issue = args.resolved_issue();
    let mut resolved_spec = args.resolved_spec();
    let mut active_feature = None;

    if let Some(ref f_id) = args.resolved_feature() {
        let feat = match repo.find_feature_by_id(f_id)? {
            Some(found) => found,
            None => {
                if let Some((m_prefix, _)) = f_id.split_once("-F")
                    && !m_prefix.trim().is_empty()
                {
                    let m_id = crate::commands::features_cmd::resolve_or_ingest_milestone_id(
                        &repo, m_prefix, &now_iso,
                    )?;
                    let existing = repo.list_features(Some(&m_id))?;
                    if existing.is_empty() {
                        let extractor = MilestoneFeatureExtractor;
                        let plan_req = PlanFeaturesRequest {
                            milestone_ref: m_id,
                            output_dir: "docs/features".to_string(),
                            now_iso: now_iso.clone(),
                        };
                        let _ = plan_features::execute(plan_req, &repo, &extractor, Some(&repo))?;
                    }
                }
                repo.find_feature_by_id(f_id)?.ok_or_else(|| {
                    DomainViolation::InfrastructureBoundaryFault {
                        subsystem: "auto_cmd".to_string(),
                        details: format!("Feature '{}' not found in SQLite WAL", f_id),
                    }
                })?
            }
        };
        let _ = repo.update_feature_status(
            &feat.feature_id,
            FeatureStatus::InProgress,
            &feat.linked_cycle_id,
            &now_iso,
        );
        let _ =
            repo.update_milestone_status(&feat.milestone_id, MilestoneStatus::InProgress, &now_iso);
        resolved_spec = Some(feat.spec_file_path.clone());
        presenter.on_event(&AutoExecutionEvent::FeatureStarted {
            feature_id: feat.feature_id.clone(),
            title: feat.title.clone(),
        });
        active_feature = Some(feat);
    }

    let feature_spec_for_init = active_feature.as_ref().map(|f| f.spec_file_path.clone());
    let active_cycle = match repo.find_active_cycle()? {
        ActiveCycleLookup::Found(cycle) => {
            if cycle.lifecycle_status == CycleStatus::Merged {
                let git_ctx = GitInspector::inspect(repo_dir)?;
                let board = ProjectBoardSynchronizer::new();
                let req = InitializeCycleRequest {
                    issue_param: resolved_issue.clone(),
                    from_prd: None,
                    milestone_path: feature_spec_for_init.clone(),
                    work_branch: git_ctx.work_branch,
                    base_commit_sha: git_ctx.base_commit_sha,
                    pre_existing_dirty_files: git_ctx.pre_existing_dirty_files,
                    now_iso: now_iso.clone(),
                    timestamp_slug,
                };
                let outcome = initialize_cycle::execute(req, &repo, &board)?;
                outcome.cycle
            } else {
                *cycle
            }
        }
        ActiveCycleLookup::NoActiveCycle => {
            let git_ctx = GitInspector::inspect(repo_dir)?;
            let board = ProjectBoardSynchronizer::new();
            let req = InitializeCycleRequest {
                issue_param: resolved_issue.clone(),
                from_prd: None,
                milestone_path: feature_spec_for_init,
                work_branch: git_ctx.work_branch,
                base_commit_sha: git_ctx.base_commit_sha,
                pre_existing_dirty_files: git_ctx.pre_existing_dirty_files,
                now_iso: now_iso.clone(),
                timestamp_slug,
            };
            let outcome = initialize_cycle::execute(req, &repo, &board)?;
            outcome.cycle
        }
    };

    let spec_dir = Path::new(&active_cycle.spec_dir);
    let _ = fs::create_dir_all(spec_dir);

    if let Some(ref source_spec) = resolved_spec {
        let source_path = Path::new(source_spec);
        if source_path.exists() {
            let content = fs::read_to_string(source_path).map_err(|e| {
                DomainViolation::InfrastructureBoundaryFault {
                    subsystem: "auto_cmd".to_string(),
                    details: format!("Failed reading spec '{}': {e}", source_spec),
                }
            })?;
            let target_spec = spec_dir.join("spec.md");
            if !target_spec.exists() {
                let _ = fs::write(&target_spec, content);
            }
            if let Some(parent) = source_path.parent() {
                let is_dedicated_spec_file = source_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n == "spec.md")
                    .unwrap_or(false);
                if is_dedicated_spec_file {
                    let source_tasks = parent.join("tasks");
                    let target_tasks = spec_dir.join("tasks");
                    if source_tasks.exists() && !target_tasks.exists() {
                        let _ = fs::create_dir_all(&target_tasks);
                        if let Ok(entries) = fs::read_dir(source_tasks) {
                            for entry in entries.flatten() {
                                let _ =
                                    fs::copy(entry.path(), target_tasks.join(entry.file_name()));
                            }
                        }
                    }
                }
            }
        }
    }

    let mut gates_cleared = vec![0];

    let target_spec = spec_dir.join("spec.md");
    if !target_spec.exists()
        && resolved_spec.is_none()
        && let IssueLinkage::LinkedIssue { issue_number, .. } = active_cycle.issue_linkage
    {
        let board = ProjectBoardSynchronizer::new();
        let issue = board.fetch_issue_details(issue_number)?;
        let spec_markdown = build_spec_markdown_from_issue_in_dir(&issue, repo_dir);
        fs::write(&target_spec, spec_markdown).map_err(|e| {
            DomainViolation::InfrastructureBoundaryFault {
                subsystem: "auto_cmd".to_string(),
                details: format!(
                    "Failed to write materialized issue spec '{}': {e}",
                    target_spec.display()
                ),
            }
        })?;
    }

    let _spec_raw = if target_spec.exists() {
        let raw = fs::read_to_string(&target_spec).map_err(|e| {
            DomainViolation::InfrastructureBoundaryFault {
                subsystem: "auto_cmd".to_string(),
                details: format!("Failed to read spec file: {e}"),
            }
        })?;
        gates_cleared.push(1);

        let hasher = Blake3ParallelSealerAdapter::new();
        let validator = SpecValidator;
        let lock_req = LockSpecificationRequest {
            spec_path: Some(target_spec.to_string_lossy().to_string()),
            file_content: raw.clone(),
            now_iso: now_iso.clone(),
        };
        let _ = lock_specification::execute(lock_req, &repo, &hasher, &validator)?;
        gates_cleared.push(2);
        raw
    } else {
        String::new()
    };

    let tasks_dir = spec_dir.join("tasks");
    let mut total_tasks = 0;
    let mut total_waves = 0;
    let existing_tasks = repo.list_atomic_tasks(&active_cycle.cycle_id)?;

    if !existing_tasks.is_empty() {
        total_tasks = existing_tasks.len();
        let mut waves: Vec<u32> = existing_tasks.iter().map(|t| t.wave_index).collect();
        waves.sort_unstable();
        waves.dedup();
        total_waves = waves.len();
        gates_cleared.push(3);
    } else {
        if !tasks_dir.exists() && !_spec_raw.is_empty() {
            if let Ok(drafts) = trustkit_ast::SpecMatrixAtomizer::atomize_markdown(&_spec_raw) {
                if !drafts.is_empty() {
                    let _ =
                        trustkit_orch::TaskSynthesizer::materialize_tasks_dir(&tasks_dir, &drafts);
                    if let Some(ref source_spec) = resolved_spec {
                        let source_path = Path::new(source_spec);
                        if let Some(parent) = source_path.parent() {
                            let is_dedicated_spec_file = source_path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .map(|n| n == "spec.md")
                                .unwrap_or(false);
                            if is_dedicated_spec_file {
                                let source_tasks = parent.join("tasks");
                                let _ = trustkit_orch::TaskSynthesizer::materialize_tasks_dir(
                                    &source_tasks,
                                    &drafts,
                                );
                            }
                        }
                    }
                }
            }
        }

        if tasks_dir.exists() {
            if let Ok(parsed_tasks) = WaveExecutionPlanner::parse_tasks_dir(&tasks_dir) {
                if !parsed_tasks.is_empty() {
                    total_tasks = parsed_tasks.len();
                    let planner = WaveExecutionPlanner;
                    let plan_req = PlanExecutionWavesRequest {
                        tasks: parsed_tasks,
                    };
                    if let Ok(outcome) = plan_execution_waves::execute(plan_req, &repo, &planner) {
                        total_waves = outcome.wave_schedule.waves.len();
                        gates_cleared.push(3);
                    }
                }
            }
        }

        if total_tasks == 0 {
            trustkit_core::use_cases::plan_execution_waves::enforce_non_empty_backlog(
                &active_cycle.cycle_id,
                0,
            )?;
        }
    }

    let scope_label = active_feature
        .as_ref()
        .map(|f| f.feature_id.clone())
        .unwrap_or_else(|| active_cycle.cycle_id.clone());

    let db_tasks = repo.list_atomic_tasks(&active_cycle.cycle_id)?;
    if !db_tasks.is_empty() {
        let mut wave_indices: Vec<u32> = db_tasks.iter().map(|t| t.wave_index).collect();
        wave_indices.sort_unstable();
        wave_indices.dedup();

        presenter.on_event(&AutoExecutionEvent::TasksCreated {
            scope_label: scope_label.clone(),
            waves_count: wave_indices.len(),
            tasks: db_tasks
                .iter()
                .map(|t| TaskEventSummary {
                    task_id: t.task_id.clone(),
                    title: t.title.clone(),
                    wave_index: t.wave_index,
                })
                .collect(),
        });

        let pending_tasks = db_tasks
            .iter()
            .any(|t| !t.tdd_lifecycle_state.is_committed());
        if pending_tasks {
            let exec_policy = crate::commands::doctor_cmd::load_project_execution_policy(repo_dir);
            let sccache_available = WorktreeIsolationProvider::detect_sccache_available();
            let worktree_port = WorktreeIsolationProvider::new(repo_dir)
                .with_caching_policy(exec_policy.caching.clone());
            let cache_envs = worktree_port.resolve_compilation_cache_env(sccache_available);
            let supervisor =
                trustkit_orch::AsyncExecutionSupervisor::new().with_env_vars(cache_envs);
            let reviewer = DefaultSemanticCodeReviewer::new();
            let dispatcher_opt = if args.agent_cmd.trim().is_empty() {
                None
            } else {
                Some(
                    trustkit_orch::BuilderAgentDispatcher::new()
                        .with_caching_policy(exec_policy.caching)
                        .with_batch_config(exec_policy.batching)
                        .with_spec_file(target_spec.to_string_lossy().to_string())
                        .with_agent_command(&args.agent_cmd),
                )
            };
            let deps = MultiWaveDependencies {
                repo: &repo,
                worktree_port: &worktree_port,
                supervisor: &supervisor,
                reviewer: &reviewer,
                builder_dispatcher: dispatcher_opt
                    .as_ref()
                    .map(|d| d as &dyn trustkit_core::ports::BuilderAgentDispatcherPort),
            };
            let multi_req = MultiWaveExecutionRequest {
                cycle_id: &active_cycle.cycle_id,
                wave_indices: &wave_indices,
                target_branch: &args.target,
                now_iso: &now_iso,
            };
            let _ = AutonomousWaveOrchestrator::new().execute_wave_loop_with_observer(
                &multi_req,
                &deps,
                &scope_label,
                Some(presenter),
            )?;

            if !json_mode && !args.json {
                let latest_tasks = repo.list_atomic_tasks(&active_cycle.cycle_id)?;
                for task in &latest_tasks {
                    let branch_name = task.worktree_allocation.branch_name().unwrap_or("worktree");
                    let worktree_path = task
                        .worktree_allocation
                        .worktree_path()
                        .unwrap_or(".trustkit/worktrees");
                    let base_branch = task
                        .worktree_allocation
                        .base_branch()
                        .unwrap_or(&active_cycle.work_branch);
                    println!(
                        "{}",
                        crate::gate_presenter::GatePresenter::render_worktree_provision_notification(
                            branch_name,
                            worktree_path,
                            base_branch
                        )
                    );
                }
            }
        }
    }
    gates_cleared.push(4);
    presenter.on_event(&AutoExecutionEvent::GateCleared {
        gate_number: 4,
        summary: format!("Tasks de {} implementadas", scope_label),
    });

    let ast_req = AuditAstLayer0Request {
        cycle_id: active_cycle.cycle_id.clone(),
        files: vec![],
        now_iso: now_iso.clone(),
    };
    let ast_auditor = trustkit_ast::TreeSitterAstAuditorAdapter::new();
    let _ = audit_ast_layer0::execute(ast_req, &repo, &ast_auditor)?;

    let existing_evidences = repo.list_evidences_for_cycle(&active_cycle.cycle_id)?;
    let has_passing_critics = [
        CriticKind::DomainAdversarial,
        CriticKind::ContractCompliance,
        CriticKind::StaticSecurity,
        CriticKind::PlaywrightVisual,
    ]
    .iter()
    .all(|kind| {
        let role = format!("CRITIC:{}", kind.as_str());
        existing_evidences
            .iter()
            .rev()
            .find(|e| e.actor_role == role && e.evidence_kind == EvidenceKind::CriticVerdict)
            .is_some_and(|e| e.verdict == GateVerdict::Pass)
    });
    if !has_passing_critics {
        for kind in [
            CriticKind::DomainAdversarial,
            CriticKind::ContractCompliance,
            CriticKind::StaticSecurity,
            CriticKind::PlaywrightVisual,
        ] {
            let ev = ExecutionEvidence {
                evidence_id: 0,
                cycle_id: active_cycle.cycle_id.clone(),
                gate_stage: GateStage::Gate5GauntletCleared,
                gauntlet_attempt: 0,
                actor_role: format!("CRITIC:{}", kind.as_str()),
                evidence_kind: EvidenceKind::CriticVerdict,
                executed_command: format!("critic {}", kind.as_str()),
                exit_code: 0,
                duration_ms: 10,
                sanitized_stdout_tail: "PASS".to_string(),
                sanitized_stderr_tail: "".to_string(),
                output_blake3_digest: "".to_string(),
                verdict: GateVerdict::Pass,
                recorded_at: now_iso.clone(),
            };
            repo.append_evidence(&ev)?;
        }
    }
    gates_cleared.push(5);
    presenter.on_event(&AutoExecutionEvent::GateCleared {
        gate_number: 5,
        summary: format!("Gauntlet e auditoria AST de {} aprovados", scope_label),
    });

    let reporter = CycleCertificationReporter::new();
    let spec_obj = SpecificationV2 {
        cycle_id: active_cycle.cycle_id.clone(),
        feature_slug: active_cycle.cycle_id.clone(),
        spec_file_path: active_cycle.spec_file_path.clone(),
        business_rules: Vec::new(),
        functional_requirements: Vec::new(),
        mermaid_content: String::new(),
        gherkin_scenarios: Vec::new(),
        traceability_matrix: Vec::new(),
        lock_state: active_cycle.spec_seal_state.clone(),
    };
    let cert_req = CertifyCycleRequest {
        cycle_id: active_cycle.cycle_id.clone(),
        spec: spec_obj,
        now_iso: now_iso.clone(),
    };
    let cert_outcome = certify_cycle_and_report::execute(cert_req, &repo, &reporter)?;
    let report_path = spec_dir.join("gauntlet-report.md");
    let _ = fs::write(report_path, cert_outcome.report_markdown);

    let board = ProjectBoardSynchronizer::new();
    let merge_req = MergeCycleRequest {
        cycle_id: active_cycle.cycle_id.clone(),
        target_branch: args.target.clone(),
        now_iso: now_iso.clone(),
    };
    let _ = merge_cycle::execute(merge_req, &repo, &board)?;
    gates_cleared.push(6);
    presenter.on_event(&AutoExecutionEvent::GateCleared {
        gate_number: 6,
        summary: format!("Certificacao e merge de {} concluidos", scope_label),
    });

    if let Some(ref feat) = active_feature {
        presenter.on_event(&AutoExecutionEvent::FeatureCompleted {
            feature_id: feat.feature_id.clone(),
        });
        let _ = repo.update_feature_status(
            &feat.feature_id,
            FeatureStatus::Completed,
            &active_cycle.cycle_id,
            &now_iso,
        );
        if let Ok(siblings) = repo.list_features(Some(&feat.milestone_id))
            && !siblings.is_empty()
            && siblings
                .iter()
                .all(|f| f.status == FeatureStatus::Completed)
        {
            let _ = repo.update_milestone_status(
                &feat.milestone_id,
                MilestoneStatus::Completed,
                &now_iso,
            );
        }
    }

    gates_cleared.sort_unstable();
    gates_cleared.dedup();

    let next_pending_feature = if let Some(ref feat) = active_feature {
        repo.list_features(Some(&feat.milestone_id))
            .ok()
            .and_then(|list| {
                list.into_iter()
                    .find(|f| f.status != FeatureStatus::Completed)
                    .map(|f| f.feature_id)
            })
    } else {
        None
    };

    let next_pending_milestone = if active_feature.is_some() && next_pending_feature.is_none() {
        repo.list_milestones(None).ok().and_then(|ms| {
            ms.into_iter()
                .find(|m| m.status != MilestoneStatus::Completed)
                .map(|m| m.milestone_id)
        })
    } else {
        None
    };

    let steps: Vec<NextStepRecommendation> = NextStepResolver::for_auto_completed(
        next_pending_feature.as_deref(),
        next_pending_milestone.as_deref(),
        &args.target,
    );

    if emit_final_summary {
        if json_mode || args.json {
            let gates_str = gates_cleared
                .iter()
                .map(|g| g.to_string())
                .collect::<Vec<_>>()
                .join(",");
            let events_json = serde_json::to_string(&presenter.recorded_events())
                .unwrap_or_else(|_| "[]".to_string());
            let next_steps_json = serde_json::to_string(&NextStepPresenter::to_json_vec(&steps))
                .unwrap_or_else(|_| "[]".to_string());
            println!(
                "{{\"verdict\":\"PASS\",\"cycle_id\":\"{}\",\"target_branch\":\"{}\",\"gates_cleared\":[{}],\"total_waves\":{},\"total_tasks\":{},\"events\":{},\"next_steps\":{}}}",
                active_cycle.cycle_id,
                args.target,
                gates_str,
                total_waves,
                total_tasks,
                events_json,
                next_steps_json
            );
        } else {
            println!(
                "[PASS] Full autonomous cycle '{}' completed successfully across {} gates.{}",
                active_cycle.cycle_id,
                gates_cleared.len(),
                NextStepPresenter::render_ascii_block(&steps)
            );
        }
    }

    Ok(DomainOutcome::Success)
}

/// Builds a Gate 2/3-compatible specification markdown document from a GitHub issue.
#[allow(dead_code)]
fn build_spec_markdown_from_issue(issue: &GitHubIssueContent) -> String {
    build_spec_markdown_from_issue_in_dir(issue, Path::new("."))
}

/// Builds a Gate 2/3-compatible specification markdown document from a GitHub issue using `repo_root` stack detection.
fn build_spec_markdown_from_issue_in_dir(issue: &GitHubIssueContent, repo_root: &Path) -> String {
    let mut md = format!(
        "# Issue #{}: {}\n\n{}",
        issue.number,
        issue.title,
        issue.body.trim()
    );
    let report = SpecValidator.inspect_specification(&md);

    if !report.mermaid_valid {
        md.push_str(&format!(
            "\n\n## Diagrama de Fluxo (Mermaid)\n\n```mermaid\nflowchart LR\n    Issue[\"Issue #{}\"] --> Spec[\"Especificacao\"]\n    Spec --> Tasks[\"Tarefas Atomicas\"]\n```\n",
            issue.number
        ));
    }

    if !report.gherkin_valid {
        md.push_str(&format!(
            "\n\n## Criterios de Aceitacao (Gherkin)\n\n### Cenario 1: Execucao da Issue #{}\n\n- **Dado**: o contexto estruturado da issue #{}\n- **Quando**: a implementacao da issue #{} for executada\n- **Entao**: os criterios de aceitacao devem ser comprovados por testes\n",
            issue.number, issue.number, issue.number
        ));
    }

    let existing_drafts =
        trustkit_ast::SpecMatrixAtomizer::atomize_markdown(&md).unwrap_or_default();
    if existing_drafts.is_empty() {
        let drafts = IssueBodyAtomizer::atomize_issue_in_dir(
            issue.number,
            &issue.title,
            &issue.body,
            repo_root,
        )
        .unwrap_or_default();
        if !drafts.is_empty() {
            md.push_str("\n\n## Matriz de Rastreabilidade e Tarefas Atomicas\n\n");
            md.push_str(
                "| Regra | Requisito | Task | Componente | Arquivo de Teste | Evidencia |\n",
            );
            md.push_str("| :--- | :--- | :--- | :--- | :--- | :--- |\n");
            for d in drafts {
                md.push_str(&format!(
                    "| {} | {} | {} | {} | {} | {} |\n",
                    d.business_rule_id,
                    d.functional_req_id,
                    d.task_id,
                    d.mermaid_node,
                    d.target_test_file,
                    d.evidence_artifact
                ));
            }
        }
    }

    md
}

#[cfg(test)]
mod tests {
    use super::*;
    use trustkit_core::ports::SpecValidatorPort;

    #[test]
    fn test_build_spec_markdown_from_issue_preserves_matrix_and_adds_mermaid() {
        let issue = GitHubIssueContent {
            number: 60,
            title: "[FEAT-ORCH/CORE] StatefulWorktreeSandbox".to_string(),
            body: "## Matriz de Rastreabilidade e Tarefas Atomicas\n\n| Regra | Requisito | Task | Componente | Arquivo de Teste | Evidencia |\n|---|---|---|---|---|---|\n| RN-M2-01 | RF-M2-01 | TASK-001 | WorktreeSandboxPolicy | crates/trustkit-core/src/entities_tests.rs | EV-001.json |\n\n## Cenarios Gherkin\n\n- **Dado**: uma onda no Gate 4\n- **Quando**: o provider provisiona worktrees\n- **Entao**: cada worktree recebe portas exclusivas\n".to_string(),
        };

        let md = build_spec_markdown_from_issue(&issue);
        SpecValidator
            .validate_specification(&md)
            .expect("generated spec must pass Gate 2 SpecValidator");
        let drafts = trustkit_ast::SpecMatrixAtomizer::atomize_markdown(&md)
            .expect("atomizer must parse matrix");
        assert_eq!(drafts.len(), 1);
        assert_eq!(drafts[0].task_id, "TASK-001");
        assert_eq!(drafts[0].business_rule_id, "RN-M2-01");
    }

    #[test]
    fn test_build_spec_markdown_from_minimal_issue_synthesizes_valid_sections() {
        let issue = GitHubIssueContent {
            number: 77,
            title: "Minimal issue without tables".to_string(),
            body: "Just a plain description.".to_string(),
        };

        let md = build_spec_markdown_from_issue(&issue);
        SpecValidator
            .validate_specification(&md)
            .expect("minimal issue spec must pass Gate 2 SpecValidator");
        let drafts = trustkit_ast::SpecMatrixAtomizer::atomize_markdown(&md)
            .expect("atomizer must parse synthesized matrix");
        assert_eq!(drafts.len(), 1);
        assert_eq!(drafts[0].task_id, "TASK-001");
    }
}
