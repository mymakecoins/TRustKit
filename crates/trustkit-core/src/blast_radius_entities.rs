// Blast Radius Domain Entities and Tiered Escalation Policy (RF-M6-01).
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlastRadiusTier {
    LocalizedPatch,
    CrossModuleFeature,
    ArchitecturalMutation,
}

impl BlastRadiusTier {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::LocalizedPatch => "LOCALIZED_PATCH",
            Self::CrossModuleFeature => "CROSS_MODULE_FEATURE",
            Self::ArchitecturalMutation => "ARCHITECTURAL_MUTATION",
        }
    }

    pub fn from_str_label(label: &str) -> Self {
        match label.trim().to_uppercase().as_str() {
            "ARCHITECTURAL_MUTATION" => Self::ArchitecturalMutation,
            "CROSS_MODULE_FEATURE" => Self::CrossModuleFeature,
            _ => Self::LocalizedPatch,
        }
    }

    pub const fn requires_high_effort_review(&self) -> bool {
        matches!(self, Self::ArchitecturalMutation)
    }

    pub const fn requires_mandatory_security_review(&self) -> bool {
        matches!(self, Self::ArchitecturalMutation)
    }

    pub const fn requires_explicit_human_confirmation(&self) -> bool {
        matches!(self, Self::ArchitecturalMutation)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlastRadiusEscalation {
    pub tier: BlastRadiusTier,
    pub review_effort: String,
    pub security_review_mandatory: bool,
    pub explicit_human_confirmation_required: bool,
    pub rationale: String,
}

impl BlastRadiusEscalation {
    pub fn from_tier(tier: BlastRadiusTier, rationale: impl Into<String>) -> Self {
        let review_effort = if tier.requires_high_effort_review() {
            "high".to_string()
        } else {
            "standard".to_string()
        };
        Self {
            tier,
            review_effort,
            security_review_mandatory: tier.requires_mandatory_security_review(),
            explicit_human_confirmation_required: tier.requires_explicit_human_confirmation(),
            rationale: rationale.into(),
        }
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"tier\":\"{}\",\"review_effort\":\"{}\",\"security_review_mandatory\":{},\"explicit_human_confirmation_required\":{},\"rationale\":\"{}\"}}",
            self.tier.as_str(),
            escape_json_str(&self.review_effort),
            self.security_review_mandatory,
            self.explicit_human_confirmation_required,
            escape_json_str(&self.rationale),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlastRadiusAssessment {
    pub tier: BlastRadiusTier,
    pub touched_nodes: Vec<String>,
    pub accumulated_fan_in: usize,
    pub altered_public_traits: Vec<String>,
    pub affected_god_nodes: Vec<String>,
    pub affected_crates: Vec<String>,
    pub touches_security_or_invariants: bool,
    pub escalation: BlastRadiusEscalation,
}

impl BlastRadiusAssessment {
    pub const HIGH_FAN_IN_THRESHOLD: usize = 10;

    pub fn evaluate(
        touched_nodes: Vec<String>,
        accumulated_fan_in: usize,
        altered_public_traits: Vec<String>,
        affected_god_nodes: Vec<String>,
        affected_crates: Vec<String>,
        touches_security_or_invariants: bool,
    ) -> Self {
        let mut reasons: Vec<&str> = Vec::new();
        if !altered_public_traits.is_empty() {
            reasons.push("altered public traits or port contracts");
        }
        if !affected_god_nodes.is_empty() {
            reasons.push("mutated high fan-in god nodes");
        }
        if touches_security_or_invariants {
            reasons.push("modified security or invariant policy");
        }
        if affected_crates.len() > 1 {
            reasons.push("impact spans multiple crates");
        }
        if accumulated_fan_in >= Self::HIGH_FAN_IN_THRESHOLD {
            reasons.push("accumulated fan-in exceeds threshold");
        }

        let tier = if !reasons.is_empty() {
            BlastRadiusTier::ArchitecturalMutation
        } else if touched_nodes.len() > 1 {
            reasons.push("changes span multiple modules without mutating public contracts");
            BlastRadiusTier::CrossModuleFeature
        } else {
            reasons.push("localized leaf module change with low fan-in");
            BlastRadiusTier::LocalizedPatch
        };

        let escalation = BlastRadiusEscalation::from_tier(tier, reasons.join("; "));
        Self {
            tier,
            touched_nodes,
            accumulated_fan_in,
            altered_public_traits,
            affected_god_nodes,
            affected_crates,
            touches_security_or_invariants,
            escalation,
        }
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"tier\":\"{}\",\"touched_nodes\":{},\"accumulated_fan_in\":{},\"altered_public_traits\":{},\"affected_god_nodes\":{},\"affected_crates\":{},\"touches_security_or_invariants\":{},\"escalation\":{}}}",
            self.tier.as_str(),
            json_str_vec(&self.touched_nodes),
            self.accumulated_fan_in,
            json_str_vec(&self.altered_public_traits),
            json_str_vec(&self.affected_god_nodes),
            json_str_vec(&self.affected_crates),
            self.touches_security_or_invariants,
            self.escalation.to_json(),
        )
    }
}

fn json_str_vec(items: &[String]) -> String {
    let quoted: Vec<String> = items
        .iter()
        .map(|s| format!("\"{}\"", escape_json_str(s)))
        .collect();
    format!("[{}]", quoted.join(","))
}

fn escape_json_str(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}
