// Deep Modules (John Ousterhout) and Seam Classification (Michael Feathers) Domain Entities.
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModuleDepthClassification {
    Deep,
    Balanced,
    ShallowPassThrough,
}

impl ModuleDepthClassification {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Deep => "Deep",
            Self::Balanced => "Balanced",
            Self::ShallowPassThrough => "ShallowPassThrough",
        }
    }

    pub const fn is_shallow(&self) -> bool {
        matches!(self, Self::ShallowPassThrough)
    }

    pub const fn is_deep(&self) -> bool {
        matches!(self, Self::Deep)
    }

    pub fn from_str_label(label: &str) -> Self {
        match label.trim() {
            "Deep" | "DEEP" => Self::Deep,
            "ShallowPassThrough" | "SHALLOW_PASS_THROUGH" => Self::ShallowPassThrough,
            _ => Self::Balanced,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDepthMetric {
    pub file_path: String,
    pub public_surface_units: usize,
    pub internal_implementation_units: usize,
    pub depth_ratio_bps: u32,
    pub classification: ModuleDepthClassification,
    pub passes_deletion_test: bool,
}

impl ModuleDepthMetric {
    pub fn evaluate(
        file_path: impl Into<String>,
        public_surface_units: usize,
        internal_implementation_units: usize,
        single_delegate_pass_through: bool,
    ) -> Self {
        let ratio_bps = internal_implementation_units
            .saturating_mul(1_000)
            .checked_div(public_surface_units)
            .unwrap_or(if internal_implementation_units > 0 {
                10_000
            } else {
                1_000
            }) as u32;

        let (classification, passes_deletion_test) = if single_delegate_pass_through
            || (public_surface_units > 0 && internal_implementation_units <= public_surface_units)
        {
            (ModuleDepthClassification::ShallowPassThrough, false)
        } else if public_surface_units > 0
            && internal_implementation_units >= public_surface_units.saturating_mul(3)
        {
            (ModuleDepthClassification::Deep, true)
        } else {
            (ModuleDepthClassification::Balanced, true)
        };

        Self {
            file_path: file_path.into(),
            public_surface_units,
            internal_implementation_units,
            depth_ratio_bps: ratio_bps,
            classification,
            passes_deletion_test,
        }
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"file_path\":\"{}\",\"public_surface_units\":{},\"internal_implementation_units\":{},\"depth_ratio_bps\":{},\"classification\":\"{}\",\"passes_deletion_test\":{}}}",
            escape_json(&self.file_path),
            self.public_surface_units,
            self.internal_implementation_units,
            self.depth_ratio_bps,
            self.classification.as_str(),
            self.passes_deletion_test
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShallowModuleCandidate {
    pub file_path: String,
    pub affected_seam: String,
    pub public_surface_units: usize,
    pub internal_implementation_units: usize,
    pub deletion_test_justification: String,
    pub deepening_recommendation: String,
}

impl ShallowModuleCandidate {
    pub fn new(
        file_path: impl Into<String>,
        affected_seam: impl Into<String>,
        public_surface_units: usize,
        internal_implementation_units: usize,
        deletion_test_justification: impl Into<String>,
        deepening_recommendation: impl Into<String>,
    ) -> Self {
        Self {
            file_path: file_path.into(),
            affected_seam: affected_seam.into(),
            public_surface_units,
            internal_implementation_units,
            deletion_test_justification: deletion_test_justification.into(),
            deepening_recommendation: deepening_recommendation.into(),
        }
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"file_path\":\"{}\",\"affected_seam\":\"{}\",\"public_surface_units\":{},\"internal_implementation_units\":{},\"deletion_test_justification\":\"{}\",\"deepening_recommendation\":\"{}\"}}",
            escape_json(&self.file_path),
            escape_json(&self.affected_seam),
            self.public_surface_units,
            self.internal_implementation_units,
            escape_json(&self.deletion_test_justification),
            escape_json(&self.deepening_recommendation)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SeamKind {
    RealSeam,
    HypotheticalSeam,
}

impl SeamKind {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::RealSeam => "RealSeam",
            Self::HypotheticalSeam => "HypotheticalSeam",
        }
    }

    pub const fn is_real(&self) -> bool {
        matches!(self, Self::RealSeam)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeamClassification {
    pub seam_id: String,
    pub source_file: String,
    pub kind: SeamKind,
    pub connected_adapters: Vec<String>,
    pub adapter_count: usize,
    pub rationale: String,
}

impl SeamClassification {
    pub fn evaluate(
        seam_id: impl Into<String>,
        source_file: impl Into<String>,
        mut connected_adapters: Vec<String>,
    ) -> Self {
        connected_adapters.sort();
        connected_adapters.dedup();
        let adapter_count = connected_adapters.len();
        let (kind, rationale) = if adapter_count >= 2 {
            (
                SeamKind::RealSeam,
                format!(
                    "Validated RealSeam with {adapter_count} concrete adapters or test fakes connected"
                ),
            )
        } else {
            (
                SeamKind::HypotheticalSeam,
                format!(
                    "Speculative HypotheticalSeam with {adapter_count} adapter(s); consider collapsing into concrete module until second variation exists"
                ),
            )
        };

        Self {
            seam_id: seam_id.into(),
            source_file: source_file.into(),
            kind,
            connected_adapters,
            adapter_count,
            rationale,
        }
    }

    pub const fn classification_label(&self) -> &'static str {
        self.kind.as_str()
    }

    pub fn to_json(&self) -> String {
        let adapters_json: Vec<String> = self
            .connected_adapters
            .iter()
            .map(|a| format!("\"{}\"", escape_json(a)))
            .collect();
        format!(
            "{{\"seam_id\":\"{}\",\"source_file\":\"{}\",\"classification\":\"{}\",\"adapter_count\":{},\"connected_adapters\":[{}],\"rationale\":\"{}\"}}",
            escape_json(&self.seam_id),
            escape_json(&self.source_file),
            self.kind.as_str(),
            self.adapter_count,
            adapters_json.join(","),
            escape_json(&self.rationale)
        )
    }
}

fn escape_json(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_module_depth_classification_labels_and_predicates() {
        assert_eq!(ModuleDepthClassification::Deep.as_str(), "Deep");
        assert!(ModuleDepthClassification::Deep.is_deep());
        assert!(!ModuleDepthClassification::Deep.is_shallow());

        assert_eq!(ModuleDepthClassification::Balanced.as_str(), "Balanced");
        assert!(!ModuleDepthClassification::Balanced.is_deep());
        assert!(!ModuleDepthClassification::Balanced.is_shallow());

        assert_eq!(
            ModuleDepthClassification::ShallowPassThrough.as_str(),
            "ShallowPassThrough"
        );
        assert!(ModuleDepthClassification::ShallowPassThrough.is_shallow());
        assert!(!ModuleDepthClassification::ShallowPassThrough.is_deep());

        assert_eq!(
            ModuleDepthClassification::from_str_label(" Deep "),
            ModuleDepthClassification::Deep
        );
        assert_eq!(
            ModuleDepthClassification::from_str_label("DEEP"),
            ModuleDepthClassification::Deep
        );
        assert_eq!(
            ModuleDepthClassification::from_str_label("ShallowPassThrough"),
            ModuleDepthClassification::ShallowPassThrough
        );
        assert_eq!(
            ModuleDepthClassification::from_str_label("SHALLOW_PASS_THROUGH"),
            ModuleDepthClassification::ShallowPassThrough
        );
        assert_eq!(
            ModuleDepthClassification::from_str_label("unknown"),
            ModuleDepthClassification::Balanced
        );
    }

    #[test]
    fn test_module_depth_metric_evaluate_classifications_and_edge_cases() {
        let deep = ModuleDepthMetric::evaluate("src/deep.rs", 2, 6, false);
        assert_eq!(deep.depth_ratio_bps, 3_000);
        assert_eq!(deep.classification, ModuleDepthClassification::Deep);
        assert!(deep.passes_deletion_test);

        let balanced = ModuleDepthMetric::evaluate("src/balanced.rs", 2, 4, false);
        assert_eq!(balanced.depth_ratio_bps, 2_000);
        assert_eq!(balanced.classification, ModuleDepthClassification::Balanced);
        assert!(balanced.passes_deletion_test);

        let shallow_ratio = ModuleDepthMetric::evaluate("src/shallow.rs", 3, 3, false);
        assert_eq!(shallow_ratio.depth_ratio_bps, 1_000);
        assert_eq!(
            shallow_ratio.classification,
            ModuleDepthClassification::ShallowPassThrough
        );
        assert!(!shallow_ratio.passes_deletion_test);

        let shallow_delegate = ModuleDepthMetric::evaluate("src/delegate.rs", 1, 10, true);
        assert_eq!(shallow_delegate.depth_ratio_bps, 10_000);
        assert_eq!(
            shallow_delegate.classification,
            ModuleDepthClassification::ShallowPassThrough
        );
        assert!(!shallow_delegate.passes_deletion_test);

        let zero_surface_with_impl = ModuleDepthMetric::evaluate("src/internal.rs", 0, 5, false);
        assert_eq!(zero_surface_with_impl.depth_ratio_bps, 10_000);
        assert_eq!(
            zero_surface_with_impl.classification,
            ModuleDepthClassification::Balanced
        );
        assert!(zero_surface_with_impl.passes_deletion_test);

        let zero_both = ModuleDepthMetric::evaluate("src/empty.rs", 0, 0, false);
        assert_eq!(zero_both.depth_ratio_bps, 1_000);
        assert_eq!(
            zero_both.classification,
            ModuleDepthClassification::Balanced
        );
        assert!(zero_both.passes_deletion_test);
    }

    #[test]
    fn test_module_depth_metric_and_candidate_to_json_escapes_special_chars() {
        let metric = ModuleDepthMetric::evaluate("src/\"a\"\t\\b\n", 1, 3, false);
        let json = metric.to_json();
        assert_eq!(
            json,
            "{\"file_path\":\"src/\\\"a\\\"\\t\\\\b\\n\",\"public_surface_units\":1,\"internal_implementation_units\":3,\"depth_ratio_bps\":3000,\"classification\":\"Deep\",\"passes_deletion_test\":true}"
        );

        let candidate = ShallowModuleCandidate::new(
            "src/thin.rs",
            "seam_1",
            4,
            2,
            "Fails deletion\r\ntest",
            "Inline into \"caller\"",
        );
        assert_eq!(
            candidate.to_json(),
            "{\"file_path\":\"src/thin.rs\",\"affected_seam\":\"seam_1\",\"public_surface_units\":4,\"internal_implementation_units\":2,\"deletion_test_justification\":\"Fails deletion\\r\\ntest\",\"deepening_recommendation\":\"Inline into \\\"caller\\\"\"}"
        );
    }

    #[test]
    fn test_seam_classification_dedups_sorts_and_distinguishes_real_vs_hypothetical() {
        assert_eq!(SeamKind::RealSeam.as_str(), "RealSeam");
        assert!(SeamKind::RealSeam.is_real());
        assert_eq!(SeamKind::HypotheticalSeam.as_str(), "HypotheticalSeam");
        assert!(!SeamKind::HypotheticalSeam.is_real());

        let real = SeamClassification::evaluate(
            "storage_port",
            "src/ports.rs",
            vec![
                "sqlite".to_string(),
                "memory".to_string(),
                "sqlite".to_string(),
            ],
        );
        assert_eq!(real.kind, SeamKind::RealSeam);
        assert_eq!(real.classification_label(), "RealSeam");
        assert_eq!(real.adapter_count, 2);
        assert_eq!(
            real.connected_adapters,
            vec!["memory".to_string(), "sqlite".to_string()]
        );
        assert!(real.rationale.contains("2 concrete adapters"));
        assert_eq!(
            real.to_json(),
            "{\"seam_id\":\"storage_port\",\"source_file\":\"src/ports.rs\",\"classification\":\"RealSeam\",\"adapter_count\":2,\"connected_adapters\":[\"memory\",\"sqlite\"],\"rationale\":\"Validated RealSeam with 2 concrete adapters or test fakes connected\"}"
        );

        let hypothetical = SeamClassification::evaluate(
            "single_port",
            "src/ports.rs",
            vec!["only_one".to_string(), "only_one".to_string()],
        );
        assert_eq!(hypothetical.kind, SeamKind::HypotheticalSeam);
        assert_eq!(hypothetical.classification_label(), "HypotheticalSeam");
        assert_eq!(hypothetical.adapter_count, 1);
        assert!(hypothetical.rationale.contains("1 adapter(s)"));
    }
}
