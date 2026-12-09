// Dedicated unit and integration tests for render_graph_report and compute_module_cohesion
// in structural_graph_report.rs (Issue #83 / TASK-001).
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use trustkit_core::entities::{
    EdgeConfidence, EdgeRelationKind, FileGraphManifest, GodNodeMetric, GraphHealthReport,
    GraphHealthVerdict, GraphNodeKind, StructuralEdge, StructuralNode, SurprisingEdge,
};
use trustkit_core::use_cases::structural_graph_report::{
    compute_module_cohesion, render_graph_report,
};

fn make_node(id: &str, layer: &str) -> StructuralNode {
    StructuralNode::new(
        id,
        id,
        GraphNodeKind::CodeFile,
        format!("src/{id}.rs"),
        layer,
    )
}

fn make_edge(source: &str, target: &str) -> StructuralEdge {
    StructuralEdge::new(
        source,
        target,
        EdgeRelationKind::Imports,
        EdgeConfidence::Extracted,
        format!("src/{source}.rs"),
    )
}

fn empty_health_report(verdict: GraphHealthVerdict) -> GraphHealthReport {
    GraphHealthReport {
        total_nodes: 0,
        total_edges: 0,
        dangling_edges: Vec::new(),
        self_loop_edges: Vec::new(),
        collapsed_edges_count: 0,
        shrink_guard_triggered: false,
        god_nodes: Vec::new(),
        surprising_connections: Vec::new(),
        module_depth_metrics: Vec::new(),
        shallow_modules: Vec::new(),
        seam_classifications: Vec::new(),
        verdict,
    }
}

#[test]
fn test_render_graph_report_empty_graph_exact_markdown_format() {
    let health = empty_health_report(GraphHealthVerdict::Healthy);
    let report = render_graph_report(&[], &[], &health, &[], "2026-12-09T04:32:00Z");

    let expected = concat!(
        "# Structural Graph Report\n\n",
        "- Generated At: 2026-12-09T04:32:00Z\n",
        "- Total Nodes: 0\n",
        "- Total Edges: 0\n",
        "- Manifested Files: 0\n",
        "- Health Verdict: HEALTHY\n\n",
        "## God Nodes\n\n",
        "No God Nodes detected.\n\n",
        "## Surprising Connections\n\n",
        "No surprising connections detected.\n\n",
        "## Module Cohesion Scores\n\n",
        "No module cohesion data available.\n\n",
        "## Graph Health Audit\n\n",
        "- Total Nodes: 0\n",
        "- Total Edges: 0\n",
        "- Dangling Edges Count: 0\n",
        "- Self-Loop Edges Count: 0\n",
        "- Collapsed Edges Count: 0\n",
        "- Shrink-Guard Triggered: false\n",
        "- Audit Verdict: HEALTHY\n",
    );

    assert_eq!(report, expected);
    assert!(!report.contains("null"));
}

#[test]
fn test_render_graph_report_manifests_and_healthy_cohesion_tables() {
    let nodes = vec![
        make_node("core_a", "CORE"),
        make_node("core_b", "CORE"),
        make_node("cli_a", "CLI"),
        make_node("db_a", "DB"),
    ];
    let edges = vec![
        make_edge("core_a", "core_b"),
        make_edge("core_b", "core_a"),
        make_edge("cli_a", "core_a"),
        make_edge("db_a", "core_a"),
    ];
    let manifests = vec![
        FileGraphManifest::new("src/core_a.rs", "blake3_1", 1, "2026-12-09T04:30:00Z"),
        FileGraphManifest::new("src/core_b.rs", "blake3_2", 1, "2026-12-09T04:30:00Z"),
        FileGraphManifest::new("src/cli_a.rs", "blake3_3", 1, "2026-12-09T04:30:00Z"),
    ];
    let mut health = empty_health_report(GraphHealthVerdict::Healthy);
    health.total_nodes = nodes.len();
    health.total_edges = edges.len();

    let report = render_graph_report(&nodes, &edges, &health, &manifests, "2026-12-09T04:32:00Z");

    assert!(report.contains("- Total Nodes: 4\n"));
    assert!(report.contains("- Total Edges: 4\n"));
    assert!(report.contains("- Manifested Files: 3\n"));
    assert!(report.contains("- Health Verdict: HEALTHY\n"));
    assert!(report.contains("No God Nodes detected.\n"));
    assert!(report.contains("No surprising connections detected.\n"));

    let expected_cohesion_table = concat!(
        "## Module Cohesion Scores\n\n",
        "| Module / Layer | Internal Edges | Total Edges | Cohesion Ratio |\n",
        "| :--- | :--- | :--- | :--- |\n",
        "| CLI | 0 | 1 | 0.0000 |\n",
        "| CORE | 2 | 4 | 0.5000 |\n",
        "| DB | 0 | 1 | 0.0000 |\n",
    );
    assert!(
        report.contains(expected_cohesion_table),
        "Unexpected cohesion table in report:\n{report}"
    );
}

#[test]
fn test_render_graph_report_health_violations_god_nodes_and_surprising_edges() {
    let nodes = vec![
        make_node("hub", "CORE"),
        make_node("leaf_core", "CORE"),
        make_node("cli_cmd", "CLI"),
    ];
    let edges = vec![
        make_edge("hub", "leaf_core"),
        make_edge("cli_cmd", "hub"),
        make_edge("hub", "hub"),
        make_edge("hub", "missing_target"),
    ];
    let manifests = vec![
        FileGraphManifest::new("src/hub.rs", "digest_hub", 1, "2026-12-09T04:32:00Z"),
        FileGraphManifest::new("src/cli_cmd.rs", "digest_cli", 1, "2026-12-09T04:32:00Z"),
    ];

    let health = GraphHealthReport {
        total_nodes: 3,
        total_edges: 4,
        dangling_edges: vec![make_edge("hub", "missing_target")],
        self_loop_edges: vec![make_edge("hub", "hub")],
        collapsed_edges_count: 5,
        shrink_guard_triggered: false,
        god_nodes: vec![
            GodNodeMetric::new(
                "hub",
                2,
                3,
                vec!["leaf_core".to_string(), "cli_cmd".to_string()],
            ),
            GodNodeMetric::new("isolated_god", 0, 0, Vec::new()),
        ],
        surprising_connections: vec![
            SurprisingEdge::new(
                "cli_cmd",
                "hub",
                "CLI",
                "CORE",
                "direct internal call bypasses port",
            ),
            SurprisingEdge::new(
                "core_x",
                "db_y",
                "CORE",
                "DB",
                "domain layer depends on adapter",
            ),
        ],
        module_depth_metrics: Vec::new(),
        shallow_modules: Vec::new(),
        seam_classifications: Vec::new(),
        verdict: GraphHealthVerdict::DegradedWarning,
    };

    let report = render_graph_report(&nodes, &edges, &health, &manifests, "2026-12-09T05:00:00Z");

    assert!(report.contains("- Generated At: 2026-12-09T05:00:00Z\n"));
    assert!(report.contains("- Manifested Files: 2\n"));
    assert!(report.contains("- Health Verdict: DEGRADED_WARNING\n"));

    let expected_god_nodes = concat!(
        "## God Nodes\n\n",
        "| Node ID | In-Degree | Out-Degree | Total Degree | Coupled Neighbors |\n",
        "| :--- | :--- | :--- | :--- | :--- |\n",
        "| hub | 2 | 3 | 5 | leaf_core, cli_cmd |\n",
        "| isolated_god | 0 | 0 | 0 | none |\n",
    );
    assert!(
        report.contains(expected_god_nodes),
        "Unexpected God Nodes table:\n{report}"
    );

    let expected_surprising = concat!(
        "## Surprising Connections\n\n",
        "| Source | Target | Source Layer | Target Layer | Reason |\n",
        "| :--- | :--- | :--- | :--- | :--- |\n",
        "| cli_cmd | hub | CLI | CORE | direct internal call bypasses port |\n",
        "| core_x | db_y | CORE | DB | domain layer depends on adapter |\n",
    );
    assert!(
        report.contains(expected_surprising),
        "Unexpected Surprising Connections table:\n{report}"
    );

    let expected_audit = concat!(
        "## Graph Health Audit\n\n",
        "- Total Nodes: 3\n",
        "- Total Edges: 4\n",
        "- Dangling Edges Count: 1\n",
        "- Self-Loop Edges Count: 1\n",
        "- Collapsed Edges Count: 5\n",
        "- Shrink-Guard Triggered: false\n",
        "- Audit Verdict: DEGRADED_WARNING\n",
    );
    assert!(
        report.contains(expected_audit),
        "Unexpected Graph Health Audit section:\n{report}"
    );
}

#[test]
fn test_render_graph_report_shrink_blocked_and_health_count_divergence() {
    let nodes = vec![make_node("n1", "CORE")];
    let manifests = vec![FileGraphManifest::new(
        "src/n1.rs",
        "digest_n1",
        1,
        "2026-12-09T05:10:00Z",
    )];

    // Verify top summary uses slice lengths while Graph Health Audit uses health fields.
    let health = GraphHealthReport {
        total_nodes: 12,
        total_edges: 24,
        dangling_edges: vec![make_edge("n1", "ghost_1"), make_edge("n1", "ghost_2")],
        self_loop_edges: Vec::new(),
        collapsed_edges_count: 3,
        shrink_guard_triggered: true,
        god_nodes: Vec::new(),
        surprising_connections: Vec::new(),
        module_depth_metrics: Vec::new(),
        shallow_modules: Vec::new(),
        seam_classifications: Vec::new(),
        verdict: GraphHealthVerdict::ShrinkBlocked,
    };

    let report = render_graph_report(&nodes, &[], &health, &manifests, "2026-12-09T05:10:00Z");

    assert!(report.contains("- Total Nodes: 1\n"));
    assert!(report.contains("- Total Edges: 0\n"));
    assert!(report.contains("- Manifested Files: 1\n"));
    assert!(report.contains("- Health Verdict: SHRINK_BLOCKED\n"));
    assert!(report.contains("- Total Nodes: 12\n"));
    assert!(report.contains("- Total Edges: 24\n"));
    assert!(report.contains("- Dangling Edges Count: 2\n"));
    assert!(report.contains("- Collapsed Edges Count: 3\n"));
    assert!(report.contains("- Shrink-Guard Triggered: true\n"));
    assert!(report.contains("- Audit Verdict: SHRINK_BLOCKED\n"));
}

#[test]
fn test_render_graph_report_has_deterministic_section_order_and_zero_emojis() {
    let nodes = vec![make_node("a", "CORE"), make_node("b", "AST")];
    let edges = vec![make_edge("a", "b")];
    let mut health = empty_health_report(GraphHealthVerdict::Healthy);
    health.total_nodes = 2;
    health.total_edges = 1;

    let report = render_graph_report(&nodes, &edges, &health, &[], "2026-12-09T06:00:00Z");

    let header_idx = report.find("# Structural Graph Report").unwrap();
    let god_idx = report.find("## God Nodes").unwrap();
    let surp_idx = report.find("## Surprising Connections").unwrap();
    let cohesion_idx = report.find("## Module Cohesion Scores").unwrap();
    let audit_idx = report.find("## Graph Health Audit").unwrap();

    assert!(header_idx < god_idx);
    assert!(god_idx < surp_idx);
    assert!(surp_idx < cohesion_idx);
    assert!(cohesion_idx < audit_idx);

    assert!(
        !report.chars().any(|c| (c as u32) >= 0x1F300),
        "Generated report must not contain emojis"
    );
}

#[test]
fn test_compute_module_cohesion_empty_and_edgeless_graphs() {
    assert!(compute_module_cohesion(&[], &[]).is_empty());

    let nodes_without_edges = vec![make_node("a", "CORE"), make_node("b", "DB")];
    assert!(compute_module_cohesion(&nodes_without_edges, &[]).is_empty());
}

#[test]
fn test_compute_module_cohesion_handles_dangling_and_empty_layers() {
    let nodes = vec![
        make_node("core_1", "CORE"),
        make_node("empty_layer", ""),
        make_node("orch_1", "ORCH"),
    ];
    let edges = vec![
        // Fully dangling edge: neither endpoint exists in nodes -> ignored.
        make_edge("ghost_a", "ghost_b"),
        // Source known (CORE), target missing -> CORE total +1, internal +0.
        make_edge("core_1", "ghost_b"),
        // Source missing, target known (ORCH) -> ORCH total +1, internal +0.
        make_edge("ghost_a", "orch_1"),
        // Empty layer to empty layer -> ignored because layer is "".
        make_edge("empty_layer", "empty_layer"),
        // Known CORE to empty layer -> CORE total +1, internal +0.
        make_edge("core_1", "empty_layer"),
    ];

    let cohesion = compute_module_cohesion(&nodes, &edges);
    assert_eq!(cohesion.len(), 2);
    assert_eq!(cohesion.get("CORE"), Some(&(0, 2, 0.0)));
    assert_eq!(cohesion.get("ORCH"), Some(&(0, 1, 0.0)));
    assert!(!cohesion.contains_key(""));
}

#[test]
fn test_compute_module_cohesion_ratios_self_loops_and_alphabetical_ordering() {
    let nodes = vec![
        make_node("z1", "ZETA"),
        make_node("z2", "ZETA"),
        make_node("a1", "ALPHA"),
        make_node("a2", "ALPHA"),
        make_node("a3", "ALPHA"),
    ];
    let edges = vec![
        // ALPHA internal: 2 edges (including 1 self-loop)
        make_edge("a1", "a2"),
        make_edge("a2", "a2"),
        // Cross-layer: ALPHA -> ZETA (counts in both ALPHA and ZETA totals)
        make_edge("a3", "z1"),
        // ZETA internal: 1 edge
        make_edge("z1", "z2"),
    ];

    let cohesion = compute_module_cohesion(&nodes, &edges);
    let keys: Vec<&String> = cohesion.keys().collect();
    assert_eq!(keys, vec!["ALPHA", "ZETA"]);

    let (a_int, a_tot, a_ratio) = cohesion["ALPHA"];
    assert_eq!((a_int, a_tot), (2, 3));
    assert!((a_ratio - (2.0 / 3.0)).abs() < 1e-12);

    let (z_int, z_tot, z_ratio) = cohesion["ZETA"];
    assert_eq!((z_int, z_tot), (1, 2));
    assert!((z_ratio - 0.5).abs() < 1e-12);
}
