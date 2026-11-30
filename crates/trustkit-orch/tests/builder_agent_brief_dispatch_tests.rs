// Integration tests for TASK-003: BuilderAgentDispatcher 3-Section Task Context Brief & Ephemeral Materialization (RN-003 / RF-003).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle III: Test-First, Anti-Cheat & Deterministic Equivalence.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::fs;
use tempfile::tempdir;
use trustkit_core::ports::BuilderAgentDispatcherPort;
use trustkit_orch::builder_agent_dispatcher::BuilderAgentDispatcher;

#[test]
fn test_task_003_dispatcher_injects_3_section_brief_and_cleans_up_ephemeral_task_brief_md() {
    let dir = tempdir().expect("tempdir");
    let wt_path = dir.path().to_str().expect("path");

    let src_dir = dir.path().join("crates/trustkit-orch/src");
    fs::create_dir_all(&src_dir).expect("mkdir src");
    fs::write(
        src_dir.join("sample_mod.rs"),
        "pub struct SampleService {\n    pub active: bool,\n}\n",
    )
    .expect("write sample_mod.rs");

    let task_dir = dir.path().join("docs/specs/issue-59/tasks");
    fs::create_dir_all(&task_dir).expect("mkdir task_dir");
    fs::write(
        task_dir.join("TASK-003.md"),
        "# TASK-003: Integracao no BuilderAgentDispatcher\nlayer: ORCH\n## Criterios de Aceitacao (Gherkin)\n- **Dado** uma worktree provisionada\n- **Quando** o dispatcher executar\n- **Entao** injeta o dossie em 3 secoes\n## Rastreabilidade\n- Regra de Negocio: RN-003\n- Requisito Funcional: RF-003\n",
    )
    .expect("write TASK-003.md");

    let captured_brief = dir.path().join("captured_brief_during_run.txt");
    let captured_prompt = dir.path().join("captured_prompt_env.txt");
    let cmd = format!(
        "sh -c 'test -f TASK_BRIEF.md && cp TASK_BRIEF.md {} && printf \"%s\" \"$TRUSTKIT_PROMPT\" > {}'",
        captured_brief.display(),
        captured_prompt.display()
    );

    let dispatcher = BuilderAgentDispatcher::new()
        .with_spec_file("docs/specs/issue-59/spec.md")
        .with_red_failure_evidence("assertion failed: expected 3 sections")
        .with_task_context_budget(2_000)
        .with_agent_command(cmd);

    let outcome = dispatcher
        .dispatch_builder_in_worktree(
            "issue-59",
            "TASK-003",
            wt_path,
            "crates/trustkit-orch/tests/builder_agent_brief_dispatch_tests.rs",
            &["crates/trustkit-orch/src/sample_mod.rs".to_string()],
        )
        .expect("dispatch must succeed");

    assert_eq!(outcome.exit_code, 0);
    assert!(
        !dir.path().join("TASK_BRIEF.md").exists(),
        "Ephemeral TASK_BRIEF.md must be removed after builder agent execution to keep worktree clean"
    );

    let brief_content =
        fs::read_to_string(&captured_brief).expect("TASK_BRIEF.md must exist during run");
    assert!(brief_content.contains("## Secao 1: Contrato e Glossario"));
    assert!(brief_content.contains("## Secao 2: Contexto AST e Memoria Viva"));
    assert!(brief_content.contains("## Secao 3: Cenarios Gherkin, Evidencia RED e Invariantes"));
    assert!(brief_content.contains("pub struct SampleService"));
    assert!(brief_content.contains("assertion failed: expected 3 sections"));
    assert!(brief_content.contains("RN-003 / RF-003"));

    let prompt_env =
        fs::read_to_string(&captured_prompt).expect("TRUSTKIT_PROMPT must be captured");
    assert_eq!(prompt_env, brief_content);
}
