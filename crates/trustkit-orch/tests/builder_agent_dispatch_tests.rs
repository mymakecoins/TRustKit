// Integration tests for TASK-007: Builder Agent Dispatch (RF-007 / RN-007).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle III: Test-First & Anti-Cheat.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tempfile::tempdir;
use trustkit_core::entities::{
    ArtifactSeal, AtomicTask, ExecutionEvidence, GateStage, GateVerdict, SddCycle, TaskNode,
    WaveSchedule,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::{
    AsyncExecutionSupervisorPort, BuilderAgentDispatcherPort, CycleEvidenceRepositoryPort,
    SupervisedExecutionOutcome, SupervisedExecutionRequest, WorktreeIsolationPort, WorktreeStatus,
};
use trustkit_core::special_cases::{ActiveCycleLookup, TddLifecycleState, WorktreeAllocation};
use trustkit_orch::autonomous_wave_orchestrator::{
    AutonomousWaveOrchestrator, DefaultSemanticCodeReviewer, MultiWaveDependencies,
    MultiWaveExecutionRequest,
};
use trustkit_orch::builder_agent_dispatch::{
    JuryDispatchRequest, JuryMemberSpec, MultiModelJuryDispatcher, parse_juror_vote_output,
};
use trustkit_orch::builder_agent_dispatcher::BuilderAgentDispatcher;

struct SpyBuilderDispatcher {
    called: Arc<AtomicBool>,
}

impl SpyBuilderDispatcher {
    fn new() -> (Self, Arc<AtomicBool>) {
        let flag = Arc::new(AtomicBool::new(false));
        (
            Self {
                called: Arc::clone(&flag),
            },
            flag,
        )
    }
}

impl BuilderAgentDispatcherPort for SpyBuilderDispatcher {
    fn dispatch_builder_in_worktree(
        &self,
        cycle_id: &str,
        task_id: &str,
        worktree_path: &str,
        _target_test_file: &str,
        _expected_files: &[String],
    ) -> Result<SupervisedExecutionOutcome, DomainViolation> {
        assert_eq!(cycle_id, "test-cycle");
        assert_eq!(task_id, "TASK-007");
        assert!(!worktree_path.is_empty());
        self.called.store(true, Ordering::SeqCst);
        Ok(SupervisedExecutionOutcome {
            exit_code: 0,
            duration_ms: 5,
            stdout_tail: "Builder dispatched successfully".to_string(),
            stderr_tail: "".to_string(),
            output_blake3_digest: "digest".to_string(),
        })
    }
}

struct MockEvidenceRepo {
    tasks: std::sync::Mutex<Vec<AtomicTask>>,
}

impl MockEvidenceRepo {
    fn new(tasks: Vec<AtomicTask>) -> Self {
        Self {
            tasks: std::sync::Mutex::new(tasks),
        }
    }
}

impl CycleEvidenceRepositoryPort for MockEvidenceRepo {
    fn save_cycle(&self, _cycle: &SddCycle) -> Result<(), DomainViolation> {
        Ok(())
    }
    fn find_active_cycle(&self) -> Result<ActiveCycleLookup, DomainViolation> {
        Ok(ActiveCycleLookup::NoActiveCycle)
    }
    fn save_artifact_seal(&self, _seal: &ArtifactSeal) -> Result<u64, DomainViolation> {
        Ok(1)
    }
    fn list_artifact_seals(&self, _cycle_id: &str) -> Result<Vec<ArtifactSeal>, DomainViolation> {
        Ok(vec![])
    }
    fn append_evidence(&self, _evidence: &ExecutionEvidence) -> Result<u64, DomainViolation> {
        Ok(1)
    }
    fn list_evidences_for_cycle(
        &self,
        _cycle_id: &str,
    ) -> Result<Vec<ExecutionEvidence>, DomainViolation> {
        Ok(vec![])
    }
    fn update_cycle_spec_lock(
        &self,
        _cycle_id: &str,
        _blake3_digest: &str,
        _locked_state: &str,
    ) -> Result<(), DomainViolation> {
        Ok(())
    }
    fn save_atomic_tasks(
        &self,
        _cycle_id: &str,
        _tasks: &[TaskNode],
        _wave_schedule: &WaveSchedule,
    ) -> Result<(), DomainViolation> {
        Ok(())
    }
    fn list_atomic_tasks(&self, _cycle_id: &str) -> Result<Vec<AtomicTask>, DomainViolation> {
        Ok(self.tasks.lock().unwrap().clone())
    }
    fn find_atomic_task(
        &self,
        _cycle_id: &str,
        task_id: &str,
    ) -> Result<Option<AtomicTask>, DomainViolation> {
        let guard = self.tasks.lock().unwrap();
        Ok(guard.iter().find(|t| t.task_id == task_id).cloned())
    }
    fn update_task_tdd_phase(
        &self,
        _cycle_id: &str,
        task_id: &str,
        state: &TddLifecycleState,
    ) -> Result<(), DomainViolation> {
        let mut guard = self.tasks.lock().unwrap();
        if let Some(t) = guard.iter_mut().find(|t| t.task_id == task_id) {
            t.tdd_lifecycle_state = state.clone();
        }
        Ok(())
    }
    fn advance_cycle_gate(
        &self,
        _cycle_id: &str,
        _target_gate: GateStage,
    ) -> Result<(), DomainViolation> {
        Ok(())
    }
}

struct MockWorktreeProvider;

impl WorktreeIsolationPort for MockWorktreeProvider {
    fn provision_worktree(
        &self,
        _cycle_id: &str,
        task_id: &str,
        target_branch: &str,
    ) -> Result<WorktreeAllocation, DomainViolation> {
        Ok(WorktreeAllocation::Provisioned {
            worktree_path: format!("/tmp/worktree-{}", task_id),
            branch_name: format!("worktree/{}", task_id),
            base_branch: target_branch.to_string(),
        })
    }
    fn check_worktree_status(
        &self,
        _worktree_path: &str,
    ) -> Result<WorktreeStatus, DomainViolation> {
        Ok(WorktreeStatus {
            worktree_path: "/tmp/worktree-TASK-007".to_string(),
            branch_name: "worktree/TASK-007".to_string(),
            is_clean: true,
            head_commit_sha: "head_commit_sha".to_string(),
        })
    }
    fn merge_and_prune_worktree(
        &self,
        _task_id: &str,
        _worktree_path: &str,
        _target_branch: &str,
    ) -> Result<String, DomainViolation> {
        Ok("commit-sha-task-007".to_string())
    }
}

struct StepSensitiveSupervisor {
    call_count: std::sync::atomic::AtomicUsize,
}

impl StepSensitiveSupervisor {
    fn new() -> Self {
        Self {
            call_count: std::sync::atomic::AtomicUsize::new(0),
        }
    }
}

impl AsyncExecutionSupervisorPort for StepSensitiveSupervisor {
    fn execute_supervised(
        &self,
        _request: &SupervisedExecutionRequest,
    ) -> Result<SupervisedExecutionOutcome, DomainViolation> {
        let count = self.call_count.fetch_add(1, Ordering::SeqCst);
        let exit_code = if count == 0 { 101 } else { 0 };
        let stdout = if count == 0 {
            "test failed as expected in red phase".to_string()
        } else {
            "test passed in green phase".to_string()
        };

        Ok(SupervisedExecutionOutcome {
            exit_code,
            duration_ms: 10,
            stdout_tail: stdout,
            stderr_tail: "".to_string(),
            output_blake3_digest: "hash".to_string(),
        })
    }
}

#[test]
fn test_builder_agent_dispatcher_materializes_expected_files() {
    let dir = tempdir().expect("tempdir");
    let wt_path = dir.path().to_str().expect("path");
    let dispatcher = BuilderAgentDispatcher::new()
        .with_agent_command(
            "sh -c 'echo \"pub fn ok() {}\" >> crates/trustkit-orch/src/new_mod.rs'",
        )
        .with_cargo_target_dir_prefix("target/test_isolated");

    let expected = vec![
        "crates/trustkit-orch/src/new_mod.rs".to_string(),
        "crates/trustkit-orch/src/another_mod.rs".to_string(),
    ];

    let outcome = dispatcher
        .dispatch_builder_in_worktree("cyc-1", "TASK-007", wt_path, "tests/dummy.rs", &expected)
        .expect("dispatch should succeed");

    assert_eq!(outcome.exit_code, 0);
    assert!(
        dir.path()
            .join("crates/trustkit-orch/src/new_mod.rs")
            .exists()
    );
    assert!(
        dir.path()
            .join("crates/trustkit-orch/src/another_mod.rs")
            .exists()
    );
}

#[test]
fn test_builder_agent_dispatcher_fails_when_worktree_missing() {
    let dispatcher = BuilderAgentDispatcher::new();
    let result = dispatcher.dispatch_builder_in_worktree(
        "cyc-1",
        "TASK-007",
        "/path/that/does/not/exist/ever/12345",
        "tests/dummy.rs",
        &[],
    );

    assert!(result.is_err());
    match result {
        Err(DomainViolation::InfrastructureBoundaryFault { subsystem, details }) => {
            assert_eq!(subsystem, "builder_agent_dispatcher");
            assert!(details.contains("Worktree path does not exist"));
        }
        _ => panic!("Expected InfrastructureBoundaryFault"),
    }
}

#[test]
fn test_autonomous_wave_orchestrator_dispatches_builder_between_red_and_green() {
    let task = AtomicTask {
        cycle_id: "test-cycle".to_string(),
        task_id: "TASK-007".to_string(),
        title: "Dispatch do Agente Construtor".to_string(),
        architectural_layer: "ORCH".to_string(),
        wave_index: 3,
        depends_on: vec![],
        expected_files: vec!["crates/trustkit-orch/src/builder_agent_dispatcher.rs".to_string()],
        target_test_file: "crates/trustkit-orch/tests/builder_agent_dispatch_tests.rs".to_string(),
        tdd_lifecycle_state: TddLifecycleState::AwaitingRedPhase,
        red_evidence_id: 0,
        green_evidence_id: 0,
        worktree_allocation: WorktreeAllocation::NotProvisioned,
        commit_sha: "UNCOMMITTED".to_string(),
    };

    let repo = MockEvidenceRepo::new(vec![task]);
    let worktree_port = MockWorktreeProvider;
    let supervisor = StepSensitiveSupervisor::new();
    let reviewer = DefaultSemanticCodeReviewer::new();
    let (spy_dispatcher, called_flag) = SpyBuilderDispatcher::new();

    let orchestrator = AutonomousWaveOrchestrator::new();
    let req = MultiWaveExecutionRequest {
        cycle_id: "test-cycle",
        wave_indices: &[3],
        target_branch: "develop",
        now_iso: "2026-11-11T21:00:00Z",
    };
    let deps = MultiWaveDependencies {
        repo: &repo,
        worktree_port: &worktree_port,
        supervisor: &supervisor,
        reviewer: &reviewer,
        builder_dispatcher: Some(&spy_dispatcher),
    };

    let outcome = orchestrator
        .execute_wave_loop(&req, &deps)
        .expect("orchestrator execution must succeed");

    assert_eq!(outcome.overall_verdict, GateVerdict::Pass);
    assert!(
        called_flag.load(Ordering::SeqCst),
        "BuilderAgentDispatcherPort must have been called between RED and GREEN"
    );
}

#[test]
fn test_builder_agent_dispatcher_never_rewrites_red_test_assertions() {
    let dir = tempdir().expect("tempdir");
    let wt_path = dir.path().to_str().expect("path");
    let test_rel = "tests/m01_contract.test.ts";
    let test_full = dir.path().join(test_rel);
    std::fs::create_dir_all(test_full.parent().unwrap()).expect("mkdir");
    let original_red_test = "import test from 'node:test';\nimport assert from 'node:assert/strict';\ntest('red', () => {\n  assert.fail('TASK RED ASSERTION: TASK-001 not implemented yet');\n});\n";
    std::fs::write(&test_full, original_red_test).expect("write red test");

    let dispatcher = BuilderAgentDispatcher::new().with_agent_command(
        "sh -c 'mkdir -p src && echo \"export const ok = true;\" > src/impl.ts'",
    );
    let outcome = dispatcher
        .dispatch_builder_in_worktree("cyc-1", "TASK-001", wt_path, test_rel, &[])
        .expect("dispatch with agent_command should run");
    assert_eq!(outcome.exit_code, 0);

    let after = std::fs::read_to_string(&test_full).expect("read test");
    assert!(
        after.contains("TASK RED ASSERTION: TASK-001 not implemented yet"),
        "BuilderAgentDispatcher must NEVER rewrite RED assertions into assert.ok(true): {after}"
    );
    assert!(
        !after.contains("assert.ok(true)"),
        "BuilderAgentDispatcher must NEVER inject assert.ok(true)"
    );
}

#[test]
fn test_builder_agent_dispatcher_fails_without_agent_command() {
    let dir = tempdir().expect("tempdir");
    let wt_path = dir.path().to_str().expect("path");
    let dispatcher = BuilderAgentDispatcher::new();

    let result = dispatcher.dispatch_builder_in_worktree(
        "cyc-1",
        "TASK-001",
        wt_path,
        "tests/m01.test.ts",
        &["src/index.ts".to_string()],
    );

    assert!(
        result.is_err(),
        "Dispatcher without agent_command must fail instead of simulating implementation"
    );
    match result {
        Err(DomainViolation::InfrastructureBoundaryFault { subsystem, details }) => {
            assert_eq!(subsystem, "builder_agent_dispatcher");
            assert!(details.contains("--agent-cmd"));
        }
        other => panic!("Expected InfrastructureBoundaryFault, got {other:?}"),
    }
}

#[test]
fn test_builder_agent_dispatcher_passes_task_context_env_and_templates() {
    let dir = tempdir().expect("tempdir");
    let wt_path = dir.path().to_str().expect("path");
    let out_file = dir.path().join("captured_context.txt");
    let cmd = format!(
        "sh -c 'printf \"%s|%s|%s|%s|%s|{{task_id}}|{{spec_file}}\" \"$TRUSTKIT_CYCLE_ID\" \"$TRUSTKIT_TASK_ID\" \"$TRUSTKIT_SPEC_FILE\" \"$TRUSTKIT_TARGET_TEST_FILE\" \"$TRUSTKIT_EXPECTED_FILES\" > {}'",
        out_file.display()
    );

    let dispatcher = BuilderAgentDispatcher::new()
        .with_spec_file("docs/specs/cyc-1/spec.md")
        .with_agent_command(cmd);

    let expected = vec!["src/domain.ts".to_string(), "src/app.ts".to_string()];
    let outcome = dispatcher
        .dispatch_builder_in_worktree(
            "cyc-1",
            "TASK-002",
            wt_path,
            "tests/domain.test.ts",
            &expected,
        )
        .expect("dispatch with context should succeed");
    assert_eq!(outcome.exit_code, 0);

    let captured = std::fs::read_to_string(&out_file).expect("read captured context");
    assert_eq!(
        captured,
        "cyc-1|TASK-002|docs/specs/cyc-1/spec.md|tests/domain.test.ts|src/domain.ts,src/app.ts|TASK-002|docs/specs/cyc-1/spec.md"
    );
}

#[test]
fn test_builder_agent_dispatcher_sets_trustkit_prompt_env_var() {
    let dir = tempdir().expect("tempdir");
    let wt_path = dir.path().to_str().expect("path");
    let out_file = dir.path().join("captured_prompt.txt");
    let cmd = format!(
        "sh -c 'printf \"%s\" \"$TRUSTKIT_PROMPT\" > {}'",
        out_file.display()
    );

    let dispatcher = BuilderAgentDispatcher::new()
        .with_spec_file("docs/specs/cyc-2/spec.md")
        .with_agent_command(cmd);

    let outcome = dispatcher
        .dispatch_builder_in_worktree(
            "cyc-2",
            "TASK-003",
            wt_path,
            "tests/adapter.test.ts",
            &["src/adapter.ts".to_string()],
        )
        .expect("dispatch should succeed");
    assert_eq!(outcome.exit_code, 0);

    let prompt = std::fs::read_to_string(&out_file).expect("read captured prompt");
    assert!(prompt.contains("TASK-003"));
    assert!(prompt.contains("docs/specs/cyc-2/spec.md"));
    assert!(prompt.contains("tests/adapter.test.ts"));
    assert!(prompt.contains("src/adapter.ts"));
}

#[test]
fn test_builder_agent_dispatcher_formats_known_agent_cli_invocation() {
    let prompt = "Implement TASK-001";
    assert_eq!(
        BuilderAgentDispatcher::format_known_agent_args("agy", prompt),
        Some(vec![
            "-p".to_string(),
            prompt.to_string(),
            "--mode".to_string(),
            "auto".to_string(),
            "--dangerously-skip-permissions".to_string(),
        ])
    );
    assert_eq!(
        BuilderAgentDispatcher::format_known_agent_args("claude", prompt),
        Some(vec![
            "-p".to_string(),
            prompt.to_string(),
            "--permission-mode".to_string(),
            "acceptEdits".to_string(),
            "--allowedTools".to_string(),
            "Edit,Write,Read,Glob,Grep,Bash".to_string(),
        ])
    );
    assert_eq!(
        BuilderAgentDispatcher::format_known_agent_args("gemini", prompt),
        Some(vec![
            "-p".to_string(),
            prompt.to_string(),
            "--yolo".to_string(),
        ])
    );
    assert_eq!(
        BuilderAgentDispatcher::format_known_agent_args("codex", prompt),
        Some(vec![
            "exec".to_string(),
            prompt.to_string(),
            "--full-auto".to_string(),
        ])
    );
    assert_eq!(
        BuilderAgentDispatcher::format_known_agent_args("custom-script", prompt),
        None
    );
}

#[test]
fn test_builder_agent_dispatcher_auto_detect_fails_when_no_cli_in_path() {
    let res = BuilderAgentDispatcher::resolve_auto_agent_from_dirs(&[]);
    assert!(res.is_err());
    let msg = res.unwrap_err().to_string();
    assert!(
        msg.contains("agy")
            && msg.contains("claude")
            && msg.contains("gemini")
            && msg.contains("codex")
    );
}

#[test]
fn test_builder_agent_dispatcher_propagates_non_zero_agent_exit_code() {
    let dir = tempdir().expect("tempdir");
    let wt_path = dir.path().to_str().expect("path");
    let dispatcher =
        BuilderAgentDispatcher::new().with_agent_command("sh -c 'echo agent-err >&2; exit 42'");

    let res = dispatcher.dispatch_builder_in_worktree(
        "cyc-1",
        "TASK-001",
        wt_path,
        "tests/m01.test.ts",
        &[],
    );
    assert!(
        res.is_err(),
        "Non-zero exit code from builder agent must fail immediately instead of falling through to GREEN"
    );
    let msg = res.unwrap_err().to_string();
    assert!(msg.contains("42"), "Must include exit code: {msg}");
    assert!(msg.contains("agent-err"), "Must include stderr: {msg}");
}

#[test]
fn test_builder_agent_dispatcher_rejects_silent_noop_agent() {
    let dir = tempdir().expect("tempdir");
    let wt_path = dir.path().to_str().expect("path");
    let dispatcher = BuilderAgentDispatcher::new().with_agent_command("true");

    let res = dispatcher.dispatch_builder_in_worktree(
        "cyc-1",
        "TASK-001",
        wt_path,
        "tests/m01.test.ts",
        &["src/m01.ts".to_string()],
    );
    assert!(
        res.is_err(),
        "Builder agent exiting 0 without modifying or creating any real file beyond placeholders must fail"
    );
    match res {
        Err(DomainViolation::InfrastructureBoundaryFault { subsystem, details }) => {
            assert_eq!(subsystem, "builder_agent_dispatcher");
            assert!(
                details.contains("no-op") || details.contains("without modifying"),
                "Unexpected details: {details}"
            );
        }
        other => panic!("Expected InfrastructureBoundaryFault, got {other:?}"),
    }
}

struct MockJurySupervisor {
    responses:
        std::collections::BTreeMap<String, Result<SupervisedExecutionOutcome, DomainViolation>>,
    recorded_commands: std::sync::Mutex<Vec<(String, Vec<String>)>>,
}

impl MockJurySupervisor {
    fn new(responses: Vec<(&str, Result<SupervisedExecutionOutcome, DomainViolation>)>) -> Self {
        let mut map = std::collections::BTreeMap::new();
        for (cmd, res) in responses {
            map.insert(cmd.to_string(), res);
        }
        Self {
            responses: map,
            recorded_commands: std::sync::Mutex::new(Vec::new()),
        }
    }
}

impl AsyncExecutionSupervisorPort for MockJurySupervisor {
    fn execute_supervised(
        &self,
        request: &SupervisedExecutionRequest,
    ) -> Result<SupervisedExecutionOutcome, DomainViolation> {
        self.recorded_commands
            .lock()
            .unwrap()
            .push((request.command.clone(), request.args.clone()));
        self.responses
            .get(&request.command)
            .cloned()
            .unwrap_or_else(|| {
                Ok(SupervisedExecutionOutcome {
                    exit_code: 1,
                    duration_ms: 1,
                    stdout_tail: String::new(),
                    stderr_tail: "unmocked command".to_string(),
                    output_blake3_digest: "none".to_string(),
                })
            })
    }
}

#[test]
fn test_task_002_red_phase_contract() {
    // Criterios: "Implementacao de MultiModelJuryDispatcher (RF-M4-02)"
    assert!(JuryMemberSpec::new("", "claude-sonnet", "claude").is_err());
    assert!(JuryMemberSpec::new("anthropic", "", "claude").is_err());
    assert!(JuryMemberSpec::new("anthropic", "claude-sonnet", "").is_err());

    let policy = trustkit_core::entities::CrossVendorConsensusPolicy::default();
    assert!(MultiModelJuryDispatcher::new(policy, vec![]).is_err());

    let dir = tempdir().expect("tempdir");
    let members = vec![
        JuryMemberSpec::new("anthropic", "claude-sonnet-4", "claude").expect("valid member"),
        JuryMemberSpec::new("google", "gemini-2.5-pro", "gemini").expect("valid member"),
    ];
    let dispatcher = MultiModelJuryDispatcher::new(policy, members).expect("valid dispatcher");

    let supervisor = MockJurySupervisor::new(vec![
        (
            "claude",
            Ok(SupervisedExecutionOutcome {
                exit_code: 0,
                duration_ms: 12,
                stdout_tail:
                    r#"{"approved": true, "confidence": 9, "rationale": "Invariants verified"}"#
                        .to_string(),
                stderr_tail: String::new(),
                output_blake3_digest: "h1".to_string(),
            }),
        ),
        (
            "gemini",
            Ok(SupervisedExecutionOutcome {
                exit_code: 0,
                duration_ms: 15,
                stdout_tail: "APPROVED: true\nCONFIDENCE: 8\nRATIONALE: Clean hexagonal boundary"
                    .to_string(),
                stderr_tail: String::new(),
                output_blake3_digest: "h2".to_string(),
            }),
        ),
    ]);

    let req = JuryDispatchRequest::new(
        "issue-62-202611301232",
        "TASK-002",
        dir.path(),
        "Review TASK-002 diff",
    );
    let report = dispatcher
        .dispatch_jury_with_supervisor(&req, &supervisor)
        .expect("jury dispatch must succeed");

    assert!(report.failed_members.is_empty());
    assert_eq!(report.votes.len(), 2);
    assert!(report.consensus.is_approved());
    assert_eq!(
        report.consensus,
        trustkit_core::entities::CrossVendorConsensusOutcome::Approved {
            distinct_vendors: 2,
            approvals: 2,
            total_votes: 2,
        }
    );

    let recorded = supervisor.recorded_commands.lock().unwrap();
    assert_eq!(recorded.len(), 2);
    assert_eq!(recorded[0].0, "claude");
    assert!(recorded[0].1.contains(&"-p".to_string()));
    assert_eq!(recorded[1].0, "gemini");
    assert!(recorded[1].1.contains(&"--yolo".to_string()));
}

#[test]
fn test_multi_model_jury_dispatcher_rejects_missing_worktree() {
    let policy = trustkit_core::entities::CrossVendorConsensusPolicy::default();
    let members = vec![
        JuryMemberSpec::new("anthropic", "claude-sonnet", "claude").unwrap(),
        JuryMemberSpec::new("google", "gemini-pro", "gemini").unwrap(),
    ];
    let dispatcher = MultiModelJuryDispatcher::new(policy, members).unwrap();
    let req = JuryDispatchRequest::new(
        "cyc-1",
        "TASK-002",
        "/path/that/does/not/exist/jury/99999",
        "Review",
    );
    let err = dispatcher.dispatch_jury(&req).unwrap_err();
    match err {
        DomainViolation::InfrastructureBoundaryFault { subsystem, details } => {
            assert_eq!(subsystem, "multi_model_jury_dispatcher");
            assert!(details.contains("Worktree path does not exist"));
        }
        other => panic!("Expected InfrastructureBoundaryFault, got {other:?}"),
    }
}

#[test]
fn test_multi_model_jury_dispatcher_handles_juror_failure_and_insufficient_diversity() {
    let dir = tempdir().expect("tempdir");
    let policy = trustkit_core::entities::CrossVendorConsensusPolicy::default();
    let members = vec![
        JuryMemberSpec::new("anthropic", "claude-sonnet", "claude").unwrap(),
        JuryMemberSpec::new("google", "gemini-pro", "gemini").unwrap(),
    ];
    let dispatcher = MultiModelJuryDispatcher::new(policy, members).unwrap();

    let supervisor = MockJurySupervisor::new(vec![
        (
            "claude",
            Ok(SupervisedExecutionOutcome {
                exit_code: 0,
                duration_ms: 10,
                stdout_tail: r#"{"approved": true, "confidence": 9, "rationale": "Looks good"}"#
                    .to_string(),
                stderr_tail: String::new(),
                output_blake3_digest: "h1".to_string(),
            }),
        ),
        (
            "gemini",
            Ok(SupervisedExecutionOutcome {
                exit_code: 2,
                duration_ms: 5,
                stdout_tail: String::new(),
                stderr_tail: "rate limited".to_string(),
                output_blake3_digest: "h2".to_string(),
            }),
        ),
    ]);

    let req = JuryDispatchRequest::new("cyc-1", "TASK-002", dir.path(), "Review");
    let report = dispatcher
        .dispatch_jury_with_supervisor(&req, &supervisor)
        .expect("report should still be produced");

    assert_eq!(report.votes.len(), 1);
    assert_eq!(report.failed_members.len(), 1);
    assert!(report.failed_members[0].contains("google/gemini-pro"));
    assert!(!report.consensus.is_approved());
    assert_eq!(
        report.consensus,
        trustkit_core::entities::CrossVendorConsensusOutcome::InsufficientVendorDiversity {
            distinct_vendors: 1,
            required_vendors: 2,
        }
    );
}

#[test]
fn test_multi_model_jury_dispatcher_rejects_when_juror_votes_against() {
    let dir = tempdir().expect("tempdir");
    let policy = trustkit_core::entities::CrossVendorConsensusPolicy::default();
    let members = vec![
        JuryMemberSpec::new("anthropic", "claude-sonnet", "claude").unwrap(),
        JuryMemberSpec::new("openai", "codex", "codex").unwrap(),
    ];
    let dispatcher = MultiModelJuryDispatcher::new(policy, members).unwrap();

    let supervisor = MockJurySupervisor::new(vec![
        (
            "claude",
            Ok(SupervisedExecutionOutcome {
                exit_code: 0,
                duration_ms: 10,
                stdout_tail: r#"{"approved": true, "confidence": 9, "rationale": "OK"}"#
                    .to_string(),
                stderr_tail: String::new(),
                output_blake3_digest: "h1".to_string(),
            }),
        ),
        (
            "codex",
            Ok(SupervisedExecutionOutcome {
                exit_code: 0,
                duration_ms: 11,
                stdout_tail:
                    r#"{"approved": false, "confidence": 9, "rationale": "Missing edge case"}"#
                        .to_string(),
                stderr_tail: String::new(),
                output_blake3_digest: "h2".to_string(),
            }),
        ),
    ]);

    let req = JuryDispatchRequest::new("cyc-1", "TASK-002", dir.path(), "Review");
    let report = dispatcher
        .dispatch_jury_with_supervisor(&req, &supervisor)
        .expect("report should be produced");

    assert!(!report.consensus.is_approved());
    match report.consensus {
        trustkit_core::entities::CrossVendorConsensusOutcome::Rejected {
            approvals,
            rejections,
            total_votes,
            ..
        } => {
            assert_eq!(approvals, 1);
            assert_eq!(rejections, 1);
            assert_eq!(total_votes, 2);
        }
        other => panic!("Expected Rejected, got {other:?}"),
    }

    let member = JuryMemberSpec::new("google", "gemini", "gemini").unwrap();
    assert!(parse_juror_vote_output(&member, "unstructured garbage").is_err());
}
