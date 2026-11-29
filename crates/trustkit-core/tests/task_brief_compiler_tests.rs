// Integration tests for TASK-001: TaskContextBrief and 3-Section TaskBriefCompiler.
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use trustkit_core::entities::{
    AtomicTask, DEFAULT_TASK_BRIEF_TOKEN_BUDGET, DomainGlossary, GherkinScenario, GlossaryEntry,
    TASK_BRIEF_FILENAME, TaskAstFileSlice, TaskBriefCompiler, TaskBriefInput, TaskLivingMemoryNote,
};
use trustkit_core::special_cases::{TddLifecycleState, WorktreeAllocation};

#[test]
fn test_task_001_compiles_deterministic_three_section_brief() {
    let entry = GlossaryEntry::new(
        "TaskContextBrief",
        "Dossie autocontido em tres secoes injetado no despacho do agente construtor no Gate 4",
        vec!["PromptSolto".to_string(), "RawPrompt".to_string()],
    )
    .expect("valid glossary entry");
    let glossary = DomainGlossary::new(vec![entry]).expect("valid glossary");

    let ast_slice = TaskAstFileSlice::new(
        "crates/trustkit-core/src/task_brief_compiler.rs",
        "pub struct TaskContextBrief {\n    pub cycle_id: String,\n    pub task_id: String,\n}",
    )
    .with_callers(vec![
        "crates/trustkit-orch/src/builder_agent_dispatcher.rs".to_string(),
    ])
    .with_callees(vec![
        "crates/trustkit-core/src/spec_prompt_builder.rs".to_string(),
    ]);

    let wiki_note = TaskLivingMemoryNote::new(
        "gate4-context-slicing",
        "Fatiamento Deterministico no Gate 4",
        "Elimina buscas exploratorias injetando contrato, AST e evidencia RED.",
    );

    let scenario = GherkinScenario {
        name: "Compilacao deterministica do dossie em 3 secoes no dominio".to_string(),
        given: vec![
            "os contratos puros de dominio em trustkit-core contendo metadados da task".to_string(),
        ],
        when: vec![
            "TaskBriefCompiler::compile processar os insumos para gerar o TaskContextBrief"
                .to_string(),
        ],
        then: vec![
            "estrutura deterministicamente o prompt nas 3 secoes canonicas respeitando o orcamento"
                .to_string(),
        ],
    };

    let input = TaskBriefInput::new(
        "issue-59-202611282117",
        "TASK-001",
        "Entidade TaskContextBrief e Compilador de Dossie em 3 Secoes no Core",
        "crates/trustkit-core/tests/task_brief_compiler_tests.rs",
        vec![
            "crates/trustkit-core/src/task_brief_compiler.rs".to_string(),
            "crates/trustkit-core/tests/task_brief_compiler_tests.rs".to_string(),
        ],
    )
    .with_architectural_layer("CORE")
    .with_traceability("RN-001", "RF-001")
    .with_glossary(glossary)
    .with_ast_slices(vec![ast_slice])
    .with_living_memory_notes(vec![wiki_note])
    .with_gherkin_scenarios(vec![scenario])
    .with_red_failure_evidence(
        "thread 'test_task_001_red_phase_contract' panicked at 'TASK RED ASSERTION: TASK-001 not implemented yet'",
    );

    let brief = TaskBriefCompiler::compile(&input).expect("compile should succeed");

    assert_eq!(TASK_BRIEF_FILENAME, "TASK_BRIEF.md");
    assert_eq!(brief.cycle_id, "issue-59-202611282117");
    assert_eq!(brief.task_id, "TASK-001");
    assert_eq!(brief.token_budget, DEFAULT_TASK_BRIEF_TOKEN_BUDGET);
    assert!(!brief.truncated);
    assert!(brief.estimated_tokens > 0);
    assert!(brief.estimated_tokens <= brief.token_budget);

    // Section 1 assertions: Contract + Ubiquitous Glossary
    assert!(
        brief
            .section_1_contract_and_glossary
            .contains("## Secao 1: Contrato e Glossario")
    );
    assert!(brief.section_1_contract_and_glossary.contains(
        "TASK-001 (Entidade TaskContextBrief e Compilador de Dossie em 3 Secoes no Core)"
    ));
    assert!(
        brief
            .section_1_contract_and_glossary
            .contains("RN-001 / RF-001")
    );
    assert!(
        brief
            .section_1_contract_and_glossary
            .contains("=== Vocabulario Ubiquo Obrigatorio (Glossario) ===")
    );
    assert!(
        brief
            .section_1_contract_and_glossary
            .contains("Termo Canonico: \"TaskContextBrief\"")
    );
    assert!(
        brief
            .section_1_contract_and_glossary
            .contains("PromptSolto, RawPrompt")
    );

    // Section 2 assertions: AST Slices + Living Memory
    assert!(
        brief
            .section_2_ast_and_living_memory
            .contains("## Secao 2: Contexto AST e Memoria Viva")
    );
    assert!(
        brief
            .section_2_ast_and_living_memory
            .contains("### Arquivo AST: crates/trustkit-core/src/task_brief_compiler.rs")
    );
    assert!(
        brief
            .section_2_ast_and_living_memory
            .contains("Callers: crates/trustkit-orch/src/builder_agent_dispatcher.rs")
    );
    assert!(
        brief
            .section_2_ast_and_living_memory
            .contains("Callees: crates/trustkit-core/src/spec_prompt_builder.rs")
    );
    assert!(
        brief
            .section_2_ast_and_living_memory
            .contains("[[gate4-context-slicing]]")
    );

    // Section 3 assertions: Gherkin + RED failure evidence + Layer 0 invariants
    assert!(
        brief
            .section_3_gherkin_red_and_invariants
            .contains("## Secao 3: Cenarios Gherkin, Evidencia RED e Invariantes")
    );
    assert!(
        brief
            .section_3_gherkin_red_and_invariants
            .contains("### Cenario: Compilacao deterministica do dossie em 3 secoes no dominio")
    );
    assert!(
        brief
            .section_3_gherkin_red_and_invariants
            .contains("TASK RED ASSERTION: TASK-001 not implemented yet")
    );
    assert!(
        brief
            .section_3_gherkin_red_and_invariants
            .contains("### Invariantes Constitucionais da Camada 0")
    );

    // Ordering of the 3 sections in the compiled prompt/markdown
    let full = brief.as_prompt();
    let idx_s1 = full.find("## Secao 1: Contrato e Glossario").unwrap();
    let idx_s2 = full
        .find("## Secao 2: Contexto AST e Memoria Viva")
        .unwrap();
    let idx_s3 = full
        .find("## Secao 3: Cenarios Gherkin, Evidencia RED e Invariantes")
        .unwrap();
    assert!(idx_s1 < idx_s2);
    assert!(idx_s2 < idx_s3);
}

#[test]
fn test_task_001_enforces_token_budget_and_truncates_deterministically() {
    let large_code = (0..120)
        .map(|i| format!("pub fn helper_symbol_{i}(input: &str) -> usize {{ input.len() + {i} }}"))
        .collect::<Vec<_>>()
        .join("\n");

    let slice = TaskAstFileSlice::new("crates/trustkit-core/src/large_module.rs", large_code);

    let input = TaskBriefInput::new(
        "issue-59-202611282117",
        "TASK-001",
        "Compilador com Orcamento Estrito",
        "crates/trustkit-core/tests/task_brief_compiler_tests.rs",
        vec!["crates/trustkit-core/src/task_brief_compiler.rs".to_string()],
    )
    .with_ast_slices(vec![slice])
    .with_token_budget(250);

    let brief = TaskBriefCompiler::compile(&input).expect("compile within budget");
    assert!(brief.truncated);
    assert_eq!(brief.token_budget, 250);
    assert!(
        brief.estimated_tokens <= 250,
        "estimated_tokens ({}) must not exceed budget (250)",
        brief.estimated_tokens
    );
    assert!(
        brief
            .section_2_ast_and_living_memory
            .contains("[Context truncated to stay within budget]")
    );
}

#[test]
fn test_task_001_from_atomic_task_and_null_free_json_contract() {
    let atomic_task = AtomicTask {
        cycle_id: "issue-59-202611282117".to_string(),
        task_id: "TASK-001".to_string(),
        title: "Entidade TaskContextBrief".to_string(),
        architectural_layer: "CORE".to_string(),
        wave_index: 0,
        depends_on: vec![],
        expected_files: vec!["crates/trustkit-core/src/task_brief_compiler.rs".to_string()],
        target_test_file: "crates/trustkit-core/tests/task_brief_compiler_tests.rs".to_string(),
        tdd_lifecycle_state: TddLifecycleState::RedVerified {
            failing_evidence_id: 42,
        },
        red_evidence_id: 42,
        green_evidence_id: 0,
        worktree_allocation: WorktreeAllocation::NotProvisioned,
        commit_sha: String::new(),
    };

    let input =
        TaskBriefInput::from_atomic_task(&atomic_task, "docs/specs/issue-59-202611282117/spec.md");
    let brief = TaskBriefCompiler::compile(&input).expect("compile from atomic task");

    let json = brief.to_json();
    assert!(json.contains("\"cycle_id\":\"issue-59-202611282117\""));
    assert!(json.contains("\"task_id\":\"TASK-001\""));
    assert!(!json.contains(":null"));
}

#[test]
fn test_task_001_rejects_empty_identifiers_and_constitutional_violations() {
    let empty_input = TaskBriefInput::new("", "TASK-001", "Titulo", "tests/t.rs", vec![]);
    assert!(TaskBriefCompiler::compile(&empty_input).is_err());

    let emoji_input = TaskBriefInput::new(
        "issue-59-202611282117",
        "TASK-001",
        "Titulo com foguete \u{1F680}",
        "tests/t.rs",
        vec![],
    );
    assert!(TaskBriefCompiler::compile(&emoji_input).is_err());

    let trailer_input = TaskBriefInput::new(
        "issue-59-202611282117",
        "TASK-001",
        "Titulo limpo",
        "tests/t.rs",
        vec![],
    )
    .with_red_failure_evidence(concat!(
        "Co-Authored-By:",
        " SyntheticBot <bot@example.com>"
    ));
    assert!(TaskBriefCompiler::compile(&trailer_input).is_err());
}
