# Issue #62: [FEAT-ORCH/CORE] Juri de consenso multi-modelo heterogeneo (CrossVendorConsensusPolicy) nos Gates 4 e 5

## Contexto e Motivacao

Na analise de fluxos autonomos de revisao e merge (`docs/research/20261128/7reels-pt-br.md`, Reels 2, 4 e 7), um dos pilares de confiabilidade para evitar regressoes silenciosas e a revisao cruzada por modelos de familias/provedores diferentes: o modelo que escreve o codigo nunca e o unico a valida-lo; outros dois modelos distintos revisam o PR e a aprovacao exige unanimidade entre os tres modelos.

Atualmente, o `BuilderAgentDispatcher` (`crates/trustkit-orch/src/builder_agent_dispatcher.rs`) ja reconhece multiplos executaveis de agentes (`agy`, `claude`, `gemini`, `codex`), mas opera com um unico `--agent-cmd`. De forma similar, a revisao semantica do Gate 4 (`review_task_code.rs`) e o swarm do Gate 5 (`run_gauntlet_layer1.rs`) nao possuem uma politica de juri heterogeneo que obrigue a revisao do diff por provedores de LLM distintos do agente construtor.

## Objetivo

Implementar no TRustKit o Juri de Consenso Multi-Modelo Heterogeneo (`CrossVendorConsensusPolicy`):

1. Permitir declarar em `trustkit.toml` (`[governance.consensus]`) ou via CLI (`--reviewer-agents gemini,codex`) uma lista de agentes revisores pertencentes a familias diferentes do `builder_agent`.
2. Garantir validacao deterministica de heterogeneidade (impedindo que o mesmo modelo atue simultaneamente como construtor e unico revisor quando o modo de consenso cruzado estiver ativo).
3. Despachar os agentes revisores em modo estritamente read-only sobre o diff da branch/worktree e a `spec.md` congelada, exigindo unanimidade (`unanimous_pass`) e registrando o parecer individual de cada modelo com digest BLAKE3 no SQLite WAL.

## Escopo Tecnico

1. `crates/trustkit-core`:
   - Definir `CrossVendorConsensusPolicy`, `ModelVendorFamily` (`Claude`, `Gemini`, `Codex`, `Antigravity`, `Custom`) e `ConsensusJuryVerdict`.
   - Integrar validacao de unanimidade multi-modelo ao caso de uso de revisao semantica (`review_task_code.rs`) e/ou Gate 5 (`run_gauntlet_layer1.rs`).
2. `crates/trustkit-orch`:
   - Implementar `MultiModelJuryDispatcher` utilizando `AsyncExecutionSupervisor` para executar concorrentemente os agentes revisores configurados com flags de permissao somente-leitura.
3. `crates/trustkit-cli`:
   - Expor configuracao em `trustkit.toml` e flags `--reviewer-agents` nos comandos `trustkit task review`, `trustkit gauntlet run` e `trustkit auto`.
4. Documentacao e Paridade:
   - Sincronizar `README.md`, `README.en.md`, `docs/manual/MANUAL_DO_USUARIO.md`, `docs/manuals/user-guide.md`, `docs/manual/manual.html` e `docs/manuals/user-guide.html`.

## Matriz de Rastreabilidade e Tarefas Atomicas

| Regra | Requisito | Task | Componente | Arquivo de Teste | Evidencia |
|---|---|---|---|---|---|
| RN-M4-01 | RF-M4-01 | TASK-001 | CrossVendorConsensusPolicy | crates/trustkit-core/src/semantic_review_entities_tests.rs | EV-001-consensus-policy.json |
| RN-M4-02 | RF-M4-02 | TASK-002 | MultiModelJuryDispatcher | crates/trustkit-orch/tests/builder_agent_dispatch_tests.rs | EV-002-jury-dispatcher.json |
| RN-M4-03 | RF-M4-03 | TASK-003 | CliConsensusFlagsAndConfig | crates/trustkit-cli/src/cli_contract_tests.rs | EV-003-cli-consensus.json |

## Cenarios Gherkin

- **Dado**: um ciclo com `CrossVendorConsensusPolicy` ativa definindo um agente construtor e dois agentes revisores de familias distintas
- **Quando**: a revisao de codigo ou o Gauntlet e executado sobre as alteracoes da tarefa/ciclo
- **Entao**: o motor despacha os revisores heterogeneos em paralelo, grava a evidencia individual com hash BLAKE3 para cada modelo e somente aprova o gate caso haja consenso unanime sem bloqueios de alta severidade

## Invariantes e Requisitos Constitucionais

- Zero Emojis em codigo, documentacao, mensagens de terminal ou commits.
- Zero AI Trailers em commits ou metadados de autoria.
- Test-Driven Development (TDD) estrito (RED comprovado antes de GREEN).
- Paridade documental sincronizada em todos os artefatos Markdown e HTML.

## Criterios de Aceitacao

- A politica rejeita configuracoes onde o revisor pertence a mesma familia do construtor quando `enforce_heterogeneous_vendors = true`.
- O veredito consolidado exige aprovacao unanime dos revisores configurados e persiste `ExecutionEvidence` para cada membro do juri.
- `cargo test --workspace`, `cargo fmt --check` e `cargo clippy --workspace --all-targets -- -D warnings` executam com sucesso.

## Diagrama de Fluxo (Mermaid)

```mermaid
flowchart LR
    Issue["Issue #62"] --> Spec["Especificacao"]
    Spec --> Tasks["Tarefas Atomicas"]
```
