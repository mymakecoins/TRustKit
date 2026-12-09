use super::*;

#[test]
fn test_parse_task_test_red_and_green() {
    let args_red = ["trustkit", "task", "test", "TASK-001", "--phase", "red"];
    let cli_red = Cli::try_parse_from(args_red).expect("parse red should succeed");
    assert!(!cli_red.is_json_mode());
    match cli_red.command {
        Command::Task(TaskArgs {
            action: TaskSubcommand::Test(args),
        }) => {
            assert_eq!(args.task_id, "TASK-001");
            assert_eq!(args.phase, TddPhaseArg::Red);
            assert_eq!(
                trustkit_core::gauntlet_entities::TddPhase::from(args.phase),
                trustkit_core::gauntlet_entities::TddPhase::Red
            );
            assert!(!args.json);
        }
        _ => panic!("Expected task test command"),
    }

    let args_green = [
        "trustkit", "--json", "task", "test", "TASK-002", "--phase", "green",
    ];
    let cli_green = Cli::try_parse_from(args_green).expect("parse green should succeed");
    assert!(cli_green.is_json_mode());
    match cli_green.command {
        Command::Task(TaskArgs {
            action: TaskSubcommand::Test(args),
        }) => {
            assert_eq!(args.task_id, "TASK-002");
            assert_eq!(args.phase, TddPhaseArg::Green);
            assert_eq!(
                trustkit_core::gauntlet_entities::TddPhase::from(args.phase),
                trustkit_core::gauntlet_entities::TddPhase::Green
            );
        }
        _ => panic!("Expected task test command"),
    }
}

#[test]
fn test_parse_task_complete() {
    let args = ["trustkit", "task", "complete", "TASK-001", "--json"];
    let cli = Cli::try_parse_from(args).expect("parse should succeed");
    assert!(cli.is_json_mode());
    match cli.command {
        Command::Task(TaskArgs {
            action: TaskSubcommand::Complete(args),
        }) => {
            assert_eq!(args.task_id, "TASK-001");
            assert!(args.json);
        }
        _ => panic!("Expected task complete command"),
    }
}

#[test]
fn test_parse_wave_run() {
    let args = ["trustkit", "wave", "run", "--wave", "1"];
    let cli = Cli::try_parse_from(args).expect("parse should succeed");
    assert!(!cli.is_json_mode());
    match cli.command {
        Command::Wave(WaveArgs {
            action: WaveSubcommand::Run(args),
        }) => {
            assert_eq!(args.wave, 1);
            assert!(!args.json);
        }
        _ => panic!("Expected wave run command"),
    }
}

#[test]
fn test_parse_gauntlet_run() {
    let args = ["trustkit", "gauntlet", "run", "--json"];
    let cli = Cli::try_parse_from(args).expect("parse should succeed");
    assert!(cli.is_json_mode());
    match cli.command {
        Command::Gauntlet(GauntletArgs {
            action: GauntletSubcommand::Run(args),
        }) => {
            assert!(args.json);
        }
        _ => panic!("Expected gauntlet run command"),
    }
}

#[test]
fn test_parse_doctor_and_done() {
    let cli_doc = Cli::try_parse_from(["trustkit", "doctor"]).expect("doctor parse");
    assert_eq!(cli_doc.command, Command::Doctor(DoctorArgs { json: false }));

    let cli_done = Cli::try_parse_from(["trustkit", "done", "--json"]).expect("done parse");
    assert!(cli_done.is_json_mode());
    assert_eq!(
        cli_done.command,
        Command::Done(DoneArgs {
            security_review: false,
            skip_security_review: false,
            json: true,
        })
    );
}

#[test]
fn test_parse_merge_and_pr() {
    let cli_merge =
        Cli::try_parse_from(["trustkit", "merge", "--target", "develop"]).expect("merge parse");
    assert!(!cli_merge.is_json_mode());
    assert_eq!(
        cli_merge.command,
        Command::Merge(MergeArgs {
            target: Some("develop".to_string()),
            json: false
        })
    );

    let cli_pr = Cli::try_parse_from(["trustkit", "pr", "--json"]).expect("pr parse");
    assert!(cli_pr.is_json_mode());
    assert_eq!(
        cli_pr.command,
        Command::Pr(PrArgs {
            target: None,
            json: true
        })
    );
}

#[test]
fn test_parse_mcp_serve() {
    let cli = Cli::try_parse_from(["trustkit", "mcp", "serve"]).expect("mcp serve parse");
    assert!(!cli.is_json_mode());
    match cli.command {
        Command::Mcp(McpArgs {
            action: McpSubcommand::Serve(args),
        }) => assert!(!args.json),
        _ => panic!("Expected mcp serve command"),
    }
}

#[test]
fn test_parse_wave_plan() {
    let args = [
        "trustkit",
        "wave",
        "plan",
        "--tasks-dir",
        "specs/tasks",
        "--json",
    ];
    let cli = Cli::try_parse_from(args).expect("parse should succeed");
    assert!(cli.is_json_mode());
    match cli.command {
        Command::Wave(WaveArgs {
            action: WaveSubcommand::Plan(args),
        }) => {
            assert_eq!(args.tasks_dir.as_deref(), Some("specs/tasks"));
            assert!(args.json);
        }
        _ => panic!("Expected wave plan command"),
    }
}

#[test]
fn test_parse_spec_lock() {
    let args = [
        "trustkit",
        "spec",
        "lock",
        "--spec",
        "specs/feat.md",
        "--json",
    ];
    let cli = Cli::try_parse_from(args).expect("parse should succeed");
    assert!(cli.is_json_mode());
    match cli.command {
        Command::Spec(SpecArgs {
            action: SpecSubcommand::Lock(args),
        }) => {
            assert_eq!(args.spec.as_deref(), Some("specs/feat.md"));
            assert!(args.json);
        }
        _ => panic!("Expected spec lock command"),
    }
}

#[test]
fn test_parse_spec_init() {
    let args = [
        "trustkit",
        "spec",
        "init",
        "--from-prd",
        "docs/PRD.md",
        "--name",
        "feat",
        "--output-dir",
        "specs/feat",
        "--json",
    ];
    let cli = Cli::try_parse_from(args).expect("parse should succeed");
    assert!(cli.is_json_mode());
    match cli.command {
        Command::Spec(SpecArgs {
            action: SpecSubcommand::Init(args),
        }) => {
            assert_eq!(args.from_prd, "docs/PRD.md");
            assert_eq!(args.name.as_deref(), Some("feat"));
            assert_eq!(args.output_dir.as_deref(), Some("specs/feat"));
            assert!(args.json);
        }
        _ => panic!("Expected spec init command"),
    }
}

#[test]
fn test_parse_init_with_issue() {
    let args = ["trustkit", "init", "--issue", "45", "--json"];
    let cli = Cli::try_parse_from(args).expect("parse should succeed");
    assert!(cli.is_json_mode());
    assert_eq!(
        cli.command,
        Command::Init(InitArgs {
            issue: Some("45".to_string()),
            from_prd: None,
            milestone: None,
            json: true
        })
    );
}

#[test]
fn test_parse_status() {
    let cli = Cli::try_parse_from(["trustkit", "status"]).expect("parse status");
    assert!(!cli.is_json_mode());
    assert_eq!(
        cli.command,
        Command::Status(StatusArgs {
            compact: false,
            json: false,
        })
    );

    let compact_cli = Cli::try_parse_from(["trustkit", "status", "--compact", "--json"])
        .expect("parse status compact");
    assert!(compact_cli.is_json_mode());
    assert_eq!(
        compact_cli.command,
        Command::Status(StatusArgs {
            compact: true,
            json: true,
        })
    );
}

#[test]
fn test_parse_context_compact_and_slice() {
    let ctx_cli = Cli::try_parse_from(["trustkit", "context", "--notes-limit", "5", "--json"])
        .expect("parse context compact");
    assert!(ctx_cli.is_json_mode());
    assert_eq!(
        ctx_cli.command,
        Command::Context(ContextArgs {
            action: None,
            notes_limit: 5,
            json: true,
        })
    );
}

#[test]
fn test_parse_hook_pre_tool() {
    let args = [
        "trustkit",
        "hook",
        "pre-tool",
        "--command",
        "git add .",
        "--json",
    ];
    let cli = Cli::try_parse_from(args).expect("parse hook pre-tool");
    assert!(cli.is_json_mode());
    match cli.command {
        Command::Hook(HookArgs {
            action: HookSubcommand::PreTool(pre_tool),
        }) => {
            assert_eq!(pre_tool.command, "git add .");
            assert!(pre_tool.json);
        }
        _ => panic!("Expected hook pre-tool command"),
    }
}

#[test]
fn test_parse_hook_session_lifecycle_subcommands() {
    let ss = Cli::try_parse_from([
        "trustkit",
        "hook",
        "session-start",
        "--notes-limit",
        "5",
        "--json",
    ])
    .expect("parse hook session-start");
    assert!(ss.is_json_mode());
    assert_eq!(
        ss.command,
        Command::Hook(HookArgs {
            action: HookSubcommand::SessionStart(SessionHookArgs {
                notes_limit: 5,
                json: true,
            })
        })
    );

    let ps = Cli::try_parse_from(["trustkit", "hook", "prompt-submit", "--json"])
        .expect("parse hook prompt-submit");
    assert!(ps.is_json_mode());
    assert_eq!(
        ps.command,
        Command::Hook(HookArgs {
            action: HookSubcommand::PromptSubmit(SessionHookArgs {
                notes_limit: 3,
                json: true,
            })
        })
    );

    let stop = Cli::try_parse_from(["trustkit", "hook", "stop", "--stop-hook-active", "--json"])
        .expect("parse hook stop");
    assert!(stop.is_json_mode());
    assert_eq!(
        stop.command,
        Command::Hook(HookArgs {
            action: HookSubcommand::Stop(StopHookArgs {
                stop_hook_active: true,
                json: true,
            })
        })
    );
}

#[test]
fn test_parse_init_with_milestone() {
    let args = [
        "trustkit",
        "init",
        "--milestone",
        "docs/milestones/M01-fundacao.md",
        "--json",
    ];
    let cli = Cli::try_parse_from(args).expect("parse should succeed");
    assert!(cli.is_json_mode());
    assert_eq!(
        cli.command,
        Command::Init(InitArgs {
            issue: None,
            from_prd: None,
            milestone: Some("docs/milestones/M01-fundacao.md".to_string()),
            json: true,
        })
    );
}

#[test]
fn test_parse_milestones_plan_list_inspect() {
    let plan_args = [
        "trustkit",
        "milestones",
        "plan",
        "--prd",
        "docs/PRD.md",
        "--adr",
        "docs/ADR.md",
        "--json",
    ];
    let cli_plan = Cli::try_parse_from(plan_args).expect("parse milestones plan");
    assert!(cli_plan.is_json_mode());
    match cli_plan.command {
        Command::Milestones(MilestonesArgs {
            action: MilestonesSubcommand::Plan(args),
        }) => {
            assert_eq!(args.prd, "docs/PRD.md");
            assert_eq!(args.adr, "docs/ADR.md");
            assert!(args.json);
        }
        _ => panic!("Expected milestones plan"),
    }

    let list_args = ["trustkit", "milestones", "list", "--json"];
    let cli_list = Cli::try_parse_from(list_args).expect("parse milestones list");
    assert!(cli_list.is_json_mode());

    let inspect_args = ["trustkit", "milestones", "inspect", "M01", "--json"];
    let cli_inspect = Cli::try_parse_from(inspect_args).expect("parse milestones inspect");
    assert!(cli_inspect.is_json_mode());
    match cli_inspect.command {
        Command::Milestones(MilestonesArgs {
            action: MilestonesSubcommand::Inspect(args),
        }) => {
            assert_eq!(args.milestone_id, "M01");
            assert!(args.json);
        }
        _ => panic!("Expected milestones inspect"),
    }
}

#[test]
fn test_parse_milestone_singular_alias() {
    let plan_args = [
        "trustkit",
        "milestone",
        "plan",
        "--prd",
        "docs/PRD.md",
        "--adr",
        "docs/ADR.md",
        "--json",
    ];
    let cli_plan = Cli::try_parse_from(plan_args).expect("parse milestone singular alias plan");
    assert!(cli_plan.is_json_mode());
    match cli_plan.command {
        Command::Milestones(MilestonesArgs {
            action: MilestonesSubcommand::Plan(args),
        }) => {
            assert_eq!(args.prd, "docs/PRD.md");
            assert_eq!(args.adr, "docs/ADR.md");
            assert!(args.json);
        }
        _ => panic!("Expected milestone plan via singular alias"),
    }

    let list_args = ["trustkit", "milestone", "list", "--json"];
    let cli_list = Cli::try_parse_from(list_args).expect("parse milestone singular alias list");
    assert!(cli_list.is_json_mode());
    match cli_list.command {
        Command::Milestones(MilestonesArgs {
            action: MilestonesSubcommand::List(args),
        }) => assert!(args.json),
        _ => panic!("Expected milestone list via singular alias"),
    }

    let inspect_args = ["trustkit", "milestone", "inspect", "M01", "--json"];
    let cli_inspect =
        Cli::try_parse_from(inspect_args).expect("parse milestone singular alias inspect");
    assert!(cli_inspect.is_json_mode());
    match cli_inspect.command {
        Command::Milestones(MilestonesArgs {
            action: MilestonesSubcommand::Inspect(args),
        }) => {
            assert_eq!(args.milestone_id, "M01");
            assert!(args.json);
        }
        _ => panic!("Expected milestone inspect via singular alias"),
    }
}

#[test]
fn test_parse_reviewer_agents_flag_on_task_review_gauntlet_and_auto() {
    let review_cli = Cli::try_parse_from([
        "trustkit",
        "task",
        "review",
        "TASK-001",
        "--reviewer-agents",
        "gemini,codex",
        "--json",
    ])
    .expect("parse task review with --reviewer-agents");
    match review_cli.command {
        Command::Task(TaskArgs {
            action: TaskSubcommand::Review(args),
        }) => {
            assert_eq!(args.reviewer_agents, vec!["gemini", "codex"]);
        }
        _ => panic!("Expected task review"),
    }

    let gauntlet_cli = Cli::try_parse_from([
        "trustkit",
        "gauntlet",
        "run",
        "--reviewer-agents",
        "gemini,codex",
        "--json",
    ])
    .expect("parse gauntlet run with --reviewer-agents");
    match gauntlet_cli.command {
        Command::Gauntlet(GauntletArgs {
            action: GauntletSubcommand::Run(args),
        }) => {
            assert_eq!(args.reviewer_agents, vec!["gemini", "codex"]);
        }
        _ => panic!("Expected gauntlet run"),
    }

    let auto_cli = Cli::try_parse_from([
        "trustkit",
        "auto",
        "--reviewer-agents",
        "gemini,codex",
        "--json",
    ])
    .expect("parse auto with --reviewer-agents");
    match auto_cli.command {
        Command::Auto(args) => {
            assert_eq!(args.reviewer_agents, vec!["gemini", "codex"]);
        }
        _ => panic!("Expected auto"),
    }
}

#[test]
fn test_task_003_red_phase_contract() {
    // Criterios: "Implementacao de CliTaskSimplifyCommand (RF-M3-03)"
    let args = [
        "trustkit",
        "task",
        "simplify",
        "TASK-003",
        "--path",
        "crates/trustkit-cli/src/cli_contract.rs",
        "--json",
    ];
    let cli = Cli::try_parse_from(args).expect("parse task simplify should succeed");
    assert!(cli.is_json_mode());
    match cli.command {
        Command::Task(TaskArgs {
            action: TaskSubcommand::Simplify(simplify_args),
        }) => {
            assert_eq!(simplify_args.task_id, "TASK-003");
            assert_eq!(
                simplify_args.path.as_deref(),
                Some("crates/trustkit-cli/src/cli_contract.rs")
            );
            assert!(simplify_args.json);
        }
        _ => panic!("Expected task simplify command"),
    }

    let minimal_cli =
        Cli::try_parse_from(["tk", "task", "simplify", "TASK-003"]).expect("parse minimal");
    assert!(!minimal_cli.is_json_mode());
    match minimal_cli.command {
        Command::Task(TaskArgs {
            action: TaskSubcommand::Simplify(simplify_args),
        }) => {
            assert_eq!(simplify_args.task_id, "TASK-003");
            assert!(simplify_args.path.is_none());
            assert!(!simplify_args.json);
        }
        _ => panic!("Expected task simplify command"),
    }
}

#[test]
fn test_parse_governance_consensus_from_trustkit_toml() {
    let toml_content = r#"
[governance.consensus]
reviewer_agents = ["gemini", "codex"]
enforce_heterogeneous_vendors = true
"#;
    let parsed = ConsensusTomlConfig::from_toml_str(toml_content);
    assert_eq!(parsed.reviewer_agents, vec!["gemini", "codex"]);
    assert!(parsed.enforce_heterogeneous_vendors);
}

#[test]
fn test_task_003_simplify_audit_detects_unslop_and_passes_clean_module() {
    let dir = tempfile::tempdir().expect("create tempdir");

    let unslop_file = dir.path().join("unslop.rs");
    std::fs::write(
        &unslop_file,
        r#"
pub fn alpha(x: i32) -> i32 {
    let doubled = x.saturating_mul(2);
    doubled.saturating_add(10)
}

pub fn beta(x: i32) -> i32 {
    let doubled = x.saturating_mul(2);
    doubled.saturating_add(10)
}

pub fn unfinished() -> i32 {
    todo!()
}
"#,
    )
    .expect("write unslop.rs");

    let fail_report = crate::commands::task_simplify_cmd::audit_paths("TASK-003", &[unslop_file])
        .expect("audit unslop");
    assert_eq!(fail_report.verdict, "FAIL");
    assert_eq!(fail_report.files_scanned, 1);
    assert!(fail_report.smells_count >= 2);
    let fail_json = serde_json::to_string(&fail_report).expect("serialize fail report");
    assert!(!fail_json.contains("null"));

    let clean_file = dir.path().join("clean.rs");
    std::fs::write(
        &clean_file,
        r#"
pub fn compute_total(a: i32, b: i32) -> i32 {
    helper_one(a).saturating_add(helper_two(b))
}

fn helper_one(v: i32) -> i32 {
    v.saturating_mul(3)
}

fn helper_two(v: i32) -> i32 {
    v.saturating_add(7)
}

fn helper_three(v: i32) -> i32 {
    v.saturating_sub(1)
}
"#,
    )
    .expect("write clean.rs");

    let pass_report = crate::commands::task_simplify_cmd::audit_paths("TASK-003", &[clean_file])
        .expect("audit clean");
    assert_eq!(pass_report.verdict, "PASS");
    assert_eq!(pass_report.smells_count, 0);
    assert_eq!(pass_report.shallow_modules_count, 0);
}

#[test]
fn test_parse_task_note_and_notes_subcommands() {
    let note_cli = Cli::try_parse_from([
        "tk",
        "task",
        "note",
        "--task",
        "TASK-001",
        "--kind",
        "attempt",
        "tried re-exporting from entities",
        "--json",
    ])
    .expect("parse task note");
    assert!(note_cli.is_json_mode());
    match note_cli.command {
        Command::Task(TaskArgs {
            action: TaskSubcommand::Note(args),
        }) => {
            assert_eq!(args.task, "TASK-001");
            assert_eq!(args.kind, TaskNoteKindArg::Attempt);
            assert_eq!(args.message, "tried re-exporting from entities");
            assert!(args.json);
        }
        _ => panic!("Expected task note command"),
    }

    let notes_cli = Cli::try_parse_from([
        "tk", "task", "notes", "--task", "TASK-001", "--limit", "5", "--all",
    ])
    .expect("parse task notes");
    assert!(!notes_cli.is_json_mode());
    match notes_cli.command {
        Command::Task(TaskArgs {
            action: TaskSubcommand::Notes(args),
        }) => {
            assert_eq!(args.task.as_deref(), Some("TASK-001"));
            assert_eq!(args.limit, 5);
            assert!(args.all);
            assert!(!args.json);
        }
        _ => panic!("Expected task notes command"),
    }
}
