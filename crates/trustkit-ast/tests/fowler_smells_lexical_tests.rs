// Integration tests for Fowler Smells and Repository Standard Override (TASK-003, RN-003, RF-003).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use trustkit_ast::fowler_smells_lexical::AstUnslopAndDeduplicationAuditor;
use trustkit_ast::{CodeSmellCandidate, FowlerSmellsLexicalEvaluator, RepositoryStandardRule};
use trustkit_core::entities::{
    DualAxisFindingKind, FowlerCodeSmell, GateVerdict, ReviewAxis, StandardsFindingKind,
};

#[test]
fn test_repo_standard_overrides_heuristic_fowler_smell() {
    let evaluator = FowlerSmellsLexicalEvaluator::new();

    let rule = RepositoryStandardRule::new(
        "RULE-EXHAUSTIVE-MATCH",
        "Repository enforces exhaustive pattern matching over dynamic polymorphism",
        vec!["match".to_string()],
        vec![FowlerCodeSmell::RepeatedSwitches],
    );

    let candidates = vec![CodeSmellCandidate::new(
        FowlerCodeSmell::RepeatedSwitches,
        "crates/trustkit-core/src/state_machine.rs",
        45,
        "match state { State::A => ..., State::B => ... }",
        "Repeated switch/match pattern detected across lifecycle transitions",
    )];

    let result = evaluator.evaluate(&[rule], &candidates);

    assert_eq!(result.axis, ReviewAxis::StandardsAndSmells);
    assert_eq!(result.verdict, GateVerdict::Pass);
    assert_eq!(result.findings.len(), 0);
}

#[test]
fn test_unendorsed_fowler_smell_reported_as_finding() {
    let evaluator = FowlerSmellsLexicalEvaluator::new();

    let rule = RepositoryStandardRule::new(
        "RULE-EXHAUSTIVE-MATCH",
        "Repository enforces exhaustive pattern matching over dynamic polymorphism",
        vec!["match".to_string()],
        vec![FowlerCodeSmell::RepeatedSwitches],
    );

    let candidates = vec![CodeSmellCandidate::new(
        FowlerCodeSmell::PrimitiveObsession,
        "crates/trustkit-core/src/service.rs",
        12,
        "let user_raw_string = \"user_123\";",
        "Primitive string used instead of strongly-typed UserId domain value object",
    )];

    let result = evaluator.evaluate(&[rule], &candidates);

    assert_eq!(result.axis, ReviewAxis::StandardsAndSmells);
    assert_eq!(result.verdict, GateVerdict::Fail);
    assert_eq!(result.findings.len(), 1);

    match &result.findings[0].kind {
        DualAxisFindingKind::StandardsAndSmells(StandardsFindingKind::FowlerSmell {
            smell,
            ..
        }) => {
            assert_eq!(*smell, FowlerCodeSmell::PrimitiveObsession);
        }
        _ => panic!("Expected FowlerSmell finding kind"),
    }
}

#[test]
fn test_parse_rules_from_markdown_agents_guidance() {
    let doc = r#"
# Architecture Guidelines
We enforce match exaustivo across state transitions instead of dynamic dispatch.
Also zero emojis in code.
"#;
    let rules = FowlerSmellsLexicalEvaluator::parse_rules_from_markdown(doc);
    assert_eq!(rules.len(), 2);
    assert!(rules[0].suppresses_smell(FowlerCodeSmell::RepeatedSwitches));
}

#[test]
fn test_ast_unslop_and_deduplication_auditor_detects_duplicates_and_stubs() {
    let auditor = AstUnslopAndDeduplicationAuditor::new();
    let src_with_issues = r#"
pub fn compute_alpha(x: i32) -> i32 {
    let doubled = x.saturating_mul(2);
    doubled.saturating_add(10)
}

pub fn compute_beta(x: i32) -> i32 {
    let doubled = x.saturating_mul(2);
    doubled.saturating_add(10)
}

pub fn unfinished_handler() {
    todo!("implement later");
}
"#;

    let result = auditor.audit_sources(&[], &[("crates/example/src/lib.rs", src_with_issues)]);
    assert_eq!(result.axis, ReviewAxis::StandardsAndSmells);
    assert_eq!(result.verdict, GateVerdict::Fail);
    assert_eq!(result.findings.len(), 2);

    assert_eq!(result.findings[0].file, "crates/example/src/lib.rs");
    assert_eq!(result.findings[0].line, 7);
    match &result.findings[0].kind {
        DualAxisFindingKind::StandardsAndSmells(StandardsFindingKind::FowlerSmell {
            smell,
            description,
        }) => {
            assert_eq!(*smell, FowlerCodeSmell::DuplicatedCode);
            assert!(description.contains("compute_alpha"));
        }
        _ => panic!("Expected DuplicatedCode FowlerSmell finding"),
    }

    assert_eq!(result.findings[1].line, 13);
    match &result.findings[1].kind {
        DualAxisFindingKind::StandardsAndSmells(StandardsFindingKind::FowlerSmell {
            smell,
            ..
        }) => {
            assert_eq!(*smell, FowlerCodeSmell::SpeculativeGenerality);
        }
        _ => panic!("Expected SpeculativeGenerality FowlerSmell finding"),
    }
}

#[test]
fn test_ast_unslop_and_deduplication_auditor_passes_clean_code_and_respects_rules() {
    let auditor = AstUnslopAndDeduplicationAuditor::new();
    let clean_src = r#"
pub fn add_one(v: i32) -> i32 {
    v.saturating_add(1)
}

pub fn sub_one(v: i32) -> i32 {
    v.saturating_sub(1)
}
"#;

    let clean_result = auditor.audit_sources(&[], &[("crates/example/src/clean.rs", clean_src)]);
    assert_eq!(clean_result.verdict, GateVerdict::Pass);
    assert!(clean_result.findings.is_empty());

    let dup_src = r#"
pub fn first(x: i32) -> i32 {
    let base = x.saturating_mul(3);
    base.saturating_add(7)
}
pub fn second(x: i32) -> i32 {
    let base = x.saturating_mul(3);
    base.saturating_add(7)
}
"#;
    let suppress_rule = RepositoryStandardRule::new(
        "RULE-ALLOW-DUP",
        "Explicitly allow intentional duplication in generated adapters",
        vec![],
        vec![FowlerCodeSmell::DuplicatedCode],
    );
    let suppressed_result =
        auditor.audit_sources(&[suppress_rule], &[("crates/example/src/gen.rs", dup_src)]);
    assert_eq!(suppressed_result.verdict, GateVerdict::Pass);
    assert!(suppressed_result.findings.is_empty());
}
