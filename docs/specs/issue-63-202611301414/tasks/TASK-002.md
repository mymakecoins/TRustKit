# TASK-002: Implementacao de GraphPlaybookLinkExtractor (RF-M5-02)

layer: AST
depends_on: []
target_test_file: crates/trustkit-ast/tests/knowledge_link_extractor_tests.rs
expected_files:
  - crates/trustkit-ast/src/knowledge_link_extractor.rs
  - crates/trustkit-ast/tests/knowledge_link_extractor_tests.rs

## Contexto
Implementacao de GraphPlaybookLinkExtractor (RF-M5-02) atendendo RN-M5-02 e RF-M5-02 no componente GraphPlaybookLinkExtractor.

## Criterios de Aceitacao (Gherkin)
- **Dado** o contexto estruturado para TASK-002
- **Quando** a execucao de Implementacao de GraphPlaybookLinkExtractor (RF-M5-02) for acionada
- **Entao** o requisito RF-M5-02 deve ser comprovado por testes

## Rastreabilidade
- Regra de Negocio: RN-M5-02
- Requisito Funcional: RF-M5-02
- Evidencia: EV-002-playbook-graph.json
