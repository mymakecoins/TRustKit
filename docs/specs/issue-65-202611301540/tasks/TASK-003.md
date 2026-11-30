# TASK-003: Implementacao de IncidentRedFixtureScaffolder (RF-M7-03)

layer: AST
depends_on: []
target_test_file: crates/trustkit-ast/tests/red_test_scaffolder_tests.rs
expected_files:
  - crates/trustkit-ast/src/red_test_scaffolder.rs
  - crates/trustkit-ast/tests/red_test_scaffolder_tests.rs

## Contexto
Implementacao de IncidentRedFixtureScaffolder (RF-M7-03) atendendo RN-M7-03 e RF-M7-03 no componente IncidentRedFixtureScaffolder.

## Criterios de Aceitacao (Gherkin)
- **Dado** o contexto estruturado para TASK-003
- **Quando** a execucao de Implementacao de IncidentRedFixtureScaffolder (RF-M7-03) for acionada
- **Entao** o requisito RF-M7-03 deve ser comprovado por testes

## Rastreabilidade
- Regra de Negocio: RN-M7-03
- Requisito Funcional: RF-M7-03
- Evidencia: EV-003-incident-red-fixture.json
