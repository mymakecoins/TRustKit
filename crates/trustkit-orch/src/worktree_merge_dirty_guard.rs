// Sandbox teardown and dirty-worktree merge guard (TASK-003 / RN-M2-03 / RF-M2-03).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::fs;
use std::path::Path;
use std::process::Command;
use trustkit_core::entities::WorktreeSandboxPolicy;
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::WorktreeIsolationPort;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxTeardownReport {
    pub task_id: String,
    pub merged_commit_sha: String,
    pub removed_env_file: bool,
    pub removed_sandbox_dir: bool,
}

#[derive(Debug, Clone)]
pub struct SandboxTeardownAndMergeGuard {
    policy: WorktreeSandboxPolicy,
}

impl Default for SandboxTeardownAndMergeGuard {
    fn default() -> Self {
        Self::with_default_policy()
    }
}

impl SandboxTeardownAndMergeGuard {
    pub fn new(policy: WorktreeSandboxPolicy) -> Self {
        Self { policy }
    }

    pub fn with_default_policy() -> Self {
        Self::new(WorktreeSandboxPolicy::default())
    }

    pub fn policy(&self) -> &WorktreeSandboxPolicy {
        &self.policy
    }

    pub fn is_ephemeral_artifact(&self, relative_path: &str) -> bool {
        let normalized = relative_path.trim().trim_matches('"').replace('\\', "/");
        let normalized = normalized.trim_end_matches('/');

        normalized == self.policy.env_file_name
            || normalized == ".trustkit"
            || normalized.starts_with(".trustkit/")
            || normalized == "target"
            || normalized.starts_with("target/")
            || normalized == "node_modules"
            || normalized.starts_with("node_modules/")
    }

    pub fn check_dirty_excluding_ephemeral(
        &self,
        worktree_path: &str,
    ) -> Result<Vec<String>, DomainViolation> {
        let wt_root = Path::new(worktree_path);
        if !wt_root.exists() {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "worktree_merge_dirty_guard".to_string(),
                details: format!("Worktree path does not exist: {}", worktree_path),
            });
        }

        let output = Command::new("git")
            .current_dir(wt_root)
            .args(["status", "--porcelain"])
            .output()
            .map_err(|e| DomainViolation::InfrastructureBoundaryFault {
                subsystem: "worktree_merge_dirty_guard".to_string(),
                details: format!("Failed to inspect git status in {:?}: {e}", wt_root),
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "worktree_merge_dirty_guard".to_string(),
                details: format!("git status --porcelain failed in {:?}: {stderr}", wt_root),
            });
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut dirty_paths = Vec::new();
        for line in stdout.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let raw_path = line.get(3..).unwrap_or(line).trim();
            let candidate = raw_path.rsplit(" -> ").next().unwrap_or(raw_path).trim();
            if !candidate.is_empty() && !self.is_ephemeral_artifact(candidate) {
                dirty_paths.push(candidate.to_string());
            }
        }

        Ok(dirty_paths)
    }

    pub fn teardown_ephemeral_artifacts(
        &self,
        task_id: &str,
        worktree_path: &str,
    ) -> Result<(bool, bool), DomainViolation> {
        let wt_root = Path::new(worktree_path);
        if !wt_root.exists() {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "worktree_merge_dirty_guard".to_string(),
                details: format!(
                    "Worktree path does not exist for teardown: {}",
                    worktree_path
                ),
            });
        }

        let mut removed_env_file = false;
        let env_path = wt_root.join(&self.policy.env_file_name);
        if env_path.exists() {
            fs::remove_file(&env_path).map_err(|e| {
                DomainViolation::InfrastructureBoundaryFault {
                    subsystem: "worktree_merge_dirty_guard".to_string(),
                    details: format!("Failed to remove sandbox env file {:?}: {e}", env_path),
                }
            })?;
            removed_env_file = true;
        }

        let mut removed_sandbox_dir = false;
        let slug = sanitize_task_slug(task_id);
        let sandbox_root = wt_root.join(".trustkit").join("sandbox");
        let task_sandbox_dir = sandbox_root.join(&slug);
        if task_sandbox_dir.exists() {
            fs::remove_dir_all(&task_sandbox_dir).map_err(|e| {
                DomainViolation::InfrastructureBoundaryFault {
                    subsystem: "worktree_merge_dirty_guard".to_string(),
                    details: format!(
                        "Failed to remove ephemeral sandbox directory {:?}: {e}",
                        task_sandbox_dir
                    ),
                }
            })?;
            removed_sandbox_dir = true;
        }

        if sandbox_root.exists() {
            let _ = fs::remove_dir(&sandbox_root);
        }

        Ok((removed_env_file, removed_sandbox_dir))
    }

    pub fn teardown_and_merge<P: WorktreeIsolationPort>(
        &self,
        provider: &P,
        task_id: &str,
        worktree_path: &str,
        target_branch: &str,
    ) -> Result<SandboxTeardownReport, DomainViolation> {
        let dirty_paths = self.check_dirty_excluding_ephemeral(worktree_path)?;
        if !dirty_paths.is_empty() {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "worktree_merge_dirty_guard".to_string(),
                details: format!(
                    "Cannot merge worktree for task '{}': worktree has uncommitted changes (RN-002 / RN-M2-03): {}",
                    task_id,
                    dirty_paths.join(", ")
                ),
            });
        }

        let (removed_env_file, removed_sandbox_dir) =
            self.teardown_ephemeral_artifacts(task_id, worktree_path)?;

        let merged_commit_sha =
            provider.merge_and_prune_worktree(task_id, worktree_path, target_branch)?;

        Ok(SandboxTeardownReport {
            task_id: task_id.trim().to_string(),
            merged_commit_sha,
            removed_env_file,
            removed_sandbox_dir,
        })
    }
}

fn sanitize_task_slug(task_id: &str) -> String {
    task_id
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}
