// Builder agent dispatch between RED and GREEN phases (TASK-007 / RF-007 / RN-007).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::async_supervisor::AsyncExecutionSupervisor;
use crate::builder_agent_dispatch::{EphemeralTaskBriefGuard, compile_worktree_task_brief};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use trustkit_core::entities::{
    BatchExecutionConfig, DEFAULT_TASK_BRIEF_TOKEN_BUDGET, ToolCachingPolicy,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::{
    AsyncExecutionSupervisorPort, BuilderAgentDispatcherPort, SupervisedExecutionOutcome,
    SupervisedExecutionRequest,
};

#[derive(Debug, Clone)]
pub struct BuilderAgentDispatcher {
    agent_command: Option<String>,
    spec_file: Option<String>,
    cargo_target_dir_prefix: String,
    custom_prefix_set: bool,
    caching_policy: ToolCachingPolicy,
    batch_config: BatchExecutionConfig,
    task_context_budget: usize,
    red_failure_evidence: String,
}

impl Default for BuilderAgentDispatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl BuilderAgentDispatcher {
    pub fn new() -> Self {
        Self {
            agent_command: None,
            spec_file: None,
            cargo_target_dir_prefix: "target/isolated".to_string(),
            custom_prefix_set: false,
            caching_policy: ToolCachingPolicy::default(),
            batch_config: BatchExecutionConfig::default(),
            task_context_budget: DEFAULT_TASK_BRIEF_TOKEN_BUDGET,
            red_failure_evidence: String::new(),
        }
    }

    pub fn with_task_context_budget(mut self, token_budget: usize) -> Self {
        self.task_context_budget = token_budget;
        self
    }

    pub fn with_red_failure_evidence(mut self, evidence: impl Into<String>) -> Self {
        self.red_failure_evidence = evidence.into();
        self
    }

    pub fn task_context_budget(&self) -> usize {
        self.task_context_budget
    }

    pub fn with_agent_command(mut self, cmd: impl Into<String>) -> Self {
        self.agent_command = Some(cmd.into());
        self
    }

    pub fn with_spec_file(mut self, spec_file: impl Into<String>) -> Self {
        self.spec_file = Some(spec_file.into());
        self
    }

    pub fn with_cargo_target_dir_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.cargo_target_dir_prefix = prefix.into();
        self.custom_prefix_set = true;
        self
    }

    pub fn with_caching_policy(mut self, policy: ToolCachingPolicy) -> Self {
        self.caching_policy = policy;
        self
    }

    pub fn with_batch_config(mut self, config: BatchExecutionConfig) -> Self {
        self.batch_config = config;
        self
    }

    pub fn caching_policy(&self) -> &ToolCachingPolicy {
        &self.caching_policy
    }

    pub fn batch_config(&self) -> &BatchExecutionConfig {
        &self.batch_config
    }

    pub fn resolve_target_dir(&self, task_id: &str) -> String {
        if !self.custom_prefix_set
            && let Some(shared) = self.caching_policy.resolve_cargo_target_dir()
        {
            return shared.to_string();
        }
        format!(
            "{}_{}",
            self.cargo_target_dir_prefix,
            task_id.to_lowercase().replace('-', "_")
        )
    }

    /// Formats non-interactive CLI arguments for known coding agent CLIs.
    pub fn format_known_agent_args(bin: &str, prompt: &str) -> Option<Vec<String>> {
        let name = Path::new(bin)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(bin)
            .to_ascii_lowercase();
        match name.as_str() {
            "agy" | "antigravity" => Some(vec![
                "-p".to_string(),
                prompt.to_string(),
                "--mode".to_string(),
                "auto".to_string(),
                "--dangerously-skip-permissions".to_string(),
            ]),
            "claude" => Some(vec![
                "-p".to_string(),
                prompt.to_string(),
                "--permission-mode".to_string(),
                "acceptEdits".to_string(),
                "--allowedTools".to_string(),
                "Edit,Write,Read,Glob,Grep,Bash".to_string(),
            ]),
            "gemini" => Some(vec![
                "-p".to_string(),
                prompt.to_string(),
                "--yolo".to_string(),
            ]),
            "codex" => Some(vec![
                "exec".to_string(),
                prompt.to_string(),
                "--full-auto".to_string(),
            ]),
            _ => None,
        }
    }

    /// Resolves an installed coding agent CLI from the provided PATH directories.
    pub fn resolve_auto_agent_from_dirs(
        dirs: &[std::path::PathBuf],
    ) -> Result<String, DomainViolation> {
        let candidates = ["agy", "claude", "gemini", "codex"];
        for candidate in candidates {
            for dir in dirs {
                let full = dir.join(candidate);
                if full.is_file() {
                    return Ok(candidate.to_string());
                }
            }
        }
        Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: "builder_agent_dispatcher".to_string(),
            details: "Auto-detection for --agent-cmd failed: none of 'agy', 'claude', 'gemini', or 'codex' were found in PATH. Pass an explicit command like --agent-cmd agy.".to_string(),
        })
    }

    fn resolve_auto_agent_command() -> Result<String, DomainViolation> {
        let path_var = std::env::var_os("PATH").unwrap_or_default();
        let dirs: Vec<std::path::PathBuf> = std::env::split_paths(&path_var).collect();
        Self::resolve_auto_agent_from_dirs(&dirs)
    }

    pub fn build_autonomous_prompt(
        cycle_id: &str,
        task_id: &str,
        spec_file: &str,
        worktree_path: &str,
        target_test_file: &str,
        expected_files_csv: &str,
    ) -> String {
        let expected: Vec<String> = expected_files_csv
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect();
        compile_worktree_task_brief(
            cycle_id,
            task_id,
            spec_file,
            Path::new(worktree_path),
            target_test_file,
            &expected,
            "",
            DEFAULT_TASK_BRIEF_TOKEN_BUDGET,
        )
        .map(|b| b.as_prompt().to_string())
        .unwrap_or_else(|_| format!("Implement task {task_id} for cycle {cycle_id}"))
    }
}

impl BuilderAgentDispatcherPort for BuilderAgentDispatcher {
    fn dispatch_builder_in_worktree(
        &self,
        _cycle_id: &str,
        task_id: &str,
        worktree_path: &str,
        _target_test_file: &str,
        expected_files: &[String],
    ) -> Result<SupervisedExecutionOutcome, DomainViolation> {
        let wt = Path::new(worktree_path);
        if !wt.exists() {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "builder_agent_dispatcher".to_string(),
                details: format!("Worktree path does not exist: {worktree_path}"),
            });
        }

        let raw_cmd = self
            .agent_command
            .as_deref()
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .ok_or_else(|| DomainViolation::InfrastructureBoundaryFault {
                subsystem: "builder_agent_dispatcher".to_string(),
                details: "No --agent-cmd configured; refusing to simulate task implementation without a builder agent.".to_string(),
            })?;

        for file in expected_files {
            let file_path = wt.join(file);
            if !file_path.exists() {
                if let Some(parent) = file_path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let placeholder = format!(
                    "// Production implementation for {}\n// Verified under strict TDD\n",
                    task_id
                );
                let _ = fs::write(&file_path, placeholder);
            }
        }

        let pre_agent_snapshot = snapshot_worktree_files(wt);

        let resolved_cmd_raw = if raw_cmd.eq_ignore_ascii_case("auto") {
            Self::resolve_auto_agent_command()?
        } else {
            raw_cmd.to_string()
        };

        let resolved_spec = self
            .spec_file
            .clone()
            .unwrap_or_else(|| format!("docs/specs/{_cycle_id}/spec.md"));
        let expected_files_csv = expected_files.join(",");
        let brief = compile_worktree_task_brief(
            _cycle_id,
            task_id,
            &resolved_spec,
            wt,
            _target_test_file,
            expected_files,
            &self.red_failure_evidence,
            self.task_context_budget,
        )?;
        let mut brief_guard = EphemeralTaskBriefGuard::materialize(wt, &brief)?;
        let brief_file_str = brief_guard.path().to_string_lossy().to_string();
        let autonomous_prompt = brief.as_prompt().to_string();

        let has_templates = resolved_cmd_raw.contains("{cycle_id}")
            || resolved_cmd_raw.contains("{task_id}")
            || resolved_cmd_raw.contains("{spec_file}")
            || resolved_cmd_raw.contains("{target_test_file}")
            || resolved_cmd_raw.contains("{expected_files}")
            || resolved_cmd_raw.contains("{worktree_path}");

        let rendered_cmd = resolved_cmd_raw
            .replace("{cycle_id}", _cycle_id)
            .replace("{task_id}", task_id)
            .replace("{spec_file}", &resolved_spec)
            .replace("{target_test_file}", _target_test_file)
            .replace("{expected_files}", &expected_files_csv)
            .replace("{worktree_path}", worktree_path);

        let parts = split_shell_command(&rendered_cmd)?;
        if parts.is_empty() {
            brief_guard.cleanup();
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "builder_agent_dispatcher".to_string(),
                details: "Builder agent command cannot be empty".to_string(),
            });
        }

        let (command, args) = if !has_templates && parts.len() == 1 {
            if let Some(known_args) = Self::format_known_agent_args(&parts[0], &autonomous_prompt) {
                (parts[0].clone(), known_args)
            } else {
                (parts[0].clone(), Vec::new())
            }
        } else {
            (parts[0].clone(), parts[1..].to_vec())
        };

        let supervisor = AsyncExecutionSupervisor::new().with_env_vars(vec![
            ("TRUSTKIT_CYCLE_ID".to_string(), _cycle_id.to_string()),
            ("TRUSTKIT_TASK_ID".to_string(), task_id.to_string()),
            ("TRUSTKIT_SPEC_FILE".to_string(), resolved_spec),
            (
                "TRUSTKIT_TARGET_TEST_FILE".to_string(),
                _target_test_file.to_string(),
            ),
            ("TRUSTKIT_EXPECTED_FILES".to_string(), expected_files_csv),
            (
                "TRUSTKIT_WORKTREE_PATH".to_string(),
                worktree_path.to_string(),
            ),
            ("TRUSTKIT_BRIEF_FILE".to_string(), brief_file_str),
            ("TRUSTKIT_PROMPT".to_string(), autonomous_prompt),
        ]);

        let request = SupervisedExecutionRequest {
            command: command.clone(),
            args,
            working_dir: worktree_path.to_string(),
            timeout_ms: 600_000,
        };

        let outcome = supervisor.execute_supervised(&request);
        brief_guard.cleanup();
        let outcome = outcome?;
        if outcome.exit_code != 0 {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "builder_agent_dispatcher".to_string(),
                details: format!(
                    "Builder agent '{}' exited with code {} for {} (stdout: {}; stderr: {})",
                    command,
                    outcome.exit_code,
                    task_id,
                    outcome.stdout_tail.trim(),
                    outcome.stderr_tail.trim()
                ),
            });
        }
        let post_agent_snapshot = snapshot_worktree_files(wt);
        if pre_agent_snapshot == post_agent_snapshot {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "builder_agent_dispatcher".to_string(),
                details: format!(
                    "Builder agent '{}' exited with code 0 for {} without modifying or creating any real file beyond initial placeholders (silent no-op)",
                    command, task_id
                ),
            });
        }
        Ok(outcome)
    }
}

/// Captures a deterministic content hash snapshot of worktree files, excluding ephemeral and VCS/build dirs.
fn snapshot_worktree_files(root: &Path) -> BTreeMap<PathBuf, [u8; 32]> {
    let mut snapshot = BTreeMap::new();
    collect_worktree_hashes(root, root, &mut snapshot);
    snapshot
}

fn collect_worktree_hashes(root: &Path, dir: &Path, out: &mut BTreeMap<PathBuf, [u8; 32]>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if matches!(
            name_str.as_ref(),
            ".git" | "target" | "node_modules" | ".trustkit"
        ) || (dir == root && name_str == "TASK_BRIEF.md")
        {
            continue;
        }
        let Ok(ft) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if ft.is_dir() {
            collect_worktree_hashes(root, &path, out);
        } else if ft.is_file()
            && let Ok(bytes) = fs::read(&path)
        {
            let rel = path.strip_prefix(root).unwrap_or(&path).to_path_buf();
            out.insert(rel, *blake3::hash(&bytes).as_bytes());
        }
    }
}

/// Splits a command string into executable and arguments while preserving single/double quoted segments.
fn split_shell_command(cmd: &str) -> Result<Vec<String>, DomainViolation> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut chars = cmd.chars().peekable();

    while let Some(ch) = chars.next() {
        match quote {
            Some(q) if ch == q => {
                quote = None;
            }
            Some(_) if ch == '\\' && quote == Some('"') => {
                if let Some(next_ch) = chars.next() {
                    current.push(next_ch);
                }
            }
            Some(_) => current.push(ch),
            None if ch == '\'' || ch == '"' => {
                quote = Some(ch);
            }
            None if ch.is_whitespace() => {
                if !current.is_empty() {
                    parts.push(std::mem::take(&mut current));
                }
            }
            None => current.push(ch),
        }
    }

    if quote.is_some() {
        return Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: "builder_agent_dispatcher".to_string(),
            details: "Unterminated quote in --agent-cmd".to_string(),
        });
    }

    if !current.is_empty() {
        parts.push(current);
    }
    Ok(parts)
}
