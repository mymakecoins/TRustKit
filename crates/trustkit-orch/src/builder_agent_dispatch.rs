// Ephemeral Task Brief Materialization and AST-Enriched Prompt Compilation (TASK-003 / RN-003 / RF-003).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::fs;
use std::path::{Path, PathBuf};
use trustkit_ast::{TaskNeighborhoodRequest, TaskNeighborhoodSlicer};
use trustkit_core::entities::{
    DEFAULT_TASK_BRIEF_TOKEN_BUDGET, GherkinScenario, TASK_BRIEF_FILENAME, TaskBriefCompiler,
    TaskBriefInput, TaskContextBrief, TaskLivingMemoryNote,
};
use trustkit_core::errors::DomainViolation;

#[derive(Debug)]
pub struct EphemeralTaskBriefGuard {
    brief_path: PathBuf,
    cleaned: bool,
}

impl EphemeralTaskBriefGuard {
    pub fn materialize(
        worktree_path: &Path,
        brief: &TaskContextBrief,
    ) -> Result<Self, DomainViolation> {
        let brief_path = worktree_path.join(TASK_BRIEF_FILENAME);
        fs::write(&brief_path, brief.to_markdown()).map_err(|e| {
            DomainViolation::InfrastructureBoundaryFault {
                subsystem: "builder_agent_dispatch".to_string(),
                details: format!(
                    "Failed to materialize ephemeral task brief '{}': {e}",
                    brief_path.display()
                ),
            }
        })?;
        Ok(Self {
            brief_path,
            cleaned: false,
        })
    }

    pub fn path(&self) -> &Path {
        &self.brief_path
    }

    pub fn cleanup(&mut self) {
        if !self.cleaned {
            if self.brief_path.exists() {
                let _ = fs::remove_file(&self.brief_path);
            }
            self.cleaned = true;
        }
    }
}

impl Drop for EphemeralTaskBriefGuard {
    fn drop(&mut self) {
        self.cleanup();
    }
}

#[allow(clippy::too_many_arguments)]
pub fn compile_worktree_task_brief(
    cycle_id: &str,
    task_id: &str,
    spec_file: &str,
    worktree_path: &Path,
    target_test_file: &str,
    expected_files: &[String],
    red_failure_evidence: &str,
    token_budget: usize,
) -> Result<TaskContextBrief, DomainViolation> {
    let task_md_rel = format!("docs/specs/{cycle_id}/tasks/{task_id}.md");
    let task_md_full = worktree_path.join(&task_md_rel);
    let task_md_content = fs::read_to_string(&task_md_full).unwrap_or_default();

    let (title, layer, rn, rf, scenarios) =
        parse_task_blueprint_metadata(task_id, &task_md_content);

    let slicer = TaskNeighborhoodSlicer::new();
    let neighborhood_req = TaskNeighborhoodRequest::new(expected_files.to_vec(), target_test_file);
    let ast_slices = slicer.slice_for_worktree(worktree_path, &neighborhood_req);
    let memory_notes = load_relevant_wiki_notes(worktree_path, task_id, &title);

    let budget = if token_budget == 0 {
        DEFAULT_TASK_BRIEF_TOKEN_BUDGET
    } else {
        token_budget
    };

    let input = TaskBriefInput::new(
        cycle_id,
        task_id,
        title,
        target_test_file,
        expected_files.to_vec(),
    )
    .with_architectural_layer(layer)
    .with_spec_file(spec_file)
    .with_traceability(rn, rf)
    .with_ast_slices(ast_slices)
    .with_living_memory_notes(memory_notes)
    .with_gherkin_scenarios(scenarios)
    .with_red_failure_evidence(red_failure_evidence)
    .with_token_budget(budget);

    TaskBriefCompiler::compile(&input)
}

fn parse_task_blueprint_metadata(
    task_id: &str,
    markdown: &str,
) -> (String, String, String, String, Vec<GherkinScenario>) {
    let mut title = format!("Implementacao atomica {task_id}");
    let mut layer = "CORE".to_string();
    let mut rn = "RN-001".to_string();
    let mut rf = "RF-001".to_string();
    let mut given = Vec::new();
    let mut when = Vec::new();
    let mut then = Vec::new();

    for raw_line in markdown.lines() {
        let line = raw_line.trim();
        if let Some(h) = line.strip_prefix("# ") {
            if let Some((_, t)) = h.split_once(':') {
                let trimmed = t.trim();
                if !trimmed.is_empty() {
                    title = trimmed.to_string();
                }
            } else if !h.trim().is_empty() {
                title = h.trim().to_string();
            }
        } else if let Some(l) = line.strip_prefix("layer:") {
            let trimmed = l.trim();
            if !trimmed.is_empty() {
                layer = trimmed.to_string();
            }
        } else if let Some(r) = line.strip_prefix("- Regra de Negocio:") {
            let trimmed = r.trim();
            if !trimmed.is_empty() {
                rn = trimmed.to_string();
            }
        } else if let Some(f) = line.strip_prefix("- Requisito Funcional:") {
            let trimmed = f.trim();
            if !trimmed.is_empty() {
                rf = trimmed.to_string();
            }
        } else if let Some(g) = line.strip_prefix("- **Dado**") {
            let cleaned = g.trim_start_matches(':').trim();
            if !cleaned.is_empty() {
                given.push(cleaned.to_string());
            }
        } else if let Some(w) = line.strip_prefix("- **Quando**") {
            let cleaned = w.trim_start_matches(':').trim();
            if !cleaned.is_empty() {
                when.push(cleaned.to_string());
            }
        } else if let Some(t) = line.strip_prefix("- **Entao**") {
            let cleaned = t.trim_start_matches(':').trim();
            if !cleaned.is_empty() {
                then.push(cleaned.to_string());
            }
        }
    }

    let scenarios = if !given.is_empty() || !when.is_empty() || !then.is_empty() {
        vec![GherkinScenario {
            name: format!("{task_id} Acceptance Criteria"),
            given,
            when,
            then,
        }]
    } else {
        Vec::new()
    };

    (title, layer, rn, rf, scenarios)
}

fn load_relevant_wiki_notes(
    worktree_path: &Path,
    task_id: &str,
    title: &str,
) -> Vec<TaskLivingMemoryNote> {
    let wiki_dir = worktree_path.join(".trustkit").join("wiki");
    let Ok(entries) = fs::read_dir(&wiki_dir) else {
        return Vec::new();
    };
    let needle_lower = title.to_ascii_lowercase();
    let task_lower = task_id.to_ascii_lowercase();
    let mut notes = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|s| s.to_str()) != Some("md") {
            continue;
        }
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        let slug = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("note")
            .to_string();
        let lower = content.to_ascii_lowercase();
        if lower.contains(&task_lower)
            || needle_lower
                .split_whitespace()
                .filter(|w| w.len() > 4)
                .any(|w| lower.contains(w))
        {
            let first_line = content
                .lines()
                .find(|l| !l.trim().is_empty() && !l.trim().starts_with("---"))
                .unwrap_or(&slug)
                .trim_start_matches('#')
                .trim()
                .to_string();
            let snippet: String = content.chars().take(120).collect();
            notes.push(TaskLivingMemoryNote::new(
                slug,
                first_line,
                snippet.replace('\n', " "),
            ));
            if notes.len() >= 3 {
                break;
            }
        }
    }
    notes
}

#[derive(Debug, Clone)]
pub struct JuryMemberEvidence {
    pub reviewer_family: trustkit_core::semantic_review_entities::ModelVendorFamily,
    pub approved: bool,
    pub blake3_digest: String,
    pub stdout_tail: String,
}

#[derive(Debug, Clone)]
pub struct JuryDispatchReport {
    pub verdict: trustkit_core::semantic_review_entities::ConsensusJuryVerdict,
    pub member_evidences: Vec<JuryMemberEvidence>,
}

#[derive(Debug, Clone)]
pub struct MultiModelJuryDispatcher {
    policy: trustkit_core::semantic_review_entities::CrossVendorConsensusPolicy,
    reviewer_commands: Vec<(
        trustkit_core::semantic_review_entities::ModelVendorFamily,
        String,
    )>,
}

impl MultiModelJuryDispatcher {
    pub fn new(policy: trustkit_core::semantic_review_entities::CrossVendorConsensusPolicy) -> Self {
        Self {
            policy,
            reviewer_commands: Vec::new(),
        }
    }

    pub fn with_reviewer_commands(
        mut self,
        commands: Vec<(
            trustkit_core::semantic_review_entities::ModelVendorFamily,
            String,
        )>,
    ) -> Self {
        self.reviewer_commands = commands;
        self
    }

    pub fn dispatch_readonly_jury(
        &self,
        worktree_path: &Path,
        _diff_content: &str,
        _spec_content: &str,
    ) -> Result<JuryDispatchReport, DomainViolation> {
        self.policy.validate_heterogeneity().map_err(|reason| {
            DomainViolation::InfrastructureBoundaryFault {
                subsystem: "multi_model_jury_dispatcher".to_string(),
                details: reason,
            }
        })?;

        let supervisor = crate::async_supervisor::AsyncExecutionSupervisor::default();
        let working_dir = worktree_path.to_string_lossy().to_string();
        let mut member_evidences = Vec::new();
        let mut approvals = Vec::new();

        for reviewer_family in &self.policy.reviewer_families {
            let cmd_str = self
                .reviewer_commands
                .iter()
                .find(|(family, _)| family == reviewer_family)
                .map(|(_, cmd)| cmd.clone())
                .ok_or_else(|| DomainViolation::InfrastructureBoundaryFault {
                    subsystem: "multi_model_jury_dispatcher".to_string(),
                    details: format!(
                        "No reviewer command configured for vendor family {reviewer_family:?}"
                    ),
                })?;

            let req = trustkit_core::ports::SupervisedExecutionRequest {
                command: "sh".to_string(),
                args: vec!["-c".to_string(), cmd_str],
                working_dir: working_dir.clone(),
                timeout_ms: 60_000,
            };
            let outcome = trustkit_core::ports::AsyncExecutionSupervisorPort::execute_supervised(
                &supervisor,
                &req,
            )?;
            let approved = outcome.exit_code == 0;
            let high_blocks = usize::from(!approved);
            approvals.push((reviewer_family.clone(), approved, high_blocks));
            member_evidences.push(JuryMemberEvidence {
                reviewer_family: reviewer_family.clone(),
                approved,
                blake3_digest: outcome.output_blake3_digest,
                stdout_tail: outcome.stdout_tail,
            });
        }

        let verdict =
            trustkit_core::semantic_review_entities::ConsensusJuryVerdict::from_member_approvals(
                &approvals,
            );
        Ok(JuryDispatchReport {
            verdict,
            member_evidences,
        })
    }
}
