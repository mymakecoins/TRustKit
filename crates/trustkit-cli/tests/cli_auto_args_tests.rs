// Tests for CLI auto command arguments and validation (TASK-001).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use clap::Parser;
use trustkit_cli::cli_contract::{AutoArgs, Cli, Command};

#[test]
fn test_task_001_parse_auto_with_issue() {
    let args = vec!["trustkit", "auto", "--issue", "42", "--json"];
    let cli = Cli::try_parse_from(args).expect("Should parse auto with issue");
    match cli.command {
        Command::Auto(auto_args) => {
            assert_eq!(auto_args.issue.as_deref(), Some("42"));
            assert_eq!(auto_args.spec, None);
            assert_eq!(auto_args.target, "develop");
            assert_eq!(auto_args.runtime, "auto");
            assert_eq!(auto_args.agent_cmd, "");
            assert!(auto_args.json);
            assert!(auto_args.validate().is_ok());
        }
        _ => panic!("Expected Command::Auto"),
    }
}

#[test]
fn test_task_001_parse_auto_with_spec_and_custom_options() {
    let args = vec![
        "trustkit",
        "auto",
        "--spec",
        "docs/specs/exemplo/spec.md",
        "--target",
        "main",
        "--runtime",
        "pty",
        "--agent-cmd",
        "gemini",
    ];
    let cli = Cli::try_parse_from(args).expect("Should parse auto with custom options");
    match cli.command {
        Command::Auto(auto_args) => {
            assert_eq!(
                auto_args.spec.as_deref(),
                Some("docs/specs/exemplo/spec.md")
            );
            assert_eq!(auto_args.issue, None);
            assert_eq!(auto_args.target, "main");
            assert_eq!(auto_args.runtime, "pty");
            assert_eq!(auto_args.agent_cmd, "gemini");
            assert!(!auto_args.json);
            assert!(auto_args.validate().is_ok());
        }
        _ => panic!("Expected Command::Auto"),
    }
}

#[test]
fn test_task_001_validate_auto_without_issue_or_spec_fails() {
    let auto_args = AutoArgs {
        target_ref: None,
        issue: None,
        spec: None,
        feature: None,
        milestone: None,
        target: "develop".to_string(),
        runtime: "auto".to_string(),
        agent_cmd: "".to_string(),
        reviewer_agents: vec![],
        json: false,
    };
    let result = auto_args.validate();
    assert!(result.is_err());
}

#[test]
fn test_task_005_auto_positional_issue_arg() {
    let args = vec![
        "trustkit",
        "auto",
        "https://github.com/mymakecoins/TRustKit/issues/7",
    ];
    let cli = Cli::try_parse_from(args).expect("Should parse positional auto target");
    match cli.command {
        Command::Auto(auto_args) => {
            assert_eq!(
                auto_args.target_ref.as_deref(),
                Some("https://github.com/mymakecoins/TRustKit/issues/7")
            );
            assert_eq!(
                auto_args.resolved_issue().as_deref(),
                Some("https://github.com/mymakecoins/TRustKit/issues/7")
            );
            assert!(auto_args.validate().is_ok());
        }
        _ => panic!("Expected Command::Auto"),
    }
}

#[test]
fn test_auto_execute_without_agent_cmd_fails_in_non_interactive_mode() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("state.db");
    let auto_args = AutoArgs {
        target_ref: None,
        issue: None,
        spec: Some("docs/specs/exemplo/spec.md".to_string()),
        feature: None,
        milestone: None,
        target: "develop".to_string(),
        runtime: "auto".to_string(),
        agent_cmd: "".to_string(),
        reviewer_agents: vec![],
        json: true,
    };

    let result = trustkit_cli::commands::auto_cmd::execute_with_db(&auto_args, true, &db_path);
    assert!(
        result.is_err(),
        "tk auto without --agent-cmd must alert and abort in non-interactive mode"
    );
    let err_msg = result.unwrap_err().to_string();
    assert!(
        err_msg.contains("--agent-cmd"),
        "Error message must mention --agent-cmd: {err_msg}"
    );
}

#[test]
fn test_auto_parse_bare_agent_cmd_sets_auto() {
    let args = vec![
        "trustkit",
        "auto",
        "--feature",
        "M01-F01",
        "--agent-cmd",
        "--target",
        "develop",
    ];
    let cli = Cli::try_parse_from(args).expect("Should parse bare --agent-cmd");
    match cli.command {
        Command::Auto(auto_args) => {
            assert_eq!(auto_args.feature.as_deref(), Some("M01-F01"));
            assert_eq!(auto_args.agent_cmd, "auto");
            assert_eq!(auto_args.target, "develop");
        }
        _ => panic!("Expected Command::Auto"),
    }
}
