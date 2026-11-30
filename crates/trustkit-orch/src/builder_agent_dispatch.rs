// Ephemeral Task Brief Materialization and AST-Enriched Prompt Compilation (TASK-003 / RN-003 / RF-003).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::async_supervisor::AsyncExecutionSupervisor;
use crate::builder_agent_dispatcher::BuilderAgentDispatcher;
use std::fs;
use std::path::{Path, PathBuf};
use trustkit_ast::{TaskNeighborhoodRequest, TaskNeighborhoodSlicer};
use trustkit_core::entities::{
    CrossVendorConsensusOutcome, CrossVendorConsensusPolicy, DEFAULT_TASK_BRIEF_TOKEN_BUDGET,
    GherkinScenario, TASK_BRIEF_FILENAME, TaskBriefCompiler, TaskBriefInput, TaskContextBrief,
    TaskLivingMemoryNote, VendorReviewVote,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::{AsyncExecutionSupervisorPort, SupervisedExecutionRequest};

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

/// Specification for a single model juror in a multi-vendor review jury (RF-M4-02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JuryMemberSpec {
    pub vendor: String,
    pub model_id: String,
    pub agent_command: String,
}

impl JuryMemberSpec {
    /// Constructs a validated `JuryMemberSpec` with non-empty vendor, model, and command.
    pub fn new(
        vendor: impl Into<String>,
        model_id: impl Into<String>,
        agent_command: impl Into<String>,
    ) -> Result<Self, DomainViolation> {
        let vendor = vendor.into().trim().to_string();
        let model_id = model_id.into().trim().to_string();
        let agent_command = agent_command.into().trim().to_string();
        if vendor.is_empty() || model_id.is_empty() || agent_command.is_empty() {
            return Err(DomainViolation::AstIntegrityOrInvariantViolation {
                invariant_id: "RF-M4-02".to_string(),
                intercepted_command: "jury_member_spec".to_string(),
                reason: "JuryMemberSpec requires non-empty vendor, model_id, and agent_command"
                    .to_string(),
                remediation: "Provide valid vendor, model_id, and agent_command values."
                    .to_string(),
            });
        }
        Ok(Self {
            vendor,
            model_id,
            agent_command,
        })
    }
}

/// Request payload for dispatching a multi-model review jury in a worktree (RF-M4-02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JuryDispatchRequest {
    pub cycle_id: String,
    pub task_id: String,
    pub worktree_path: PathBuf,
    pub prompt: String,
    pub timeout_ms: u64,
}

impl JuryDispatchRequest {
    /// Creates a `JuryDispatchRequest` with a default 120s per-juror timeout.
    pub fn new(
        cycle_id: impl Into<String>,
        task_id: impl Into<String>,
        worktree_path: impl Into<PathBuf>,
        prompt: impl Into<String>,
    ) -> Self {
        Self {
            cycle_id: cycle_id.into(),
            task_id: task_id.into(),
            worktree_path: worktree_path.into(),
            prompt: prompt.into(),
            timeout_ms: 120_000,
        }
    }
}

/// Aggregated result of dispatching all jury members and evaluating consensus (RF-M4-02).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JuryDispatchReport {
    pub votes: Vec<VendorReviewVote>,
    pub failed_members: Vec<String>,
    pub consensus: CrossVendorConsensusOutcome,
}

/// Dispatches a multi-vendor review jury and evaluates votes via `CrossVendorConsensusPolicy` (RF-M4-02).
#[derive(Debug, Clone)]
pub struct MultiModelJuryDispatcher {
    policy: CrossVendorConsensusPolicy,
    members: Vec<JuryMemberSpec>,
}

impl MultiModelJuryDispatcher {
    /// Constructs a new `MultiModelJuryDispatcher` with the given policy and jury members.
    pub fn new(
        policy: CrossVendorConsensusPolicy,
        members: Vec<JuryMemberSpec>,
    ) -> Result<Self, DomainViolation> {
        if members.is_empty() {
            return Err(DomainViolation::AstIntegrityOrInvariantViolation {
                invariant_id: "RF-M4-02".to_string(),
                intercepted_command: "multi_model_jury_dispatcher".to_string(),
                reason: "MultiModelJuryDispatcher requires at least one JuryMemberSpec".to_string(),
                remediation: "Configure at least two distinct vendor jury members.".to_string(),
            });
        }
        Ok(Self { policy, members })
    }

    pub fn policy(&self) -> CrossVendorConsensusPolicy {
        self.policy
    }

    pub fn members(&self) -> &[JuryMemberSpec] {
        &self.members
    }

    /// Dispatches all configured jurors using the default `AsyncExecutionSupervisor`.
    pub fn dispatch_jury(
        &self,
        request: &JuryDispatchRequest,
    ) -> Result<JuryDispatchReport, DomainViolation> {
        let supervisor = AsyncExecutionSupervisor::new();
        self.dispatch_jury_with_supervisor(request, &supervisor)
    }

    /// Dispatches all configured jurors using the provided `AsyncExecutionSupervisorPort`.
    pub fn dispatch_jury_with_supervisor(
        &self,
        request: &JuryDispatchRequest,
        supervisor: &dyn AsyncExecutionSupervisorPort,
    ) -> Result<JuryDispatchReport, DomainViolation> {
        if !request.worktree_path.exists() {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "multi_model_jury_dispatcher".to_string(),
                details: format!(
                    "Worktree path does not exist: {}",
                    request.worktree_path.display()
                ),
            });
        }

        let working_dir = request.worktree_path.to_string_lossy().to_string();
        let mut votes = Vec::with_capacity(self.members.len());
        let mut failed_members = Vec::new();

        for member in &self.members {
            let (command, args) = resolve_juror_command(&member.agent_command, &request.prompt);
            let exec_req = SupervisedExecutionRequest {
                command,
                args,
                working_dir: working_dir.clone(),
                timeout_ms: request.timeout_ms,
            };

            match supervisor.execute_supervised(&exec_req) {
                Ok(outcome) if outcome.exit_code == 0 => {
                    match parse_juror_vote_output(member, &outcome.stdout_tail) {
                        Ok(vote) => votes.push(vote),
                        Err(err) => failed_members
                            .push(format!("{}/{}: {}", member.vendor, member.model_id, err)),
                    }
                }
                Ok(outcome) => {
                    failed_members.push(format!(
                        "{}/{}: exit_code={}",
                        member.vendor, member.model_id, outcome.exit_code
                    ));
                }
                Err(err) => {
                    failed_members.push(format!("{}/{}: {}", member.vendor, member.model_id, err));
                }
            }
        }

        let consensus = self.policy.evaluate(&votes);
        Ok(JuryDispatchReport {
            votes,
            failed_members,
            consensus,
        })
    }
}

fn resolve_juror_command(agent_command: &str, prompt: &str) -> (String, Vec<String>) {
    let trimmed = agent_command.trim();
    if let Some(known_args) = BuilderAgentDispatcher::format_known_agent_args(trimmed, prompt) {
        return (trimmed.to_string(), known_args);
    }
    let mut parts = trimmed.split_whitespace();
    let cmd = parts.next().unwrap_or(trimmed).to_string();
    let args: Vec<String> = parts.map(String::from).collect();
    (cmd, args)
}

/// Parses a juror's stdout into a `VendorReviewVote` from JSON or key-value lines.
pub fn parse_juror_vote_output(
    member: &JuryMemberSpec,
    raw_output: &str,
) -> Result<VendorReviewVote, DomainViolation> {
    let trimmed = raw_output.trim();
    if let Some(json_slice) = extract_json_object(trimmed)
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(json_slice)
        && let Some(approved) = val.get("approved").and_then(|v| v.as_bool())
        && let Some(confidence_u64) = val.get("confidence").and_then(|v| v.as_u64())
        && (1..=10).contains(&confidence_u64)
    {
        let rationale = val
            .get("rationale")
            .and_then(|v| v.as_str())
            .unwrap_or("No rationale provided")
            .trim()
            .to_string();
        return Ok(VendorReviewVote {
            vendor: member.vendor.clone(),
            model_id: member.model_id.clone(),
            approved,
            confidence: confidence_u64 as u8,
            rationale,
        });
    }

    let mut approved: Option<bool> = None;
    let mut confidence: Option<u8> = None;
    let mut rationale = String::new();

    for line in trimmed.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("APPROVED:") {
            approved = rest.trim().parse::<bool>().ok();
        } else if let Some(rest) = l.strip_prefix("CONFIDENCE:") {
            if let Ok(c) = rest.trim().parse::<u8>()
                && (1..=10).contains(&c)
            {
                confidence = Some(c);
            }
        } else if let Some(rest) = l.strip_prefix("RATIONALE:") {
            rationale = rest.trim().to_string();
        }
    }

    if let (Some(app), Some(conf)) = (approved, confidence) {
        if rationale.is_empty() {
            rationale = "No rationale provided".to_string();
        }
        return Ok(VendorReviewVote {
            vendor: member.vendor.clone(),
            model_id: member.model_id.clone(),
            approved: app,
            confidence: conf,
            rationale,
        });
    }

    Err(DomainViolation::InfrastructureBoundaryFault {
        subsystem: "multi_model_jury_dispatcher".to_string(),
        details: format!(
            "Failed to parse juror vote output for {}/{}",
            member.vendor, member.model_id
        ),
    })
}

fn extract_json_object(input: &str) -> Option<&str> {
    let start = input.find('{')?;
    let end = input.rfind('}')?;
    if end > start {
        Some(&input[start..=end])
    } else {
        None
    }
}
