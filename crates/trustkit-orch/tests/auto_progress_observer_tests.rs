// Tests for progress event emission in AutonomousWaveOrchestrator.
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle III: Test-First & Anti-Cheat.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::sync::Mutex;
use trustkit_core::auto_progress_entities::{
    AutoExecutionEvent, AutoProgressObserverPort, TaskExecutionStage,
};
use trustkit_core::entities::{
    ArtifactSeal, AtomicTask, ExecutionEvidence, GateStage, SddCycle, TaskNode, WaveSchedule,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::{
    AsyncExecutionSupervisorPort, CycleEvidenceRepositoryPort, SupervisedExecutionOutcome,
    SupervisedExecutionRequest, WorktreeIsolationPort, WorktreeStatus,
};
use trustkit_core::special_cases::{ActiveCycleLookup, TddLifecycleState, WorktreeAllocation};
use trustkit_orch::autonomous_wave_orchestrator::{
    AutonomousWaveOrchestrator, DefaultSemanticCodeReviewer, MultiWaveDependencies,
    MultiWaveExecutionRequest,
};

struct MockRepo {
    tasks: Mutex<Vec<AtomicTask>>,
}

impl MockRepo {
    fn new(tasks: Vec<AtomicTask>) -> Self {
        Self {
            tasks: Mutex::new(tasks),
        }
    }
}

impl CycleEvidenceRepositoryPort for MockRepo {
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
        Ok(self
            .tasks
            .lock()
            .unwrap()
            .iter()
            .find(|t| t.task_id == task_id)
            .cloned())
    }
    fn update_task_tdd_phase(
        &self,
        _cycle_id: &str,
        task_id: &str,
        state: &TddLifecycleState,
    ) -> Result<(), DomainViolation> {
        if let Some(t) = self
            .tasks
            .lock()
            .unwrap()
            .iter_mut()
            .find(|t| t.task_id == task_id)
        {
            t.tdd_lifecycle_state = state.clone();
        }
        Ok(())
    }
    fn advance_cycle_gate(
        &self,
        _cycle_id: &str,
        _next_gate: GateStage,
    ) -> Result<(), DomainViolation> {
        Ok(())
    }
}

struct MockWorktree;
impl WorktreeIsolationPort for MockWorktree {
    fn provision_worktree(
        &self,
        _cycle_id: &str,
        task_id: &str,
        _base_branch: &str,
    ) -> Result<WorktreeAllocation, DomainViolation> {
        Ok(WorktreeAllocation::Provisioned {
            worktree_path: format!(".trustkit/worktrees/{task_id}"),
            branch_name: format!("worktree/{task_id}"),
            base_branch: "develop".to_string(),
        })
    }
    fn check_worktree_status(
        &self,
        _worktree_path: &str,
    ) -> Result<WorktreeStatus, DomainViolation> {
        Ok(WorktreeStatus {
            worktree_path: ".trustkit/worktrees/mock".to_string(),
            branch_name: "worktree/mock".to_string(),
            is_clean: true,
            head_commit_sha: "abc1234".to_string(),
        })
    }
    fn merge_and_prune_worktree(
        &self,
        _task_id: &str,
        _worktree_path: &str,
        _target_branch: &str,
    ) -> Result<String, DomainViolation> {
        Ok("abc1234567890".to_string())
    }
}

struct MockTddSupervisor {
    calls: Mutex<usize>,
}
impl MockTddSupervisor {
    fn new() -> Self {
        Self {
            calls: Mutex::new(0),
        }
    }
}
impl AsyncExecutionSupervisorPort for MockTddSupervisor {
    fn execute_supervised(
        &self,
        _request: &SupervisedExecutionRequest,
    ) -> Result<SupervisedExecutionOutcome, DomainViolation> {
        let mut c = self.calls.lock().unwrap();
        *c += 1;
        let exit_code = if *c % 2 == 1 { 1 } else { 0 };
        Ok(SupervisedExecutionOutcome {
            exit_code,
            duration_ms: 5,
            stdout_tail: "ok".to_string(),
            stderr_tail: String::new(),
            output_blake3_digest: "digest".to_string(),
        })
    }
}

struct EventRecorder {
    events: Mutex<Vec<AutoExecutionEvent>>,
}
impl EventRecorder {
    fn new() -> Self {
        Self {
            events: Mutex::new(Vec::new()),
        }
    }
}
impl AutoProgressObserverPort for EventRecorder {
    fn on_event(&self, event: &AutoExecutionEvent) {
        self.events.lock().unwrap().push(event.clone());
    }
}

#[test]
fn test_orchestrator_emits_wave_and_task_lifecycle_events() {
    let task = AtomicTask {
        cycle_id: "cycle-1".to_string(),
        task_id: "TASK-001".to_string(),
        title: "Implementar evento".to_string(),
        architectural_layer: "CORE".to_string(),
        wave_index: 1,
        depends_on: vec![],
        expected_files: vec!["src/lib.rs".to_string()],
        target_test_file: "tests/t1.rs".to_string(),
        tdd_lifecycle_state: TddLifecycleState::AwaitingRedPhase,
        red_evidence_id: 0,
        green_evidence_id: 0,
        worktree_allocation: WorktreeAllocation::NotProvisioned,
        commit_sha: "UNCOMMITTED".to_string(),
    };

    let repo = MockRepo::new(vec![task]);
    let worktree_port = MockWorktree;
    let supervisor = MockTddSupervisor::new();
    let reviewer = DefaultSemanticCodeReviewer::new();
    let recorder = EventRecorder::new();

    let orchestrator = AutonomousWaveOrchestrator::new();
    let req = MultiWaveExecutionRequest {
        cycle_id: "cycle-1",
        wave_indices: &[1],
        target_branch: "develop",
        now_iso: "2026-11-28T14:00:00Z",
    };
    let deps = MultiWaveDependencies {
        repo: &repo,
        worktree_port: &worktree_port,
        supervisor: &supervisor,
        reviewer: &reviewer,
        builder_dispatcher: None,
    };

    let outcome = orchestrator
        .execute_wave_loop_with_observer(&req, &deps, "M01-F01", Some(&recorder))
        .expect("wave loop should succeed");
    assert_eq!(outcome.tasks_executed.len(), 1);

    let events = recorder.events.lock().unwrap();
    assert!(events.iter().any(|e| matches!(
        e,
        AutoExecutionEvent::WaveStarted {
            wave_index: 1,
            total_waves: 1
        }
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        AutoExecutionEvent::TaskStarted { scope_label, task_id, .. }
        if scope_label == "M01-F01" && task_id == "TASK-001"
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        AutoExecutionEvent::TaskStageUpdated {
            stage: TaskExecutionStage::RedVerified,
            ..
        }
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        AutoExecutionEvent::TaskStageUpdated {
            stage: TaskExecutionStage::GreenVerified,
            ..
        }
    )));
    assert!(events.iter().any(|e| matches!(
        e,
        AutoExecutionEvent::TaskCompleted { scope_label, task_id, .. }
        if scope_label == "M01-F01" && task_id == "TASK-001"
    )));
}
