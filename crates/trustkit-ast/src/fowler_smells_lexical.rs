// Sub-evaluator for Axis 1: Standards and 12 Fowler Smells (TASK-003, RN-003, RF-003).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::collections::HashMap;
use tree_sitter::{Node, Parser};
use trustkit_core::entities::{
    AxisReviewResult, DualAxisFinding, DualAxisFindingKind, FowlerCodeSmell, GateVerdict,
    ReviewAxis, StandardsFindingKind,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryStandardRule {
    pub rule_id: String,
    pub description: String,
    pub endorsed_patterns: Vec<String>,
    pub suppressed_smells: Vec<FowlerCodeSmell>,
}

impl RepositoryStandardRule {
    pub fn new(
        rule_id: &str,
        description: &str,
        endorsed_patterns: Vec<String>,
        suppressed_smells: Vec<FowlerCodeSmell>,
    ) -> Self {
        Self {
            rule_id: rule_id.to_string(),
            description: description.to_string(),
            endorsed_patterns,
            suppressed_smells,
        }
    }

    pub fn suppresses_smell(&self, smell: FowlerCodeSmell) -> bool {
        self.suppressed_smells.contains(&smell)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeSmellCandidate {
    pub smell: FowlerCodeSmell,
    pub file_path: String,
    pub line: u32,
    pub snippet: String,
    pub rationale: String,
}

impl CodeSmellCandidate {
    pub fn new(
        smell: FowlerCodeSmell,
        file_path: &str,
        line: u32,
        snippet: &str,
        rationale: &str,
    ) -> Self {
        Self {
            smell,
            file_path: file_path.to_string(),
            line,
            snippet: snippet.to_string(),
            rationale: rationale.to_string(),
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FowlerSmellsLexicalEvaluator;

impl FowlerSmellsLexicalEvaluator {
    pub const fn new() -> Self {
        Self
    }

    pub fn parse_rules_from_markdown(content: &str) -> Vec<RepositoryStandardRule> {
        let mut rules = Vec::new();
        let lower = content.to_lowercase();

        if lower.contains("match") && (lower.contains("exaustivo") || lower.contains("exhaustive"))
        {
            rules.push(RepositoryStandardRule::new(
                "RULE-EXHAUSTIVE-MATCH",
                "Repository enforces exhaustive pattern matching over dynamic polymorphism",
                vec!["match".to_string(), "exhaustive_match".to_string()],
                vec![FowlerCodeSmell::RepeatedSwitches],
            ));
        }

        if lower.contains("zero emojis") {
            rules.push(RepositoryStandardRule::new(
                "RULE-ZERO-EMOJIS",
                "Repository strictly forbids emojis in code and documentation",
                vec!["zero_emojis".to_string()],
                vec![],
            ));
        }

        rules
    }

    pub fn evaluate(
        &self,
        rules: &[RepositoryStandardRule],
        candidates: &[CodeSmellCandidate],
    ) -> AxisReviewResult {
        let mut findings = Vec::new();

        for candidate in candidates {
            let is_suppressed = rules
                .iter()
                .any(|rule| rule.suppresses_smell(candidate.smell));

            if !is_suppressed {
                findings.push(DualAxisFinding {
                    file: candidate.file_path.clone(),
                    line: candidate.line,
                    kind: DualAxisFindingKind::StandardsAndSmells(
                        StandardsFindingKind::FowlerSmell {
                            smell: candidate.smell,
                            description: candidate.rationale.clone(),
                        },
                    ),
                    summary: format!("{}: {}", candidate.smell.as_str(), candidate.snippet),
                    recommendation: "Refactor to satisfy Fowler clean code baseline".to_string(),
                });
            }
        }

        let verdict = if findings.is_empty() {
            GateVerdict::Pass
        } else {
            GateVerdict::Fail
        };

        AxisReviewResult {
            axis: ReviewAxis::StandardsAndSmells,
            verdict,
            findings,
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct AstUnslopAndDeduplicationAuditor;

impl AstUnslopAndDeduplicationAuditor {
    pub const fn new() -> Self {
        Self
    }

    pub fn scan_rust_source(&self, file_path: &str, source_code: &str) -> Vec<CodeSmellCandidate> {
        let mut parser = Parser::new();
        if parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .is_err()
        {
            return Vec::new();
        }
        let Some(tree) = parser.parse(source_code, None) else {
            return Vec::new();
        };

        let mut candidates = Vec::new();
        let mut seen_bodies: HashMap<String, (String, u32)> = HashMap::new();
        Self::walk_node(
            &tree.root_node(),
            file_path,
            source_code.as_bytes(),
            &mut seen_bodies,
            &mut candidates,
        );
        candidates
    }

    pub fn audit_sources(
        &self,
        rules: &[RepositoryStandardRule],
        sources: &[(&str, &str)],
    ) -> AxisReviewResult {
        let mut candidates = Vec::new();
        for (file_path, source_code) in sources {
            candidates.extend(self.scan_rust_source(file_path, source_code));
        }
        FowlerSmellsLexicalEvaluator::new().evaluate(rules, &candidates)
    }

    fn walk_node(
        node: &Node,
        file_path: &str,
        bytes: &[u8],
        seen_bodies: &mut HashMap<String, (String, u32)>,
        candidates: &mut Vec<CodeSmellCandidate>,
    ) {
        match node.kind() {
            "function_item" => {
                let fn_name = node
                    .child_by_field_name("name")
                    .and_then(|n| n.utf8_text(bytes).ok())
                    .unwrap_or("anonymous");
                let line = node.start_position().row as u32 + 1;
                if let Some(body) = node.child_by_field_name("body")
                    && let Ok(body_text) = body.utf8_text(bytes)
                {
                    let normalized = Self::normalize_ws(body_text);
                    if normalized.len() >= 20 {
                        if let Some((orig_name, orig_line)) = seen_bodies.get(&normalized) {
                            let reason = format!(
                                "Duplicated body matching '{orig_name}' at line {orig_line}"
                            );
                            candidates.push(CodeSmellCandidate::new(
                                FowlerCodeSmell::DuplicatedCode,
                                file_path,
                                line,
                                &format!("fn {fn_name}"),
                                &reason,
                            ));
                        } else {
                            seen_bodies.insert(normalized, (fn_name.to_string(), line));
                        }
                    }
                }
            }
            "macro_invocation" => {
                if let Ok(text) = node.utf8_text(bytes) {
                    let trimmed = text.trim();
                    if trimmed.starts_with("todo!") || trimmed.starts_with("unimplemented!") {
                        let line = node.start_position().row as u32 + 1;
                        candidates.push(CodeSmellCandidate::new(
                            FowlerCodeSmell::SpeculativeGenerality,
                            file_path,
                            line,
                            trimmed,
                            "Unslop: unfinished stub macro detected in source",
                        ));
                    }
                }
            }
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            Self::walk_node(&child, file_path, bytes, seen_bodies, candidates);
        }
    }

    fn normalize_ws(input: &str) -> String {
        input.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}
