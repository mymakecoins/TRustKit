// End-to-end tests for `tk context` and `tk status --compact` (Issue #76).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use assert_cmd::Command;
use std::fs;
use tempfile::tempdir;
use trustkit_cli::commands::context_cmd;
use trustkit_cli::compact_context_presenter::CompactContextPresenter;
use trustkit_core::entities::{
    CycleStatus, EvidenceKind, ExecutionEvidence, ExecutionWave, GateStage, GateVerdict,
    MethodologyProfile, SddCycle, TaskExecutionNote, TaskNode, TaskNoteKind, TddExecutionProof,
    TddPhase, WaveSchedule, build_session_context_snapshot,
};
use trustkit_core::ports::CycleEvidenceRepositoryPort;
use trustkit_core::special_cases::{BoardColumn, IssueLinkage, SpecLockState};
use trustkit_db::sqlite_adapter::SqliteWalRepositoryAdapter;

fn setup_cycle_with_tasks(
    dir: &std::path::Path,
    cycle_id: &str,
    mark_task1_red: bool,
) -> SqliteWalRepositoryAdapter {
    let db_path = dir.join(".trustkit/state.db");
    let repo = SqliteWalRepositoryAdapter::open(&db_path).expect("open db");
    let cycle = SddCycle {
        cycle_id: cycle_id.to_string(),
        issue_linkage: IssueLinkage::LinkedIssue {
            issue_number: 76,
            issue_url: "https://github.com/example/trustkit/issues/76".to_string(),
            project_board_id: "board-1".to_string(),
            project_item_id: "item-1".to_string(),
            board_column: BoardColumn::InProgress,
        },
        methodology_profile: MethodologyProfile::StandardGauntletV2,
        current_gate: GateStage::Gate4TasksImplemented,
        lifecycle_status: CycleStatus::Active,
        gauntlet_attempt: 0,
        spec_dir: format!("docs/specs/{cycle_id}"),
        spec_file_path: format!("docs/specs/{cycle_id}/spec.md"),
        spec_seal_state: SpecLockState::DraftUnverified,
        work_branch: "worktree/TASK-001".to_string(),
        base_commit_sha: "b".repeat(40),
        pre_existing_dirty_files: Vec::new(),
        created_at: "2026-12-09T04:15:00Z".to_string(),
        updated_at: "2026-12-09T04:15:00Z".to_string(),
    };
    repo.save_cycle(&cycle).expect("save cycle");

    let tasks = vec![
        TaskNode::new(
            "TASK-001".to_string(),
            "Compact context snapshot".to_string(),
            "CORE".to_string(),
            Vec::new(),
            vec!["crates/trustkit-core/src/issue_76.rs".to_string()],
            "crates/trustkit-core/tests/issue_76_tests.rs".to_string(),
        ),
        TaskNode::new(
            "TASK-002".to_string(),
            "CLI compact presenter".to_string(),
            "CLI".to_string(),
            vec!["TASK-001".to_string()],
            vec!["crates/trustkit-cli/src/compact_context_presenter.rs".to_string()],
            "crates/trustkit-cli/tests/e2e_context_compact.rs".to_string(),
        ),
    ];
    let schedule = WaveSchedule {
        cycle_id: cycle_id.to_string(),
        total_tasks: tasks.len(),
        waves: vec![
            ExecutionWave {
                wave_index: 1,
                tasks: vec![tasks[0].clone()],
            },
            ExecutionWave {
                wave_index: 2,
                tasks: vec![tasks[1].clone()],
            },
        ],
    };
    repo.save_atomic_tasks(cycle_id, &tasks, &schedule)
        .expect("save atomic tasks");

    if mark_task1_red {
        let mut t1 = repo
            .find_atomic_task(cycle_id, "TASK-001")
            .expect("find task")
            .expect("TASK-001 exists");
        let ev_id = repo
            .append_evidence(&ExecutionEvidence {
                evidence_id: 0,
                cycle_id: cycle_id.to_string(),
                gate_stage: GateStage::Gate4TasksImplemented,
                gauntlet_attempt: 0,
                actor_role: "BUILDER".to_string(),
                evidence_kind: EvidenceKind::CmdExec,
                executed_command: "cargo test".to_string(),
                exit_code: 101,
                duration_ms: 12,
                sanitized_stdout_tail: "test failed".to_string(),
                sanitized_stderr_tail: String::new(),
                output_blake3_digest: "c".repeat(64),
                verdict: GateVerdict::Fail,
                recorded_at: "2026-12-09T04:16:00Z".to_string(),
            })
            .expect("append evidence");
        t1.advance_red_phase(&TddExecutionProof::new(TddPhase::Red, 101, 12, ev_id))
            .expect("advance red");
        repo.update_task_tdd_phase(cycle_id, "TASK-001", &t1.tdd_lifecycle_state)
            .expect("persist red");
        repo.advance_cycle_gate(cycle_id, GateStage::Gate4TasksImplemented)
            .expect("advance to gate 4");
    }

    repo
}

#[test]
fn test_tk_context_and_status_compact_without_state_db() {
    let dir = tempdir().expect("tempdir");

    let ctx_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args(["context", "--json"])
        .output()
        .expect("run tk context --json");
    assert!(
        ctx_out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ctx_out.stderr)
    );
    assert!(
        !dir.path().join(".trustkit/state.db").exists(),
        "context command must not create state.db in empty workspace"
    );

    let stdout = String::from_utf8_lossy(&ctx_out.stdout);
    assert!(!stdout.contains(": null"));
    let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON");
    assert_eq!(parsed["verdict"], "PASS");
    assert_eq!(parsed["mode"], "COMPACT_CONTEXT");
    assert_eq!(parsed["context_state"]["kind"], "NO_ACTIVE_CYCLE");
    assert!(!parsed["next_steps"].as_array().unwrap().is_empty());

    let status_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args(["status", "--compact"])
        .output()
        .expect("run tk status --compact");
    assert!(status_out.status.success());
    let ascii = String::from_utf8_lossy(&status_out.stdout);
    assert!(ascii.is_ascii());
    assert!(ascii.contains("No active SDD cycle found."));
    assert!(ascii.contains("NEXT STEP:"));
}

#[test]
fn test_tk_context_with_db_but_no_active_cycle() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join(".trustkit/state.db");
    let _repo = SqliteWalRepositoryAdapter::open(&db_path).expect("open empty db");

    let ctx_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args(["context", "--json"])
        .output()
        .expect("run tk context --json");
    assert!(ctx_out.status.success());
    let stdout = String::from_utf8_lossy(&ctx_out.stdout);
    assert!(!stdout.contains(": null"));
    let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON");
    assert_eq!(parsed["context_state"]["kind"], "NO_ACTIVE_CYCLE");
    assert!(!parsed["next_steps"].as_array().unwrap().is_empty());
}

#[test]
fn test_tk_context_and_status_compact_with_in_progress_task_and_notes() {
    let dir = tempdir().expect("tempdir");
    let repo = setup_cycle_with_tasks(dir.path(), "issue-76-202612090415", true);

    let note = TaskExecutionNote::new(
        "issue-76-202612090415",
        "TASK-001",
        TaskNoteKind::Error,
        "GateStage label uses underscore GATE_4_TASKS_IMPLEMENTED",
        "2026-12-09T04:17:00Z",
    )
    .expect("valid note");
    repo.append_task_note(&note).expect("append note");

    // 1. JSON mode via `tk context --json`
    let ctx_json_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args(["context", "--json"])
        .output()
        .expect("run tk context --json");
    assert!(ctx_json_out.status.success());
    let json_str = String::from_utf8_lossy(&ctx_json_out.stdout);
    assert!(!json_str.contains(": null"));
    let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid JSON");
    assert_eq!(parsed["verdict"], "PASS");
    assert_eq!(parsed["context_state"]["kind"], "ACTIVE_CYCLE");
    assert_eq!(parsed["context_state"]["cycle_id"], "issue-76-202612090415");
    assert_eq!(parsed["context_state"]["issue_ref"]["kind"], "LINKED_ISSUE");
    assert_eq!(parsed["context_state"]["issue_ref"]["issue_number"], 76);
    assert_eq!(parsed["context_state"]["current_gate"], 4);
    assert_eq!(parsed["context_state"]["focus_task"]["kind"], "IN_PROGRESS");
    assert_eq!(parsed["context_state"]["focus_task"]["task_id"], "TASK-001");
    assert_eq!(
        parsed["context_state"]["focus_task"]["tdd_phase"],
        "red_verified"
    );
    assert_eq!(parsed["context_state"]["recent_notes"][0]["kind"], "error");
    assert!(!parsed["next_steps"].as_array().unwrap().is_empty());

    // 2. ASCII mode via `tk status --compact` must remain compact (< 250 tokens)
    let status_ascii_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args(["status", "--compact"])
        .output()
        .expect("run tk status --compact");
    assert!(status_ascii_out.status.success());
    let ascii = String::from_utf8_lossy(&status_ascii_out.stdout);
    assert!(ascii.is_ascii());
    assert!(ascii.contains("issue-76-202612090415"));
    assert!(ascii.contains("[GATE-4]"));
    assert!(ascii.contains("TASK-001 [in_progress/red_verified]"));
    assert!(ascii.contains("[TASK-001][ERROR]"));
    assert!(ascii.contains("NEXT STEP:"));
    let word_count = ascii.split_whitespace().count();
    assert!(
        word_count < 180,
        "Compact ASCII output exceeded token budget heuristic: {word_count} words\n{ascii}"
    );
}

#[test]
fn test_tk_context_with_pending_tasks_and_slice_subcommand_preserved() {
    let dir = tempdir().expect("tempdir");
    let _repo = setup_cycle_with_tasks(dir.path(), "issue-76-pending-cli", false);
    fs::write(
        dir.path().join("sample.rs"),
        "pub fn ok() -> bool { true }\n",
    )
    .expect("write sample.rs");

    // 1. Pending task selection
    let ctx_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args(["context", "--json"])
        .output()
        .expect("run tk context --json");
    assert!(ctx_out.status.success());
    let parsed: serde_json::Value = serde_json::from_slice(&ctx_out.stdout).expect("valid JSON");
    assert_eq!(parsed["context_state"]["focus_task"]["kind"], "PENDING");
    assert_eq!(parsed["context_state"]["focus_task"]["task_id"], "TASK-001");

    // 2. `tk context slice` subcommand continues to work
    let slice_out = Command::cargo_bin("tk")
        .expect("tk bin")
        .current_dir(dir.path())
        .args(["context", "slice", "--file", "sample.rs", "--json"])
        .output()
        .expect("run tk context slice");
    assert!(slice_out.status.success());
    let slice_json: serde_json::Value =
        serde_json::from_slice(&slice_out.stdout).expect("valid slice JSON");
    assert_eq!(slice_json["status"], "CONTEXT_SLICED");

    // 3. Direct handler execution in directory without changing cwd
    context_cmd::execute_in_dir(dir.path(), 3, true).expect("execute_in_dir succeeds");
    let repo =
        SqliteWalRepositoryAdapter::open(&dir.path().join(".trustkit/state.db")).expect("open");
    let outcome = build_session_context_snapshot(&repo, false, false, 3).expect("snapshot");
    let rendered = CompactContextPresenter::render(&outcome, false);
    assert!(rendered.contains("TASK-001 [pending/awaiting_red]"));
}
