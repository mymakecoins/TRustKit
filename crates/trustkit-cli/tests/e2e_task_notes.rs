// End-to-end tests for `tk task note`, `tk task notes`, and status/context surfacing (Issue #77).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use assert_cmd::Command;
use std::fs;
use tempfile::tempdir;
use trustkit_cli::cli_contract::{
    ContextSliceArgs, StatusArgs, TaskNoteArgs, TaskNoteKindArg, TaskNotesArgs,
};
use trustkit_cli::commands::{context_slice_cmd, status_cmd, task_note_cmd};
use trustkit_cli::presenter::Presenter;
use trustkit_core::entities::{
    CycleStatus, ExecutionWave, GateStage, MethodologyProfile, SddCycle, TaskExecutionNote,
    TaskNode, TaskNoteKind, WaveSchedule,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::CycleEvidenceRepositoryPort;
use trustkit_core::special_cases::{ActiveCycleLookup, IssueLinkage, SpecLockState};
use trustkit_db::sqlite_adapter::SqliteWalRepositoryAdapter;

fn setup_active_cycle_db(dir: &std::path::Path, cycle_id: &str) -> SqliteWalRepositoryAdapter {
    let db_path = dir.join(".trustkit/state.db");
    let repo = SqliteWalRepositoryAdapter::open(&db_path).expect("open db");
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
    repo.save_cycle(&cycle).expect("save cycle");
    let tasks = vec![
        TaskNode::new(
            "TASK-001".to_string(),
            "Implement notes".to_string(),
            "CORE".to_string(),
            Vec::new(),
            vec!["src/lib.rs".to_string()],
            "tests/lib_tests.rs".to_string(),
        ),
        TaskNode::new(
            "TASK-002".to_string(),
            "Second task".to_string(),
            "CLI".to_string(),
            Vec::new(),
            vec!["src/main.rs".to_string()],
            "tests/cli_tests.rs".to_string(),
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
    repo
}

#[test]
fn test_cli_task_note_and_notes_handlers_persist_and_reject_unknown_task() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join(".trustkit/state.db");
    let repo = setup_active_cycle_db(dir.path(), "issue-77-e2e");

    // 1. Record notes across kinds
    task_note_cmd::execute_note_with_db(
        &TaskNoteArgs {
            task: "TASK-001".to_string(),
            kind: TaskNoteKindArg::Error,
            message: "missing trait method in CycleEvidenceRepositoryPort".to_string(),
            json: true,
        },
        true,
        &db_path,
    )
    .expect("record error note");

    task_note_cmd::execute_note_with_db(
        &TaskNoteArgs {
            task: "TASK-001".to_string(),
            kind: TaskNoteKindArg::Attempt,
            message: "tried separate trait but collided on adapter".to_string(),
            json: false,
        },
        false,
        &db_path,
    )
    .expect("record attempt note");

    task_note_cmd::execute_note_with_db(
        &TaskNoteArgs {
            task: "TASK-002".to_string(),
            kind: TaskNoteKindArg::Decision,
            message: "keep JSON output null-free".to_string(),
            json: true,
        },
        true,
        &db_path,
    )
    .expect("record decision note");

    // 2. Unknown task_id must fail cleanly without panic
    let err = task_note_cmd::execute_note_with_db(
        &TaskNoteArgs {
            task: "TASK-999".to_string(),
            kind: TaskNoteKindArg::Error,
            message: "should fail".to_string(),
            json: true,
        },
        true,
        &db_path,
    )
    .unwrap_err();
    assert!(matches!(err, DomainViolation::TddLifecycleViolation { .. }));

    // 3. List handler succeeds in both JSON and ASCII modes
    task_note_cmd::execute_notes_with_db(
        &TaskNotesArgs {
            task: Some("TASK-001".to_string()),
            limit: 10,
            all: false,
            json: true,
        },
        true,
        &db_path,
    )
    .expect("list json");

    task_note_cmd::execute_notes_with_db(
        &TaskNotesArgs {
            task: None,
            limit: 5,
            all: false,
            json: false,
        },
        false,
        &db_path,
    )
    .expect("list ascii");

    let stored = repo
        .list_task_notes("issue-77-e2e", Some("TASK-001"), false, 10)
        .expect("query stored");
    assert_eq!(stored.len(), 2);
    assert_eq!(stored[0].kind, TaskNoteKind::Attempt);
    assert_eq!(stored[1].kind, TaskNoteKind::Error);
}

#[test]
fn test_presenter_status_surfaces_active_task_notes_null_free() {
    let dir = tempdir().expect("tempdir");
    let repo = setup_active_cycle_db(dir.path(), "issue-77-status");
    let lookup = repo.find_active_cycle().expect("find active");
    let note = TaskExecutionNote {
        note_id: 7,
        cycle_id: "issue-77-status".to_string(),
        task_id: "TASK-001".to_string(),
        kind: TaskNoteKind::Error,
        message: "clippy flagged unused import".to_string(),
        is_archived: false,
        created_at: "2026-12-09T04:06:00Z".to_string(),
    };

    let json_rendered = Presenter::render_status_with_tasks_and_notes(
        &lookup,
        &[],
        std::slice::from_ref(&note),
        true,
    );
    assert!(!json_rendered.contains(": null"));
    assert!(json_rendered.contains("\"active_task_notes\""));
    assert!(json_rendered.contains("clippy flagged unused import"));

    let ascii_rendered =
        Presenter::render_status_with_tasks_and_notes(&lookup, &[], &[note], false);
    assert!(ascii_rendered.is_ascii());
    assert!(ascii_rendered.contains("Active Task Notes :"));
    assert!(ascii_rendered.contains("#7 [TASK-001][ERROR] clippy flagged unused import"));
    assert!(ascii_rendered.contains("NEXT STEP:"));
}

#[test]
fn test_context_slice_and_status_binaries_handle_active_notes() {
    let dir = tempdir().expect("tempdir");
    let _repo = setup_active_cycle_db(dir.path(), "issue-77-ctx");
    let db_path = dir.path().join(".trustkit/state.db");
    let sample_rs = dir.path().join("sample.rs");
    fs::write(&sample_rs, "pub fn demo() -> i32 { 42 }\n").expect("write sample.rs");

    task_note_cmd::execute_note_with_db(
        &TaskNoteArgs {
            task: "TASK-001".to_string(),
            kind: TaskNoteKindArg::Decision,
            message: "prefer BTreeMap over HashMap".to_string(),
            json: true,
        },
        true,
        &db_path,
    )
    .expect("record note");

    // Verify status_cmd and context_slice_cmd execute cleanly against the active DB
    let original_dir = std::env::current_dir().expect("cwd");
    std::env::set_current_dir(dir.path()).expect("chdir");

    let status_res = status_cmd::execute(
        &StatusArgs {
            compact: false,
            json: true,
        },
        true,
    );
    let ctx_res = context_slice_cmd::execute(
        &ContextSliceArgs {
            file: Some("sample.rs".to_string()),
            files: Vec::new(),
            budget: Some(50),
            symbols: Vec::new(),
            mode: None,
            hops: None,
            json: true,
        },
        true,
    );

    let _ = std::env::set_current_dir(original_dir);
    assert!(status_res.is_ok());
    assert!(ctx_res.is_ok());

    // Ensure ActiveCycleLookup contract remains intact
    let repo2 = SqliteWalRepositoryAdapter::open(&db_path).expect("reopen");
    assert!(matches!(
        repo2.find_active_cycle().expect("lookup"),
        ActiveCycleLookup::Found(_)
    ));
}

#[test]
fn test_tk_binary_task_note_notes_status_and_context_e2e() {
    let dir = tempdir().expect("tempdir");
    let _repo = setup_active_cycle_db(dir.path(), "issue-77-bin");
    fs::write(
        dir.path().join("sample.rs"),
        "pub fn compute() -> i32 { 7 }\n",
    )
    .expect("write sample.rs");

    // 1. tk task note --task TASK-001 --kind attempt "..." --json
    let note_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args([
            "task",
            "note",
            "--task",
            "TASK-001",
            "--kind",
            "attempt",
            "tried slice budget 50",
            "--json",
        ])
        .output()
        .expect("run tk task note");
    assert!(
        note_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&note_out.stderr)
    );
    let note_stdout = String::from_utf8_lossy(&note_out.stdout);
    assert!(!note_stdout.contains(": null"));
    let note_json: serde_json::Value =
        serde_json::from_str(&note_stdout).expect("valid JSON from tk task note");
    assert_eq!(note_json["verdict"], "PASS");
    assert_eq!(note_json["note"]["task_id"], "TASK-001");
    assert_eq!(note_json["note"]["kind"], "attempt");
    assert!(!note_json["next_steps"].as_array().unwrap().is_empty());

    // 2. tk task notes --task TASK-001 --json
    let notes_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args(["task", "notes", "--task", "TASK-001", "--json"])
        .output()
        .expect("run tk task notes");
    assert!(notes_out.status.success());
    let notes_stdout = String::from_utf8_lossy(&notes_out.stdout);
    assert!(!notes_stdout.contains(": null"));
    let notes_json: serde_json::Value =
        serde_json::from_str(&notes_stdout).expect("valid JSON from tk task notes");
    assert_eq!(notes_json["notes_count"], 1);
    assert_eq!(notes_json["notes"][0]["message"], "tried slice budget 50");

    // 3. tk status --json and tk context slice --file sample.rs --json both include active_task_notes
    let status_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args(["status", "--json"])
        .output()
        .expect("run tk status");
    assert!(status_out.status.success());
    let status_stdout = String::from_utf8_lossy(&status_out.stdout);
    assert!(!status_stdout.contains(": null"));
    let status_json: serde_json::Value =
        serde_json::from_str(&status_stdout).expect("valid JSON from tk status");
    assert_eq!(
        status_json["cycle_state"]["active_task_notes"][0]["message"],
        "tried slice budget 50"
    );

    let ctx_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args(["context", "slice", "--file", "sample.rs", "--json"])
        .output()
        .expect("run tk context slice");
    assert!(ctx_out.status.success());
    let ctx_stdout = String::from_utf8_lossy(&ctx_out.stdout);
    assert!(!ctx_stdout.contains(": null"));
    let ctx_json: serde_json::Value =
        serde_json::from_str(&ctx_stdout).expect("valid JSON from tk context slice");
    assert_eq!(
        ctx_json["active_task_notes"][0]["message"],
        "tried slice budget 50"
    );

    // 4. tk task note for nonexistent task exits non-zero cleanly
    let bad_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args([
            "task",
            "note",
            "--task",
            "TASK-999",
            "--kind",
            "error",
            "missing task",
        ])
        .output()
        .expect("run tk task note invalid");
    assert!(!bad_out.status.success());
}
