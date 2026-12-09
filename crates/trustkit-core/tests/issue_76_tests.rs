// Integration tests for Issue #76 / TASK-001: Compact session context snapshot & selection.
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::sync::Mutex;
use trustkit_core::entities::{
    ArtifactSeal, AtomicTask, CompactTaskNote, ContextIssueRef, CycleStatus,
    DEFAULT_CONTEXT_NOTES_LIMIT, ExecutionEvidence, FocusTaskSelection, GateStage,
    MethodologyProfile, SddCycle, SessionContextSnapshot, TaskExecutionNote, TaskNode,
    TaskNoteKind, WaveSchedule, build_session_context_snapshot, empty_session_context,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::CycleEvidenceRepositoryPort;
use trustkit_core::special_cases::{
    ActiveCycleLookup, BoardColumn, IssueLinkage, SpecLockState, TddLifecycleState,
    WorktreeAllocation,
};

struct InMemoryContextRepo {
    active_cycle: Mutex<ActiveCycleLookup>,
    tasks: Mutex<Vec<AtomicTask>>,
    notes: Mutex<Vec<TaskExecutionNote>>,
}

impl InMemoryContextRepo {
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

impl CycleEvidenceRepositoryPort for InMemoryContextRepo {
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

fn make_cycle(cycle_id: &str, gate: GateStage, issue_linkage: IssueLinkage) -> SddCycle {
    SddCycle {
        cycle_id: cycle_id.to_string(),
        issue_linkage,
        methodology_profile: MethodologyProfile::StandardGauntletV2,
        current_gate: gate,
        lifecycle_status: CycleStatus::Active,
        gauntlet_attempt: 0,
        spec_dir: format!("docs/specs/{cycle_id}"),
        spec_file_path: format!("docs/specs/{cycle_id}/spec.md"),
        spec_seal_state: SpecLockState::DraftUnverified,
        work_branch: "worktree/TASK-001".to_string(),
        base_commit_sha: "a".repeat(40),
        pre_existing_dirty_files: Vec::new(),
        created_at: "2026-12-09T04:15:00Z".to_string(),
        updated_at: "2026-12-09T04:15:00Z".to_string(),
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
    archived: bool,
) -> TaskExecutionNote {
    TaskExecutionNote {
        note_id,
        cycle_id: cycle_id.to_string(),
        task_id: task_id.to_string(),
        kind,
        message: message.to_string(),
        is_archived: archived,
        created_at: "2026-12-09T04:16:00Z".to_string(),
    }
}

#[test]
fn test_empty_session_context_when_no_active_cycle() {
    let repo = InMemoryContextRepo::without_cycle();
    let outcome = build_session_context_snapshot(&repo, false, false, DEFAULT_CONTEXT_NOTES_LIMIT)
        .expect("no active cycle returns valid empty outcome");

    match outcome.snapshot {
        SessionContextSnapshot::Empty {
            reason,
            remediation,
        } => {
            assert!(reason.contains("No active"));
            assert!(remediation.contains("trustkit init"));
        }
        SessionContextSnapshot::Active(_) => panic!("Expected Empty snapshot"),
    }
    assert!(!outcome.next_steps.is_empty());
    assert!(outcome.next_steps[0].command.contains("trustkit init"));
}

#[test]
fn test_empty_session_context_helper_for_missing_db() {
    let outcome = empty_session_context("No .trustkit/state.db found in workspace.");
    match outcome.snapshot {
        SessionContextSnapshot::Empty {
            reason,
            remediation,
        } => {
            assert_eq!(reason, "No .trustkit/state.db found in workspace.");
            assert!(remediation.contains("trustkit init"));
        }
        SessionContextSnapshot::Active(_) => panic!("Expected Empty snapshot"),
    }
    assert!(!outcome.next_steps.is_empty());
}

#[test]
fn test_session_context_prioritizes_in_progress_task_over_pending() {
    let cycle_id = "issue-76-202612090415";
    let cycle = make_cycle(
        cycle_id,
        GateStage::Gate4TasksImplemented,
        IssueLinkage::LinkedIssue {
            issue_number: 76,
            issue_url: "https://github.com/example/repo/issues/76".to_string(),
            project_board_id: "proj-1".to_string(),
            project_item_id: "item-1".to_string(),
            board_column: BoardColumn::InProgress,
        },
    );
    let tasks = vec![
        make_task(
            cycle_id,
            "TASK-001",
            1,
            TddLifecycleState::Committed {
                commit_sha: "abc1234".to_string(),
            },
            WorktreeAllocation::NotProvisioned,
        ),
        make_task(
            cycle_id,
            "TASK-002",
            2,
            TddLifecycleState::AwaitingRedPhase,
            WorktreeAllocation::NotProvisioned,
        ),
        make_task(
            cycle_id,
            "TASK-003",
            2,
            TddLifecycleState::RedVerified {
                failing_evidence_id: 11,
            },
            WorktreeAllocation::Provisioned {
                worktree_path: ".trustkit/worktrees/TASK-003".to_string(),
                branch_name: "worktree/TASK-003".to_string(),
                base_branch: "develop".to_string(),
            },
        ),
    ];

    let repo = InMemoryContextRepo::with_cycle(cycle, tasks, Vec::new());
    let outcome = build_session_context_snapshot(&repo, true, true, DEFAULT_CONTEXT_NOTES_LIMIT)
        .expect("snapshot succeeds");

    let SessionContextSnapshot::Active(ctx) = outcome.snapshot else {
        panic!("Expected Active snapshot");
    };
    assert_eq!(ctx.cycle_id, cycle_id);
    assert_eq!(ctx.current_gate, 4);
    assert_eq!(ctx.gate_label, "GATE_4_TASKS_IMPLEMENTED");
    assert_eq!(ctx.completed_tasks, 1);
    assert_eq!(ctx.total_tasks, 3);
    assert_eq!(
        ctx.issue_ref,
        ContextIssueRef::LinkedIssue {
            issue_number: 76,
            issue_url: "https://github.com/example/repo/issues/76".to_string(),
            board_column: "In progress".to_string(),
        }
    );

    match ctx.focus_task {
        FocusTaskSelection::InProgress(task) => {
            assert_eq!(task.task_id, "TASK-003");
            assert_eq!(task.selection_status, "in_progress");
            assert_eq!(task.tdd_phase, "red_verified");
        }
        other => panic!("Expected InProgress focus task, got {other:?}"),
    }

    assert!(!outcome.next_steps.is_empty());
    assert!(
        outcome.next_steps[0]
            .command
            .contains("trustkit task test TASK-003 --phase green")
    );
}

#[test]
fn test_session_context_treats_provisioned_awaiting_red_as_in_progress() {
    let cycle_id = "issue-76-provisioned";
    let cycle = make_cycle(
        cycle_id,
        GateStage::Gate4TasksImplemented,
        IssueLinkage::UnlinkedLocalCycle {
            directory_slug: cycle_id.to_string(),
        },
    );
    let tasks = vec![
        make_task(
            cycle_id,
            "TASK-001",
            1,
            TddLifecycleState::AwaitingRedPhase,
            WorktreeAllocation::Provisioned {
                worktree_path: ".trustkit/worktrees/TASK-001".to_string(),
                branch_name: "worktree/TASK-001".to_string(),
                base_branch: "develop".to_string(),
            },
        ),
        make_task(
            cycle_id,
            "TASK-002",
            1,
            TddLifecycleState::AwaitingRedPhase,
            WorktreeAllocation::NotProvisioned,
        ),
    ];

    let repo = InMemoryContextRepo::with_cycle(cycle, tasks, Vec::new());
    let outcome = build_session_context_snapshot(&repo, true, true, DEFAULT_CONTEXT_NOTES_LIMIT)
        .expect("snapshot succeeds");

    let SessionContextSnapshot::Active(ctx) = outcome.snapshot else {
        panic!("Expected Active snapshot");
    };
    match ctx.focus_task {
        FocusTaskSelection::InProgress(task) => {
            assert_eq!(task.task_id, "TASK-001");
            assert_eq!(task.tdd_phase, "awaiting_red");
        }
        other => panic!("Expected InProgress focus task, got {other:?}"),
    }
}

#[test]
fn test_session_context_selects_next_pending_task_when_none_in_progress() {
    let cycle_id = "issue-76-pending";
    let cycle = make_cycle(
        cycle_id,
        GateStage::Gate3WavePlanned,
        IssueLinkage::UnlinkedLocalCycle {
            directory_slug: cycle_id.to_string(),
        },
    );
    let tasks = vec![
        make_task(
            cycle_id,
            "TASK-001",
            1,
            TddLifecycleState::Committed {
                commit_sha: "def5678".to_string(),
            },
            WorktreeAllocation::NotProvisioned,
        ),
        make_task(
            cycle_id,
            "TASK-003",
            3,
            TddLifecycleState::AwaitingRedPhase,
            WorktreeAllocation::NotProvisioned,
        ),
        make_task(
            cycle_id,
            "TASK-002",
            2,
            TddLifecycleState::AwaitingRedPhase,
            WorktreeAllocation::NotProvisioned,
        ),
    ];

    let repo = InMemoryContextRepo::with_cycle(cycle, tasks, Vec::new());
    let outcome = build_session_context_snapshot(&repo, true, true, DEFAULT_CONTEXT_NOTES_LIMIT)
        .expect("snapshot succeeds");

    let SessionContextSnapshot::Active(ctx) = outcome.snapshot else {
        panic!("Expected Active snapshot");
    };
    assert_eq!(
        ctx.issue_ref,
        ContextIssueRef::LocalCycle {
            feature_slug: cycle_id.to_string(),
        }
    );
    match ctx.focus_task {
        FocusTaskSelection::Pending(task) => {
            assert_eq!(task.task_id, "TASK-002");
            assert_eq!(task.selection_status, "pending");
            assert_eq!(task.tdd_phase, "awaiting_red");
        }
        other => panic!("Expected Pending focus task, got {other:?}"),
    }
}

#[test]
fn test_session_context_includes_recent_tactical_notes_for_focus_task_and_caps_limit() {
    let cycle_id = "issue-76-notes";
    let cycle = make_cycle(
        cycle_id,
        GateStage::Gate4TasksImplemented,
        IssueLinkage::UnlinkedLocalCycle {
            directory_slug: cycle_id.to_string(),
        },
    );
    let tasks = vec![
        make_task(
            cycle_id,
            "TASK-001",
            1,
            TddLifecycleState::GreenVerified {
                red_evidence_id: 1,
                green_evidence_id: 2,
            },
            WorktreeAllocation::NotProvisioned,
        ),
        make_task(
            cycle_id,
            "TASK-002",
            2,
            TddLifecycleState::AwaitingRedPhase,
            WorktreeAllocation::NotProvisioned,
        ),
    ];
    let notes = vec![
        make_note(
            1,
            cycle_id,
            "TASK-001",
            TaskNoteKind::Error,
            "old archived",
            true,
        ),
        make_note(
            2,
            cycle_id,
            "TASK-001",
            TaskNoteKind::Attempt,
            "attempt 1",
            false,
        ),
        make_note(
            3,
            cycle_id,
            "TASK-002",
            TaskNoteKind::Decision,
            "other task note",
            false,
        ),
        make_note(
            4,
            cycle_id,
            "TASK-001",
            TaskNoteKind::Error,
            "borrow error",
            false,
        ),
        make_note(
            5,
            cycle_id,
            "TASK-001",
            TaskNoteKind::Decision,
            "use slice",
            false,
        ),
    ];

    let repo = InMemoryContextRepo::with_cycle(cycle, tasks, notes);
    let outcome = build_session_context_snapshot(&repo, true, true, 2).expect("snapshot succeeds");

    let SessionContextSnapshot::Active(ctx) = outcome.snapshot else {
        panic!("Expected Active snapshot");
    };
    assert_eq!(
        ctx.recent_notes,
        vec![
            CompactTaskNote {
                note_id: 5,
                task_id: "TASK-001".to_string(),
                kind: TaskNoteKind::Decision,
                message: "use slice".to_string(),
            },
            CompactTaskNote {
                note_id: 4,
                task_id: "TASK-001".to_string(),
                kind: TaskNoteKind::Error,
                message: "borrow error".to_string(),
            },
        ]
    );
}

#[test]
fn test_session_context_all_tasks_completed_and_no_tasks_planned() {
    let cycle_id = "issue-76-done";
    let cycle = make_cycle(
        cycle_id,
        GateStage::Gate5GauntletCleared,
        IssueLinkage::UnlinkedLocalCycle {
            directory_slug: cycle_id.to_string(),
        },
    );

    let repo_empty_tasks = InMemoryContextRepo::with_cycle(cycle.clone(), Vec::new(), Vec::new());
    let out_empty =
        build_session_context_snapshot(&repo_empty_tasks, true, false, DEFAULT_CONTEXT_NOTES_LIMIT)
            .expect("empty tasks snapshot");
    let SessionContextSnapshot::Active(ctx_empty) = out_empty.snapshot else {
        panic!("Expected Active");
    };
    assert_eq!(ctx_empty.focus_task, FocusTaskSelection::NoTasksPlanned);

    let completed_tasks = vec![make_task(
        cycle_id,
        "TASK-001",
        1,
        TddLifecycleState::Committed {
            commit_sha: "deadbeef".to_string(),
        },
        WorktreeAllocation::NotProvisioned,
    )];
    let repo_done = InMemoryContextRepo::with_cycle(cycle, completed_tasks, Vec::new());
    let out_done =
        build_session_context_snapshot(&repo_done, true, true, DEFAULT_CONTEXT_NOTES_LIMIT)
            .expect("all completed snapshot");
    let SessionContextSnapshot::Active(ctx_done) = out_done.snapshot else {
        panic!("Expected Active");
    };
    assert_eq!(
        ctx_done.focus_task,
        FocusTaskSelection::AllTasksCompleted { total_tasks: 1 }
    );
}
