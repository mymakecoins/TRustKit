# Issue #63: [FEAT-DB/ORCH] Catalogo vivo de playbooks de verificacao (create/maintain verification) e bundler BLAKE3 de evidencias visuais

## Contexto e Motivacao

Na analise dos Reels 1 e 2 (`docs/research/20261128/7reels-pt-br.md`), o autor destaca que o maior multiplicador de confianca para delegar testes e validacao a agentes e manter um catalogo vivo de habilidades de verificacao (`create verification` e `maintain verification`). Essas instrucoes ensinam os agentes a inicializar a aplicacao, interagir com cada modulo/rota, capturar evidencias visuais (screenshots/traces) anexadas ao PR e atualizar obrigatoriamente as instrucoes de verificacao antes de encerrar o ciclo.

Atualmente, o TRustKit possui a memoria viva `.trustkit/wiki/` indexada via FTS5 BM25 (`trustkit-db`), o critico `CriticKind::PlaywrightVisual` no Gate 5 (`run_gauntlet_layer1.rs`) e o `VisualEvidenceGuard` (`crates/trustkit-orch/src/visual_evidence_guard.rs`). Contudo:
1. Nao existe uma estrutura formal de **Playbooks de Verificacao** (`.trustkit/wiki/verification/`) mapeada aos nos de modulo do grafo AST que ensine futuros agentes como exercitar cada feature da aplicacao.
2. Nao ha verificacao de manutencao (`maintain-verification`) no Gate 5/6 para garantir que modulos alterados tenham seu playbook de verificacao criado ou atualizado.
3. O `VisualEvidenceGuard` apenas restaura screenshots de outras issues e valida tags `<img src="...?raw=true" />`, sem gerar automaticamente um manifesto selado com BLAKE3 das evidencias visuais capturadas para embutir em `gauntlet-report.md` e no PR.

## Objetivo

Implementar no TRustKit o Catalogo Vivo de Playbooks de Verificacao e o Bundler de Evidencias Visuais:

1. Suportar a criacao, indexacao FTS5 e vinculacao no grafo estrutural de notas de playbook de verificacao (`.trustkit/wiki/verification/<module-slug>.md`) contendo comando de boot, endpoint/healthcheck, passos de interacao e assercoes visuais/E2E.
2. Incorporar a checagem `maintain-verification` no Gate 5/6: identificar quais modulos do grafo foram alterados no ciclo e verificar se o playbook de verificacao correspondente foi criado ou atualizado.
3. Expandir o `VisualEvidenceGuard` para catalogar screenshots/traces gerados na pasta de evidencias do ciclo, calcular seus hashes BLAKE3 e formatar automaticamente a galeria HTML padronizada (`?raw=true`) para o `gauntlet-report.md` e corpo do Pull Request (`open_pull_request.rs`).

## Escopo Tecnico

1. `crates/trustkit-core`:
   - Definir entidades `VerificationPlaybook`, `VisualEvidenceManifest` e `VisualArtifactEntry` (caminho relativo, cenario Gherkin vinculado, hash BLAKE3 e tag HTML validada).
2. `crates/trustkit-db` e `crates/trustkit-ast`:
   - Indexar playbooks de verificacao na wiki FTS5 e extrair arestas `VerifiesModule` conectando o playbook aos nos do grafo estrutural.
3. `crates/trustkit-orch`:
   - Expandir `VisualEvidenceGuard` (`crates/trustkit-orch/src/visual_evidence_guard.rs`) e `CertificationReporter` (`crates/trustkit-orch/src/certification_reporter.rs`) para empacotar o manifesto visual no relatorio do Gate 6.
4. `crates/trustkit-cli`:
   - Adicionar subcomandos ou flags em `trustkit memory` / `trustkit gauntlet` para inspecao e manutencao de playbooks de verificacao.
5. Documentacao e Paridade:
   - Sincronizar `README.md`, `README.en.md`, `docs/manual/MANUAL_DO_USUARIO.md`, `docs/manuals/user-guide.md`, `docs/manual/manual.html` e `docs/manuals/user-guide.html`.

## Matriz de Rastreabilidade e Tarefas Atomicas

| Regra | Requisito | Task | Componente | Arquivo de Teste | Evidencia |
|---|---|---|---|---|---|
| RN-M5-01 | RF-M5-01 | TASK-001 | VerificationPlaybookEntities | crates/trustkit-core/src/knowledge_entities_tests.rs | EV-001-playbook-core.json |
| RN-M5-02 | RF-M5-02 | TASK-002 | GraphPlaybookLinkExtractor | crates/trustkit-ast/tests/knowledge_link_extractor_tests.rs | EV-002-playbook-graph.json |
| RN-M5-03 | RF-M5-03 | TASK-003 | VisualEvidenceManifestBundler | crates/trustkit-orch/src/visual_evidence_guard.rs | EV-003-visual-bundler.json |

## Cenarios Gherkin

- **Dado**: um ciclo SDD que altera componentes ou fluxos cobertos por verificacao E2E/visual e gera artefatos de imagem na pasta de evidencias da issue ativa
- **Quando**: o Gauntlet (Gate 5) e a certificacao `trustkit done` (Gate 6) sao executados
- **Entao**: o motor valida a atualizacao do playbook de verificacao vinculado no grafo, restaura qualquer screenshot alheio, sela os artefatos visuais do ciclo com BLAKE3 e embute o manifesto HTML `?raw=true` no `gauntlet-report.md`

## Invariantes e Requisitos Constitucionais

- Zero Emojis em codigo, documentacao, mensagens de terminal ou commits.
- Zero AI Trailers em commits ou metadados de autoria.
- Test-Driven Development (TDD) estrito (RED comprovado antes de GREEN).
- Proibicao de links `raw.githubusercontent.com` (RN-008), exigindo formato `<img src="https://github.com/...?raw=true" />`.
- Paridade documental sincronizada em todos os artefatos Markdown e HTML.

## Criterios de Aceitacao

- Playbooks de verificacao em `.trustkit/wiki/verification/` sao indexados no FTS5 e vinculados aos nos do grafo AST.
- `VisualEvidenceGuard` gera o manifesto BLAKE3 das evidencias visuais do ciclo ativo e preserva a restauracao automatica de screenshots de outras issues.
- `cargo test --workspace`, `cargo fmt --check` e `cargo clippy --workspace --all-targets -- -D warnings` executam com sucesso.

## Diagrama de Fluxo (Mermaid)

```mermaid
flowchart LR
    Issue["Issue #63"] --> Spec["Especificacao"]
    Spec --> Tasks["Tarefas Atomicas"]
```
