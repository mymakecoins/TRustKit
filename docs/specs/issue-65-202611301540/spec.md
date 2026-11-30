# Issue #65: [FEAT-AST/ORCH] Ingestao sanitizada de payloads de incidentes como fixtures deterministicas para a fase RED (--from-incident)

## Contexto e Motivacao

Na analise de fluxos autonomos de correcao de bugs 24/7 (`docs/research/20261128/7reels-pt-br.md`, Reels 2, 4 e 7), um requisito fundamental para evitar falsas correcoes e proibir que o agente tente corrigir um bug usando dados ficticios ou mocks inventados. O processo exige:
1. Capturar o payload real e o stacktrace do erro ocorrido em producao (ex: evento JSON de telemetria PostHog/Sentry/OpenTelemetry ou log de incidente).
2. Clonar/sanitizar esse payload para o ambiente de teste local.
3. Exigir que o agente primeiro reproduza deterministicamente a falha original na fase RED consumindo o payload real antes de implementar qualquer correcao na fase GREEN.

Atualmente, o `RedTestScaffolder` (`crates/trustkit-ast/src/red_test_scaffolder.rs`) gera esqueletos de testes a partir da Matriz de Rastreabilidade do `spec.md` ou do texto de issues (`issue_body_atomizer.rs`), mas o TRustKit nao possui um pipeline nativo para ingerir payloads JSON de incidentes, sanitizar segredos/PII, mapear o stacktrace aos nos do grafo AST e congelar uma fixture de regressao para a fase RED.

## Objetivo

Implementar o pipeline de Ingestao Sanitizada de Incidentes para Fixtures da Fase RED (`IncidentToRedFixture`):

1. Suportar a flag `--from-incident <CAMINHO_JSON>` em `trustkit init` e `trustkit auto`.
2. Sanitizar deterministicamente o payload do incidente (expandindo as regras de redacao de segredos de `terminal_output_sanitizer.rs` para expurgar tokens JWT, chaves de API, senhas e PII), preservando a estrutura exata, tipos e valores de borda que dispararam o erro.
3. Extrair os frames do stacktrace do incidente, mapear os arquivos e linhas para os simbolos correspondentes no Grafo Estrutural AST (`trustkit graph`) e pre-popular a `spec.md` de correcao com o contexto fatiado dos simbolos envolvidos.
4. Gravar a fixture sanitizada e selada com BLAKE3 em `tests/fixtures/incidents/<cycle_id>.json` e configurar o `RedTestScaffolder` para gerar o teste RED carregando obrigatoriamente essa fixture.

## Escopo Tecnico

1. `crates/trustkit-core`:
   - Definir entidades `IncidentPayload`, `StacktraceFrame`, `SanitizedIncidentFixture` (com digest BLAKE3) e integrar ao caso de uso `initialize_cycle.rs`.
2. `crates/trustkit-ast`:
   - Implementar resolvedor `stacktrace_graph_mapper.rs` que localiza os nos AST (`GraphNode`) a partir de pares `(file_path, line_number)` extraidos do stacktrace.
   - Atualizar `red_test_scaffolder.rs` para vincular a fixture `tests/fixtures/incidents/<cycle_id>.json` ao teste RED gerado.
3. `crates/trustkit-orch`:
   - Implementar `incident_payload_sanitizer.rs` reutilizando e estendendo os padroes de redacao de segredos de `terminal_output_sanitizer.rs`.
4. `crates/trustkit-cli`:
   - Adicionar a flag `--from-incident <PATH>` em `trustkit init` e `trustkit auto`.
5. Documentacao e Paridade:
   - Sincronizar `README.md`, `README.en.md`, `docs/manual/MANUAL_DO_USUARIO.md`, `docs/manuals/user-guide.md`, `docs/manual/manual.html` e `docs/manuals/user-guide.html`.

## Matriz de Rastreabilidade e Tarefas Atomicas

| Regra | Requisito | Task | Componente | Arquivo de Teste | Evidencia |
|---|---|---|---|---|---|
| RN-M7-01 | RF-M7-01 | TASK-001 | IncidentEntitiesAndSanitizer | crates/trustkit-orch/tests/terminal_output_sanitizer_tests.rs | EV-001-incident-sanitizer.json |
| RN-M7-02 | RF-M7-02 | TASK-002 | StacktraceAstGraphMapper | crates/trustkit-ast/tests/ast_graph_extractor_tests.rs | EV-002-stacktrace-mapper.json |
| RN-M7-03 | RF-M7-03 | TASK-003 | IncidentRedFixtureScaffolder | crates/trustkit-ast/tests/red_test_scaffolder_tests.rs | EV-003-incident-red-fixture.json |

## Cenarios Gherkin

- **Dado**: um payload JSON de erro de producao contendo stacktrace, inputs que causaram a falha e credenciais sensiveis nos headers
- **Quando**: o comando `trustkit init --from-incident incident.json --json` e executado
- **Entao**: o motor expurga todos os segredos/PII, mapeia o stacktrace para os nos do grafo AST, congela a fixture sanitizada com selo BLAKE3 e sintetiza o teste RED vinculado a fixture real

## Invariantes e Requisitos Constitucionais

- Zero Emojis em codigo, documentacao, mensagens de terminal ou commits.
- Zero AI Trailers em commits ou metadados de autoria.
- Test-Driven Development (TDD) estrito (RED comprovado antes de GREEN).
- Redacao obrigatoria de qualquer credencial ou token antes de persistir fixtures no repositorio ou SQLite WAL.
- Paridade documental sincronizada em todos os artefatos Markdown e HTML.

## Criterios de Aceitacao

- O sanitizador remove tokens, chaves de API e cabecalhos `Authorization`/`Cookie` do JSON do incidente sem corromper os campos de dominio que reproduzem o bug.
- O mapeador de stacktrace identifica com precisao os simbolos afetados no grafo AST para fatiamento de contexto.
- O scaffold da fase RED referencia a fixture selada com BLAKE3 e falha comprovadamente antes da implementacao da correcao.
- `cargo test --workspace`, `cargo fmt --check` e `cargo clippy --workspace --all-targets -- -D warnings` executam com sucesso.

## Diagrama de Fluxo (Mermaid)

```mermaid
flowchart LR
    Issue["Issue #65"] --> Spec["Especificacao"]
    Spec --> Tasks["Tarefas Atomicas"]
```
