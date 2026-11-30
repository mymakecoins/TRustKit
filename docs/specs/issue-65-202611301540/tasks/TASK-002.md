# TASK-002: Implementacao de StacktraceAstGraphMapper (RF-M7-02)

layer: AST
depends_on: []
target_test_file: crates/trustkit-ast/tests/ast_graph_extractor_tests.rs
expected_files:
  - crates/trustkit-ast/src/ast_graph_extractor.rs
  - crates/trustkit-ast/tests/ast_graph_extractor_tests.rs

## Contexto
Implementacao de StacktraceAstGraphMapper (RF-M7-02) atendendo RN-M7-02 e RF-M7-02 no componente StacktraceAstGraphMapper.

## Criterios de Aceitacao (Gherkin)
- **Dado** o contexto estruturado para TASK-002
- **Quando** a execucao de Implementacao de StacktraceAstGraphMapper (RF-M7-02) for acionada
- **Entao** o requisito RF-M7-02 deve ser comprovado por testes

## Rastreabilidade
- Regra de Negocio: RN-M7-02
- Requisito Funcional: RF-M7-02
- Evidencia: EV-002-stacktrace-mapper.json
