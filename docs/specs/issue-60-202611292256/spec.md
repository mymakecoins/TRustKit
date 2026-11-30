# Issue #60: [FEAT-ORCH/CORE] StatefulWorktreeSandbox: isolamento de portas, ambiente e banco de dados efemero por worktree

## Contexto e Motivacao

Na analise de fluxos paralelos de engenharia com agentes (`docs/research/20261128/7reels-pt-br.md`, Reel 3), destaca-se uma limitacao estrutural do uso puro de Git Worktrees: embora as worktrees isolem o sistema de arquivos do codigo-fonte, multiplos agentes executando em paralelo na mesma maquina frequentemente compartilham recursos com estado (bancos de dados locais como PostgreSQL/Supabase/SQLite, portas de servidores HTTP/RPC de desenvolvimento e variaveis de ambiente `.env`). Quando duas worktrees alteram schemas ou rodam suites de integracao simultaneamente, ocorrem colisoes de porta e sobrescrita mutua de estado.

Atualmente, o `WorktreeIsolationProvider` (`crates/trustkit-orch/src/worktree_provider.rs`) cria a arvore Git em `.trustkit/worktrees/<TASK_ID>` e gerencia symlinks de cache (`target` e `node_modules`), mas nao isola portas de aplicacao, bancos de dados locais efemeros ou variaveis de ambiente por worktree.

## Objetivo

Expandir o isolamento de worktrees do TRustKit para um modelo `StatefulWorktreeSandbox`:

1. Alocacao deterministica e sem colisao de portas efemeras por worktree (`TRUSTKIT_WT_APP_PORT`, `TRUSTKIT_WT_DB_PORT`, `TRUSTKIT_WT_INDEX`), injetadas no ambiente do `AsyncExecutionSupervisor` e em um arquivo `.env.trustkit` local da worktree.
2. Isolamento de banco de dados efemero por worktree (clonagem Copy-on-Write/reflink de bancos SQLite de teste, provisionamento de schema/database isolado `tk_wt_<task_id>` ou namespace isolado de containers `--project-name tk_<task_id>`).
3. Teardown deterministico dos recursos efemeros e limpeza de `.env.trustkit` durante `merge_and_prune_worktree`.
4. Suporte opcional a runtime de sandbox em container (`--runtime container`) no `SupervisorRuntimeSelector`.

## Escopo Tecnico

1. `crates/trustkit-core`:
   - Definir `WorktreeSandboxPolicy`, `EphemeralResourceAllocation` e estender `WorktreeAllocation::Provisioned` com metadados de sandbox (portas e DSN/paths isolados).
2. `crates/trustkit-orch`:
   - Integrar alocador de portas por task (`wave_board_port_allocator.rs`) ao `WorktreeIsolationProvider` (`crates/trustkit-orch/src/worktree_provider.rs`).
   - Implementar hooks de setup e teardown de estado efemero (SQLite CoW clone / env injection) sem sujar o `git status --porcelain` no momento do merge.
   - Propagar as variaveis de ambiente isoladas da worktree no `BuilderAgentDispatcher` e no executor de testes TDD.
3. `crates/trustkit-cli`:
   - Permitir configuracao declarativa em `trustkit.toml` sob `[harness.worktree.sandbox]`.
4. Documentacao e Paridade:
   - Sincronizar `README.md`, `README.en.md`, `docs/manual/MANUAL_DO_USUARIO.md`, `docs/manuals/user-guide.md`, `docs/manual/manual.html` e `docs/manuals/user-guide.html`.

## Matriz de Rastreabilidade e Tarefas Atomicas

| Regra | Requisito | Task | Componente | Arquivo de Teste | Evidencia |
|---|---|---|---|---|---|
| RN-M2-01 | RF-M2-01 | TASK-001 | WorktreeSandboxPolicy | crates/trustkit-core/src/entities_tests.rs | EV-001-sandbox-policy.json |
| RN-M2-02 | RF-M2-02 | TASK-002 | StatefulWorktreeProvider | crates/trustkit-orch/tests/worktree_provision_notification_tests.rs | EV-002-stateful-worktree.json |
| RN-M2-03 | RF-M2-03 | TASK-003 | SandboxTeardownAndMergeGuard | crates/trustkit-orch/tests/worktree_merge_dirty_guard_tests.rs | EV-003-sandbox-teardown.json |

## Cenarios Gherkin

- **Dado**: uma onda no Gate 4 com multiplas tarefas paralelas que exigem portas locais e estado de banco de dados isolado
- **Quando**: o `WorktreeIsolationProvider` provisiona as worktrees da onda e executa os testes TDD
- **Entao**: cada worktree recebe portas exclusivas e estado de banco efemero isolado sem colisao concorrente, e o teardown limpa os recursos antes do merge deterministico

## Invariantes e Requisitos Constitucionais

- Zero Emojis em codigo, documentacao, mensagens de terminal ou commits.
- Zero AI Trailers em commits ou metadados de autoria.
- Test-Driven Development (TDD) estrito (RED comprovado antes de GREEN).
- Paridade documental sincronizada em todos os artefatos Markdown e HTML.

## Criterios de Aceitacao

- Duas ou mais worktrees da mesma onda recebem portas e paths de estado estritamente distintos em suas variaveis de ambiente.
- Arquivos efemeros de sandbox nao impedem `check_worktree_status` nem causam falha de arvore suja em `merge_and_prune_worktree`.
- `cargo test --workspace`, `cargo fmt --check` e `cargo clippy --workspace --all-targets -- -D warnings` executam com sucesso.

## Diagrama de Fluxo (Mermaid)

```mermaid
flowchart LR
    Issue["Issue #60"] --> Spec["Especificacao"]
    Spec --> Tasks["Tarefas Atomicas"]
```
