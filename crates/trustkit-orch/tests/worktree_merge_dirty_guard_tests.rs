// Worktree merge dirty guard tests (TASK-002 / RF-002 / RN-002).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::tempdir;
use trustkit_core::entities::{
    EphemeralDatabaseStrategy, SandboxRuntimeMode, WorktreeSandboxPolicy,
};
use trustkit_core::ports::WorktreeIsolationPort;
use trustkit_core::special_cases::WorktreeAllocation;
use trustkit_orch::{
    SandboxTeardownAndMergeGuard, StatefulWorktreeProvider, WorktreeIsolationProvider,
};

fn setup_test_git_repo(initial_branch: &str) -> tempfile::TempDir {
    let dir = tempdir().expect("tempdir");
    let path = dir.path();

    Command::new("git")
        .args(["init", "-b", initial_branch])
        .current_dir(path)
        .output()
        .expect("git init");
    Command::new("git")
        .args(["config", "user.name", "Tester"])
        .current_dir(path)
        .output()
        .expect("git config user.name");
    Command::new("git")
        .args(["config", "user.email", "tester@test.local"])
        .current_dir(path)
        .output()
        .expect("git config user.email");

    fs::write(path.join("README.md"), "# Test Repo\n").expect("write README");
    Command::new("git")
        .args(["add", "README.md"])
        .current_dir(path)
        .output()
        .expect("git add");
    Command::new("git")
        .args(["commit", "-m", "chore: #0 initial repository setup"])
        .current_dir(path)
        .output()
        .expect("git commit");

    dir
}

#[test]
fn test_merge_and_prune_rejected_when_worktree_is_dirty() {
    let repo_dir = setup_test_git_repo("main");
    let provider = WorktreeIsolationProvider::new(repo_dir.path());

    let alloc = provider
        .provision_worktree("cycle-1", "TASK-002", "main")
        .expect("provision task");
    let wt_path = match alloc {
        WorktreeAllocation::Provisioned { worktree_path, .. } => worktree_path,
        _ => panic!("Expected Provisioned allocation for TASK-002"),
    };

    fs::write(
        Path::new(&wt_path).join("dirty_worktree_file.txt"),
        "uncommitted worktree file\n",
    )
    .expect("write dirty file");

    let result = provider.merge_and_prune_worktree("TASK-002", &wt_path, "main");

    assert!(
        result.is_err(),
        "Expected merge_and_prune_worktree to fail when worktree has uncommitted files"
    );

    let err_str = format!("{:?}", result.err().unwrap());
    assert!(
        err_str.contains("uncommitted") || err_str.contains("RN-002") || err_str.contains("dirty"),
        "Expected error to mention uncommitted/RN-002/dirty, got: {err_str}"
    );
}

#[test]
fn test_sandbox_teardown_and_merge_cleans_ephemeral_artifacts_and_merges() {
    let repo_dir = setup_test_git_repo("main");
    let provider = WorktreeIsolationProvider::new(repo_dir.path());
    let guard = SandboxTeardownAndMergeGuard::with_default_policy();

    let alloc = provider
        .provision_worktree("cycle-1", "TASK-003", "main")
        .expect("provision task");
    let wt_path = match alloc {
        WorktreeAllocation::Provisioned { worktree_path, .. } => worktree_path,
        _ => panic!("Expected Provisioned allocation for TASK-003"),
    };

    // Commit a real source change in the worktree
    let wt_root = Path::new(&wt_path);
    fs::write(wt_root.join("feature.txt"), "implemented feature\n").expect("write feature");
    Command::new("git")
        .args(["add", "feature.txt"])
        .current_dir(wt_root)
        .output()
        .expect("git add");
    Command::new("git")
        .args(["commit", "-m", "feat: #60 task-003 change"])
        .current_dir(wt_root)
        .output()
        .expect("git commit");

    // Simulate untracked ephemeral sandbox artifacts (.env.trustkit and .trustkit/sandbox/task_003)
    fs::write(
        wt_root.join(".env.trustkit"),
        "TRUSTKIT_WT_APP_PORT=4100\nTRUSTKIT_WT_DB_PORT=5500\n",
    )
    .expect("write env file");
    let sandbox_dir = wt_root.join(".trustkit").join("sandbox").join("task_003");
    fs::create_dir_all(&sandbox_dir).expect("create sandbox dir");
    fs::write(sandbox_dir.join("ephemeral.db"), b"sqlite-ephemeral").expect("write ephemeral db");

    let dirty = guard
        .check_dirty_excluding_ephemeral(&wt_path)
        .expect("check dirty excluding ephemeral");
    assert!(
        dirty.is_empty(),
        "Expected ephemeral sandbox files not to be flagged as dirty, got: {:?}",
        dirty
    );

    let report = guard
        .teardown_and_merge(&provider, "TASK-003", &wt_path, "main")
        .expect("teardown and merge should succeed");

    assert_eq!(report.task_id, "TASK-003");
    assert!(report.removed_env_file);
    assert!(report.removed_sandbox_dir);
    assert!(!report.merged_commit_sha.is_empty());
    assert!(!wt_root.exists(), "Worktree directory should be pruned");
    assert!(
        repo_dir.path().join("feature.txt").exists(),
        "Committed change should be merged into main"
    );
}

#[test]
fn test_sandbox_teardown_and_merge_rejects_real_dirty_files_preserving_sandbox() {
    let repo_dir = setup_test_git_repo("main");
    let template_db = repo_dir.path().join("template.sqlite");
    fs::write(&template_db, b"SQLite format 3\0").expect("write template db");

    let policy = WorktreeSandboxPolicy::new(
        true,
        4200,
        5600,
        10,
        ".env.trustkit",
        SandboxRuntimeMode::HostProcess,
        EphemeralDatabaseStrategy::SqliteCowClone {
            template_db_path: "template.sqlite".to_string(),
        },
    )
    .expect("valid policy");

    let provider = StatefulWorktreeProvider::new(repo_dir.path(), policy.clone());
    let guard = SandboxTeardownAndMergeGuard::new(policy);

    let prov = provider
        .provision_stateful("cycle-1", "TASK-003", "main")
        .expect("provision stateful");
    let wt_path = prov
        .allocation
        .worktree_path()
        .expect("worktree path")
        .to_string();
    let wt_root = Path::new(&wt_path);

    // Create a real uncommitted source file
    fs::write(wt_root.join("uncommitted_code.rs"), "pub fn wip() {}\n")
        .expect("write uncommitted code");

    let result = guard.teardown_and_merge(&provider, "TASK-003", &wt_path, "main");
    assert!(result.is_err(), "Real dirty file must block merge");

    let err_msg = format!("{:?}", result.err().unwrap());
    assert!(
        err_msg.contains("RN-M2-03") && err_msg.contains("uncommitted_code.rs"),
        "Expected RN-M2-03 and dirty filename in error, got: {err_msg}"
    );
    assert!(
        wt_root.join(".env.trustkit").exists(),
        "Sandbox env file must be preserved when merge is rejected"
    );
    assert!(
        wt_root
            .join(".trustkit")
            .join("sandbox")
            .join("task_003")
            .join("ephemeral.db")
            .exists(),
        "Ephemeral DB must be preserved when merge is rejected"
    );
}
