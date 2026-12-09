// Integration tests for Issue #77 / TASK-001: Ephemeral tactical task execution diary.
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::sync::Mutex;
use trustkit_core::entities::{
    ArtifactSeal, AtomicTask, CycleStatus, ExecutionEvidence, GateStage, MethodologyProfile,
    RecordTaskNoteRequest, SddCycle, TaskExecutionNote, TaskNode, TaskNoteKind, WaveSchedule,
    query_task_notes, record_task_note,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::{CycleEvidenceRepositoryPort, ProjectBoardGatewayPort};
use trustkit_core::special_cases::{
    ActiveCycleLookup, BoardColumn, BoardSyncOutcome, IdentityVerification, IssueLinkage,
    SpecLockState, TddLifecycleState, WorktreeAllocation,
};
use trustkit_core::use_cases::close_cycle::{self, CloseCycleRequest};
use trustkit_core::use_cases::complete_task::{self, CompleteTaskRequest};

struct InMemoryTaskNoteRepo {
    cycle: SddCycle,
    tasks: Mutex<Vec<AtomicTask>>,
    notes: Mutex<Vec<TaskExecutionNote>>,
    next_id: Mutex<u64>,
}

impl InMemoryTaskNoteRepo {
    fn new(cycle_id: &str, task_ids: &[&str]) -> Self {
        let cycle = SddCycle {
            cycle_id: cycle_id.to_string(),
            issue_linkage: IssueLinkage::UnlinkedLocalCycle {
                directory_slug: cycle_id.to_string(),
            },
            methodology_profile: MethodologyProfile::StandardGauntletV2,
            current_gate: GateStage::Gate4TasksImplemented,
            lifecycle_status: CycleStatus::Active,
            gauntlet_attempt: 0,
            spec_dir: format!("docs/specs/{cycle_id}"),
            spec_file_path: format!("docs/specs/{cycle_id}/spec.md"),
            spec_seal_state: SpecLockState::DraftUnverified,
            work_branch: "worktree/TASK-001".to_string(),
            base_commit_sha: "a".repeat(40),
            pre_existing_dirty_files: Vec::new(),
            created_at: "2026-12-09T04:00:00Z".to_string(),
            updated_at: "2026-12-09T04:00:00Z".to_string(),
        };
        let tasks = task_ids
            .iter()
            .map(|tid| AtomicTask {
                cycle_id: cycle_id.to_string(),
                task_id: (*tid).to_string(),
                title: format!("Task {tid}"),
                architectural_layer: "CORE".to_string(),
                wave_index: 1,
                depends_on: Vec::new(),
                expected_files: Vec::new(),
                target_test_file: "tests/issue_77_tests.rs".to_string(),
                tdd_lifecycle_state: TddLifecycleState::GreenVerified {
                    red_evidence_id: 1,
                    green_evidence_id: 2,
                },
                red_evidence_id: 1,
                green_evidence_id: 2,
                worktree_allocation: WorktreeAllocation::NotProvisioned,
                commit_sha: "UNCOMMITTED".to_string(),
            })
            .collect();

        Self {
            cycle,
            tasks: Mutex::new(tasks),
            notes: Mutex::new(Vec::new()),
            next_id: Mutex::new(1),
        }
    }

    fn set_cycle_certified(&mut self) {
        self.cycle.lifecycle_status = CycleStatus::Certified;
    }
}

impl CycleEvidenceRepositoryPort for InMemoryTaskNoteRepo {
    fn save_cycle(&self, _cycle: &SddCycle) -> Result<(), DomainViolation> {
        Ok(())
    }
    fn find_active_cycle(&self) -> Result<ActiveCycleLookup, DomainViolation> {
        Ok(ActiveCycleLookup::Found(Box::new(self.cycle.clone())))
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
    fn find_atomic_task(
        &self,
        cycle_id: &str,
        task_id: &str,
    ) -> Result<Option<AtomicTask>, DomainViolation> {
        let tasks = self.tasks.lock().expect("lock tasks");
        Ok(tasks
            .iter()
            .find(|t| t.cycle_id == cycle_id && t.task_id == task_id)
            .cloned())
    }
    fn update_task_tdd_phase(
        &self,
        cycle_id: &str,
        task_id: &str,
        state: &TddLifecycleState,
    ) -> Result<(), DomainViolation> {
        let mut tasks = self.tasks.lock().expect("lock tasks");
        if let Some(t) = tasks
            .iter_mut()
            .find(|t| t.cycle_id == cycle_id && t.task_id == task_id)
        {
            t.tdd_lifecycle_state = state.clone();
        }
        Ok(())
    }
    fn append_task_note(&self, note: &TaskExecutionNote) -> Result<u64, DomainViolation> {
        let mut next = self.next_id.lock().expect("lock next_id");
        let id = *next;
        *next += 1;
        let mut stored = note.clone();
        stored.note_id = id;
        self.notes.lock().expect("lock notes").push(stored);
        Ok(id)
    }
    fn list_task_notes(
        &self,
        cycle_id: &str,
        task_id: Option<&str>,
        include_archived: bool,
        limit: usize,
    ) -> Result<Vec<TaskExecutionNote>, DomainViolation> {
        let notes = self.notes.lock().expect("lock notes");
        let mut matched: Vec<TaskExecutionNote> = notes
            .iter()
            .filter(|n| n.cycle_id == cycle_id)
            .filter(|n| task_id.is_none_or(|tid| n.task_id == tid))
            .filter(|n| include_archived || !n.is_archived)
            .cloned()
            .collect();
        matched.sort_by_key(|n| std::cmp::Reverse(n.note_id));
        if limit > 0 && matched.len() > limit {
            matched.truncate(limit);
        }
        Ok(matched)
    }
    fn archive_task_notes(
        &self,
        cycle_id: &str,
        task_id: Option<&str>,
    ) -> Result<usize, DomainViolation> {
        let mut notes = self.notes.lock().expect("lock notes");
        let mut count = 0usize;
        for note in notes.iter_mut() {
            if note.cycle_id == cycle_id
                && task_id.is_none_or(|tid| note.task_id == tid)
                && !note.is_archived
            {
                note.archive();
                count += 1;
            }
        }
        Ok(count)
    }
}

struct NoOpBoardGateway;
impl ProjectBoardGatewayPort for NoOpBoardGateway {
    fn verify_active_identity(
        &self,
        handle: &str,
    ) -> Result<IdentityVerification, DomainViolation> {
        Ok(IdentityVerification::Verified {
            operator_handle: handle.to_string(),
        })
    }
    fn transition_issue_column(
        &self,
        _issue_number: u64,
        _target: BoardColumn,
    ) -> Result<BoardSyncOutcome, DomainViolation> {
        Ok(BoardSyncOutcome::SkippedUnlinkedCycle)
    }
}

#[test]
fn test_task_note_kind_parsing_and_labels() {
    assert_eq!(TaskNoteKind::parse("error").unwrap(), TaskNoteKind::Error);
    assert_eq!(
        TaskNoteKind::parse("ATTEMPT").unwrap(),
        TaskNoteKind::Attempt
    );
    assert_eq!(
        TaskNoteKind::parse(" Decision ").unwrap(),
        TaskNoteKind::Decision
    );
    assert_eq!(TaskNoteKind::Error.as_str(), "error");
    assert_eq!(TaskNoteKind::Attempt.label(), "ATTEMPT");
    assert_eq!(TaskNoteKind::Decision.to_string(), "decision");

    let invalid = TaskNoteKind::parse("warning").unwrap_err();
    assert!(matches!(
        invalid,
        DomainViolation::InfrastructureBoundaryFault { .. }
    ));
}

#[test]
fn test_task_execution_note_enforces_invariants_and_rejects_empty_emoji_trailer() {
    let valid = TaskExecutionNote::new(
        "issue-77-202612090406",
        "TASK-001",
        TaskNoteKind::Decision,
        "  Use BTreeMap for deterministic ordering  ",
        "2026-12-09T04:06:00Z",
    )
    .expect("valid note");
    assert_eq!(valid.message, "Use BTreeMap for deterministic ordering");
    assert!(!valid.is_archived);
    assert_eq!(valid.note_id, 0);

    let empty_msg = TaskExecutionNote::new(
        "issue-77-202612090406",
        "TASK-001",
        TaskNoteKind::Error,
        "   ",
        "2026-12-09T04:06:00Z",
    )
    .unwrap_err();
    assert!(matches!(
        empty_msg,
        DomainViolation::TddLifecycleViolation { .. }
    ));

    let with_emoji = TaskExecutionNote::new(
        "issue-77-202612090406",
        "TASK-001",
        TaskNoteKind::Error,
        "Build failed \u{1F680}",
        "2026-12-09T04:06:00Z",
    )
    .unwrap_err();
    assert!(matches!(
        with_emoji,
        DomainViolation::AstIntegrityOrInvariantViolation { .. }
    ));

    let with_trailer = TaskExecutionNote::new(
        "issue-77-202612090406",
        "TASK-001",
        TaskNoteKind::Attempt,
        "Co-Authored-By: Claude",
        "2026-12-09T04:06:00Z",
    )
    .unwrap_err();
    assert!(matches!(
        with_trailer,
        DomainViolation::AstIntegrityOrInvariantViolation { .. }
    ));
}

#[test]
fn test_record_task_note_rejects_nonexistent_task_id() {
    let repo = InMemoryTaskNoteRepo::new("issue-77-202612090406", &["TASK-001"]);
    let err = record_task_note(
        RecordTaskNoteRequest {
            cycle_id: "issue-77-202612090406".to_string(),
            task_id: "TASK-999".to_string(),
            kind: TaskNoteKind::Error,
            message: "linker failed".to_string(),
            now_iso: "2026-12-09T04:06:00Z".to_string(),
        },
        &repo,
    )
    .unwrap_err();

    match err {
        DomainViolation::TddLifecycleViolation { task_id, reason } => {
            assert_eq!(task_id, "TASK-999");
            assert!(reason.contains("not found"));
        }
        other => panic!("Expected TddLifecycleViolation, got {other:?}"),
    }
}

#[test]
fn test_record_query_and_ephemeral_archival_lifecycle() {
    let mut repo = InMemoryTaskNoteRepo::new("issue-77-202612090406", &["TASK-001", "TASK-002"]);

    let n1 = record_task_note(
        RecordTaskNoteRequest {
            cycle_id: "issue-77-202612090406".to_string(),
            task_id: "TASK-001".to_string(),
            kind: TaskNoteKind::Error,
            message: "cargo test failed on missing trait impl".to_string(),
            now_iso: "100".to_string(),
        },
        &repo,
    )
    .expect("record n1");
    let n2 = record_task_note(
        RecordTaskNoteRequest {
            cycle_id: "issue-77-202612090406".to_string(),
            task_id: "TASK-001".to_string(),
            kind: TaskNoteKind::Attempt,
            message: "tried default impl on port".to_string(),
            now_iso: "101".to_string(),
        },
        &repo,
    )
    .expect("record n2");
    let n3 = record_task_note(
        RecordTaskNoteRequest {
            cycle_id: "issue-77-202612090406".to_string(),
            task_id: "TASK-002".to_string(),
            kind: TaskNoteKind::Decision,
            message: "keep sqlite schema normalized".to_string(),
            now_iso: "102".to_string(),
        },
        &repo,
    )
    .expect("record n3");

    assert_eq!(n1.note_id, 1);
    assert_eq!(n2.note_id, 2);
    assert_eq!(n3.note_id, 3);

    // Deterministic newest-first ordering and task filtering
    let t1_notes = query_task_notes("issue-77-202612090406", Some("TASK-001"), false, 10, &repo)
        .expect("query t1");
    assert_eq!(t1_notes.len(), 2);
    assert_eq!(t1_notes[0].note_id, 2);
    assert_eq!(t1_notes[1].note_id, 1);

    // Limit enforcement
    let limited =
        query_task_notes("issue-77-202612090406", None, false, 2, &repo).expect("query limited");
    assert_eq!(limited.len(), 2);
    assert_eq!(limited[0].note_id, 3);
    assert_eq!(limited[1].note_id, 2);

    // Completing TASK-001 archives only TASK-001 notes
    complete_task::execute(
        CompleteTaskRequest {
            cycle_id: "issue-77-202612090406".to_string(),
            task_id: "TASK-001".to_string(),
            commit_sha: "b".repeat(40),
            now_iso: "200".to_string(),
        },
        &repo,
    )
    .expect("complete task 1");

    let active_after_t1 =
        query_task_notes("issue-77-202612090406", None, false, 10, &repo).expect("active notes");
    assert_eq!(active_after_t1.len(), 1);
    assert_eq!(active_after_t1[0].task_id, "TASK-002");

    let archived_included =
        query_task_notes("issue-77-202612090406", Some("TASK-001"), true, 10, &repo)
            .expect("archived t1 notes");
    assert_eq!(archived_included.len(), 2);
    assert!(archived_included.iter().all(|n| n.is_archived));

    // Closing cycle archives remaining active notes
    repo.set_cycle_certified();
    close_cycle::execute(
        CloseCycleRequest {
            cycle_id: "issue-77-202612090406".to_string(),
            now_iso: "300".to_string(),
        },
        &repo,
        &NoOpBoardGateway,
    )
    .expect("close cycle");

    let active_after_close =
        query_task_notes("issue-77-202612090406", None, false, 10, &repo).expect("post close");
    assert!(active_after_close.is_empty());
}
