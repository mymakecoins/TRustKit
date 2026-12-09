// Acceptance tests for GitHub issue body atomization (TASK-004, RN-004, RF-004).
// Zero Emojis and Zero AI Trailers.

use trustkit_core::entities::AtomizationSource;
use trustkit_core::ports::TaskAtomizerPort;
use trustkit_gh::IssueBodyAtomizer;

#[test]
fn test_atomize_issue_with_traceability_table() {
    let issue_number = 42;
    let title = "Feature Spec Issue";
    let body = r#"
## Context
This is an automated issue for feature delivery.

### Criterios de Aceitacao (Gherkin)
- **Dado** o corpo textual de uma issue do GitHub
- **Quando** o IssueBodyAtomizer processar o payload
- **Entao** deve derivar as tarefas atomicas correspondentes mantendo rastreabilidade

### Matriz de Rastreabilidade
| Regra Negocio | Requisito Funcional | Tarefa | Componente | Teste | Evidencia |
| :--- | :--- | :--- | :--- | :--- | :--- |
| RN-001 | RF-001 | TASK-001 | AstParser | crates/trustkit-ast/tests/parser_tests.rs | EV-001.json |
| RN-002 | RF-002 | TASK-002 | GhSync | crates/trustkit-gh/tests/sync_tests.rs | EV-002.json |
"#;

    let drafts =
        IssueBodyAtomizer::atomize_issue(issue_number, title, body).expect("atomize success");
    assert_eq!(drafts.len(), 2);

    let t1 = &drafts[0];
    assert_eq!(t1.task_id, "TASK-001");
    assert_eq!(t1.architectural_layer, "AST");
    assert_eq!(
        t1.target_test_file,
        "crates/trustkit-ast/tests/parser_tests.rs"
    );
    assert!(t1.context_summary.contains("Issue #42"));

    let t2 = &drafts[1];
    assert_eq!(t2.task_id, "TASK-002");
    assert_eq!(t2.architectural_layer, "GH");
    assert_eq!(
        t2.target_test_file,
        "crates/trustkit-gh/tests/sync_tests.rs"
    );
    assert!(t2.context_summary.contains("Issue #42"));
}

#[test]
fn test_atomize_issue_with_checklist() {
    let issue_number = 99;
    let title = "Checklist Issue";
    let body = r#"
## Tarefas
- [ ] TASK-010: Implement Core Logic
- [x] TASK-020: Implement Database Storage
"#;

    let drafts =
        IssueBodyAtomizer::atomize_issue(issue_number, title, body).expect("atomize success");
    assert_eq!(drafts.len(), 2);
    assert_eq!(drafts[0].task_id, "TASK-010");
    assert_eq!(drafts[0].title, "Implement Core Logic");
    assert!(drafts[0].context_summary.contains("Issue #99"));
    assert_eq!(drafts[1].task_id, "TASK-020");
    assert_eq!(drafts[1].title, "Implement Database Storage");
}

#[test]
fn test_atomize_issue_fallback_single_task() {
    let issue_number = 101;
    let title = "Quick fix bug in CLI";
    let body = "Please fix the argument parser bug.";

    let drafts =
        IssueBodyAtomizer::atomize_issue(issue_number, title, body).expect("atomize success");
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].task_id, "TASK-001");
    assert_eq!(drafts[0].title, "Quick fix bug in CLI");
    assert!(drafts[0].context_summary.contains("Issue #101"));
    assert_eq!(drafts[0].business_rule_id, "RN-101");
    assert_eq!(drafts[0].functional_req_id, "RF-101");
}

#[test]
fn test_atomize_source_port_contract() {
    let atomizer = IssueBodyAtomizer::new();
    let source = AtomizationSource::GitHubIssueBody {
        issue_number: 777,
        title: "Integration Test Issue".to_string(),
        body_markdown: "- [ ] TASK-005: Verify port contract".to_string(),
    };

    let drafts = atomizer.atomize_source(&source).expect("atomize source");
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].task_id, "TASK-005");
    assert!(drafts[0].context_summary.contains("Issue #777"));
}

#[test]
fn test_atomize_issue_in_node_ts_repo_uses_ts_test_extension() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("package.json"),
        r#"{"name":"obrasmart-agent","scripts":{"test":"node --test tests/*.test.ts"}}"#,
    )
    .expect("write package.json");
    std::fs::write(dir.path().join("tsconfig.json"), "{}").expect("write tsconfig.json");

    let drafts = IssueBodyAtomizer::atomize_issue_in_dir(
        1,
        "Corrigir fluxo do agente",
        "Descricao simples sem tabela",
        dir.path(),
    )
    .expect("atomize in node/ts repo");

    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].target_test_file, "tests/issue_1.test.ts");
    assert_eq!(drafts[0].expected_files, vec!["tests/issue_1.test.ts"]);
}

#[test]
fn test_atomize_issue_table_accepts_non_rust_test_extensions() {
    let body = r#"
| Regra | Requisito | Task | Componente | Arquivo de Teste | Evidencia |
|---|---|---|---|---|---|
| RN-01 | RF-01 | TASK-001 | AuthWeb | tests/auth.test.ts | EV-001.json |
| RN-02 | RF-02 | TASK-002 | WorkerPy | tests/test_worker.py | EV-002.json |
"#;
    let drafts =
        IssueBodyAtomizer::atomize_issue(12, "Multi-stack table", body).expect("atomize table");
    assert_eq!(drafts.len(), 2);
    assert_eq!(drafts[0].target_test_file, "tests/auth.test.ts");
    assert_eq!(drafts[1].target_test_file, "tests/test_worker.py");
}

#[test]
fn test_atomize_issue_in_cargo_virtual_workspace_targets_mentioned_member() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[workspace]\nmembers = [\n    \"crates/alpha-core\",\n    \"crates/alpha-orch\",\n]\n",
    )
    .expect("write workspace Cargo.toml");
    std::fs::create_dir_all(dir.path().join("crates/alpha-core")).expect("mkdir alpha-core");
    std::fs::write(
        dir.path().join("crates/alpha-core/Cargo.toml"),
        "[package]\nname = \"alpha-core\"\nversion = \"0.1.0\"\n",
    )
    .expect("write alpha-core Cargo.toml");
    std::fs::create_dir_all(dir.path().join("crates/alpha-orch")).expect("mkdir alpha-orch");
    std::fs::write(
        dir.path().join("crates/alpha-orch/Cargo.toml"),
        "[package]\nname = \"alpha-orch\"\nversion = \"0.1.0\"\n",
    )
    .expect("write alpha-orch Cargo.toml");

    let drafts = IssueBodyAtomizer::atomize_issue_in_dir(
        80,
        "[TEST-ORCH] Cobertura de testes",
        "Em crates/alpha-orch/src/reporter.rs faltam testes.",
        dir.path(),
    )
    .expect("atomize in virtual workspace");

    assert_eq!(drafts.len(), 1);
    assert_eq!(
        drafts[0].target_test_file,
        "crates/alpha-orch/tests/issue_80_tests.rs"
    );
    assert!(
        drafts[0]
            .expected_files
            .contains(&"crates/alpha-orch/tests/issue_80_tests.rs".to_string())
    );
}

#[test]
fn test_atomize_issue_in_cargo_virtual_workspace_falls_back_to_first_member() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/alpha-core\", \"crates/alpha-orch\"]\n",
    )
    .expect("write workspace Cargo.toml");
    std::fs::create_dir_all(dir.path().join("crates/alpha-core")).expect("mkdir alpha-core");
    std::fs::write(
        dir.path().join("crates/alpha-core/Cargo.toml"),
        "[package]\nname = \"alpha-core\"\nversion = \"0.1.0\"\n",
    )
    .expect("write alpha-core Cargo.toml");
    std::fs::create_dir_all(dir.path().join("crates/alpha-orch")).expect("mkdir alpha-orch");
    std::fs::write(
        dir.path().join("crates/alpha-orch/Cargo.toml"),
        "[package]\nname = \"alpha-orch\"\nversion = \"0.1.0\"\n",
    )
    .expect("write alpha-orch Cargo.toml");

    let drafts = IssueBodyAtomizer::atomize_issue_in_dir(
        99,
        "Generic improvement",
        "No crate path mentioned in body.",
        dir.path(),
    )
    .expect("atomize fallback in virtual workspace");

    assert_eq!(drafts.len(), 1);
    assert_eq!(
        drafts[0].target_test_file,
        "crates/alpha-core/tests/issue_99_tests.rs"
    );
}

#[test]
fn test_atomize_issue_in_cargo_root_package_keeps_root_tests_dir() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[package]\nname = \"single-crate\"\nversion = \"0.1.0\"\n",
    )
    .expect("write root Cargo.toml");

    let drafts = IssueBodyAtomizer::atomize_issue_in_dir(
        5,
        "Single crate fix",
        "Fix root crate parser.",
        dir.path(),
    )
    .expect("atomize in root crate");

    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].target_test_file, "tests/issue_5_tests.rs");
}
