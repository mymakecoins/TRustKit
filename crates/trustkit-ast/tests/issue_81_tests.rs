// Dedicated unit and integration tests for ModuleDepthAnalyzer (Issue #81 / TASK-001).
// Covers evaluate_source_depth, classify_seams, and audit_depth_and_seams.
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::fs;
use tempfile::tempdir;
use trustkit_ast::ModuleDepthAnalyzer;
use trustkit_core::entities::{
    EdgeConfidence, EdgeRelationKind, GraphNodeKind, ModuleDepthClassification, SeamKind,
    StructuralEdge, StructuralNode,
};

#[test]
fn test_evaluate_source_depth_rust_empty_and_comments_only() {
    let analyzer = ModuleDepthAnalyzer::new();

    let empty = analyzer.evaluate_source_depth("src/empty.rs", "");
    assert_eq!(empty.file_path, "src/empty.rs");
    assert_eq!(empty.public_surface_units, 0);
    assert_eq!(empty.internal_implementation_units, 0);
    assert_eq!(empty.depth_ratio_bps, 1_000);
    assert_eq!(empty.classification, ModuleDepthClassification::Balanced);
    assert!(empty.passes_deletion_test);
    assert!(!empty.to_json().contains("null"));

    let comments_only = analyzer.evaluate_source_depth(
        "src/comments.rs",
        "// module header\nuse std::collections::HashMap;\n/* block */\n",
    );
    assert_eq!(comments_only.public_surface_units, 0);
    assert_eq!(comments_only.internal_implementation_units, 0);
    assert_eq!(
        comments_only.classification,
        ModuleDepthClassification::Balanced
    );
    assert!(comments_only.passes_deletion_test);
}

#[test]
fn test_evaluate_source_depth_rust_private_only_and_visibility_modifiers() {
    let analyzer = ModuleDepthAnalyzer::new();

    let private_only = analyzer.evaluate_source_depth(
        "src/internal.rs",
        r#"
        struct InternalCache {
            entries: usize,
        }

        fn compute(x: usize) -> usize {
            let doubled = x * 2;
            if doubled > 10 {
                return doubled;
            }
            doubled + 1
        }
        "#,
    );
    assert_eq!(private_only.public_surface_units, 0);
    assert!(private_only.internal_implementation_units >= 8);
    assert_eq!(private_only.depth_ratio_bps, 10_000);
    assert_eq!(
        private_only.classification,
        ModuleDepthClassification::Balanced
    );
    assert!(private_only.passes_deletion_test);

    let pub_crate = analyzer.evaluate_source_depth(
        "src/scoped_pub.rs",
        r#"
        pub(crate) struct ScopedService;
        pub(super) fn run(&self, input: usize) -> usize {
            input.saturating_add(1)
        }
        "#,
    );
    // pub(crate) struct (+1) + pub(super) fn (+1) + 1 non-self param (+1) = 3;
    // body has 1 method_call_expression (complexity 1 <= 1) -> pass-through.
    assert_eq!(pub_crate.public_surface_units, 3);
    assert_eq!(pub_crate.internal_implementation_units, 1);
    assert_eq!(
        pub_crate.classification,
        ModuleDepthClassification::ShallowPassThrough
    );
    assert!(!pub_crate.passes_deletion_test);
}

#[test]
fn test_evaluate_source_depth_rust_shallow_balanced_and_deep() {
    let analyzer = ModuleDepthAnalyzer::new();

    // Pure pass-through wrapper: trivial public fn with single call (complexity <= 1).
    let pass_through = analyzer.evaluate_source_depth(
        "src/wrapper.rs",
        r#"
        pub fn forward(x: i32) -> i32 {
            inner_call(x)
        }
        "#,
    );
    assert_eq!(pass_through.public_surface_units, 2);
    assert_eq!(pass_through.internal_implementation_units, 1);
    assert_eq!(
        pass_through.classification,
        ModuleDepthClassification::ShallowPassThrough
    );
    assert!(!pass_through.passes_deletion_test);

    // Non-trivial body (complexity = 2 > 1) but wide surface (pub_surface = 6 >= internal = 2).
    let wide_shallow = analyzer.evaluate_source_depth(
        "src/wide_surface.rs",
        r#"
        pub struct A;
        pub enum B { One }
        pub type Alias = u8;
        pub fn wide(a: i32, b: i32) -> i32 {
            let sum = a + b;
            sum
        }
        "#,
    );
    assert_eq!(wide_shallow.public_surface_units, 6);
    assert_eq!(wide_shallow.internal_implementation_units, 2);
    assert_eq!(
        wide_shallow.classification,
        ModuleDepthClassification::ShallowPassThrough
    );
    assert!(!wide_shallow.passes_deletion_test);

    // Balanced: non-trivial public fn where surface < internal < 3 * surface.
    // pub fn (1 + 1 = 2), body has let (+2) + call (+1) = 3 => ratio 1500 bps.
    let balanced = analyzer.evaluate_source_depth(
        "src/balanced.rs",
        r#"
        pub fn process(value: i32) -> i32 {
            let normalized = normalize(value);
            normalized
        }
        "#,
    );
    assert_eq!(balanced.public_surface_units, 2);
    assert_eq!(balanced.internal_implementation_units, 3);
    assert_eq!(balanced.depth_ratio_bps, 1_500);
    assert_eq!(balanced.classification, ModuleDepthClassification::Balanced);
    assert!(balanced.passes_deletion_test);

    // Deep module: narrow interface hiding rich internal logic and private helpers.
    let deep = analyzer.evaluate_source_depth(
        "src/deep.rs",
        r#"
        pub fn execute(input: i32) -> i32 {
            let step1 = sanitize(input);
            let mut acc = 0;
            for idx in 0..step1 {
                if idx % 2 == 0 {
                    acc += idx;
                }
            }
            finalize(acc)
        }

        fn sanitize(v: i32) -> i32 {
            match v {
                0 => 1,
                n if n < 0 => 1,
                n => n,
            }
        }

        fn finalize(acc: i32) -> i32 {
            let adjusted = acc + 1;
            adjusted
        }
        "#,
    );
    assert_eq!(deep.public_surface_units, 2);
    assert!(deep.internal_implementation_units >= 6);
    assert!(deep.depth_ratio_bps >= 3_000);
    assert_eq!(deep.classification, ModuleDepthClassification::Deep);
    assert!(deep.passes_deletion_test);
}

#[test]
fn test_evaluate_source_depth_typescript_and_javascript_variants() {
    let analyzer = ModuleDepthAnalyzer::new();

    let empty_ts = analyzer.evaluate_source_depth("web/empty.ts", "");
    assert_eq!(empty_ts.public_surface_units, 0);
    assert_eq!(empty_ts.internal_implementation_units, 0);
    assert_eq!(empty_ts.classification, ModuleDepthClassification::Balanced);

    let imports_only_tsx = analyzer.evaluate_source_depth(
        "web/imports.tsx",
        "import { useState } from 'react';\nimport type { Props } from './types';\n",
    );
    assert_eq!(imports_only_tsx.public_surface_units, 0);
    assert_eq!(imports_only_tsx.internal_implementation_units, 0);
    assert_eq!(
        imports_only_tsx.classification,
        ModuleDepthClassification::Balanced
    );

    let pass_through_ts = analyzer.evaluate_source_depth(
        "web/reexport.ts",
        r#"
        import { rawFetch } from './client';
        export function identity(x: number): number {
            return x;
        }
        export { rawFetch };
        "#,
    );
    assert_eq!(pass_through_ts.public_surface_units, 2);
    assert_eq!(pass_through_ts.internal_implementation_units, 1);
    assert_eq!(
        pass_through_ts.classification,
        ModuleDepthClassification::ShallowPassThrough
    );
    assert!(!pass_through_ts.passes_deletion_test);

    for ext_path in ["web/deep.ts", "web/deep.js", "web/deep.jsx"] {
        let deep_js = analyzer.evaluate_source_depth(
            ext_path,
            r#"
            import { seed } from './seed';

            function internalPipeline(items) {
                const results = [];
                for (let i = 0; i < items.length; i++) {
                    if (items[i] > 0) {
                        results.push(seed(items[i]));
                    }
                }
                return results;
            }

            export function run(items) {
                const out = internalPipeline(items);
                if (out.length === 0) {
                    return [];
                }
                return out;
            }
            "#,
        );
        assert_eq!(deep_js.file_path, ext_path);
        assert_eq!(deep_js.public_surface_units, 1);
        assert!(deep_js.internal_implementation_units >= 3);
        assert_eq!(deep_js.classification, ModuleDepthClassification::Deep);
        assert!(deep_js.passes_deletion_test);
    }
}

#[test]
fn test_classify_seams_empty_and_filtering_rules() {
    let analyzer = ModuleDepthAnalyzer::new();
    assert!(analyzer.classify_seams(&[], &[]).is_empty());

    let nodes = vec![
        // CodeFile ending in Port must be ignored (only PublicSymbol is inspected).
        StructuralNode::new(
            "crates/core/src/FakePort",
            "FakePort",
            GraphNodeKind::CodeFile,
            "crates/core/src/FakePort",
            "CORE",
        ),
        // Regular PublicSymbol outside ports.rs without seam suffix must be ignored.
        StructuralNode::new(
            "sym:HelperService",
            "HelperService",
            GraphNodeKind::PublicSymbol,
            "crates/core/src/helper.rs",
            "CORE",
        ),
        // PublicSymbol inside ports.rs without suffix must STILL be treated as a seam.
        StructuralNode::new(
            "sym:Clock",
            "Clock",
            GraphNodeKind::PublicSymbol,
            "crates/core/src/ports.rs",
            "CORE",
        ),
        // All recognized seam suffixes.
        StructuralNode::new(
            "sym:StoragePort",
            "StoragePort",
            GraphNodeKind::PublicSymbol,
            "crates/core/src/storage.rs",
            "CORE",
        ),
        StructuralNode::new(
            "sym:MailerGateway",
            "MailerGateway",
            GraphNodeKind::PublicSymbol,
            "crates/core/src/mail.rs",
            "CORE",
        ),
        StructuralNode::new(
            "sym:UserRepository",
            "UserRepository",
            GraphNodeKind::PublicSymbol,
            "crates/core/src/repo.rs",
            "CORE",
        ),
        StructuralNode::new(
            "sym:AuditTrait",
            "AuditTrait",
            GraphNodeKind::PublicSymbol,
            "crates/core/src/audit.rs",
            "CORE",
        ),
        StructuralNode::new(
            "sym:LegacyInterface",
            "LegacyInterface",
            GraphNodeKind::PublicSymbol,
            "crates/core/src/legacy.rs",
            "CORE",
        ),
    ];

    let edges = vec![
        // DefinesSymbol and self-references must NOT count as adapters.
        StructuralEdge::new(
            "crates/core/src/ports.rs",
            "sym:Clock",
            EdgeRelationKind::DefinesSymbol,
            EdgeConfidence::Extracted,
            "crates/core/src/ports.rs",
        ),
        StructuralEdge::new(
            "crates/core/src/ports.rs",
            "sym:Clock",
            EdgeRelationKind::ReferencesSymbol,
            EdgeConfidence::Extracted,
            "crates/core/src/ports.rs",
        ),
        StructuralEdge::new(
            "sym:Clock",
            "sym:Clock",
            EdgeRelationKind::ReferencesSymbol,
            EdgeConfidence::Extracted,
            "crates/core/src/ports.rs",
        ),
        // Duplicate edges from the same adapter must deduplicate to adapter_count == 1.
        StructuralEdge::new(
            "crates/db/src/sqlite_storage.rs",
            "sym:StoragePort",
            EdgeRelationKind::ReferencesSymbol,
            EdgeConfidence::Extracted,
            "crates/db/src/sqlite_storage.rs",
        ),
        StructuralEdge::new(
            "crates/db/src/sqlite_storage.rs",
            "StoragePort",
            EdgeRelationKind::Imports,
            EdgeConfidence::Inferred,
            "crates/db/src/sqlite_storage.rs",
        ),
        // RealSeam: two distinct adapters matching by label and `::Label` suffix.
        StructuralEdge::new(
            "crates/adapters/src/smtp.rs",
            "MailerGateway",
            EdgeRelationKind::ReferencesSymbol,
            EdgeConfidence::Extracted,
            "crates/adapters/src/smtp.rs",
        ),
        StructuralEdge::new(
            "crates/adapters/tests/mock_mail.rs",
            "mail::MailerGateway",
            EdgeRelationKind::ReferencesSymbol,
            EdgeConfidence::Extracted,
            "crates/adapters/tests/mock_mail.rs",
        ),
    ];

    let seams = analyzer.classify_seams(&nodes, &edges);
    assert_eq!(seams.len(), 6);
    assert!(seams.iter().all(|s| s.seam_id != "HelperService"));
    assert!(seams.iter().all(|s| s.seam_id != "FakePort"));

    let clock = seams.iter().find(|s| s.seam_id == "Clock").unwrap();
    assert_eq!(clock.kind, SeamKind::HypotheticalSeam);
    assert_eq!(clock.adapter_count, 0);
    assert!(clock.connected_adapters.is_empty());

    let storage = seams.iter().find(|s| s.seam_id == "StoragePort").unwrap();
    assert_eq!(storage.kind, SeamKind::HypotheticalSeam);
    assert_eq!(storage.adapter_count, 1);
    assert_eq!(
        storage.connected_adapters,
        vec!["crates/db/src/sqlite_storage.rs".to_string()]
    );

    let mailer = seams.iter().find(|s| s.seam_id == "MailerGateway").unwrap();
    assert_eq!(mailer.kind, SeamKind::RealSeam);
    assert_eq!(mailer.adapter_count, 2);
    assert_eq!(
        mailer.connected_adapters,
        vec![
            "crates/adapters/src/smtp.rs".to_string(),
            "crates/adapters/tests/mock_mail.rs".to_string(),
        ]
    );
    assert!(!mailer.to_json().contains("null"));
}

#[test]
fn test_audit_depth_and_seams_empty_and_graph_only_fallback() {
    let analyzer = ModuleDepthAnalyzer::new();

    let (empty_metrics, empty_shallow, empty_seams) = analyzer.audit_depth_and_seams(&[], &[]);
    assert!(empty_metrics.is_empty());
    assert!(empty_shallow.is_empty());
    assert!(empty_seams.is_empty());

    let nodes = vec![
        // Virtual file with 0 public symbols and not on disk -> must be skipped.
        StructuralNode::new(
            "virtual/no_symbols.rs",
            "no_symbols.rs",
            GraphNodeKind::CodeFile,
            "virtual/no_symbols.rs",
            "CORE",
        ),
        // Single-delegate pass-through (1 unique outgoing import, even if duplicated).
        StructuralNode::new(
            "virtual/wrapper.rs",
            "wrapper.rs",
            GraphNodeKind::CodeFile,
            "virtual/wrapper.rs",
            "CORE",
        ),
        StructuralNode::new(
            "sym:WrapperFn",
            "WrapperFn",
            GraphNodeKind::PublicSymbol,
            "virtual/wrapper.rs",
            "CORE",
        ),
        // Multi-target module (2 outgoing targets -> Balanced, not single delegate).
        StructuralNode::new(
            "virtual/orchestrator.rs",
            "orchestrator.rs",
            GraphNodeKind::CodeFile,
            "virtual/orchestrator.rs",
            "CORE",
        ),
        StructuralNode::new(
            "sym:OrchestratorPort",
            "OrchestratorPort",
            GraphNodeKind::PublicSymbol,
            "virtual/orchestrator.rs",
            "CORE",
        ),
    ];

    let edges = vec![
        StructuralEdge::new(
            "virtual/wrapper.rs",
            "virtual/orchestrator.rs",
            EdgeRelationKind::Imports,
            EdgeConfidence::Extracted,
            "virtual/wrapper.rs",
        ),
        StructuralEdge::new(
            "virtual/wrapper.rs",
            "virtual/orchestrator.rs",
            EdgeRelationKind::ReferencesSymbol,
            EdgeConfidence::Inferred,
            "virtual/wrapper.rs",
        ),
        StructuralEdge::new(
            "virtual/orchestrator.rs",
            "virtual/dep_a.rs",
            EdgeRelationKind::Imports,
            EdgeConfidence::Extracted,
            "virtual/orchestrator.rs",
        ),
        StructuralEdge::new(
            "virtual/orchestrator.rs",
            "virtual/dep_b.rs",
            EdgeRelationKind::Imports,
            EdgeConfidence::Extracted,
            "virtual/orchestrator.rs",
        ),
    ];

    let (metrics, shallow, seams) = analyzer.audit_depth_and_seams(&nodes, &edges);
    assert_eq!(metrics.len(), 2);
    assert!(
        metrics
            .iter()
            .all(|m| m.file_path != "virtual/no_symbols.rs")
    );

    let wrapper_metric = metrics
        .iter()
        .find(|m| m.file_path == "virtual/wrapper.rs")
        .unwrap();
    assert_eq!(
        wrapper_metric.classification,
        ModuleDepthClassification::ShallowPassThrough
    );
    assert!(!wrapper_metric.passes_deletion_test);

    let orch_metric = metrics
        .iter()
        .find(|m| m.file_path == "virtual/orchestrator.rs")
        .unwrap();
    assert_eq!(
        orch_metric.classification,
        ModuleDepthClassification::Balanced
    );
    assert!(orch_metric.passes_deletion_test);

    assert_eq!(shallow.len(), 1);
    assert_eq!(shallow[0].file_path, "virtual/wrapper.rs");
    assert_eq!(shallow[0].affected_seam, "virtual/orchestrator.rs");
    assert!(
        shallow[0]
            .deletion_test_justification
            .contains("Deletion Test failed")
    );
    assert!(!shallow[0].to_json().contains("null"));

    assert_eq!(seams.len(), 1);
    assert_eq!(seams[0].seam_id, "OrchestratorPort");
    assert_eq!(seams[0].kind, SeamKind::HypotheticalSeam);
}

#[test]
fn test_audit_depth_and_seams_reads_disk_files_and_respects_500_node_cutoff() {
    let dir = tempdir().expect("tempdir must be created");
    let shallow_path = dir.path().join("thin_facade.rs");
    let deep_path = dir.path().join("deep_engine.rs");
    let zero_sym_disk_path = dir.path().join("empty_on_disk.rs");

    fs::write(
        &shallow_path,
        "pub fn delegate(v: i32) -> i32 { target_call(v) }\n",
    )
    .expect("write shallow file");
    fs::write(
        &deep_path,
        r#"
        pub fn run(n: i32) -> i32 {
            let mut sum = 0;
            for i in 0..n {
                if i % 2 == 0 {
                    sum += helper(i);
                }
            }
            sum
        }
        fn helper(v: i32) -> i32 {
            let x = v + 1;
            x
        }
        "#,
    )
    .expect("write deep file");
    fs::write(&zero_sym_disk_path, "// only comments on disk\n").expect("write empty disk file");

    let shallow_str = shallow_path.to_string_lossy().to_string();
    let deep_str = deep_path.to_string_lossy().to_string();
    let zero_sym_str = zero_sym_disk_path.to_string_lossy().to_string();

    let analyzer = ModuleDepthAnalyzer::new();
    let nodes = vec![
        StructuralNode::new(
            &shallow_str,
            "thin_facade.rs",
            GraphNodeKind::CodeFile,
            &shallow_str,
            "CORE",
        ),
        StructuralNode::new(
            &deep_str,
            "deep_engine.rs",
            GraphNodeKind::CodeFile,
            &deep_str,
            "CORE",
        ),
        // Existing file on disk with 0 PublicSymbol nodes must still be evaluated when nodes <= 500.
        StructuralNode::new(
            &zero_sym_str,
            "empty_on_disk.rs",
            GraphNodeKind::CodeFile,
            &zero_sym_str,
            "CORE",
        ),
    ];

    // No outgoing edges: affected_seam for thin_facade.rs falls back to shallow_str itself.
    let (metrics, shallow, _seams) = analyzer.audit_depth_and_seams(&nodes, &[]);
    assert_eq!(metrics.len(), 3);

    let thin_m = metrics.iter().find(|m| m.file_path == shallow_str).unwrap();
    assert_eq!(
        thin_m.classification,
        ModuleDepthClassification::ShallowPassThrough
    );
    let deep_m = metrics.iter().find(|m| m.file_path == deep_str).unwrap();
    assert_eq!(deep_m.classification, ModuleDepthClassification::Deep);
    let empty_m = metrics
        .iter()
        .find(|m| m.file_path == zero_sym_str)
        .unwrap();
    assert_eq!(empty_m.classification, ModuleDepthClassification::Balanced);

    assert_eq!(shallow.len(), 1);
    assert_eq!(shallow[0].file_path, shallow_str);
    assert_eq!(shallow[0].affected_seam, shallow_str);

    // Above 500 nodes, allow_disk_io becomes false: disk files are NOT read,
    // and graph-only heuristic is used instead.
    let mut large_nodes = Vec::with_capacity(502);
    large_nodes.push(StructuralNode::new(
        &deep_str,
        "deep_engine.rs",
        GraphNodeKind::CodeFile,
        &deep_str,
        "CORE",
    ));
    large_nodes.push(StructuralNode::new(
        "sym:run",
        "run",
        GraphNodeKind::PublicSymbol,
        &deep_str,
        "CORE",
    ));
    for idx in 0..500 {
        large_nodes.push(StructuralNode::new(
            format!("virtual/filler_{idx}.rs"),
            format!("filler_{idx}.rs"),
            GraphNodeKind::CodeFile,
            format!("virtual/filler_{idx}.rs"),
            "CORE",
        ));
    }

    let (large_metrics, large_shallow, _) = analyzer.audit_depth_and_seams(&large_nodes, &[]);
    assert_eq!(large_metrics.len(), 1);
    // Graph-only heuristic with 1 symbol and 0 outgoing edges gives internal=2, surface=1 -> Balanced (not Deep from disk).
    assert_eq!(
        large_metrics[0].classification,
        ModuleDepthClassification::Balanced
    );
    assert!(large_shallow.is_empty());
}
