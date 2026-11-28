// Domain events and observer port for `tk auto` executive progress feedback.
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureEventSummary {
    pub feature_id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskEventSummary {
    pub task_id: String,
    pub title: String,
    pub wave_index: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskExecutionStage {
    WorktreeProvisioned,
    RedVerified,
    BuilderDispatched,
    GreenVerified,
    CodeReviewed,
    CommittedAndMerged,
}

impl TaskExecutionStage {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WorktreeProvisioned => "WORKTREE",
            Self::RedVerified => "RED",
            Self::BuilderDispatched => "BUILDER",
            Self::GreenVerified => "GREEN",
            Self::CodeReviewed => "REVIEW",
            Self::CommittedAndMerged => "MERGE",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutoExecutionEvent {
    MilestoneFeaturesCreated {
        milestone_id: String,
        features: Vec<FeatureEventSummary>,
    },
    FeatureStarted {
        feature_id: String,
        title: String,
    },
    TasksCreated {
        scope_label: String,
        waves_count: usize,
        tasks: Vec<TaskEventSummary>,
    },
    WaveStarted {
        wave_index: u32,
        total_waves: usize,
    },
    TaskStarted {
        scope_label: String,
        task_id: String,
        title: String,
        wave_index: u32,
    },
    TaskStageUpdated {
        scope_label: String,
        task_id: String,
        stage: TaskExecutionStage,
    },
    TaskCompleted {
        scope_label: String,
        task_id: String,
        commit_sha: String,
    },
    FeatureCompleted {
        feature_id: String,
    },
    GateCleared {
        gate_number: u8,
        summary: String,
    },
}

impl AutoExecutionEvent {
    pub fn kind_code(&self) -> &'static str {
        match self {
            Self::MilestoneFeaturesCreated { .. } => "milestone_features_created",
            Self::FeatureStarted { .. } => "feature_started",
            Self::TasksCreated { .. } => "tasks_created",
            Self::WaveStarted { .. } => "wave_started",
            Self::TaskStarted { .. } => "task_started",
            Self::TaskStageUpdated { .. } => "task_stage_updated",
            Self::TaskCompleted { .. } => "task_completed",
            Self::FeatureCompleted { .. } => "feature_completed",
            Self::GateCleared { .. } => "gate_cleared",
        }
    }

    pub fn format_executive_lines(&self) -> Vec<String> {
        match self {
            Self::MilestoneFeaturesCreated {
                milestone_id,
                features,
            } => {
                let mut lines = vec![format!(
                    "[tk auto] Features criadas para {} ({}):",
                    milestone_id,
                    features.len()
                )];
                for f in features {
                    lines.push(format!("  - {}: {}", f.feature_id, f.title));
                }
                lines
            }
            Self::FeatureStarted { feature_id, title } => {
                vec![format!(
                    "[tk auto] Feature {} em andamento: {}",
                    feature_id, title
                )]
            }
            Self::TasksCreated {
                scope_label,
                waves_count,
                tasks,
            } => {
                let mut lines = vec![format!(
                    "[tk auto] Tasks de {} criadas ({} waves, {} tasks):",
                    scope_label,
                    waves_count,
                    tasks.len()
                )];
                for t in tasks {
                    lines.push(format!(
                        "  - [W{}] {}: {}",
                        t.wave_index, t.task_id, t.title
                    ));
                }
                lines
            }
            Self::WaveStarted {
                wave_index,
                total_waves,
            } => {
                vec![format!(
                    "[tk auto] Executando wave {} de {}",
                    wave_index, total_waves
                )]
            }
            Self::TaskStarted {
                scope_label,
                task_id,
                title,
                wave_index,
            } => {
                vec![format!(
                    "[tk auto] Task {} de {} em andamento [W{}]: {}",
                    task_id, scope_label, wave_index, title
                )]
            }
            Self::TaskStageUpdated {
                scope_label,
                task_id,
                stage,
            } => {
                vec![format!(
                    "[tk auto] Task {} de {} -> etapa {} concluida",
                    task_id,
                    scope_label,
                    stage.as_str()
                )]
            }
            Self::TaskCompleted {
                scope_label,
                task_id,
                commit_sha,
            } => {
                let short_sha: String = commit_sha.chars().take(7).collect();
                vec![format!(
                    "[tk auto] Task {} de {} finalizada (commit {})",
                    task_id, scope_label, short_sha
                )]
            }
            Self::FeatureCompleted { feature_id } => {
                vec![format!("[tk auto] Feature {} finalizada", feature_id)]
            }
            Self::GateCleared {
                gate_number,
                summary,
            } => {
                vec![format!(
                    "[tk auto] Gate {} concluido: {}",
                    gate_number, summary
                )]
            }
        }
    }
}

pub trait AutoProgressObserverPort: Send + Sync {
    fn on_event(&self, event: &AutoExecutionEvent);
}
