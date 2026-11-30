// Cross-vendor consensus policy for multi-provider semantic review (RF-M4-01).
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).

use std::collections::BTreeSet;

use crate::errors::DomainViolation;

/// A single provider/vendor vote in a cross-vendor semantic review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VendorReviewVote {
    pub vendor: String,
    pub model_id: String,
    pub approved: bool,
    pub confidence: u8,
    pub rationale: String,
}

impl VendorReviewVote {
    /// Returns the normalized (trimmed, lowercase) vendor identifier.
    pub fn normalized_vendor(&self) -> String {
        self.vendor.trim().to_lowercase()
    }
}

/// Typed outcome of evaluating a set of vendor votes against `CrossVendorConsensusPolicy`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CrossVendorConsensusOutcome {
    Approved {
        distinct_vendors: usize,
        approvals: usize,
        total_votes: usize,
    },
    Rejected {
        approvals: usize,
        rejections: usize,
        total_votes: usize,
        reason: String,
    },
    InsufficientVendorDiversity {
        distinct_vendors: usize,
        required_vendors: usize,
    },
    InsufficientConfidence {
        low_confidence_vendors: Vec<String>,
        min_confidence: u8,
    },
}

impl CrossVendorConsensusOutcome {
    /// Returns `true` only when cross-vendor consensus was reached and approved.
    pub const fn is_approved(&self) -> bool {
        matches!(self, Self::Approved { .. })
    }

    /// Returns a deterministic status label for reporting without null values.
    pub const fn status_label(&self) -> &'static str {
        match self {
            Self::Approved { .. } => "APPROVED",
            Self::Rejected { .. } => "REJECTED",
            Self::InsufficientVendorDiversity { .. } => "INSUFFICIENT_VENDOR_DIVERSITY",
            Self::InsufficientConfidence { .. } => "INSUFFICIENT_CONFIDENCE",
        }
    }
}

/// Policy enforcing multi-vendor diversity, confidence floor, and agreement ratio (RF-M4-01).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrossVendorConsensusPolicy {
    pub min_distinct_vendors: usize,
    pub min_agreement_percent: u8,
    pub min_confidence: u8,
}

impl Default for CrossVendorConsensusPolicy {
    fn default() -> Self {
        Self {
            min_distinct_vendors: 2,
            min_agreement_percent: 100,
            min_confidence: 8,
        }
    }
}

impl CrossVendorConsensusPolicy {
    /// Constructs a validated `CrossVendorConsensusPolicy`.
    pub fn new(
        min_distinct_vendors: usize,
        min_agreement_percent: u8,
        min_confidence: u8,
    ) -> Result<Self, DomainViolation> {
        if min_distinct_vendors < 2 {
            return Err(DomainViolation::AstIntegrityOrInvariantViolation {
                invariant_id: "RF-M4-01".to_string(),
                intercepted_command: "cross_vendor_consensus_policy".to_string(),
                reason: format!(
                    "min_distinct_vendors ({min_distinct_vendors}) must be at least 2 for cross-vendor consensus"
                ),
                remediation: "Set min_distinct_vendors >= 2.".to_string(),
            });
        }
        if !(1..=100).contains(&min_agreement_percent) {
            return Err(DomainViolation::AstIntegrityOrInvariantViolation {
                invariant_id: "RF-M4-01".to_string(),
                intercepted_command: "cross_vendor_consensus_policy".to_string(),
                reason: format!(
                    "min_agreement_percent ({min_agreement_percent}) must be between 1 and 100"
                ),
                remediation: "Set min_agreement_percent within 1..=100.".to_string(),
            });
        }
        if !(1..=10).contains(&min_confidence) {
            return Err(DomainViolation::AstIntegrityOrInvariantViolation {
                invariant_id: "RF-M4-01".to_string(),
                intercepted_command: "cross_vendor_consensus_policy".to_string(),
                reason: format!("min_confidence ({min_confidence}) must be between 1 and 10"),
                remediation: "Set min_confidence within 1..=10.".to_string(),
            });
        }
        Ok(Self {
            min_distinct_vendors,
            min_agreement_percent,
            min_confidence,
        })
    }

    /// Evaluates vendor review votes deterministically against the configured policy.
    pub fn evaluate(&self, votes: &[VendorReviewVote]) -> CrossVendorConsensusOutcome {
        let mut distinct_vendors = BTreeSet::new();
        let mut valid_votes = Vec::new();

        for vote in votes {
            let vendor = vote.normalized_vendor();
            if !vendor.is_empty() {
                distinct_vendors.insert(vendor);
                valid_votes.push(vote);
            }
        }

        if distinct_vendors.len() < self.min_distinct_vendors {
            return CrossVendorConsensusOutcome::InsufficientVendorDiversity {
                distinct_vendors: distinct_vendors.len(),
                required_vendors: self.min_distinct_vendors,
            };
        }

        let low_confidence_vendors: Vec<String> = valid_votes
            .iter()
            .filter(|v| v.confidence < self.min_confidence)
            .map(|v| v.normalized_vendor())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        if !low_confidence_vendors.is_empty() {
            return CrossVendorConsensusOutcome::InsufficientConfidence {
                low_confidence_vendors,
                min_confidence: self.min_confidence,
            };
        }

        let total_votes = valid_votes.len();
        let approvals = valid_votes.iter().filter(|v| v.approved).count();
        let rejections = total_votes.saturating_sub(approvals);

        if approvals.saturating_mul(100)
            >= total_votes.saturating_mul(self.min_agreement_percent as usize)
        {
            CrossVendorConsensusOutcome::Approved {
                distinct_vendors: distinct_vendors.len(),
                approvals,
                total_votes,
            }
        } else {
            CrossVendorConsensusOutcome::Rejected {
                approvals,
                rejections,
                total_votes,
                reason: format!(
                    "Approval ratio ({approvals}/{total_votes}) below required {}%",
                    self.min_agreement_percent
                ),
            }
        }
    }
}
