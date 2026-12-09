// Integration tests for Issue #78 / TASK-001: Deterministic session lifecycle hooks.
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::sync::Mutex;
use trustkit_core::entities::{
    ArtifactSeal, AtomicTask, CycleStatus, DEFAULT_HOOK_NOTES_LIMIT, ExecutionEvidence, GateStage,
    HookDecision, HookEventKind, MethodologyProfile, SddCycle, SessionContextSnapshot,
    TaskExecutionNote, TaskNode, TaskNoteKind, WaveSchedule, evaluate_prompt_submit_hook,
    evaluate_prompt_submit_without_db, evaluate_session_start_hook,
    evaluate_session_start_without_db, evaluate_stop_hook, evaluate_stop_without_db,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::CycleEvidenceRepositoryPort;
use trustkit_core::special_cases::{
    ActiveCycleLookup, BoardColumn, IssueLinkage, SpecLockState, TddLifecycleState,
    WorktreeAllocation,
};

struct InMemoryHookRepo {
    active_cycle: Mutex<ActiveCycleLookup>,
    tasks: Mutex<Vec<AtomicTask>>,
    notes: Mutex<Vec<TaskExecutionNote>>,
}

impl InMemoryHookRepo {
    fn without_cycle() -> Self {
        Self {
            active_cycle: Mutex::new(ActiveCycleLookup::NoActiveCycle),
            tasks: Mutex::new(Vec::new()),
            notes: Mutex::new(Vec::new()),
        }
    }

    fn with_cycle(cycle: SddCycle, tasks: Vec<AtomicTask>, notes: Vec<TaskExecutionNote>) -> Self {
        Self {
            active_cycle: Mutex::new(ActiveCycleLookup::Found(Box::new(cycle))),
            tasks: Mutex::new(tasks),
            notes: Mutex::new(notes),
        }
    }
}

impl CycleEvidenceRepositoryPort for InMemoryHookRepo {
    fn save_cycle(&self, _cycle: &SddCycle) -> Result<(), DomainViolation> {
        Ok(())
    }

    fn find_active_cycle(&self) -> Result<ActiveCycleLookup, DomainViolation> {
        Ok(self.active_cycle.lock().unwrap().clone())
    }

    fn save_artifact_seal(&self, _seal: &ArtifactSeal) -> Result<u64, DomainViolation> {
        Ok(1)
    }

    fn list_artifact_seals(&self, _cycle_id: &str) -> Result<Vec<ArtifactSeal>, DomainViolation> {
        Ok(Vec::new())
    }

    fn append_evidence(&self, _evidence: &ExecutionEvidence) -> Result<u64, DomainViolation> {
        Ok(1)
    }

    fn list_evidences_for_cycle(
        &self,
        _cycle_id: &str,
    ) -> Result<Vec<ExecutionEvidence>, DomainViolation> {
        Ok(Vec::new())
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

    fn list_task_notes(
        &self,
        cycle_id: &str,
        task_id: Option<&str>,
        include_archived: bool,
        limit: usize,
    ) -> Result<Vec<TaskExecutionNote>, DomainViolation> {
        let notes = self.notes.lock().unwrap();
        let mut filtered: Vec<TaskExecutionNote> = notes
            .iter()
            .filter(|n| n.cycle_id == cycle_id)
            .filter(|n| include_archived || !n.is_archived)
            .filter(|n| task_id.is_none_or(|tid| n.task_id == tid))
            .cloned()
            .collect();
        filtered.sort_by_key(|n| std::cmp::Reverse(n.note_id));
        if limit > 0 && filtered.len() > limit {
            filtered.truncate(limit);
        }
        Ok(filtered)
    }
}

fn make_cycle(cycle_id: &str, gate: GateStage, status: CycleStatus) -> SddCycle {
    SddCycle {
        cycle_id: cycle_id.to_string(),
        issue_linkage: IssueLinkage::LinkedIssue {
            issue_number: 78,
            issue_url: "https://github.com/example/trustkit/issues/78".to_string(),
            project_board_id: "proj-1".to_string(),
            project_item_id: "item-1".to_string(),
            board_column: BoardColumn::InProgress,
        },
        methodology_profile: MethodologyProfile::StandardGauntletV2,
        current_gate: gate,
        lifecycle_status: status,
        gauntlet_attempt: 0,
        spec_dir: format!("docs/specs/{cycle_id}"),
        spec_file_path: format!("docs/specs/{cycle_id}/spec.md"),
        spec_seal_state: SpecLockState::DraftUnverified,
        work_branch: "worktree/TASK-001".to_string(),
        base_commit_sha: "a".repeat(40),
        pre_existing_dirty_files: Vec::new(),
        created_at: "2026-12-09T04:23:00Z".to_string(),
        updated_at: "2026-12-09T04:23:00Z".to_string(),
    }
}

fn make_task(
    cycle_id: &str,
    task_id: &str,
    wave_index: u32,
    tdd_state: TddLifecycleState,
    worktree: WorktreeAllocation,
) -> AtomicTask {
    AtomicTask {
        cycle_id: cycle_id.to_string(),
        task_id: task_id.to_string(),
        title: format!("Implement {task_id}"),
        architectural_layer: "CORE".to_string(),
        wave_index,
        depends_on: Vec::new(),
        expected_files: vec![format!("src/{task_id}.rs")],
        target_test_file: format!("tests/{task_id}_tests.rs"),
        tdd_lifecycle_state: tdd_state,
        red_evidence_id: 0,
        green_evidence_id: 0,
        worktree_allocation: worktree,
        commit_sha: "UNCOMMITTED".to_string(),
    }
}

fn make_note(
    note_id: u64,
    cycle_id: &str,
    task_id: &str,
    kind: TaskNoteKind,
    message: &str,
) -> TaskExecutionNote {
    TaskExecutionNote {
        note_id,
        cycle_id: cycle_id.to_string(),
        task_id: task_id.to_string(),
        kind,
        message: message.to_string(),
        is_archived: false,
        created_at: "2026-12-09T04:24:00Z".to_string(),
    }
}

#[test]
fn test_hooks_without_db_or_active_cycle_allow_without_noise() {
    let ss_no_db = evaluate_session_start_without_db();
    assert_eq!(ss_no_db.hook_event, HookEventKind::SessionStart);
    assert_eq!(ss_no_db.decision, HookDecision::Allow);
    assert!(!ss_no_db.has_active_cycle);
    assert!(ss_no_db.additional_context.is_empty());

    let ps_no_db = evaluate_prompt_submit_without_db();
    assert_eq!(ps_no_db.hook_event, HookEventKind::UserPromptSubmit);
    assert_eq!(ps_no_db.decision, HookDecision::Allow);
    assert!(!ps_no_db.has_active_cycle);
    assert!(ps_no_db.additional_context.is_empty());

    let stop_no_db = evaluate_stop_without_db();
    assert_eq!(stop_no_db.hook_event, HookEventKind::Stop);
    assert_eq!(stop_no_db.decision, HookDecision::Allow);
    assert!(!stop_no_db.has_active_cycle);
    assert!(stop_no_db.additional_context.is_empty());

    let repo = InMemoryHookRepo::without_cycle();
    let ss_empty = evaluate_session_start_hook(&repo, false, false, DEFAULT_HOOK_NOTES_LIMIT)
        .expect("session start without cycle");
    assert_eq!(ss_empty.decision, HookDecision::Allow);
    assert!(!ss_empty.has_active_cycle);
    assert!(ss_empty.additional_context.is_empty());

    let ps_empty = evaluate_prompt_submit_hook(&repo, false, false, DEFAULT_HOOK_NOTES_LIMIT)
        .expect("prompt submit without cycle");
    assert_eq!(ps_empty.decision, HookDecision::Allow);
    assert!(!ps_empty.has_active_cycle);
    assert!(ps_empty.additional_context.is_empty());

    let stop_empty = evaluate_stop_hook(&repo, false, false, false).expect("stop without cycle");
    assert_eq!(stop_empty.decision, HookDecision::Allow);
    assert!(!stop_empty.has_active_cycle);
    assert!(stop_empty.additional_context.is_empty());
}

#[test]
fn test_session_start_and_prompt_submit_reinject_active_cycle_and_errors() {
    let cycle_id = "issue-78-202612090423";
    let cycle = make_cycle(
        cycle_id,
        GateStage::Gate4TasksImplemented,
        CycleStatus::Active,
    );
    let tasks = vec![make_task(
        cycle_id,
        "TASK-001",
        1,
        TddLifecycleState::RedVerified {
            failing_evidence_id: 10,
        },
        WorktreeAllocation::Provisioned {
            worktree_path: ".trustkit/worktrees/TASK-001".to_string(),
            branch_name: "worktree/TASK-001".to_string(),
            base_branch: "develop".to_string(),
        },
    )];
    let notes = vec![
        make_note(
            1,
            cycle_id,
            "TASK-001",
            TaskNoteKind::Decision,
            "keep FastSyncBootstrap",
        ),
        make_note(
            2,
            cycle_id,
            "TASK-001",
            TaskNoteKind::Error,
            "clippy missing doc comment",
        ),
    ];

    let repo = InMemoryHookRepo::with_cycle(cycle, tasks, notes);
    let ss = evaluate_session_start_hook(&repo, true, true, DEFAULT_HOOK_NOTES_LIMIT)
        .expect("session start active");
    assert_eq!(ss.decision, HookDecision::Allow);
    assert!(ss.has_active_cycle);
    assert_eq!(ss.cycle_id, cycle_id);
    assert!(ss.additional_context.contains("[TRustKit SessionStart]"));
    assert!(ss.additional_context.contains("TASK-001"));
    assert!(
        ss.additional_context
            .contains("trustkit task test TASK-001 --phase green")
    );
    assert!(matches!(ss.snapshot, SessionContextSnapshot::Active(_)));

    let ps = evaluate_prompt_submit_hook(&repo, true, true, DEFAULT_HOOK_NOTES_LIMIT)
        .expect("prompt submit active");
    assert_eq!(ps.decision, HookDecision::Allow);
    assert!(ps.has_active_cycle);
    assert!(ps.additional_context.contains("[TRustKit Focus]"));
    assert!(
        ps.additional_context
            .contains("cycle=issue-78-202612090423")
    );
    assert!(
        ps.additional_context
            .contains("recent_errors=TASK-001: clippy missing doc comment")
    );
    assert!(ps.additional_context.is_ascii());
}

#[test]
fn test_stop_hook_blocks_in_progress_task_and_respects_stop_hook_active_loop_guard() {
    let cycle_id = "issue-78-202612090423";
    let cycle = make_cycle(
        cycle_id,
        GateStage::Gate4TasksImplemented,
        CycleStatus::Active,
    );
    let tasks = vec![make_task(
        cycle_id,
        "TASK-001",
        1,
        TddLifecycleState::GreenVerified {
            red_evidence_id: 10,
            green_evidence_id: 11,
        },
        WorktreeAllocation::Provisioned {
            worktree_path: ".trustkit/worktrees/TASK-001".to_string(),
            branch_name: "worktree/TASK-001".to_string(),
            base_branch: "develop".to_string(),
        },
    )];

    let repo = InMemoryHookRepo::with_cycle(cycle, tasks, Vec::new());

    let stop_blocked =
        evaluate_stop_hook(&repo, true, true, false).expect("stop hook evaluates active task");
    assert_eq!(stop_blocked.decision, HookDecision::Block);
    assert!(stop_blocked.has_active_cycle);
    assert_eq!(
        stop_blocked.in_progress_tasks,
        vec!["TASK-001 [green_verified]"]
    );
    assert!(stop_blocked.reason.contains("TASK-001 [green_verified]"));
    assert!(
        stop_blocked
            .reason
            .contains("trustkit task complete TASK-001")
    );

    // When stop_hook_active is true, downgrade Block -> Warn to prevent infinite loops
    let stop_reentry =
        evaluate_stop_hook(&repo, true, true, true).expect("stop hook respects loop guard");
    assert_eq!(stop_reentry.decision, HookDecision::Warn);
}

#[test]
fn test_stop_hook_warns_on_pending_tasks_and_allows_certified_cycle() {
    let cycle_id = "issue-78-pending";
    let active_cycle = make_cycle(cycle_id, GateStage::Gate3WavePlanned, CycleStatus::Active);
    let pending_tasks = vec![make_task(
        cycle_id,
        "TASK-002",
        1,
        TddLifecycleState::AwaitingRedPhase,
        WorktreeAllocation::NotProvisioned,
    )];
    let repo_pending = InMemoryHookRepo::with_cycle(active_cycle, pending_tasks, Vec::new());
    let stop_warn = evaluate_stop_hook(&repo_pending, true, true, false).expect("stop warns");
    assert_eq!(stop_warn.decision, HookDecision::Warn);
    assert!(stop_warn.in_progress_tasks.is_empty());
    assert_eq!(stop_warn.pending_tasks, vec!["TASK-002"]);

    let certified_cycle = make_cycle(cycle_id, GateStage::Gate6Certified, CycleStatus::Certified);
    let repo_certified = InMemoryHookRepo::with_cycle(certified_cycle, Vec::new(), Vec::new());
    let stop_ok = evaluate_stop_hook(&repo_certified, true, true, false).expect("stop allows");
    assert_eq!(stop_ok.decision, HookDecision::Allow);
    assert!(stop_ok.has_active_cycle);
}
