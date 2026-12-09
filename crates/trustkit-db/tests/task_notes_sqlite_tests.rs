// Integration tests for SQLite tactical task notes persistence (Issue #77).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use rusqlite::Connection;
use tempfile::tempdir;
use trustkit_core::entities::{
    CycleStatus, ExecutionWave, GateStage, MethodologyProfile, SddCycle, TaskExecutionNote,
    TaskNode, TaskNoteKind, WaveSchedule,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::CycleEvidenceRepositoryPort;
use trustkit_core::special_cases::{IssueLinkage, SpecLockState};
use trustkit_db::migrations::initialize_database;
use trustkit_db::sqlite_adapter::SqliteWalRepositoryAdapter;

fn seed_cycle_and_tasks(repo: &SqliteWalRepositoryAdapter, cycle_id: &str) {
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
        work_branch: "feat/issue-77".to_string(),
        base_commit_sha: "a".repeat(40),
        pre_existing_dirty_files: Vec::new(),
        created_at: "2026-12-09T04:00:00Z".to_string(),
        updated_at: "2026-12-09T04:00:00Z".to_string(),
    };
    repo.save_cycle(&cycle).expect("save cycle");

    let tasks = vec![
        TaskNode::new(
            "TASK-001".to_string(),
            "Core notes".to_string(),
            "CORE".to_string(),
            Vec::new(),
            vec!["crates/trustkit-core/src/issue_77.rs".to_string()],
            "crates/trustkit-core/tests/issue_77_tests.rs".to_string(),
        ),
        TaskNode::new(
            "TASK-002".to_string(),
            "DB notes".to_string(),
            "DB".to_string(),
            Vec::new(),
            vec!["crates/trustkit-db/src/task_note_ops.rs".to_string()],
            "crates/trustkit-db/tests/task_notes_sqlite_tests.rs".to_string(),
        ),
    ];
    let schedule = WaveSchedule {
        cycle_id: cycle_id.to_string(),
        total_tasks: tasks.len(),
        waves: vec![ExecutionWave {
            wave_index: 1,
            tasks: tasks.clone(),
        }],
    };
    repo.save_atomic_tasks(cycle_id, &tasks, &schedule)
        .expect("save tasks");
}

#[test]
fn test_migration_is_idempotent_for_task_execution_notes() {
    let conn = Connection::open_in_memory().expect("open in-memory db");
    initialize_database(&conn).expect("first migration");
    initialize_database(&conn).expect("second migration");

    let table_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='task_execution_notes'",
            [],
            |r| r.get(0),
        )
        .expect("query sqlite_master");
    assert_eq!(table_count, 1);
}

#[test]
fn test_sqlite_task_notes_ordering_isolation_limit_and_archival() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join(".trustkit/state.db");
    let repo = SqliteWalRepositoryAdapter::open(&db_path).expect("open adapter");

    seed_cycle_and_tasks(&repo, "cycle-a");
    seed_cycle_and_tasks(&repo, "cycle-b");

    let note1 = TaskExecutionNote::new(
        "cycle-a",
        "TASK-001",
        TaskNoteKind::Error,
        "first error",
        "100",
    )
    .unwrap();
    let note2 = TaskExecutionNote::new(
        "cycle-a",
        "TASK-001",
        TaskNoteKind::Attempt,
        "second attempt",
        "101",
    )
    .unwrap();
    let note3 = TaskExecutionNote::new(
        "cycle-a",
        "TASK-002",
        TaskNoteKind::Decision,
        "third decision on task 2",
        "102",
    )
    .unwrap();
    let note_b = TaskExecutionNote::new(
        "cycle-b",
        "TASK-001",
        TaskNoteKind::Error,
        "other cycle note",
        "103",
    )
    .unwrap();

    let id1 = repo.append_task_note(&note1).expect("append 1");
    let id2 = repo.append_task_note(&note2).expect("append 2");
    let id3 = repo.append_task_note(&note3).expect("append 3");
    let _idb = repo.append_task_note(&note_b).expect("append b");

    // Cycle isolation + newest-first ordering
    let all_a = repo
        .list_task_notes("cycle-a", None, false, 10)
        .expect("list cycle-a");
    assert_eq!(all_a.len(), 3);
    assert_eq!(all_a[0].note_id, id3);
    assert_eq!(all_a[1].note_id, id2);
    assert_eq!(all_a[2].note_id, id1);

    // Task filtering + limit
    let t1_limited = repo
        .list_task_notes("cycle-a", Some("TASK-001"), false, 1)
        .expect("list limited");
    assert_eq!(t1_limited.len(), 1);
    assert_eq!(t1_limited[0].note_id, id2);
    assert_eq!(t1_limited[0].kind, TaskNoteKind::Attempt);

    // Archiving TASK-001 preserves TASK-002 and cycle-b
    let archived_count = repo
        .archive_task_notes("cycle-a", Some("TASK-001"))
        .expect("archive task 1");
    assert_eq!(archived_count, 2);

    let active_a = repo
        .list_task_notes("cycle-a", None, false, 10)
        .expect("active cycle-a");
    assert_eq!(active_a.len(), 1);
    assert_eq!(active_a[0].task_id, "TASK-002");

    let all_including_archived = repo
        .list_task_notes("cycle-a", Some("TASK-001"), true, 10)
        .expect("archived task 1");
    assert_eq!(all_including_archived.len(), 2);
    assert!(all_including_archived.iter().all(|n| n.is_archived));
}

#[test]
fn test_sqlite_rejects_note_for_unknown_task_via_foreign_key() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join(".trustkit/state.db");
    let repo = SqliteWalRepositoryAdapter::open(&db_path).expect("open adapter");
    seed_cycle_and_tasks(&repo, "cycle-fk");

    let orphan = TaskExecutionNote::new(
        "cycle-fk",
        "TASK-404",
        TaskNoteKind::Error,
        "orphan note",
        "100",
    )
    .unwrap();
    let err = repo.append_task_note(&orphan).unwrap_err();
    assert!(matches!(
        err,
        DomainViolation::InfrastructureBoundaryFault { .. }
    ));
}
