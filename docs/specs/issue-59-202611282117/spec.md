# Especificacao: dossie-pre-fatiado-em-3-secoes-no-builderagentdispatcher-gate-4

## 1. Product Trio

- **PM**: Durante a execucao do Gate 4 em `trustkit auto` e `trustkit wave run`, o `BuilderAgentDispatcher` atualmente envia um prompt generico de 6 linhas orientando o agente construtor a abrir e procurar o `spec.md`, o blueprint da tarefa e o arquivo de teste RED por conta propria. Isso causa desperdicio de tokens em buscas exploratorias e perda de precisao. Precisamos compilar deterministicamente um dossie autocontido em 3 secoes (Contrato/Glossario, Contexto AST/Wiki Pre-Fatiado e Cenarios de Verificacao/Evidencia RED) injetado diretamente em `TRUSTKIT_PROMPT` e materializado em `TASK_BRIEF.md` na worktree.
- **Tech Lead**: Definir em `trustkit-core` a entidade `TaskContextBrief` e o compilador puro `TaskBriefCompiler` integrando o contrato da `TASK-NNN`, o vocabulario ubiquo (`SpecPromptBuilder::format_glossary_guidance`), cenarios Gherkin e a saida da falha RED. Em `trustkit-ast`, implementar o fatiador de vizinhanca de tarefa (`TaskNeighborhoodSlicer`) que extrai assinaturas publicas, structs, traits e callers/callees para `expected_files` e `target_test_file` respeitando orcamento de tokens. Em `trustkit-orch`, atualizar `BuilderAgentDispatcher` para sintetizar o dossie em 3 secoes em `TRUSTKIT_PROMPT` e `.trustkit/worktrees/<TASK_ID>/TASK_BRIEF.md` (removendo o arquivo efemero antes do commit/merge da worktree) e sincronizar toda a documentacao.
- **Design / QA**: Garantir conformidade integral com os invariantes constitucionais: proibicao absoluta de emojis, zero trailers de autoria IA, isolamento hexagonal estrito (`std` only em `trustkit-core`), contratos JSON deterministicos livres de `null`, cobertura TDD estrita com fase RED demonstrada antes de GREEN para cada tarefa atomica e paridade documental completa nos READMEs e manuais em Markdown e HTML.

## 2. Diagrama de Fluxo (Mermaid)

```mermaid
flowchart LR
    Node1[Entidade TaskContextBrief e Compilador de Dossie em 3 Secoes no Core] --> Node2[Fatiador AST de Vizinhanca para Arquivos Esperados da Task]
    Node1 --> Node3[Integracao no BuilderAgentDispatcher Materializacao Efemera e Paridade Documental]
    Node2 --> Node3
```

## 3. Criterios de Aceitacao (Gherkin)

### Cenario 1: Compilacao deterministica do dossie em 3 secoes no dominio (Atendimento de RF-001)

- **Dado** os contratos puros de dominio em `trustkit-core` contendo os metadados de uma tarefa atomica, glossario ubiquo, fatias AST e evidencia de falha RED
- **Quando** `TaskBriefCompiler::compile` processar os insumos para gerar o `TaskContextBrief`
- **Entao** estrutura deterministicamente o prompt nas 3 secoes canonicas (Secao 1: Contrato e Glossario; Secao 2: Contexto AST e Memoria Viva; Secao 3: Cenarios Gherkin, Evidencia RED e Invariantes) respeitando o orcamento de tokens.

### Cenario 2: Fatiamento AST de vizinhanca para expected_files da tarefa (Atendimento de RF-002)

- **Dado** uma lista de `expected_files` e `target_test_file` de uma tarefa atomica no Gate 4 em `trustkit-ast`
- **Quando** o fatiador de contexto extrair as assinaturas e dependencias locais dos arquivos existentes no workspace
- **Entao** retorna os cabecalhos, structs, traits e assinaturas relevantes sem ultrapassar o orcamento de linhas/tokens configurado.

### Cenario 3: Despacho enriquecido no BuilderAgentDispatcher e limpeza pre-merge (Atendimento de RF-003)

- **Dado** uma worktree provisionada no Gate 4 com fase RED verificada em `trustkit-orch`
- **Quando** `BuilderAgentDispatcher::dispatch_builder_in_worktree` preparar a execucao do agente construtor
- **Entao** injeta o dossie completo em 3 secoes na variavel `TRUSTKIT_PROMPT` e no argumento CLI do agente, materializa `TASK_BRIEF.md` na worktree durante a execucao e garante que artefatos temporarios de brief nao sujem o commit final nem o merge da worktree.

## 4. Matriz de Rastreabilidade

| Regra Negocio | Requisito Funcional | Tarefa | No Mermaid | Teste Unitario / Integracao | Evidencia / Verificacao |
| :--- | :--- | :--- | :--- | :--- | :--- |
| RN-001 | RF-001 | TASK-001 | Node1 | crates/trustkit-core/tests/task_brief_compiler_tests.rs | EV-001-task-brief-core.json |
| RN-002 | RF-002 | TASK-002 | Node2 | crates/trustkit-ast/tests/task_neighborhood_slicer_tests.rs | EV-002-task-slicer-ast.json |
| RN-003 | RF-003 | TASK-003 | Node3 | crates/trustkit-orch/tests/builder_agent_brief_dispatch_tests.rs | EV-003-dispatcher-brief-orch.json |
