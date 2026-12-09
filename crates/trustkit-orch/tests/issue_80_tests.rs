// Dedicated integration tests for CycleCertificationReporter (Issue #80 / TASK-001).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use trustkit_core::entities::{
    CertificationSummary, CircuitBreakerState, CriticFinding, CriticKind, CriticVerdict,
    EvidenceKind, ExecutionEvidence, GateStage, GateVerdict, GherkinScenario, SpecificationV2,
    TraceabilityRow,
};
use trustkit_core::ports::CycleCertificationPort;
use trustkit_core::special_cases::SpecLockState;
use trustkit_orch::CycleCertificationReporter;

struct EvidenceSpec<'a> {
    evidence_id: u64,
    gate_stage: GateStage,
    actor_role: &'a str,
    evidence_kind: EvidenceKind,
    verdict: GateVerdict,
    exit_code: i32,
    digest: &'a str,
    command: &'a str,
    stdout_tail: &'a str,
}

fn sample_evidence(spec: EvidenceSpec<'_>) -> ExecutionEvidence {
    ExecutionEvidence {
        evidence_id: spec.evidence_id,
        cycle_id: "issue-80-202612090402".to_string(),
        gate_stage: spec.gate_stage,
        gauntlet_attempt: 1,
        actor_role: spec.actor_role.to_string(),
        evidence_kind: spec.evidence_kind,
        executed_command: spec.command.to_string(),
        exit_code: spec.exit_code,
        duration_ms: 42,
        sanitized_stdout_tail: spec.stdout_tail.to_string(),
        sanitized_stderr_tail: String::new(),
        output_blake3_digest: spec.digest.to_string(),
        verdict: spec.verdict,
        recorded_at: "2026-12-09T04:02:00Z".to_string(),
    }
}

fn sample_spec(traceability_matrix: Vec<TraceabilityRow>) -> SpecificationV2 {
    SpecificationV2 {
        cycle_id: "issue-80-202612090402".to_string(),
        feature_slug: "certification-reporter-tests".to_string(),
        spec_file_path: "docs/specs/issue-80-202612090402/spec.md".to_string(),
        business_rules: Vec::new(),
        functional_requirements: Vec::new(),
        mermaid_content: String::new(),
        gherkin_scenarios: vec![GherkinScenario {
            name: "Execucao da Issue #80".to_string(),
            given: vec!["contexto da issue #80".to_string()],
            when: vec!["relatorio gerado".to_string()],
            then: vec!["saida validada".to_string()],
        }],
        traceability_matrix,
        lock_state: SpecLockState::Frozen {
            spec_path: "docs/specs/issue-80-202612090402/spec.md".to_string(),
            blake3_digest: "abcdef1234567890abcdef1234567890".to_string(),
        },
    }
}

fn all_passing_critics() -> Vec<CriticFinding> {
    vec![
        CriticFinding {
            kind: CriticKind::DomainAdversarial,
            verdict: CriticVerdict::pass(),
            duration_ms: 110,
        },
        CriticFinding {
            kind: CriticKind::ContractCompliance,
            verdict: CriticVerdict::pass(),
            duration_ms: 95,
        },
        CriticFinding {
            kind: CriticKind::StaticSecurity,
            verdict: CriticVerdict::pass(),
            duration_ms: 140,
        },
        CriticFinding {
            kind: CriticKind::PlaywrightVisual,
            verdict: CriticVerdict::pass(),
            duration_ms: 320,
        },
    ]
}

#[test]
fn test_render_gauntlet_report_nominal_certified_cycle() {
    let reporter = CycleCertificationReporter::new();
    let cloned = reporter.clone();
    let port: &dyn CycleCertificationPort = &cloned;

    let summary = CertificationSummary {
        cycle_id: "issue-80-202612090402".to_string(),
        layer0_clean_pass: true,
        critic_findings: all_passing_critics(),
        total_evidences_recorded: 2,
        circuit_breaker_state: CircuitBreakerState::Closed,
        certified_at: "2026-12-09T04:10:00Z".to_string(),
    };

    let long_digest = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let evidences = vec![
        sample_evidence(EvidenceSpec {
            evidence_id: 10,
            gate_stage: GateStage::Gate4TasksImplemented,
            actor_role: "BUILDER:TASK-001",
            evidence_kind: EvidenceKind::CmdExec,
            verdict: GateVerdict::Pass,
            exit_code: 0,
            digest: long_digest,
            command: "cargo test -p trustkit-orch",
            stdout_tail: "sccache hit: 100%",
        }),
        sample_evidence(EvidenceSpec {
            evidence_id: 11,
            gate_stage: GateStage::Gate5GauntletCleared,
            actor_role: "SECURITY_REVIEWER",
            evidence_kind: EvidenceKind::SecurityReview,
            verdict: GateVerdict::Pass,
            exit_code: 0,
            digest: "fedcba9876543210fedcba9876543210",
            command: "trustkit security review",
            stdout_tail: "Confidence=9/10",
        }),
    ];

    let report = port
        .render_gauntlet_report(&summary, &evidences)
        .expect("nominal report rendering must succeed");

    assert!(report.contains("# Gauntlet Certification Report: issue-80-202612090402"));
    assert!(report.contains("- **Cycle ID:** issue-80-202612090402"));
    assert!(report.contains("- **Certified At:** 2026-12-09T04:10:00Z"));
    assert!(report.contains("- **Verdict:** PASS (Gate 6 Certified)"));
    assert!(report.contains("- **Layer 0 AST Integrity:** CLEAN PASS"));
    assert!(report.contains("- **Total Evidences Recorded:** 2"));
    assert!(report.contains("- **Circuit Breaker State:** Closed"));
    assert!(report.contains("- **Specialized Security Review:** PASS (Confianca >= 8)"));

    assert!(report.contains("## Gauntlet Critics Summary"));
    assert!(report.contains("| Domain/Adversarial Critic | PASS | 110 |"));
    assert!(report.contains("| Contract Compliance Critic | PASS | 95 |"));
    assert!(report.contains("| Static Security Critic | PASS | 140 |"));
    assert!(report.contains("| Playwright Visual Critic | PASS | 320 |"));

    assert!(report.contains("## Audit Evidence Log"));
    assert!(report.contains(
        "| #10 | Gate4TasksImplemented | BUILDER:TASK-001 | 0 | `0123456789ab` | `cargo test -p trustkit-orch` |"
    ));
    assert!(report.contains(
        "| #11 | Gate5GauntletCleared | SECURITY_REVIEWER | 0 | `fedcba987654` | `trustkit security review` |"
    ));
    assert!(!report.contains(long_digest));

    assert!(report.contains("## Merge Danger"));
    assert!(report.contains("- Classification:"));
    assert!(report.contains("- Blast Radius:"));
    assert!(report.contains("## Retrospectiva de Harness"));
    assert!(report.contains("Economia de Ferramentas"));
}

#[test]
fn test_render_gauntlet_report_failures_tripped_breaker_and_short_digests() {
    let reporter = CycleCertificationReporter;

    let summary = CertificationSummary {
        cycle_id: "issue-80-fail".to_string(),
        layer0_clean_pass: false,
        critic_findings: vec![
            CriticFinding {
                kind: CriticKind::DomainAdversarial,
                verdict: CriticVerdict::pass(),
                duration_ms: 50,
            },
            CriticFinding {
                kind: CriticKind::StaticSecurity,
                verdict: CriticVerdict::fail("unsafe unwrap", "src/lib.rs", 14),
                duration_ms: 75,
            },
        ],
        total_evidences_recorded: 3,
        circuit_breaker_state: CircuitBreakerState::Tripped {
            consecutive_failures: 5,
            diagnostic: "persistent test failure".to_string(),
        },
        certified_at: "2026-12-09T04:15:00Z".to_string(),
    };

    let evidences = vec![
        sample_evidence(EvidenceSpec {
            evidence_id: 1,
            gate_stage: GateStage::Gate5GauntletCleared,
            actor_role: "CRITIC:STATIC_SECURITY",
            evidence_kind: EvidenceKind::AstAudit,
            verdict: GateVerdict::Fail,
            exit_code: 101,
            digest: "short",
            command: "cargo clippy",
            stdout_tail: "error: cannot find symbol",
        }),
        sample_evidence(EvidenceSpec {
            evidence_id: 2,
            gate_stage: GateStage::Gate5GauntletCleared,
            actor_role: "SECURITY_REVIEWER",
            evidence_kind: EvidenceKind::SecurityReview,
            verdict: GateVerdict::Fail,
            exit_code: 1,
            digest: "",
            command: "sec-scan",
            stdout_tail: "critical finding detected",
        }),
    ];

    let report = reporter
        .render_gauntlet_report(&summary, &evidences)
        .expect("failure report rendering must succeed without panicking");

    assert!(report.contains("- **Layer 0 AST Integrity:** REJECTED"));
    assert!(
        report.contains(
            "Tripped { consecutive_failures: 5, diagnostic: \"persistent test failure\" }"
        )
    );
    assert!(
        report.contains("- **Specialized Security Review:** FAIL (Vulnerabilidades detectadas)")
    );
    assert!(report.contains("| Domain/Adversarial Critic | PASS | 50 |"));
    assert!(report.contains("| Static Security Critic | FAIL | 75 |"));
    assert!(report.contains(
        "| #1 | Gate5GauntletCleared | CRITIC:STATIC_SECURITY | 101 | `short` | `cargo clippy` |"
    ));
    assert!(
        report.contains("| #2 | Gate5GauntletCleared | SECURITY_REVIEWER | 1 | `` | `sec-scan` |")
    );
    assert!(report.contains("Novas Checagens Automatizadas"));
    assert!(report.contains("Regras de Revisao"));
    assert!(report.contains("Ponteiros de Navegacao"));
}

#[test]
fn test_render_gauntlet_report_security_review_precedence_and_empty_inputs() {
    let reporter = CycleCertificationReporter::new();

    // Case 1: Empty critics & evidences -> skipped security review & empty retro
    let empty_summary = CertificationSummary {
        cycle_id: "issue-80-empty".to_string(),
        layer0_clean_pass: true,
        critic_findings: Vec::new(),
        total_evidences_recorded: 0,
        circuit_breaker_state: CircuitBreakerState::Closed,
        certified_at: "2026-12-09T04:20:00Z".to_string(),
    };

    let empty_report = reporter
        .render_gauntlet_report(&empty_summary, &[])
        .expect("empty report rendering must succeed");
    assert!(
        empty_report
            .contains("- **Specialized Security Review:** SKIPPED (Opt-out pelo desenvolvedor)")
    );
    assert!(empty_report.contains("Nenhuma oportunidade de melhoria identificada no ciclo."));

    // Case 2: Earlier Fail superseded by later Pass
    let superseded_to_pass = vec![
        sample_evidence(EvidenceSpec {
            evidence_id: 1,
            gate_stage: GateStage::Gate5GauntletCleared,
            actor_role: "SECURITY_REVIEWER",
            evidence_kind: EvidenceKind::SecurityReview,
            verdict: GateVerdict::Fail,
            exit_code: 1,
            digest: "aaaa1111bbbb2222",
            command: "sec-scan",
            stdout_tail: "failed first pass",
        }),
        sample_evidence(EvidenceSpec {
            evidence_id: 2,
            gate_stage: GateStage::Gate5GauntletCleared,
            actor_role: "SECURITY_REVIEWER",
            evidence_kind: EvidenceKind::SecurityReview,
            verdict: GateVerdict::Pass,
            exit_code: 0,
            digest: "cccc3333dddd4444",
            command: "sec-scan",
            stdout_tail: "all issues fixed",
        }),
    ];
    let pass_report = reporter
        .render_gauntlet_report(&empty_summary, &superseded_to_pass)
        .expect("superseded pass report must succeed");
    assert!(pass_report.contains("- **Specialized Security Review:** PASS (Confianca >= 8)"));

    // Case 3: Earlier Pass superseded by later SkippedByDeveloper opt-out
    let opt_out_evidences = vec![
        sample_evidence(EvidenceSpec {
            evidence_id: 1,
            gate_stage: GateStage::Gate5GauntletCleared,
            actor_role: "SECURITY_REVIEWER",
            evidence_kind: EvidenceKind::SecurityReview,
            verdict: GateVerdict::Pass,
            exit_code: 0,
            digest: "1111222233334444",
            command: "sec-scan",
            stdout_tail: "ok",
        }),
        sample_evidence(EvidenceSpec {
            evidence_id: 2,
            gate_stage: GateStage::Gate5GauntletCleared,
            actor_role: "SECURITY_REVIEWER",
            evidence_kind: EvidenceKind::SecurityReview,
            verdict: GateVerdict::Pass,
            exit_code: 0,
            digest: "5555666677778888",
            command: "sec-scan --skip",
            stdout_tail: "SkippedByDeveloper: manual bypass",
        }),
    ];
    let skipped_report = reporter
        .render_gauntlet_report(&empty_summary, &opt_out_evidences)
        .expect("opt-out report must succeed");
    assert!(
        skipped_report
            .contains("- **Specialized Security Review:** SKIPPED (Opt-out pelo desenvolvedor)")
    );

    // Case 4: Non-Pass verdict (Blocked) without SkippedByDeveloper -> FAIL
    let blocked_evidences = vec![sample_evidence(EvidenceSpec {
        evidence_id: 3,
        gate_stage: GateStage::Gate5GauntletCleared,
        actor_role: "SECURITY_REVIEWER",
        evidence_kind: EvidenceKind::SecurityReview,
        verdict: GateVerdict::Blocked,
        exit_code: 2,
        digest: "99990000aaaabbbb",
        command: "sec-scan",
        stdout_tail: "blocked by policy",
    })];
    let blocked_report = reporter
        .render_gauntlet_report(&empty_summary, &blocked_evidences)
        .expect("blocked report must succeed");
    assert!(
        blocked_report
            .contains("- **Specialized Security Review:** FAIL (Vulnerabilidades detectadas)")
    );
}

#[test]
fn test_format_issue_completion_comment_with_traceability_matrix() {
    let reporter = CycleCertificationReporter::new();
    let port: &dyn CycleCertificationPort = &reporter;

    let summary = CertificationSummary {
        cycle_id: "issue-80-202612090402".to_string(),
        layer0_clean_pass: true,
        critic_findings: all_passing_critics(),
        total_evidences_recorded: 7,
        circuit_breaker_state: CircuitBreakerState::Closed,
        certified_at: "2026-12-09T04:30:00Z".to_string(),
    };
    let spec = sample_spec(vec![
        TraceabilityRow {
            business_rule_id: "RN-80".to_string(),
            functional_req_id: "RF-80".to_string(),
            task_id: "TASK-001".to_string(),
            mermaid_node: "Reporter".to_string(),
            playwright_spec_path: "crates/trustkit-orch/tests/issue_80_tests.rs".to_string(),
            evidence_screenshot: "EV-001-issue-80.json".to_string(),
        },
        TraceabilityRow {
            business_rule_id: "RN-81".to_string(),
            functional_req_id: "RF-81".to_string(),
            task_id: "TASK-002".to_string(),
            mermaid_node: "Port".to_string(),
            playwright_spec_path: "crates/trustkit-core/tests/ports_tests.rs".to_string(),
            evidence_screenshot: "EV-002-issue-80.json".to_string(),
        },
    ]);

    let comment = port
        .format_issue_completion_comment(&summary, &spec)
        .expect("completion comment formatting must succeed");

    assert!(comment.contains("## [Gate 6] SDD Cycle issue-80-202612090402 Certified"));
    assert!(comment.contains("Feature: **certification-reporter-tests**"));
    assert!(comment.contains("Certified At: `2026-12-09T04:30:00Z`"));
    assert!(comment.contains("### Gauntlet Verification Results"));
    assert!(comment.contains("- Layer 0 AST Integrity: CLEAN PASS"));
    assert!(comment.contains("- Layer 1 Critics: 4/4 passed unanimously"));
    assert!(comment.contains("- Evidences committed in SQLite: 7"));
    assert!(comment.contains("### Traceability Matrix"));
    assert!(comment.contains("| Business Rule | Functional Req | Task | Node | Spec | Evidence |"));
    assert!(comment.contains(
        "| RN-80 | RF-80 | TASK-001 | Reporter | `crates/trustkit-orch/tests/issue_80_tests.rs` | `EV-001-issue-80.json` |"
    ));
    assert!(comment.contains(
        "| RN-81 | RF-81 | TASK-002 | Port | `crates/trustkit-core/tests/ports_tests.rs` | `EV-002-issue-80.json` |"
    ));
}

#[test]
fn test_format_issue_completion_comment_without_traceability_and_partial_critics() {
    let reporter = CycleCertificationReporter::new();

    let summary = CertificationSummary {
        cycle_id: "issue-80-no-matrix".to_string(),
        layer0_clean_pass: true,
        critic_findings: vec![
            CriticFinding {
                kind: CriticKind::DomainAdversarial,
                verdict: CriticVerdict::pass(),
                duration_ms: 10,
            },
            CriticFinding {
                kind: CriticKind::ContractCompliance,
                verdict: CriticVerdict::fail("mismatch", "ports.rs", 195),
                duration_ms: 20,
            },
        ],
        total_evidences_recorded: 1,
        circuit_breaker_state: CircuitBreakerState::Closed,
        certified_at: "2026-12-09T04:35:00Z".to_string(),
    };
    let spec = sample_spec(Vec::new());

    let comment = reporter
        .format_issue_completion_comment(&summary, &spec)
        .expect("completion comment without matrix must succeed");

    assert!(comment.contains("- Layer 1 Critics: 1/2 passed unanimously"));
    assert!(comment.contains("- Evidences committed in SQLite: 1"));
    assert!(!comment.contains("### Traceability Matrix"));
    assert!(!comment.contains("| Business Rule |"));
}
