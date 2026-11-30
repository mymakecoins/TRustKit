# TASK-002: Fatiador AST de Vizinhanca para Arquivos Esperados da Task

layer: AST
depends_on: ["TASK-001"]
target_test_file: crates/trustkit-ast/tests/task_neighborhood_slicer_tests.rs
expected_files:
  - crates/trustkit-ast/src/task_neighborhood_slicer.rs
  - crates/trustkit-ast/tests/task_neighborhood_slicer_tests.rs

## Contexto
Fatiador AST de Vizinhanca para Arquivos Esperados da Task atendendo RN-002 e RF-002 no componente Node2.

## Criterios de Aceitacao (Gherkin)
- **Dado** uma lista de `expected_files` e `target_test_file` de uma tarefa atomica no Gate 4 em `trustkit-ast`
- **Quando** o fatiador de contexto extrair as assinaturas e dependencias locais dos arquivos existentes no workspace
- **Entao** retorna os cabecalhos, structs, traits e assinaturas relevantes sem ultrapassar o orcamento de linhas/tokens configurado.

## Rastreabilidade
- Regra de Negocio: RN-002
- Requisito Funcional: RF-002
- Evidencia: EV-002-task-slicer-ast.json
