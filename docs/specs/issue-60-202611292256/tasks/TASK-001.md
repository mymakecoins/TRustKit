# TASK-001: Implementacao de WorktreeSandboxPolicy (RF-M2-01)

layer: CORE
depends_on: []
target_test_file: crates/trustkit-core/src/entities_tests.rs
expected_files:
  - crates/trustkit-core/src/entities_tests.rs

## Contexto
Implementacao de WorktreeSandboxPolicy (RF-M2-01) atendendo RN-M2-01 e RF-M2-01 no componente WorktreeSandboxPolicy.

## Criterios de Aceitacao (Gherkin)
- **Dado** o contexto estruturado para TASK-001
- **Quando** a execucao de Implementacao de WorktreeSandboxPolicy (RF-M2-01) for acionada
- **Entao** o requisito RF-M2-01 deve ser comprovado por testes

## Rastreabilidade
- Regra de Negocio: RN-M2-01
- Requisito Funcional: RF-M2-01
- Evidencia: EV-001-sandbox-policy.json
