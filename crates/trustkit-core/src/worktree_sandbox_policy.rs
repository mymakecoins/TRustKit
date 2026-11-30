// Worktree sandbox policy and ephemeral resource allocation (TASK-001 / RN-M2-01 / RF-M2-01).
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::errors::DomainViolation;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SandboxRuntimeMode {
    #[default]
    HostProcess,
    Container,
}

impl SandboxRuntimeMode {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::HostProcess => "host",
            Self::Container => "container",
        }
    }

    pub fn from_str_case_insensitive(val: &str) -> Option<Self> {
        match val.trim().to_ascii_lowercase().as_str() {
            "host" | "host_process" | "host-process" | "local" => Some(Self::HostProcess),
            "container" | "docker" | "podman" => Some(Self::Container),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EphemeralDatabaseStrategy {
    Disabled,
    SqliteCowClone { template_db_path: String },
    IsolatedSchema { schema_prefix: String },
    ContainerNamespace { project_prefix: String },
}

impl Default for EphemeralDatabaseStrategy {
    fn default() -> Self {
        Self::IsolatedSchema {
            schema_prefix: "tk_wt_".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeSandboxPolicy {
    pub enabled: bool,
    pub base_app_port: u16,
    pub base_db_port: u16,
    pub port_stride: u16,
    pub env_file_name: String,
    pub runtime_mode: SandboxRuntimeMode,
    pub database_strategy: EphemeralDatabaseStrategy,
}

impl Default for WorktreeSandboxPolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            base_app_port: 4100,
            base_db_port: 5500,
            port_stride: 10,
            env_file_name: ".env.trustkit".to_string(),
            runtime_mode: SandboxRuntimeMode::HostProcess,
            database_strategy: EphemeralDatabaseStrategy::default(),
        }
    }
}

impl WorktreeSandboxPolicy {
    pub fn new(
        enabled: bool,
        base_app_port: u16,
        base_db_port: u16,
        port_stride: u16,
        env_file_name: impl Into<String>,
        runtime_mode: SandboxRuntimeMode,
        database_strategy: EphemeralDatabaseStrategy,
    ) -> Result<Self, DomainViolation> {
        let env_file_name = env_file_name.into();
        if enabled {
            if base_app_port == 0 || base_db_port == 0 {
                return Err(sandbox_violation(
                    "base_app_port and base_db_port must be non-zero when sandbox is enabled",
                    "Configure valid non-zero base ports in [harness.worktree.sandbox].",
                ));
            }
            if base_app_port == base_db_port {
                return Err(sandbox_violation(
                    "base_app_port and base_db_port cannot be identical",
                    "Assign distinct port ranges for application and database ports.",
                ));
            }
            if port_stride == 0 {
                return Err(sandbox_violation(
                    "port_stride must be at least 1 when sandbox is enabled",
                    "Set port_stride >= 1 to guarantee collision-free port allocation.",
                ));
            }
            if env_file_name.trim().is_empty() || env_file_name.contains("..") {
                return Err(sandbox_violation(
                    "env_file_name must be a non-empty relative filename without '..'",
                    "Use a safe filename such as '.env.trustkit'.",
                ));
            }
        }

        match &database_strategy {
            EphemeralDatabaseStrategy::SqliteCowClone { template_db_path }
                if template_db_path.trim().is_empty() =>
            {
                return Err(sandbox_violation(
                    "template_db_path cannot be empty for SqliteCowClone strategy",
                    "Provide a valid SQLite template database path.",
                ));
            }
            EphemeralDatabaseStrategy::IsolatedSchema { schema_prefix }
                if schema_prefix.trim().is_empty() =>
            {
                return Err(sandbox_violation(
                    "schema_prefix cannot be empty for IsolatedSchema strategy",
                    "Provide a non-empty schema prefix such as 'tk_wt_'.",
                ));
            }
            EphemeralDatabaseStrategy::ContainerNamespace { project_prefix }
                if project_prefix.trim().is_empty() =>
            {
                return Err(sandbox_violation(
                    "project_prefix cannot be empty for ContainerNamespace strategy",
                    "Provide a non-empty container project prefix such as 'tk_'.",
                ));
            }
            _ => {}
        }

        Ok(Self {
            enabled,
            base_app_port,
            base_db_port,
            port_stride,
            env_file_name,
            runtime_mode,
            database_strategy,
        })
    }

    pub fn allocate_for_task(
        &self,
        task_id: &str,
        worker_index: u16,
    ) -> Result<EphemeralResourceAllocation, DomainViolation> {
        let trimmed_task = task_id.trim();
        if trimmed_task.is_empty() {
            return Err(sandbox_violation(
                "task_id cannot be empty when allocating sandbox resources",
                "Pass a valid atomic task identifier such as 'TASK-001'.",
            ));
        }

        let offset = worker_index.checked_mul(self.port_stride).ok_or_else(|| {
            sandbox_violation(
                "worker_index * port_stride overflowed u16 port range",
                "Reduce worker_index or port_stride.",
            )
        })?;
        let app_port = self.base_app_port.checked_add(offset).ok_or_else(|| {
            sandbox_violation(
                "allocated app_port overflowed u16 port range",
                "Lower base_app_port or port_stride.",
            )
        })?;
        let db_port = self.base_db_port.checked_add(offset).ok_or_else(|| {
            sandbox_violation(
                "allocated db_port overflowed u16 port range",
                "Lower base_db_port or port_stride.",
            )
        })?;

        if app_port == db_port {
            return Err(sandbox_violation(
                "allocated app_port and db_port collided",
                "Separate base_app_port and base_db_port ranges.",
            ));
        }

        let slug = sanitize_task_slug(trimmed_task);
        let isolated_db_identifier = match &self.database_strategy {
            EphemeralDatabaseStrategy::Disabled => "disabled".to_string(),
            EphemeralDatabaseStrategy::SqliteCowClone { .. } => {
                format!(".trustkit/sandbox/{slug}/ephemeral.db")
            }
            EphemeralDatabaseStrategy::IsolatedSchema { schema_prefix } => {
                format!("{schema_prefix}{slug}")
            }
            EphemeralDatabaseStrategy::ContainerNamespace { project_prefix } => {
                format!("{project_prefix}{slug}")
            }
        };

        Ok(EphemeralResourceAllocation {
            task_id: trimmed_task.to_string(),
            worker_index,
            app_port,
            db_port,
            env_file_name: self.env_file_name.clone(),
            runtime_mode: self.runtime_mode,
            isolated_db_identifier,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EphemeralResourceAllocation {
    pub task_id: String,
    pub worker_index: u16,
    pub app_port: u16,
    pub db_port: u16,
    pub env_file_name: String,
    pub runtime_mode: SandboxRuntimeMode,
    pub isolated_db_identifier: String,
}

impl EphemeralResourceAllocation {
    pub fn env_pairs(&self) -> Vec<(String, String)> {
        vec![
            (
                "TRUSTKIT_WT_INDEX".to_string(),
                self.worker_index.to_string(),
            ),
            (
                "TRUSTKIT_WT_APP_PORT".to_string(),
                self.app_port.to_string(),
            ),
            ("TRUSTKIT_WT_DB_PORT".to_string(), self.db_port.to_string()),
            ("TRUSTKIT_WT_TASK_ID".to_string(), self.task_id.clone()),
            (
                "TRUSTKIT_WT_DB_NAMESPACE".to_string(),
                self.isolated_db_identifier.clone(),
            ),
            (
                "TRUSTKIT_WT_RUNTIME".to_string(),
                self.runtime_mode.as_str().to_string(),
            ),
        ]
    }

    pub fn render_env_file(&self) -> String {
        self.env_pairs()
            .into_iter()
            .map(|(k, v)| format!("{k}={v}\n"))
            .collect()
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

fn sandbox_violation(reason: impl Into<String>, remediation: impl Into<String>) -> DomainViolation {
    DomainViolation::AstIntegrityOrInvariantViolation {
        invariant_id: "RN-M2-01".to_string(),
        intercepted_command: "worktree_sandbox_policy".to_string(),
        reason: reason.into(),
        remediation: remediation.into(),
    }
}
