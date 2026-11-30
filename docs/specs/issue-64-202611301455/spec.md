# Issue #64: [FEAT-AST/CORE] Classificador deterministico de Blast Radius arquitetural via grafo AST para governanca escalonada

## Contexto e Motivacao

Na analise de fluxos autonomos de correcao e entrega (`docs/research/20261128/7reels-pt-br.md`, Reels 4 e 7), o agente avalia explicitamente o risco arquitetural antes de integrar uma alteracao: correcoes pontuais e localizadas de baixo risco seguem caminho rapido de integracao, ao passo que mudancas arquiteturais amplas ou de alto impacto exigem revisao aprofundada e aprovacao humana explicita.

O TRustKit ja possui toda a fundacao de Inteligencia de Grafo Estrutural em `crates/trustkit-ast` (`graph_health_auditor.rs`, deteccao de God Nodes, analise de acoplamento `wave_coupling_analyzer.rs` e classificacao de costuras `seam_classifier.rs`). Entretanto, os Gates 5 e 6 aplicam uma politica estatica uniforme a todos os ciclos, sem calcular o **Blast Radius (Raio de Impacto Arquitetural)** do diff para escalonar automaticamente o rigor das verificacoes.

## Objetivo

Implementar o `BlastRadiusClassifier` deterministico baseado no Grafo Estrutural AST para governanca escalonada nos Gates 4, 5 e 6:

1. Calcular deterministicamente o `BlastRadiusTier` do ciclo a partir dos arquivos e simbolos modificados no diff contra o grafo estrutural:
   - `LocalizedPatch`: modifica apenas implementacao interna de modulo folha (baixo fan-in), sem alterar assinaturas publicas, traits/portas ou schemas de banco.
   - `CrossModuleFeature`: modifica ou adiciona simbolos em multiplos modulos sem mutar God Nodes nem quebrar contratos publicos existentes.
   - `ArchitecturalMutation`: modifica portas/traits da camada `Schema & Contrato`, altera God Nodes (alto fan-in), modifica politicas de seguranca/invariantes ou afeta mais de N crates.
2. Escalonar automaticamente as exigencias de governanca conforme o `BlastRadiusTier`:
   - Ciclos classificados como `ArchitecturalMutation` acionam automaticamente `--effort high` no code review (Gate 4), tornam obrigatorio o `security-review` no Gate 5 (mesmo quando configurado como `prompt`) e exigem confirmacao humana explicita antes do merge no Gate 6.
3. Exibir o score de Blast Radius, nos afetados e fan-in total no `trustkit status`, `trustkit gauntlet run` e no `gauntlet-report.md`.

## Escopo Tecnico

1. `crates/trustkit-core`:
   - Definir entidades `BlastRadiusTier`, `BlastRadiusAssessment` (nos tocados, fan-in acumulado, traits publicas alteradas, God Nodes afetados) e integrar a politica de escalonamento em `security_review_policy.rs` e `certify_cycle_and_report.rs`.
2. `crates/trustkit-ast`:
   - Implementar `blast_radius_classifier.rs` cruzando o diff Git com os nos e arestas do grafo estrutural (`ast_graph_extractor.rs` e `graph_health_auditor.rs`).
3. `crates/trustkit-cli`:
   - Apresentar a classificacao de Blast Radius nas saidas ASCII e JSON (`--json` null-free) dos Gates 5 e 6.
4. Documentacao e Paridade:
   - Sincronizar `README.md`, `README.en.md`, `docs/manual/MANUAL_DO_USUARIO.md`, `docs/manuals/user-guide.md`, `docs/manual/manual.html` e `docs/manuals/user-guide.html`.

## Matriz de Rastreabilidade e Tarefas Atomicas

| Regra | Requisito | Task | Componente | Arquivo de Teste | Evidencia |
|---|---|---|---|---|---|
| RN-M6-01 | RF-M6-01 | TASK-001 | BlastRadiusDomainAndPolicy | crates/trustkit-core/src/graph_entities_tests.rs | EV-001-blast-radius-core.json |
| RN-M6-02 | RF-M6-02 | TASK-002 | AstBlastRadiusClassifier | crates/trustkit-ast/tests/graph_health_auditor_tests.rs | EV-002-blast-radius-ast.json |
| RN-M6-03 | RF-M6-03 | TASK-003 | TieredGateEscalation | crates/trustkit-cli/src/cli_contract_tests.rs | EV-003-tiered-escalation.json |

## Cenarios Gherkin

- **Dado**: um ciclo ativo cujo diff modifica uma trait publica de porta ou um God Node de alto fan-in no grafo estrutural
- **Quando**: o classificador de Blast Radius e executado na transicao para o Gate 5
- **Entao**: o ciclo e classificado como `ArchitecturalMutation`, escalonando automaticamente a obrigatoriedade do `security-review` e registrando a analise de impacto em `gauntlet-report.md`

## Invariantes e Requisitos Constitucionais

- Zero Emojis em codigo, documentacao, mensagens de terminal ou commits.
- Zero AI Trailers em commits ou metadados de autoria.
- Test-Driven Development (TDD) estrito (RED comprovado antes de GREEN).
- Preservacao absoluta dos Invariantes 5 e 6 (PRs somente sob demanda humana e proibicao de push direto em branches protegidas).
- Paridade documental sincronizada em todos os artefatos Markdown e HTML.

## Criterios de Aceitacao

- `BlastRadiusClassifier` distingue deterministicamente `LocalizedPatch`, `CrossModuleFeature` e `ArchitecturalMutation` com base na topologia AST.
- Mudancas `ArchitecturalMutation` promovem `security-review` para obrigatorio e registram a justificativa topologica no relatorio de certificacao.
- `cargo test --workspace`, `cargo fmt --check` e `cargo clippy --workspace --all-targets -- -D warnings` executam com sucesso.

## Diagrama de Fluxo (Mermaid)

```mermaid
flowchart LR
    Issue["Issue #64"] --> Spec["Especificacao"]
    Spec --> Tasks["Tarefas Atomicas"]
```
