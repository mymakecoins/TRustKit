# TASK-003: Integracao no BuilderAgentDispatcher Materializacao Efemera e Paridade Documental

layer: ORCH
depends_on: ["TASK-001", "TASK-002"]
target_test_file: crates/trustkit-orch/tests/builder_agent_brief_dispatch_tests.rs
expected_files:
  - crates/trustkit-orch/src/builder_agent_brief_dispatch.rs
  - crates/trustkit-orch/tests/builder_agent_brief_dispatch_tests.rs

## Contexto
Integracao no BuilderAgentDispatcher Materializacao Efemera e Paridade Documental atendendo RN-003 e RF-003 no componente Node3.

## Criterios de Aceitacao (Gherkin)
- **Dado** uma worktree provisionada no Gate 4 com fase RED verificada em `trustkit-orch`
- **Quando** `BuilderAgentDispatcher::dispatch_builder_in_worktree` preparar a execucao do agente construtor
- **Entao** injeta o dossie completo em 3 secoes na variavel `TRUSTKIT_PROMPT` e no argumento CLI do agente, materializa `TASK_BRIEF.md` na worktree durante a execucao e garante que artefatos temporarios de brief nao sujem o commit final nem o merge da worktree.

## Rastreabilidade
- Regra de Negocio: RN-003
- Requisito Funcional: RF-003
- Evidencia: EV-003-dispatcher-brief-orch.json
