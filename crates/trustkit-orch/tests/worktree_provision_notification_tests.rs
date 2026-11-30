// Worktree Provision Notification Integration Tests (TASK-001 / RF-001 / RN-001).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle IV: Zero Panic.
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
use trustkit_orch::{StatefulWorktreeProvider, WorktreeIsolationProvider};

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
fn test_worktree_provision_structured_details_and_root_preservation() {
    let repo_dir = setup_test_git_repo("develop");
    let provider = WorktreeIsolationProvider::new(repo_dir.path());

    let alloc = provider
        .provision_worktree("cycle-1", "TASK-001", "develop")
        .expect("provision worktree");

    assert!(alloc.is_provisioned());
    match &alloc {
        WorktreeAllocation::Provisioned {
            worktree_path,
            branch_name,
            base_branch,
        } => {
            assert!(worktree_path.contains(".trustkit/worktrees/TASK-001"));
            assert_eq!(branch_name, "worktree/TASK-001");
            assert_eq!(base_branch, "develop");
        }
        _ => panic!("Expected Provisioned allocation"),
    }

    assert_eq!(alloc.branch_name(), Some("worktree/TASK-001"));
    assert_eq!(alloc.base_branch(), Some("develop"));
    assert!(
        alloc
            .worktree_path()
            .expect("worktree path")
            .contains(".trustkit/worktrees/TASK-001")
    );

    // Verify root repo active branch is untouched and preserved
    let root_branch_out = Command::new("git")
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .current_dir(repo_dir.path())
        .output()
        .expect("git rev-parse HEAD in root");
    let root_branch = String::from_utf8_lossy(&root_branch_out.stdout)
        .trim()
        .to_string();
    assert_eq!(root_branch, "develop");

    // Verify worktree exists on filesystem and is valid git worktree
    let wt_path = alloc.worktree_path().unwrap();
    assert!(Path::new(wt_path).exists());
    let status = provider
        .check_worktree_status(wt_path)
        .expect("check status");
    assert!(status.is_clean);
    assert_eq!(status.branch_name, "worktree/TASK-001");
}

#[test]
fn test_stateful_worktree_provider_isolates_ports_env_and_prunes_cleanly() {
    let repo_dir = setup_test_git_repo("develop");
    let provider = StatefulWorktreeProvider::with_default_policy(repo_dir.path());

    let prov1 = provider
        .provision_stateful("cycle-1", "TASK-001", "develop")
        .expect("provision TASK-001");
    let prov2 = provider
        .provision_stateful("cycle-1", "TASK-002", "develop")
        .expect("provision TASK-002");

    let sb1 = prov1.sandbox.expect("sandbox 1");
    let sb2 = prov2.sandbox.expect("sandbox 2");
    assert_eq!(sb1.worker_index, 0);
    assert_eq!(sb2.worker_index, 1);
    assert_ne!(sb1.app_port, sb2.app_port);
    assert_ne!(sb1.db_port, sb2.db_port);
    assert_eq!(sb2.app_port - sb1.app_port, 10);
    assert_eq!(sb2.db_port - sb1.db_port, 10);

    let env_path_1 = prov1.env_file_path.expect("env file 1");
    assert!(env_path_1.exists());
    let env_content_1 = fs::read_to_string(&env_path_1).expect("read env file 1");
    assert!(env_content_1.contains(&format!("TRUSTKIT_WT_APP_PORT={}", sb1.app_port)));
    assert!(env_content_1.contains(&format!("TRUSTKIT_WT_DB_PORT={}", sb1.db_port)));
    assert!(env_content_1.contains("TRUSTKIT_WT_TASK_ID=TASK-001"));

    // Worktree status must remain clean despite .env.trustkit presence
    let wt1_path = prov1.allocation.worktree_path().expect("wt1 path");
    let status1 = provider.check_worktree_status(wt1_path).expect("status 1");
    assert!(status1.is_clean);

    // Commit a change inside TASK-001 worktree and merge+prune
    fs::write(Path::new(wt1_path).join("feature.txt"), "stateful ok\n").expect("write feature");
    Command::new("git")
        .args(["add", "feature.txt"])
        .current_dir(wt1_path)
        .output()
        .expect("git add feature");
    Command::new("git")
        .args(["commit", "-m", "feat: #60 stateful worktree change"])
        .current_dir(wt1_path)
        .output()
        .expect("git commit feature");

    let merged_sha = provider
        .merge_and_prune_worktree("TASK-001", wt1_path, "develop")
        .expect("merge and prune TASK-001");
    assert!(!merged_sha.is_empty());
    assert!(provider.allocation_for("TASK-001").is_none());
    assert_eq!(provider.active_allocations().len(), 1);

    // Freed worker_index 0 should be reused for TASK-003
    let prov3 = provider
        .provision_stateful("cycle-1", "TASK-003", "develop")
        .expect("provision TASK-003");
    let sb3 = prov3.sandbox.expect("sandbox 3");
    assert_eq!(sb3.worker_index, 0);
    assert_eq!(sb3.app_port, sb1.app_port);
}

#[test]
fn test_stateful_worktree_provider_clones_sqlite_template_and_supports_disabled_mode() {
    let repo_dir = setup_test_git_repo("develop");
    let template_rel = ".trustkit/template.db";
    let template_abs = repo_dir.path().join(template_rel);
    fs::create_dir_all(template_abs.parent().expect("parent")).expect("create template dir");
    fs::write(&template_abs, b"SQLite format 3\0mock").expect("write template db");

    let policy = WorktreeSandboxPolicy::new(
        true,
        4200,
        5600,
        5,
        ".env.sandbox",
        SandboxRuntimeMode::Container,
        EphemeralDatabaseStrategy::SqliteCowClone {
            template_db_path: template_rel.to_string(),
        },
    )
    .expect("valid policy");

    let provider = StatefulWorktreeProvider::new(repo_dir.path(), policy);
    let prov = provider
        .provision_stateful("cycle-2", "TASK-010", "develop")
        .expect("provision TASK-010");
    let wt_path = prov.allocation.worktree_path().expect("wt path");
    let cloned_db = Path::new(wt_path).join(".trustkit/sandbox/task_010/ephemeral.db");
    assert!(cloned_db.exists());
    assert_eq!(
        fs::read(&cloned_db).expect("read cloned db"),
        b"SQLite format 3\0mock"
    );

    let disabled_policy = WorktreeSandboxPolicy::new(
        false,
        4100,
        5500,
        10,
        ".env.trustkit",
        SandboxRuntimeMode::HostProcess,
        EphemeralDatabaseStrategy::Disabled,
    )
    .expect("disabled policy");
    let disabled_provider = StatefulWorktreeProvider::new(repo_dir.path(), disabled_policy);
    let disabled_prov = disabled_provider
        .provision_stateful("cycle-2", "TASK-011", "develop")
        .expect("provision TASK-011");
    assert!(disabled_prov.sandbox.is_none());
    assert!(disabled_prov.env_file_path.is_none());
    let disabled_wt = disabled_prov
        .allocation
        .worktree_path()
        .expect("disabled wt");
    assert!(!Path::new(disabled_wt).join(".env.trustkit").exists());
}
