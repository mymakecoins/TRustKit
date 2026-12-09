// TDD RED/GREEN tests for runner/extension compatibility and builder no-op guard (Issue #73).

use tempfile::tempdir;
use trustkit_core::errors::DomainViolation;
use trustkit_orch::AutonomousWaveOrchestrator;

#[test]
fn test_validate_test_runner_compatibility_rejects_mismatched_runner_and_extension() {
    let res_node_on_rs = AutonomousWaveOrchestrator::validate_test_runner_compatibility(
        "TASK-001",
        "node",
        "tests/issue_1_tests.rs",
    );
    assert!(
        matches!(
            res_node_on_rs,
            Err(DomainViolation::TddLifecycleViolation { .. })
        ),
        "node runner must reject .rs test file: {res_node_on_rs:?}"
    );

    let res_cargo_on_ts = AutonomousWaveOrchestrator::validate_test_runner_compatibility(
        "TASK-001",
        "cargo",
        "tests/issue_1.test.ts",
    );
    assert!(
        matches!(
            res_cargo_on_ts,
            Err(DomainViolation::TddLifecycleViolation { .. })
        ),
        "cargo runner must reject .ts test file: {res_cargo_on_ts:?}"
    );

    let res_node_on_ts = AutonomousWaveOrchestrator::validate_test_runner_compatibility(
        "TASK-001",
        "node",
        "tests/issue_1.test.ts",
    );
    assert!(res_node_on_ts.is_ok(), "node runner must accept .test.ts");
}

#[test]
fn test_worktree_fingerprint_detects_noop_vs_modified_worktree() {
    let dir = tempdir().expect("tempdir");
    let init = std::process::Command::new("git")
        .args(["init"])
        .current_dir(dir.path())
        .output()
        .expect("git init");
    assert!(init.status.success());

    std::fs::write(dir.path().join("README.md"), "init\n").expect("write readme");
    let _ = std::process::Command::new("git")
        .args(["config", "user.email", "test@example.com"])
        .current_dir(dir.path())
        .output();
    let _ = std::process::Command::new("git")
        .args(["config", "user.name", "Tester"])
        .current_dir(dir.path())
        .output();
    let add = std::process::Command::new("git")
        .args(["add", "."])
        .current_dir(dir.path())
        .output()
        .expect("git add");
    assert!(add.status.success());
    let commit = std::process::Command::new("git")
        .args(["commit", "-m", "init"])
        .current_dir(dir.path())
        .output()
        .expect("git commit");
    assert!(commit.status.success());

    let fp_before = AutonomousWaveOrchestrator::capture_worktree_change_fingerprint(dir.path())
        .expect("must capture fingerprint in git repo");
    let fp_same = AutonomousWaveOrchestrator::capture_worktree_change_fingerprint(dir.path())
        .expect("must capture same fingerprint");
    assert_eq!(fp_before, fp_same);

    std::fs::write(dir.path().join("app.ts"), "export const ok = true;\n").expect("write app.ts");
    let fp_after = AutonomousWaveOrchestrator::capture_worktree_change_fingerprint(dir.path())
        .expect("must capture updated fingerprint");
    assert_ne!(fp_before, fp_after);
}

#[test]
fn test_resolve_test_invocation_detects_non_crates_workspace_member_package() {
    let dir = tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[workspace]\nmembers = [\"packages/orch-mod\"]\n",
    )
    .expect("write workspace Cargo.toml");
    std::fs::create_dir_all(dir.path().join("packages/orch-mod/tests"))
        .expect("mkdir packages/orch-mod/tests");
    std::fs::write(
        dir.path().join("packages/orch-mod/Cargo.toml"),
        "[package]\nname = \"orch-mod-pkg\"\nversion = \"0.1.0\"\n",
    )
    .expect("write member Cargo.toml");

    let (cmd, args) = AutonomousWaveOrchestrator::resolve_test_invocation(
        dir.path(),
        "packages/orch-mod/tests/issue_80_tests.rs",
        "TASK-001",
    );
    assert_eq!(cmd, "cargo");
    assert_eq!(
        args,
        vec![
            "test".to_string(),
            "-p".to_string(),
            "orch-mod-pkg".to_string(),
            "--test".to_string(),
            "issue_80_tests".to_string(),
        ]
    );
}
