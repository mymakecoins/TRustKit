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

#[test]
fn test_cross_vendor_consensus_policy_rejects_same_vendor_reviewer_when_enforced() {
    let policy = CrossVendorConsensusPolicy {
        builder_family: ModelVendorFamily::Claude,
        reviewer_families: vec![ModelVendorFamily::Claude, ModelVendorFamily::Gemini],
        enforce_heterogeneous_vendors: true,
    };

    let result = policy.validate_heterogeneity();
    assert!(result.is_err());
}

#[test]
fn test_cross_vendor_consensus_policy_accepts_distinct_reviewer_families() {
    let policy = CrossVendorConsensusPolicy {
        builder_family: ModelVendorFamily::Claude,
        reviewer_families: vec![ModelVendorFamily::Gemini, ModelVendorFamily::Codex],
        enforce_heterogeneous_vendors: true,
    };

    assert!(policy.validate_heterogeneity().is_ok());
    assert_eq!(
        ModelVendorFamily::from_agent_name("agy"),
        ModelVendorFamily::Antigravity
    );
    assert_eq!(
        ModelVendorFamily::from_agent_name("gemini"),
        ModelVendorFamily::Gemini
    );
    assert_eq!(
        ModelVendorFamily::from_agent_name("codex"),
        ModelVendorFamily::Codex
    );
    assert_eq!(
        ModelVendorFamily::from_agent_name("claude"),
        ModelVendorFamily::Claude
    );
}

#[test]
fn test_consensus_jury_verdict_requires_unanimous_pass() {
    let unanimous = ConsensusJuryVerdict::from_member_approvals(&[
        (ModelVendorFamily::Gemini, true, 0),
        (ModelVendorFamily::Codex, true, 0),
    ]);
    assert!(unanimous.is_unanimous_pass());

    let split = ConsensusJuryVerdict::from_member_approvals(&[
        (ModelVendorFamily::Gemini, true, 0),
        (ModelVendorFamily::Codex, false, 1),
    ]);
    assert!(!split.is_unanimous_pass());
}
