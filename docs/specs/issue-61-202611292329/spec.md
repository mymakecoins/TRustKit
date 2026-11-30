# Issue #61: [FEAT-AST/CLI] Estagio deterministico 'trustkit task simplify' (anti-slop e deduplicacao via grafo estrutural no Gate 4)

## Contexto e Motivacao

Na analise de praticas para manter alta qualidade de codigo em ambientes com alto volume de entregas geradas por IA (`docs/research/20261128/7reels-pt-br.md`, Reel 5), observa-se a necessidade de um estagio dedicado de desinchamento e simplificacao (`simplify` / `unslop` / `no comments`) antes da conclusao de cada tarefa e abertura de PR. Sem esse filtro, modelos tendem a introduzir comentarios narrativos redundantes, wrappers pass-through rasos, abstracoes especulativas com uma unica implementacao e duplicacao de funcoes utilitarias ja presentes no repositorio.

O TRustKit ja possui analisadores AST fundamentais em `crates/trustkit-ast` (`fowler_smells_lexical.rs`, `module_depth_analyzer.rs` de Ousterhout, `seam_classifier.rs` de Feathers e `dual_axis_scope_creep.rs` em `trustkit-core`), mas eles ainda nao estao unificados em um comando/estagio deterministico de simplificacao e anti-bloat no Gate 4 (`REFACTOR`).

## Objetivo

Criar o motor deterministico de desinchamento e simplificacao (`AstUnslopAuditor` e subcomando `trustkit task simplify <TASK_ID>`, integrado ao Gate 4 e ao `trustkit auto`):

1. Deteccao mecanica via Tree-Sitter de "AI Slop": comentarios narrativos obvios que apenas parafraseiam nomes de simbolos ou etapas do prompt, codigo morto/nao referenciado introduzido no diff e inflacao excessiva de LOC frente ao escopo da task.
2. Unificacao com `ModuleDepthMetric` (barrando `ShallowModuleCandidate` pass-through) e `SeamClassification` (alertando `HypotheticalSeam` desnecessario).
3. Auditoria de deduplicacao contra o Grafo Estrutural (`trustkit-db` / `trustkit-ast`): detectar quando o diff da task cria uma funcao ou struct cuja assinatura/semantica duplica simbolos ja existentes em outros modulos do workspace, recomendando o reuso.

## Escopo Tecnico

1. `crates/trustkit-core`:
   - Definir entidades `UnslopAuditReport`, `SlopViolationKind` (`RedundantNarrativeComment`, `ShallowWrapper`, `SpeculativeSingleImplTrait`, `DuplicateGraphSymbol`, `DisproportionateLocInflation`) e o caso de uso `simplify_task_code.rs`.
2. `crates/trustkit-ast`:
   - Implementar `ast_unslop_auditor.rs` combinando analise lexica/AST de comentarios redundantes, metricas de profundidade de Ousterhout, costuras de Feathers e busca de simbolos similares no grafo estrutural.
3. `crates/trustkit-cli`:
   - Adicionar subcomando `trustkit task simplify <TASK_ID> [--json]` (e alias via `tk task simplify`) e integra-lo opcionalmente ao passo `REFACTOR` do `trustkit auto`.
4. Documentacao e Paridade:
   - Sincronizar `README.md`, `README.en.md`, `docs/manual/MANUAL_DO_USUARIO.md`, `docs/manuals/user-guide.md`, `docs/manual/manual.html` e `docs/manuals/user-guide.html`.

## Matriz de Rastreabilidade e Tarefas Atomicas

| Regra | Requisito | Task | Componente | Arquivo de Teste | Evidencia |
|---|---|---|---|---|---|
| RN-M3-01 | RF-M3-01 | TASK-001 | UnslopDomainEntitiesAndUseCase | crates/trustkit-core/src/module_depth_entities.rs | EV-001-unslop-core.json |
| RN-M3-02 | RF-M3-02 | TASK-002 | AstUnslopAndDeduplicationAuditor | crates/trustkit-ast/tests/fowler_smells_lexical_tests.rs | EV-002-unslop-ast.json |
| RN-M3-03 | RF-M3-03 | TASK-003 | CliTaskSimplifyCommand | crates/trustkit-cli/src/cli_contract_tests.rs | EV-003-cli-simplify.json |

## Cenarios Gherkin

- **Dado**: uma tarefa atomica no Gate 4 que passou na fase GREEN mas introduziu wrappers rasos, comentarios narrativos redundantes ou funcao duplicada no grafo
- **Quando**: o comando `trustkit task simplify <TASK_ID> --json` e executado na fase REFACTOR
- **Entao**: o motor identifica deterministicamente os pontos de bloat e duplicacao estrutural, registra a evidencia no SQLite WAL e orienta a refatoracao enxuta antes da homologacao da task

## Invariantes e Requisitos Constitucionais

- Zero Emojis em codigo, documentacao, mensagens de terminal ou commits.
- Zero AI Trailers em commits ou metadados de autoria.
- Test-Driven Development (TDD) estrito (RED comprovado antes de GREEN).
- Paridade documental sincronizada em todos os artefatos Markdown e HTML.

## Criterios de Aceitacao

- `AstUnslopAuditor` detecta comentarios narrativos redundantes, wrappers pass-through e simbolos duplicados no grafo AST.
- `tk task simplify <TASK_ID> --json` emite relatorio null-free com `next_steps` deterministico.
- `cargo test --workspace`, `cargo fmt --check` e `cargo clippy --workspace --all-targets -- -D warnings` executam com sucesso.

## Diagrama de Fluxo (Mermaid)

```mermaid
flowchart LR
    Issue["Issue #61"] --> Spec["Especificacao"]
    Spec --> Tasks["Tarefas Atomicas"]
```
