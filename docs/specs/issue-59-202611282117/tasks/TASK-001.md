# TASK-001: Entidade TaskContextBrief e Compilador de Dossie em 3 Secoes no Core

layer: CORE
depends_on: []
target_test_file: crates/trustkit-core/tests/task_brief_compiler_tests.rs
expected_files:
  - crates/trustkit-core/src/task_brief_compiler.rs
  - crates/trustkit-core/tests/task_brief_compiler_tests.rs

## Contexto
Entidade TaskContextBrief e Compilador de Dossie em 3 Secoes no Core atendendo RN-001 e RF-001 no componente Node1.

## Criterios de Aceitacao (Gherkin)
- **Dado** os contratos puros de dominio em `trustkit-core` contendo os metadados de uma tarefa atomica, glossario ubiquo, fatias AST e evidencia de falha RED
- **Quando** `TaskBriefCompiler::compile` processar os insumos para gerar o `TaskContextBrief`
- **Entao** estrutura deterministicamente o prompt nas 3 secoes canonicas (Secao 1: Contrato e Glossario; Secao 2: Contexto AST e Memoria Viva; Secao 3: Cenarios Gherkin, Evidencia RED e Invariantes) respeitando o orcamento de tokens.

## Rastreabilidade
- Regra de Negocio: RN-001
- Requisito Funcional: RF-001
- Evidencia: EV-001-task-brief-core.json
