// Tests for TASK-002: TaskNeighborhoodSlicer (RN-002 / RF-002).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle III: Test-First, Anti-Cheat & Deterministic Equivalence.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::fs;
use tempfile::tempdir;
use trustkit_ast::{TaskNeighborhoodRequest, TaskNeighborhoodSlicer};
use trustkit_core::entities::{
    EdgeConfidence, EdgeRelationKind, GraphNodeKind, StructuralEdge, StructuralNode,
    TaskBriefCompiler, TaskBriefInput,
};

#[test]
fn test_task_002_slices_expected_files_and_extracts_public_signatures() {
    let dir = tempdir().expect("tempdir");
    let src_dir = dir.path().join("crates/trustkit-core/src");
    let test_dir = dir.path().join("crates/trustkit-core/tests");
    fs::create_dir_all(&src_dir).expect("create src dir");
    fs::create_dir_all(&test_dir).expect("create test dir");

    let sample_rs = r#"use crate::errors::DomainViolation;

pub struct OrderProcessor {
    pub max_items: usize,
}

pub trait PaymentPort {
    fn charge(&self, cents: u64) -> Result<String, DomainViolation>;
}

impl OrderProcessor {
    pub fn process_order(&self, items: usize) -> bool {
        let internal_check = items <= self.max_items;
        let step_a = internal_check && items > 0;
        step_a
    }
}
"#;
    fs::write(src_dir.join("order_processor.rs"), sample_rs).expect("write source");
    fs::write(
        test_dir.join("order_processor_tests.rs"),
        "#[test]\nfn test_process_order() {\n    assert_eq!(1, 1);\n}\n",
    )
    .expect("write test");

    let req = TaskNeighborhoodRequest::new(
        vec!["crates/trustkit-core/src/order_processor.rs".to_string()],
        "crates/trustkit-core/tests/order_processor_tests.rs",
    )
    .with_max_line_budget(40);

    let slicer = TaskNeighborhoodSlicer::new();
    let slices = slicer.slice_for_worktree(dir.path(), &req);

    assert_eq!(slices.len(), 2);
    assert_eq!(
        slices[0].file_path,
        "crates/trustkit-core/src/order_processor.rs"
    );
    assert!(
        slices[0]
            .sliced_content
            .contains("pub struct OrderProcessor")
    );
    assert!(slices[0].sliced_content.contains("pub trait PaymentPort"));
    assert!(slices[0].sliced_content.contains("pub fn process_order"));
    assert!(
        slices[0]
            .callees
            .iter()
            .any(|c| c.contains("DomainViolation"))
    );
}

#[test]
fn test_task_002_enforces_line_budget_and_resolves_graph_callers_callees() {
    let dir = tempdir().expect("tempdir");
    let src_dir = dir.path().join("src");
    fs::create_dir_all(&src_dir).expect("create src");

    let mut large_rs = String::new();
    for idx in 0..30 {
        large_rs.push_str(&format!(
            "pub fn exported_fn_{idx}(val: u32) -> u32 {{\n    val + {idx}\n}}\n"
        ));
    }
    fs::write(src_dir.join("service.rs"), &large_rs).expect("write large file");

    let nodes = vec![
        StructuralNode::new(
            "src/service.rs::exported_fn_0",
            "exported_fn_0",
            GraphNodeKind::PublicSymbol,
            "src/service.rs",
            "CORE",
        ),
        StructuralNode::new(
            "src/handler.rs::handle_req",
            "handle_req",
            GraphNodeKind::PublicSymbol,
            "src/handler.rs",
            "CLI",
        ),
    ];
    let edges = vec![
        StructuralEdge::new(
            "src/handler.rs::handle_req",
            "src/service.rs::exported_fn_0",
            EdgeRelationKind::ReferencesSymbol,
            EdgeConfidence::Extracted,
            "src/handler.rs",
        ),
        StructuralEdge::new(
            "src/service.rs::exported_fn_0",
            "src/repo.rs::save_record",
            EdgeRelationKind::ReferencesSymbol,
            EdgeConfidence::Extracted,
            "src/service.rs",
        ),
    ];

    let req = TaskNeighborhoodRequest::new(vec!["src/service.rs".to_string()], "")
        .with_max_line_budget(10)
        .with_include_target_test(false);

    let slicer = TaskNeighborhoodSlicer::new();
    let slices = slicer.slice_with_graph(dir.path(), &req, &nodes, &edges);

    assert_eq!(slices.len(), 1);
    let line_count = slices[0].sliced_content.lines().count();
    assert!(
        line_count <= 10,
        "Sliced content must obey max_line_budget (got {line_count} lines)"
    );
    assert_eq!(
        slices[0].callers,
        vec!["src/handler.rs::handle_req".to_string()]
    );
    assert_eq!(
        slices[0].callees,
        vec!["src/repo.rs::save_record".to_string()]
    );

    // Verify seamless integration with TaskBriefCompiler (RN-001 + RN-002)
    let brief_input = TaskBriefInput::new(
        "issue-59",
        "TASK-002",
        "Fatiador AST de Vizinhanca",
        "crates/trustkit-ast/tests/task_neighborhood_slicer_tests.rs",
        vec!["src/service.rs".to_string()],
    )
    .with_ast_slices(slices);

    let compiled = TaskBriefCompiler::compile(&brief_input).expect("compile brief");
    assert!(
        compiled
            .section_2_ast_and_living_memory
            .contains("src/handler.rs::handle_req")
    );
    assert!(
        compiled
            .section_2_ast_and_living_memory
            .contains("src/repo.rs::save_record")
    );
}
