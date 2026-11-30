// StatefulWorktreeProvider implementing WorktreeIsolationPort with sandbox allocation (RF-M2-02).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use trustkit_core::entities::{
    EphemeralDatabaseStrategy, EphemeralResourceAllocation, WorktreeSandboxPolicy,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::{WorktreeIsolationPort, WorktreeStatus};
use trustkit_core::special_cases::WorktreeAllocation;

use crate::worktree_merge_dirty_guard::SandboxTeardownAndMergeGuard;
use crate::worktree_provider::WorktreeIsolationProvider;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatefulWorktreeProvision {
    pub allocation: WorktreeAllocation,
    pub sandbox: Option<EphemeralResourceAllocation>,
    pub env_file_path: Option<PathBuf>,
}

#[derive(Debug, Default)]
struct AllocationRegistry {
    by_task: BTreeMap<String, EphemeralResourceAllocation>,
    used_indices: BTreeSet<u16>,
}

impl AllocationRegistry {
    fn reserve_index(&mut self, task_id: &str) -> Result<u16, DomainViolation> {
        if let Some(existing) = self.by_task.get(task_id) {
            return Ok(existing.worker_index);
        }
        for idx in 0..=u16::MAX {
            if !self.used_indices.contains(&idx) {
                self.used_indices.insert(idx);
                return Ok(idx);
            }
        }
        Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: "stateful_worktree_provider".to_string(),
            details: "Exhausted u16 worker index space for active worktrees".to_string(),
        })
    }

    fn record(&mut self, allocation: EphemeralResourceAllocation) {
        self.used_indices.insert(allocation.worker_index);
        self.by_task.insert(allocation.task_id.clone(), allocation);
    }

    fn release(&mut self, task_id: &str) -> Option<EphemeralResourceAllocation> {
        if let Some(removed) = self.by_task.remove(task_id) {
            self.used_indices.remove(&removed.worker_index);
            return Some(removed);
        }
        None
    }
}

#[derive(Debug)]
pub struct StatefulWorktreeProvider {
    inner: WorktreeIsolationProvider,
    policy: WorktreeSandboxPolicy,
    registry: Mutex<AllocationRegistry>,
}

impl StatefulWorktreeProvider {
    pub fn new(repo_root: impl Into<PathBuf>, policy: WorktreeSandboxPolicy) -> Self {
        Self::with_provider(WorktreeIsolationProvider::new(repo_root), policy)
    }

    pub fn with_default_policy(repo_root: impl Into<PathBuf>) -> Self {
        Self::new(repo_root, WorktreeSandboxPolicy::default())
    }

    pub fn with_provider(inner: WorktreeIsolationProvider, policy: WorktreeSandboxPolicy) -> Self {
        Self {
            inner,
            policy,
            registry: Mutex::new(AllocationRegistry::default()),
        }
    }

    pub fn inner(&self) -> &WorktreeIsolationProvider {
        &self.inner
    }

    pub fn policy(&self) -> &WorktreeSandboxPolicy {
        &self.policy
    }

    pub fn allocation_for(&self, task_id: &str) -> Option<EphemeralResourceAllocation> {
        let guard = self.registry.lock().ok()?;
        guard.by_task.get(task_id.trim()).cloned()
    }

    pub fn active_allocations(&self) -> Vec<EphemeralResourceAllocation> {
        match self.registry.lock() {
            Ok(guard) => guard.by_task.values().cloned().collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn provision_stateful(
        &self,
        cycle_id: &str,
        task_id: &str,
        base_branch: &str,
    ) -> Result<StatefulWorktreeProvision, DomainViolation> {
        let trimmed_task = task_id.trim();
        let sandbox = if self.policy.enabled {
            let worker_index = {
                let mut guard = self.lock_registry()?;
                guard.reserve_index(trimmed_task)?
            };
            match self.policy.allocate_for_task(trimmed_task, worker_index) {
                Ok(alloc) => Some(alloc),
                Err(err) => {
                    if let Ok(mut guard) = self.registry.lock()
                        && !guard.by_task.contains_key(trimmed_task)
                    {
                        guard.used_indices.remove(&worker_index);
                    }
                    return Err(err);
                }
            }
        } else {
            None
        };

        let allocation = self
            .inner
            .provision_worktree(cycle_id, trimmed_task, base_branch)?;

        let env_file_path =
            if let (Some(sb), Some(wt_path)) = (&sandbox, allocation.worktree_path()) {
                let wt_root = Path::new(wt_path);
                self.ensure_git_exclude_entries(wt_root)?;
                let env_path = wt_root.join(&sb.env_file_name);
                fs::write(&env_path, sb.render_env_file()).map_err(|e| {
                    DomainViolation::InfrastructureBoundaryFault {
                        subsystem: "stateful_worktree_provider".to_string(),
                        details: format!("Failed to write sandbox env file {:?}: {e}", env_path),
                    }
                })?;
                self.materialize_ephemeral_database(wt_root, sb)?;
                let mut guard = self.lock_registry()?;
                guard.record(sb.clone());
                Some(env_path)
            } else {
                None
            };

        Ok(StatefulWorktreeProvision {
            allocation,
            sandbox,
            env_file_path,
        })
    }

    fn lock_registry(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, AllocationRegistry>, DomainViolation> {
        self.registry
            .lock()
            .map_err(|_| DomainViolation::InfrastructureBoundaryFault {
                subsystem: "stateful_worktree_provider".to_string(),
                details: "StatefulWorktreeProvider registry mutex poisoned".to_string(),
            })
    }

    fn materialize_ephemeral_database(
        &self,
        wt_root: &Path,
        sandbox: &EphemeralResourceAllocation,
    ) -> Result<(), DomainViolation> {
        if let EphemeralDatabaseStrategy::SqliteCowClone { template_db_path } =
            &self.policy.database_strategy
        {
            let template_candidate = Path::new(template_db_path);
            let source_path = if template_candidate.is_absolute() {
                template_candidate.to_path_buf()
            } else {
                self.inner.repo_root().join(template_candidate)
            };
            let target_path = wt_root.join(&sandbox.isolated_db_identifier);
            if let Some(parent) = target_path.parent() {
                fs::create_dir_all(parent).map_err(|e| {
                    DomainViolation::InfrastructureBoundaryFault {
                        subsystem: "stateful_worktree_provider".to_string(),
                        details: format!("Failed to create sandbox db dir {:?}: {e}", parent),
                    }
                })?;
            }
            fs::copy(&source_path, &target_path).map_err(|e| {
                DomainViolation::InfrastructureBoundaryFault {
                    subsystem: "stateful_worktree_provider".to_string(),
                    details: format!(
                        "Failed to clone SQLite template {:?} to {:?}: {e}",
                        source_path, target_path
                    ),
                }
            })?;
        }
        Ok(())
    }

    fn ensure_git_exclude_entries(&self, wt_root: &Path) -> Result<(), DomainViolation> {
        let output = Command::new("git")
            .current_dir(wt_root)
            .args(["rev-parse", "--git-common-dir"])
            .output()
            .map_err(|e| DomainViolation::InfrastructureBoundaryFault {
                subsystem: "stateful_worktree_provider".to_string(),
                details: format!("Failed to resolve git common dir: {e}"),
            })?;

        if !output.status.success() {
            return Ok(());
        }

        let common_dir_raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if common_dir_raw.is_empty() {
            return Ok(());
        }
        let common_dir_path = Path::new(&common_dir_raw);
        let common_dir = if common_dir_path.is_absolute() {
            common_dir_path.to_path_buf()
        } else {
            wt_root.join(common_dir_path)
        };

        let info_dir = common_dir.join("info");
        fs::create_dir_all(&info_dir).map_err(|e| {
            DomainViolation::InfrastructureBoundaryFault {
                subsystem: "stateful_worktree_provider".to_string(),
                details: format!("Failed to create git info dir {:?}: {e}", info_dir),
            }
        })?;

        let exclude_path = info_dir.join("exclude");
        let existing = fs::read_to_string(&exclude_path).unwrap_or_default();
        let mut updated = existing.clone();
        let required_entries = [self.policy.env_file_name.as_str(), ".trustkit/"];

        let mut changed = false;
        for entry in required_entries {
            if !existing.lines().any(|line| line.trim() == entry) {
                if !updated.is_empty() && !updated.ends_with('\n') {
                    updated.push('\n');
                }
                updated.push_str(entry);
                updated.push('\n');
                changed = true;
            }
        }

        if changed {
            fs::write(&exclude_path, updated).map_err(|e| {
                DomainViolation::InfrastructureBoundaryFault {
                    subsystem: "stateful_worktree_provider".to_string(),
                    details: format!("Failed to update git exclude {:?}: {e}", exclude_path),
                }
            })?;
        }

        Ok(())
    }
}

impl WorktreeIsolationPort for StatefulWorktreeProvider {
    fn provision_worktree(
        &self,
        cycle_id: &str,
        task_id: &str,
        base_branch: &str,
    ) -> Result<WorktreeAllocation, DomainViolation> {
        self.provision_stateful(cycle_id, task_id, base_branch)
            .map(|res| res.allocation)
    }

    fn check_worktree_status(
        &self,
        worktree_path: &str,
    ) -> Result<WorktreeStatus, DomainViolation> {
        self.inner.check_worktree_status(worktree_path)
    }

    fn merge_and_prune_worktree(
        &self,
        task_id: &str,
        worktree_path: &str,
        target_branch: &str,
    ) -> Result<String, DomainViolation> {
        let report = SandboxTeardownAndMergeGuard::new(self.policy.clone()).teardown_and_merge(
            &self.inner,
            task_id,
            worktree_path,
            target_branch,
        )?;
        let mut guard = self.lock_registry()?;
        guard.release(task_id.trim());
        Ok(report.merged_commit_sha)
    }
}
