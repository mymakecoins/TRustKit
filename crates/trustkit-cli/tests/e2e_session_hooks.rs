// End-to-end tests for `trustkit hook session-start|prompt-submit|stop` (Issue #78).
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use assert_cmd::Command;
use tempfile::tempdir;
use trustkit_core::entities::{
    CycleStatus, EvidenceKind, ExecutionEvidence, ExecutionWave, GateStage, GateVerdict,
    MethodologyProfile, SddCycle, TaskExecutionNote, TaskNode, TaskNoteKind, TddExecutionProof,
    TddPhase, WaveSchedule,
};
use trustkit_core::ports::CycleEvidenceRepositoryPort;
use trustkit_core::special_cases::{BoardColumn, IssueLinkage, SpecLockState};
use trustkit_db::sqlite_adapter::SqliteWalRepositoryAdapter;

fn setup_active_cycle_with_in_progress_task(dir: &std::path::Path, cycle_id: &str) {
    let db_path = dir.join(".trustkit/state.db");
    let repo = SqliteWalRepositoryAdapter::open(&db_path).expect("open db");
    let cycle = SddCycle {
        cycle_id: cycle_id.to_string(),
        issue_linkage: IssueLinkage::LinkedIssue {
            issue_number: 78,
            issue_url: "https://github.com/example/trustkit/issues/78".to_string(),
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
        created_at: "2026-12-09T04:23:00Z".to_string(),
        updated_at: "2026-12-09T04:23:00Z".to_string(),
    };
    repo.save_cycle(&cycle).expect("save cycle");

    let tasks = vec![TaskNode::new(
        "TASK-001".to_string(),
        "Session lifecycle hooks".to_string(),
        "CORE".to_string(),
        Vec::new(),
        vec!["crates/trustkit-core/src/issue_78.rs".to_string()],
        "crates/trustkit-core/tests/issue_78_tests.rs".to_string(),
    )];
    let schedule = WaveSchedule {
        cycle_id: cycle_id.to_string(),
        total_tasks: 1,
        waves: vec![ExecutionWave {
            wave_index: 1,
            tasks: tasks.clone(),
        }],
    };
    repo.save_atomic_tasks(cycle_id, &tasks, &schedule)
        .expect("save atomic tasks");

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
            sanitized_stdout_tail: "1 failed".to_string(),
            sanitized_stderr_tail: String::new(),
            output_blake3_digest: "c".repeat(64),
            verdict: GateVerdict::Fail,
            recorded_at: "2026-12-09T04:24:00Z".to_string(),
        })
        .expect("append evidence");
    t1.advance_red_phase(&TddExecutionProof::new(TddPhase::Red, 101, 12, ev_id))
        .expect("advance red");
    repo.update_task_tdd_phase(cycle_id, "TASK-001", &t1.tdd_lifecycle_state)
        .expect("persist red");

    let note = TaskExecutionNote::new(
        cycle_id,
        "TASK-001",
        TaskNoteKind::Error,
        "missing HookSubcommand stop handler",
        "2026-12-09T04:25:00Z",
    )
    .expect("valid note");
    repo.append_task_note(&note).expect("append note");
}

#[test]
fn test_e2e_session_hooks_without_state_db_allow_cleanly() {
    let dir = tempdir().expect("tempdir");

    for sub in ["session-start", "prompt-submit", "stop"] {
        let assert = Command::cargo_bin("trustkit")
            .expect("binary")
            .current_dir(dir.path())
            .args(["hook", sub, "--json"])
            .assert()
            .success()
            .code(0);
        let stdout = String::from_utf8(assert.get_output().stdout.clone()).expect("utf8");
        assert!(!stdout.contains(": null"), "Zero null allowed: {stdout}");
        let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("valid json");
        assert_eq!(parsed["verdict"], "PASS");
        assert_eq!(parsed["decision"], "allow");
        assert_eq!(parsed["has_active_cycle"], false);
        assert_eq!(parsed["additional_context"], "");
    }
}

#[test]
fn test_e2e_session_hooks_with_empty_db_allow_without_noise() {
    let dir = tempdir().expect("tempdir");
    let _repo = SqliteWalRepositoryAdapter::open(&dir.path().join(".trustkit/state.db"))
        .expect("open empty db");

    for sub in ["session-start", "prompt-submit", "stop"] {
        let assert = Command::cargo_bin("trustkit")
            .expect("binary")
            .current_dir(dir.path())
            .args(["hook", sub])
            .assert()
            .success()
            .code(0);
        let stdout = String::from_utf8(assert.get_output().stdout.clone()).expect("utf8");
        assert!(stdout.is_ascii());
        assert!(stdout.contains("[PASS]"));
        assert!(!stdout.contains("NEXT STEP:"));
    }
}

#[test]
fn test_e2e_session_hooks_reinject_active_context_and_block_stop_when_in_progress() {
    let dir = tempdir().expect("tempdir");
    let cycle_id = "issue-78-202612090423";
    setup_active_cycle_with_in_progress_task(dir.path(), cycle_id);

    // 1. session-start
    let ss_out = Command::cargo_bin("trustkit")
        .expect("binary")
        .current_dir(dir.path())
        .args(["hook", "session-start", "--json"])
        .assert()
        .success()
        .code(0);
    let ss_stdout = String::from_utf8(ss_out.get_output().stdout.clone()).expect("utf8");
    assert!(!ss_stdout.contains(": null"));
    let ss_json: serde_json::Value = serde_json::from_str(&ss_stdout).expect("valid json");
    assert_eq!(ss_json["hook_event"], "SessionStart");
    assert_eq!(ss_json["decision"], "allow");
    assert_eq!(ss_json["has_active_cycle"], true);
    assert_eq!(ss_json["cycle_id"], cycle_id);
    assert!(
        ss_json["additional_context"]
            .as_str()
            .unwrap()
            .contains("TASK-001")
    );

    // 2. prompt-submit
    let ps_out = Command::cargo_bin("trustkit")
        .expect("binary")
        .current_dir(dir.path())
        .args(["hook", "prompt-submit", "--json"])
        .assert()
        .success()
        .code(0);
    let ps_stdout = String::from_utf8(ps_out.get_output().stdout.clone()).expect("utf8");
    assert!(!ps_stdout.contains(": null"));
    let ps_json: serde_json::Value = serde_json::from_str(&ps_stdout).expect("valid json");
    assert_eq!(ps_json["hook_event"], "UserPromptSubmit");
    assert_eq!(ps_json["decision"], "allow");
    assert!(
        ps_json["additional_context"]
            .as_str()
            .unwrap()
            .contains("recent_errors=TASK-001: missing HookSubcommand stop handler")
    );

    // 3. stop (blocks while TASK-001 is in_progress)
    let stop_out = Command::cargo_bin("trustkit")
        .expect("binary")
        .current_dir(dir.path())
        .args(["hook", "stop", "--json"])
        .assert()
        .success()
        .code(0);
    let stop_stdout = String::from_utf8(stop_out.get_output().stdout.clone()).expect("utf8");
    assert!(!stop_stdout.contains(": null"));
    let stop_json: serde_json::Value = serde_json::from_str(&stop_stdout).expect("valid json");
    assert_eq!(stop_json["hook_event"], "Stop");
    assert_eq!(stop_json["verdict"], "BLOCKED");
    assert_eq!(stop_json["decision"], "block");
    assert_eq!(stop_json["in_progress_tasks"][0], "TASK-001 [red_verified]");

    // 4. stop with --stop-hook-active downgrades to warn
    let stop_reentry = Command::cargo_bin("trustkit")
        .expect("binary")
        .current_dir(dir.path())
        .args(["hook", "stop", "--stop-hook-active", "--json"])
        .assert()
        .success()
        .code(0);
    let reentry_stdout = String::from_utf8(stop_reentry.get_output().stdout.clone()).expect("utf8");
    let reentry_json: serde_json::Value =
        serde_json::from_str(&reentry_stdout).expect("valid json");
    assert_eq!(reentry_json["verdict"], "WARN");
    assert_eq!(reentry_json["decision"], "warn");
}
