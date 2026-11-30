// Verification Playbook & Visual Evidence Manifest Entities (TASK-001 / RF-M5-01).
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).

use crate::errors::DomainViolation;
use crate::knowledge_entities::KnowledgeDocument;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationPlaybook {
    pub module_slug: String,
    pub wiki_slug: String,
    pub boot_command: String,
    pub healthcheck_endpoint: String,
    pub interaction_steps: Vec<String>,
    pub visual_assertions: Vec<String>,
    pub target_modules: Vec<String>,
}

impl VerificationPlaybook {
    pub fn new(
        module_slug: impl Into<String>,
        boot_command: impl Into<String>,
        healthcheck_endpoint: impl Into<String>,
        interaction_steps: Vec<String>,
        visual_assertions: Vec<String>,
        target_modules: Vec<String>,
    ) -> Result<Self, DomainViolation> {
        let raw_slug = module_slug.into();
        let normalized_slug = KnowledgeDocument::validate_slug(&raw_slug)?;
        let stripped_slug = normalized_slug
            .strip_prefix("verification/")
            .unwrap_or(&normalized_slug)
            .to_string();

        let boot_cmd = require_non_empty("boot_command", boot_command.into())?;
        let healthcheck = require_non_empty("healthcheck_endpoint", healthcheck_endpoint.into())?;
        let steps = require_non_empty_list("interaction_steps", interaction_steps)?;
        let assertions = require_non_empty_list("visual_assertions", visual_assertions)?;

        Ok(Self {
            wiki_slug: format!("verification/{stripped_slug}"),
            module_slug: stripped_slug,
            boot_command: boot_cmd,
            healthcheck_endpoint: healthcheck,
            interaction_steps: steps,
            visual_assertions: assertions,
            target_modules: target_modules
                .into_iter()
                .map(|m| m.trim().to_string())
                .filter(|m| !m.is_empty())
                .collect(),
        })
    }

    pub fn to_markdown(&self) -> String {
        let steps_md: Vec<String> = self
            .interaction_steps
            .iter()
            .enumerate()
            .map(|(idx, step)| format!("{}. {}", idx + 1, step))
            .collect();
        let assertions_md: Vec<String> = self
            .visual_assertions
            .iter()
            .map(|item| format!("- {item}"))
            .collect();
        let modules_md = if self.target_modules.is_empty() {
            "- none".to_string()
        } else {
            self.target_modules
                .iter()
                .map(|m| format!("- [[{m}]]"))
                .collect::<Vec<_>>()
                .join("\n")
        };

        format!(
            "# Verification Playbook: {}\n\n## Boot Command\n```sh\n{}\n```\n\n## Healthcheck Endpoint\n`{}`\n\n## Interaction Steps\n{}\n\n## Visual Assertions\n{}\n\n## Verified Modules\n{}\n",
            self.module_slug,
            self.boot_command,
            self.healthcheck_endpoint,
            steps_md.join("\n"),
            assertions_md.join("\n"),
            modules_md
        )
    }

    pub fn to_knowledge_document(
        &self,
        updated_at: impl Into<String>,
        blake3_digest: impl Into<String>,
    ) -> KnowledgeDocument {
        KnowledgeDocument::new(
            self.wiki_slug.clone(),
            format!("Verification Playbook: {}", self.module_slug),
            vec!["verification".to_string(), "playbook".to_string()],
            self.to_markdown(),
            updated_at,
            blake3_digest,
        )
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"module_slug\":\"{}\",\"wiki_slug\":\"{}\",\"boot_command\":\"{}\",\"healthcheck_endpoint\":\"{}\",\"interaction_steps\":{},\"visual_assertions\":{},\"target_modules\":{}}}",
            escape_json(&self.module_slug),
            escape_json(&self.wiki_slug),
            escape_json(&self.boot_command),
            escape_json(&self.healthcheck_endpoint),
            strings_to_json_array(&self.interaction_steps),
            strings_to_json_array(&self.visual_assertions),
            strings_to_json_array(&self.target_modules)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualArtifactEntry {
    pub relative_path: String,
    pub gherkin_scenario: String,
    pub blake3_digest: String,
    pub html_img_tag: String,
}

impl VisualArtifactEntry {
    pub fn new(
        relative_path: impl Into<String>,
        gherkin_scenario: impl Into<String>,
        blake3_digest: impl Into<String>,
        html_img_tag: impl Into<String>,
    ) -> Result<Self, DomainViolation> {
        let path = require_non_empty("relative_path", relative_path.into())?;
        if path.starts_with('/') || path.starts_with('\\') || path.contains("..") {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "visual_evidence".to_string(),
                details: format!("Unsafe relative artifact path: '{path}'"),
            });
        }
        let scenario = require_non_empty("gherkin_scenario", gherkin_scenario.into())?;
        let digest = require_non_empty("blake3_digest", blake3_digest.into())?;
        let tag = html_img_tag.into().trim().to_string();
        Self::validate_html_img_tag(&tag)?;

        Ok(Self {
            relative_path: path,
            gherkin_scenario: scenario,
            blake3_digest: digest,
            html_img_tag: tag,
        })
    }

    pub fn validate_html_img_tag(tag: &str) -> Result<(), DomainViolation> {
        if tag.contains("raw.githubusercontent.com") {
            return Err(DomainViolation::AstIntegrityOrInvariantViolation {
                invariant_id: "RN-008".to_string(),
                intercepted_command: "visual_evidence_tag".to_string(),
                reason: "Forbidden raw.githubusercontent.com URL in HTML image tag".to_string(),
                remediation: "Use GitHub blob URL with ?raw=true suffix".to_string(),
            });
        }
        if !tag.starts_with("<img ") || !tag.contains("src=\"") || !tag.contains("?raw=true") {
            return Err(DomainViolation::SpecOrTraceabilityIncomplete {
                reason: "HTML image tag must use <img src=\"...?raw=true\" /> format".to_string(),
                missing_artefact: "valid_html_img_tag".to_string(),
            });
        }
        Ok(())
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\"relative_path\":\"{}\",\"gherkin_scenario\":\"{}\",\"blake3_digest\":\"{}\",\"html_img_tag\":\"{}\"}}",
            escape_json(&self.relative_path),
            escape_json(&self.gherkin_scenario),
            escape_json(&self.blake3_digest),
            escape_json(&self.html_img_tag)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualEvidenceManifest {
    pub cycle_id: String,
    pub entries: Vec<VisualArtifactEntry>,
}

impl VisualEvidenceManifest {
    pub fn new(
        cycle_id: impl Into<String>,
        entries: Vec<VisualArtifactEntry>,
    ) -> Result<Self, DomainViolation> {
        let cycle = require_non_empty("cycle_id", cycle_id.into())?;
        Ok(Self {
            cycle_id: cycle,
            entries,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn variant_label(&self) -> &'static str {
        if self.entries.is_empty() {
            "EMPTY_VISUAL_EVIDENCE"
        } else {
            "POPULATED"
        }
    }

    pub fn to_markdown_gallery(&self) -> String {
        if self.entries.is_empty() {
            return format!(
                "### Visual Evidence Manifest ({})\n\nNo visual artifacts recorded for this cycle.\n",
                self.cycle_id
            );
        }
        let items: Vec<String> = self
            .entries
            .iter()
            .map(|entry| {
                format!(
                    "- **{}** (`{}` | BLAKE3: `{}`)\n  {}",
                    entry.gherkin_scenario,
                    entry.relative_path,
                    entry.blake3_digest,
                    entry.html_img_tag
                )
            })
            .collect();
        format!(
            "### Visual Evidence Manifest ({})\n\n{}\n",
            self.cycle_id,
            items.join("\n")
        )
    }

    pub fn to_json(&self) -> String {
        let entries_json: Vec<String> = self
            .entries
            .iter()
            .map(VisualArtifactEntry::to_json)
            .collect();
        format!(
            "{{\"outcome\":\"{}\",\"cycle_id\":\"{}\",\"artifact_count\":{},\"entries\":[{}]}}",
            self.variant_label(),
            escape_json(&self.cycle_id),
            self.entries.len(),
            entries_json.join(",")
        )
    }
}

fn require_non_empty(field: &str, value: String) -> Result<String, DomainViolation> {
    let trimmed = value.trim().to_string();
    if trimmed.is_empty() {
        return Err(DomainViolation::SpecOrTraceabilityIncomplete {
            reason: format!("Mandatory field '{field}' cannot be empty"),
            missing_artefact: field.to_string(),
        });
    }
    Ok(trimmed)
}

fn require_non_empty_list(
    field: &str,
    values: Vec<String>,
) -> Result<Vec<String>, DomainViolation> {
    let cleaned: Vec<String> = values
        .into_iter()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .collect();
    if cleaned.is_empty() {
        return Err(DomainViolation::SpecOrTraceabilityIncomplete {
            reason: format!("Mandatory list '{field}' must contain at least one entry"),
            missing_artefact: field.to_string(),
        });
    }
    Ok(cleaned)
}

fn strings_to_json_array(items: &[String]) -> String {
    let encoded: Vec<String> = items
        .iter()
        .map(|item| format!("\"{}\"", escape_json(item)))
        .collect();
    format!("[{}]", encoded.join(","))
}

fn escape_json(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}
