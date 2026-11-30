use super::*;

#[test]
fn test_effort_level_parsing_and_caps() {
    assert_eq!(
        CodeReviewEffortLevel::from_str_case_insensitive("low"),
        Some(CodeReviewEffortLevel::Low)
    );
    assert_eq!(
        CodeReviewEffortLevel::from_str_case_insensitive("MEDIUM"),
        Some(CodeReviewEffortLevel::Medium)
    );
    assert_eq!(
        CodeReviewEffortLevel::from_str_case_insensitive("high"),
        Some(CodeReviewEffortLevel::High)
    );
    assert_eq!(
        CodeReviewEffortLevel::from_str_case_insensitive("max"),
        Some(CodeReviewEffortLevel::Max)
    );
    assert_eq!(
        CodeReviewEffortLevel::from_str_case_insensitive("invalid"),
        None
    );

    assert_eq!(CodeReviewEffortLevel::Low.default_max_findings(), 4);
    assert_eq!(CodeReviewEffortLevel::Medium.default_max_findings(), 8);
    assert_eq!(CodeReviewEffortLevel::High.default_max_findings(), 10);
    assert_eq!(CodeReviewEffortLevel::Max.default_max_findings(), 15);
}

#[test]
fn test_security_review_verdict_skipped_preserves_typed_reason_without_null() {
    let verdict = SecurityReviewVerdict::SkippedByDeveloper {
        reason: SecuritySkipReason::DeveloperPromptOptOut,
    };

    assert!(verdict.is_pass_or_skipped());
    assert_eq!(
        verdict.report_status_line(),
        "SKIPPED (Opt-out pelo desenvolvedor)"
    );
    match verdict {
        SecurityReviewVerdict::SkippedByDeveloper { reason } => {
            assert_eq!(reason, SecuritySkipReason::DeveloperPromptOptOut);
            assert_eq!(reason.as_str(), "DEVELOPER_PROMPT_OPT_OUT");
        }
        other => panic!("Expected SkippedByDeveloper, got {other:?}"),
    }
}

#[test]
fn test_semantic_finding_confidence_threshold_and_priority() {
    let finding = SemanticReviewFinding {
        file: "src/db.rs".to_string(),
        line: 42,
        severity: ReviewSeverity::High,
        category_or_angle: ReviewAngle::LogicCorrectness.as_str().to_string(),
        confidence: 9,
        summary: "Off-by-one boundary error".to_string(),
        scenario: "When slice is empty, index 0 panics".to_string(),
        recommendation: "Use .first() instead of direct index".to_string(),
    };

    assert!(finding.meets_confidence_threshold(8));
    assert!(!finding.meets_confidence_threshold(10));
    assert!(finding.is_correctness_priority());
}

#[test]
fn test_security_review_verdict_vulnerabilities_detected_report_line() {
    let finding = SemanticReviewFinding {
        file: "src/query.rs".to_string(),
        line: 15,
        severity: ReviewSeverity::High,
        category_or_angle: AppSecCategory::InputValidationInjection
            .as_str()
            .to_string(),
        confidence: 9,
        summary: "SQL injection on filter param".to_string(),
        scenario: "Unsanitized input concatenated into SQL query".to_string(),
        recommendation: "Use parameterized rusqlite::params! macro".to_string(),
    };
    let verdict = SecurityReviewVerdict::VulnerabilitiesDetected {
        findings: vec![finding],
    };

    assert!(!verdict.is_pass_or_skipped());
    assert_eq!(
        verdict.report_status_line(),
        "FAIL (1 vulnerabilidades detectadas)"
    );
}

fn make_vote(vendor: &str, approved: bool, confidence: u8) -> VendorReviewVote {
    VendorReviewVote {
        vendor: vendor.to_string(),
        model_id: format!("{vendor}-default"),
        approved,
        confidence,
        rationale: "Verified against domain invariants".to_string(),
    }
}

#[test]
fn test_task_001_red_phase_contract() {
    // Criterios: "Implementacao de CrossVendorConsensusPolicy (RF-M4-01)"
    let policy = CrossVendorConsensusPolicy::default();
    assert_eq!(policy.min_distinct_vendors, 2);
    assert_eq!(policy.min_agreement_percent, 100);
    assert_eq!(policy.min_confidence, 8);

    let votes = vec![
        make_vote("anthropic", true, 9),
        make_vote("google", true, 9),
    ];
    let outcome = policy.evaluate(&votes);
    assert!(outcome.is_approved());
    assert_eq!(outcome.status_label(), "APPROVED");
    assert_eq!(
        outcome,
        CrossVendorConsensusOutcome::Approved {
            distinct_vendors: 2,
            approvals: 2,
            total_votes: 2,
        }
    );
}

#[test]
fn test_cross_vendor_consensus_policy_validation_rejects_invalid_bounds() {
    assert!(CrossVendorConsensusPolicy::new(1, 100, 8).is_err());
    assert!(CrossVendorConsensusPolicy::new(2, 0, 8).is_err());
    assert!(CrossVendorConsensusPolicy::new(2, 101, 8).is_err());
    assert!(CrossVendorConsensusPolicy::new(2, 100, 0).is_err());
    assert!(CrossVendorConsensusPolicy::new(2, 100, 11).is_err());

    let valid = CrossVendorConsensusPolicy::new(3, 67, 8).expect("valid policy");
    assert_eq!(valid.min_distinct_vendors, 3);
    assert_eq!(valid.min_agreement_percent, 67);
    assert_eq!(valid.min_confidence, 8);
}

#[test]
fn test_cross_vendor_consensus_requires_distinct_vendors_case_insensitive() {
    let policy = CrossVendorConsensusPolicy::default();
    let single_vendor_votes = vec![
        make_vote("Anthropic", true, 9),
        make_vote("  anthropic ", true, 10),
        make_vote("", true, 10),
    ];

    let outcome = policy.evaluate(&single_vendor_votes);
    assert!(!outcome.is_approved());
    assert_eq!(outcome.status_label(), "INSUFFICIENT_VENDOR_DIVERSITY");
    assert_eq!(
        outcome,
        CrossVendorConsensusOutcome::InsufficientVendorDiversity {
            distinct_vendors: 1,
            required_vendors: 2,
        }
    );
}

#[test]
fn test_cross_vendor_consensus_enforces_confidence_floor_and_agreement_ratio() {
    let policy = CrossVendorConsensusPolicy::default();
    let low_conf_votes = vec![
        make_vote("anthropic", true, 7),
        make_vote("google", true, 9),
    ];
    let low_conf_outcome = policy.evaluate(&low_conf_votes);
    assert!(!low_conf_outcome.is_approved());
    assert_eq!(low_conf_outcome.status_label(), "INSUFFICIENT_CONFIDENCE");
    assert_eq!(
        low_conf_outcome,
        CrossVendorConsensusOutcome::InsufficientConfidence {
            low_confidence_vendors: vec!["anthropic".to_string()],
            min_confidence: 8,
        }
    );

    let split_votes = vec![
        make_vote("anthropic", true, 9),
        make_vote("google", false, 9),
    ];
    let rejected = policy.evaluate(&split_votes);
    assert!(!rejected.is_approved());
    assert_eq!(rejected.status_label(), "REJECTED");

    let majority_policy = CrossVendorConsensusPolicy::new(2, 50, 8).expect("valid majority");
    assert!(majority_policy.evaluate(&split_votes).is_approved());
}
