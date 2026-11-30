// Unit tests for Structural Graph Domain Entities and Ports (TASK-001).
// Constitutional Principle III: Test-First & Anti-Cheat.
// Constitutional Principle I: Zero External Dependencies (std only).
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).

use super::*;
use crate::errors::DomainViolation;
use crate::ports::{StructuralGraphAnalyzerPort, StructuralGraphRepositoryPort};

struct InMemoryGraphRepository {
    nodes: std::sync::Mutex<Vec<StructuralNode>>,
    edges: std::sync::Mutex<Vec<StructuralEdge>>,
    manifests: std::sync::Mutex<Vec<FileGraphManifest>>,
}

impl InMemoryGraphRepository {
    fn new() -> Self {
        Self {
            nodes: std::sync::Mutex::new(Vec::new()),
            edges: std::sync::Mutex::new(Vec::new()),
            manifests: std::sync::Mutex::new(Vec::new()),
        }
    }
}

impl StructuralGraphRepositoryPort for InMemoryGraphRepository {
    fn detect_changed_files(
        &self,
        current_manifests: &[FileGraphManifest],
    ) -> Result<Vec<String>, DomainViolation> {
        let existing = self.manifests.lock().unwrap();
        let mut changed = Vec::new();
        for manifest in current_manifests {
            let unchanged = existing.iter().any(|m| {
                m.file_path == manifest.file_path && m.blake3_digest == manifest.blake3_digest
            });
            if !unchanged {
                changed.push(manifest.file_path.clone());
            }
        }
        Ok(changed)
    }

    fn save_graph_snapshot(
        &self,
        nodes: &[StructuralNode],
        edges: &[StructuralEdge],
        manifests: &[FileGraphManifest],
        force: bool,
    ) -> Result<GraphHealthVerdict, DomainViolation> {
        let mut nodes_guard = self.nodes.lock().unwrap();
        if !force && nodes.len() < nodes_guard.len() {
            return Ok(GraphHealthVerdict::ShrinkBlocked);
        }
        *nodes_guard = nodes.to_vec();
        *self.edges.lock().unwrap() = edges.to_vec();
        *self.manifests.lock().unwrap() = manifests.to_vec();
        Ok(GraphHealthVerdict::Healthy)
    }

    fn load_nodes(&self) -> Result<Vec<StructuralNode>, DomainViolation> {
        Ok(self.nodes.lock().unwrap().clone())
    }

    fn load_edges(&self) -> Result<Vec<StructuralEdge>, DomainViolation> {
        Ok(self.edges.lock().unwrap().clone())
    }

    fn load_manifests(&self) -> Result<Vec<FileGraphManifest>, DomainViolation> {
        Ok(self.manifests.lock().unwrap().clone())
    }
}

struct MockGraphAnalyzer;

impl StructuralGraphAnalyzerPort for MockGraphAnalyzer {
    fn audit_graph_health(
        &self,
        nodes: &[StructuralNode],
        edges: &[StructuralEdge],
        _top_god_nodes: usize,
    ) -> Result<GraphHealthReport, DomainViolation> {
        let mut self_loops = Vec::new();
        for edge in edges {
            if edge.source_id == edge.target_id {
                self_loops.push(edge.clone());
            }
        }
        let verdict = if self_loops.is_empty() {
            GraphHealthVerdict::Healthy
        } else {
            GraphHealthVerdict::DegradedWarning
        };
        Ok(GraphHealthReport {
            total_nodes: nodes.len(),
            total_edges: edges.len(),
            dangling_edges: Vec::new(),
            self_loop_edges: self_loops,
            collapsed_edges_count: 0,
            shrink_guard_triggered: false,
            god_nodes: Vec::new(),
            surprising_connections: Vec::new(),
            module_depth_metrics: Vec::new(),
            shallow_modules: Vec::new(),
            seam_classifications: Vec::new(),
            verdict,
        })
    }

    fn find_shortest_path(
        &self,
        _nodes: &[StructuralNode],
        edges: &[StructuralEdge],
        source_id: &str,
        target_id: &str,
    ) -> Result<ShortestPathOutcome, DomainViolation> {
        if edges
            .iter()
            .any(|e| e.source_id == source_id && e.target_id == target_id)
        {
            Ok(ShortestPathOutcome::PathFound(vec![
                source_id.to_string(),
                target_id.to_string(),
            ]))
        } else {
            Ok(ShortestPathOutcome::NoPathConnected)
        }
    }

    fn slice_graph_context(
        &self,
        _nodes: &[StructuralNode],
        edges: &[StructuralEdge],
        root_file: &str,
        _mode: TraversalMode,
        _max_hops: usize,
        _max_line_budget: usize,
    ) -> Result<GraphTraversalOutcome, DomainViolation> {
        if root_file.is_empty() {
            return Ok(GraphTraversalOutcome::EmptyGraphSlice);
        }
        Ok(GraphTraversalOutcome::VisitedSlice(GraphContextSlice {
            sliced_content: format!("// slice for {root_file}"),
            visited_nodes: vec![root_file.to_string()],
            traversed_edges: edges.to_vec(),
            consumed_lines: 1,
        }))
    }
}

#[test]
fn test_structural_edge_confidence_classifications_preserve_metadata_without_nulls() {
    let extracted = StructuralEdge::new(
        "crates/trustkit-ast/src/lib.rs",
        "crates/trustkit-core/src/ports.rs",
        EdgeRelationKind::Imports,
        EdgeConfidence::Extracted,
        "crates/trustkit-ast/src/lib.rs",
    );
    let inferred = StructuralEdge::new(
        "crates/trustkit-cli/src/main.rs",
        "crates/trustkit-cli/src/bootstrap.rs",
        EdgeRelationKind::ReferencesSymbol,
        EdgeConfidence::Inferred,
        "crates/trustkit-cli/src/main.rs",
    );
    let ambiguous = StructuralEdge::new(
        "specs/006/spec.md",
        "adrs/unknown-target",
        EdgeRelationKind::WikiLinksTo,
        EdgeConfidence::Ambiguous,
        "specs/006/spec.md",
    );

    assert_eq!(extracted.confidence, EdgeConfidence::Extracted);
    assert_eq!(extracted.confidence.as_str(), "EXTRACTED");
    assert_eq!(inferred.confidence, EdgeConfidence::Inferred);
    assert_eq!(inferred.confidence.as_str(), "INFERRED");
    assert_eq!(ambiguous.confidence, EdgeConfidence::Ambiguous);
    assert_eq!(ambiguous.confidence.as_str(), "AMBIGUOUS");
    assert!(extracted.confidence.priority_weight() > inferred.confidence.priority_weight());
    assert!(inferred.confidence.priority_weight() > ambiguous.confidence.priority_weight());

    for edge in [&extracted, &inferred, &ambiguous] {
        let json = edge.to_json();
        assert!(!json.contains("null"));
        assert!(json.contains(edge.confidence.as_str()));
        assert!(json.contains(edge.relation.as_str()));
        assert!(json.contains(&edge.source_file));
    }
}

#[test]
fn test_shortest_path_outcome_no_path_connected_serializes_with_empty_array_and_no_null() {
    let disconnected = ShortestPathOutcome::from_path(vec![]);
    assert_eq!(disconnected, ShortestPathOutcome::NoPathConnected);
    assert!(!disconnected.is_connected());
    assert_eq!(disconnected.as_slice().len(), 0);
    assert_eq!(disconnected.variant_label(), "NO_PATH_CONNECTED");
    assert_eq!(disconnected.as_json_array(), "[]");

    let json = disconnected.to_json();
    assert!(json.contains("\"outcome\":\"NO_PATH_CONNECTED\""));
    assert!(json.contains("\"path\":[]"));
    assert!(!json.contains("null"));

    let connected = ShortestPathOutcome::from_path(vec![
        "node_a".to_string(),
        "node_b".to_string(),
        "node_c".to_string(),
    ]);
    assert!(connected.is_connected());
    assert_eq!(connected.variant_label(), "PATH_FOUND");
    assert_eq!(connected.as_slice().len(), 3);
    assert!(!connected.to_json().contains("null"));
}

#[test]
fn test_graph_traversal_outcome_and_health_report_zero_null_invariants() {
    let empty_slice = GraphTraversalOutcome::EmptyGraphSlice;
    assert!(empty_slice.is_empty());
    assert_eq!(empty_slice.variant_label(), "EMPTY_GRAPH_SLICE");
    let empty_json = empty_slice.to_json();
    assert!(empty_json.contains("\"outcome\":\"EMPTY_GRAPH_SLICE\""));
    assert!(empty_json.contains("\"visited_nodes\":[]"));
    assert!(!empty_json.contains("null"));

    let god_node = GodNodeMetric::new(
        "crates/trustkit-core/src/ports.rs",
        14,
        2,
        vec!["crates/trustkit-ast/src/lib.rs".to_string()],
    );
    assert_eq!(god_node.total_degree, 16);
    assert!(!god_node.to_json().contains("null"));

    let surprising = SurprisingEdge::new(
        "crates/trustkit-core/src/bad.rs",
        "crates/trustkit-db/src/lib.rs",
        "CORE",
        "DB",
        "Core domain must not depend on database adapter",
    );
    assert!(!surprising.to_json().contains("null"));

    let report = GraphHealthReport {
        total_nodes: 12,
        total_edges: 20,
        dangling_edges: vec![],
        self_loop_edges: vec![],
        collapsed_edges_count: 1,
        shrink_guard_triggered: false,
        god_nodes: vec![god_node],
        surprising_connections: vec![surprising],
        module_depth_metrics: vec![],
        shallow_modules: vec![],
        seam_classifications: vec![],
        verdict: GraphHealthVerdict::DegradedWarning,
    };
    let report_json = report.to_json();
    assert!(report_json.contains("\"verdict\":\"DEGRADED_WARNING\""));
    assert!(!report_json.contains("null"));
}

#[test]
fn test_structural_graph_repository_and_analyzer_ports_contract() {
    let repo = InMemoryGraphRepository::new();
    let analyzer = MockGraphAnalyzer;

    let node_a = StructuralNode::new(
        "crates/trustkit-core/src/ports.rs",
        "ports.rs",
        GraphNodeKind::CodeFile,
        "crates/trustkit-core/src/ports.rs",
        "CORE",
    );
    let node_b = StructuralNode::new(
        "crates/trustkit-ast/src/lib.rs",
        "lib.rs",
        GraphNodeKind::CodeFile,
        "crates/trustkit-ast/src/lib.rs",
        "AST",
    );
    let edge = StructuralEdge::new(
        "crates/trustkit-ast/src/lib.rs",
        "crates/trustkit-core/src/ports.rs",
        EdgeRelationKind::Imports,
        EdgeConfidence::Extracted,
        "crates/trustkit-ast/src/lib.rs",
    );
    let manifest = FileGraphManifest::new(
        "crates/trustkit-core/src/ports.rs",
        "blake3_hash_ports",
        1,
        "2026-10-29T22:00:00Z",
    );

    let verdict = repo
        .save_graph_snapshot(
            &[node_a.clone(), node_b.clone()],
            std::slice::from_ref(&edge),
            std::slice::from_ref(&manifest),
            false,
        )
        .expect("initial snapshot should succeed");
    assert_eq!(verdict, GraphHealthVerdict::Healthy);

    let shrink_verdict = repo
        .save_graph_snapshot(std::slice::from_ref(&node_a), &[], &[manifest], false)
        .expect("shrink check should return verdict");
    assert_eq!(shrink_verdict, GraphHealthVerdict::ShrinkBlocked);
    assert_eq!(repo.load_nodes().unwrap().len(), 2);

    let path_res = analyzer
        .find_shortest_path(
            &[node_a, node_b],
            &[edge],
            "crates/trustkit-ast/src/lib.rs",
            "crates/trustkit-core/src/ports.rs",
        )
        .expect("path query should succeed");
    assert!(path_res.is_connected());
}

#[test]
fn test_module_depth_metric_classifies_deep_balanced_and_shallow_pass_through_without_null() {
    let deep =
        ModuleDepthMetric::evaluate("crates/trustkit-db/src/sqlite_adapter.rs", 2, 18, false);
    assert_eq!(deep.classification, ModuleDepthClassification::Deep);
    assert_eq!(deep.classification.as_str(), "Deep");
    assert!(deep.passes_deletion_test);
    assert!(!deep.to_json().contains("null"));

    let balanced = ModuleDepthMetric::evaluate("crates/trustkit-core/src/entities.rs", 4, 8, false);
    assert_eq!(balanced.classification, ModuleDepthClassification::Balanced);
    assert_eq!(balanced.classification.as_str(), "Balanced");
    assert!(balanced.passes_deletion_test);
    assert!(!balanced.to_json().contains("null"));

    let shallow =
        ModuleDepthMetric::evaluate("crates/trustkit-cli/src/pass_through.rs", 5, 3, true);
    assert_eq!(
        shallow.classification,
        ModuleDepthClassification::ShallowPassThrough
    );
    assert_eq!(shallow.classification.as_str(), "ShallowPassThrough");
    assert!(!shallow.passes_deletion_test);
    let shallow_json = shallow.to_json();
    assert!(!shallow_json.contains("null"));
    assert!(shallow_json.contains("\"classification\":\"ShallowPassThrough\""));
}

#[test]
fn test_shallow_module_candidate_and_seam_classification_null_free_serialization() {
    let candidate = ShallowModuleCandidate::new(
        "crates/trustkit-cli/src/thin_wrapper.rs",
        "ThinWrapperPort",
        4,
        2,
        "Interface complexity equals implementation; pure pass-through delegation",
        "Inline wrapper into caller or merge into concrete adapter to deepen module",
    );
    let cand_json = candidate.to_json();
    assert!(!cand_json.contains("null"));
    assert!(cand_json.contains("thin_wrapper.rs"));
    assert!(cand_json.contains("ThinWrapperPort"));

    let real_seam = SeamClassification::evaluate(
        "CycleEvidenceRepositoryPort",
        "crates/trustkit-core/src/ports.rs",
        vec![
            "SqliteWalRepositoryAdapter".to_string(),
            "InMemoryCycleRepo".to_string(),
        ],
    );
    assert_eq!(real_seam.kind, SeamKind::RealSeam);
    assert_eq!(real_seam.classification_label(), "RealSeam");
    assert_eq!(real_seam.adapter_count, 2);
    assert!(!real_seam.to_json().contains("null"));

    let hypothetical_seam = SeamClassification::evaluate(
        "SingleUseSpeculativePort",
        "crates/trustkit-core/src/ports.rs",
        vec!["OnlyConcreteAdapter".to_string()],
    );
    assert_eq!(hypothetical_seam.kind, SeamKind::HypotheticalSeam);
    assert_eq!(hypothetical_seam.classification_label(), "HypotheticalSeam");
    assert_eq!(hypothetical_seam.adapter_count, 1);
    assert!(!hypothetical_seam.to_json().contains("null"));
}

#[test]
fn test_blast_radius_tier_classification_and_escalation_policy_rf_m6_01() {
    use crate::entities::{CliSecurityReviewFlag, SecurityReviewDecision, SecurityReviewMode};
    use crate::security_review_policy::{
        SecurityReviewPolicyConfig, resolve_security_review_decision_with_blast_radius,
    };

    let localized = BlastRadiusAssessment::evaluate(
        vec!["crates/trustkit-core/src/osc7501_encoder.rs".to_string()],
        2,
        vec![],
        vec![],
        vec!["trustkit-core".to_string()],
        false,
    );
    assert_eq!(localized.tier, BlastRadiusTier::LocalizedPatch);
    assert_eq!(localized.tier.as_str(), "LOCALIZED_PATCH");
    assert_eq!(localized.escalation.review_effort, "standard");
    assert!(!localized.escalation.security_review_mandatory);
    assert!(!localized.escalation.explicit_human_confirmation_required);
    assert!(!localized.to_json().contains("null"));

    let cross_module = BlastRadiusAssessment::evaluate(
        vec![
            "crates/trustkit-core/src/a.rs".to_string(),
            "crates/trustkit-core/src/b.rs".to_string(),
        ],
        4,
        vec![],
        vec![],
        vec!["trustkit-core".to_string()],
        false,
    );
    assert_eq!(cross_module.tier, BlastRadiusTier::CrossModuleFeature);
    assert_eq!(cross_module.tier.as_str(), "CROSS_MODULE_FEATURE");
    assert_eq!(cross_module.escalation.review_effort, "standard");
    assert!(!cross_module.escalation.security_review_mandatory);
    assert!(!cross_module.to_json().contains("null"));

    let architectural = BlastRadiusAssessment::evaluate(
        vec!["crates/trustkit-core/src/ports.rs".to_string()],
        14,
        vec!["CycleEvidenceRepositoryPort".to_string()],
        vec!["crates/trustkit-core/src/ports.rs".to_string()],
        vec!["trustkit-core".to_string()],
        false,
    );
    assert_eq!(architectural.tier, BlastRadiusTier::ArchitecturalMutation);
    assert_eq!(architectural.tier.as_str(), "ARCHITECTURAL_MUTATION");
    assert_eq!(architectural.escalation.review_effort, "high");
    assert!(architectural.escalation.security_review_mandatory);
    assert!(
        architectural
            .escalation
            .explicit_human_confirmation_required
    );
    let arch_json = architectural.to_json();
    assert!(arch_json.contains("\"tier\":\"ARCHITECTURAL_MUTATION\""));
    assert!(arch_json.contains("\"review_effort\":\"high\""));
    assert!(!arch_json.contains("null"));

    let prompt_policy = SecurityReviewPolicyConfig::new(SecurityReviewMode::Prompt, 8)
        .expect("valid prompt policy");
    let escalated_decision = resolve_security_review_decision_with_blast_radius(
        CliSecurityReviewFlag::Unspecified,
        &prompt_policy,
        architectural.tier,
        false,
        true,
    );
    assert_eq!(escalated_decision, SecurityReviewDecision::Execute);

    let localized_decision = resolve_security_review_decision_with_blast_radius(
        CliSecurityReviewFlag::Unspecified,
        &prompt_policy,
        localized.tier,
        false,
        true,
    );
    assert!(matches!(
        localized_decision,
        SecurityReviewDecision::Skip { .. }
    ));

    let roundtrip = BlastRadiusTier::from_str_label(architectural.tier.as_str());
    assert_eq!(roundtrip, BlastRadiusTier::ArchitecturalMutation);
}
