// Compact session context snapshot entities and selection policy (Issue #76 / TASK-001).
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::entities::{AtomicTask, CycleStatus, TaskExecutionNote, TaskNoteKind};
use crate::errors::DomainViolation;
use crate::next_step_guidance::{NextStepRecommendation, NextStepResolver};
use crate::ports::CycleEvidenceRepositoryPort;
use crate::special_cases::{
    ActiveCycleLookup, IssueLinkage, TddLifecycleState, WorktreeAllocation,
};

/// Default cap on active tactical notes included in compact session context.
pub const DEFAULT_CONTEXT_NOTES_LIMIT: usize = 3;

/// Remediation message when no active cycle or state database is present.
pub const NO_ACTIVE_CYCLE_REMEDIATION: &str =
    "Run 'trustkit init [--issue <ID>]' to initialize a new SDD cycle.";

/// Issue or local feature reference bound to the active SDD cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextIssueRef {
    LinkedIssue {
        issue_number: u64,
        issue_url: String,
        board_column: String,
    },
    LocalCycle {
        feature_slug: String,
    },
}

/// Compact summary of the single active or next pending atomic task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactTaskSummary {
    pub task_id: String,
    pub title: String,
    pub architectural_layer: String,
    pub wave_index: u32,
    pub selection_status: String,
    pub tdd_phase: String,
    pub target_test_file: String,
}

/// Selection algebraic outcome for the current focus task in the active cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FocusTaskSelection {
    InProgress(CompactTaskSummary),
    Pending(CompactTaskSummary),
    AllTasksCompleted { total_tasks: usize },
    NoTasksPlanned,
}

impl FocusTaskSelection {
    /// Returns the selected task ID when an in-progress or pending task is in focus.
    pub fn task_id(&self) -> Option<&str> {
        match self {
            Self::InProgress(task) | Self::Pending(task) => Some(task.task_id.as_str()),
            Self::AllTasksCompleted { .. } | Self::NoTasksPlanned => None,
        }
    }
}

/// Compact representation of an active tactical execution note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactTaskNote {
    pub note_id: u64,
    pub task_id: String,
    pub kind: TaskNoteKind,
    pub message: String,
}

impl From<&TaskExecutionNote> for CompactTaskNote {
    fn from(note: &TaskExecutionNote) -> Self {
        Self {
            note_id: note.note_id,
            task_id: note.task_id.clone(),
            kind: note.kind,
            message: note.message.clone(),
        }
    }
}

/// Live operational snapshot for an active SDD cycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveSessionContext {
    pub cycle_id: String,
    pub issue_ref: ContextIssueRef,
    pub current_gate: u8,
    pub gate_label: String,
    pub lifecycle_status: String,
    pub work_branch: String,
    pub completed_tasks: usize,
    pub total_tasks: usize,
    pub focus_task: FocusTaskSelection,
    pub recent_notes: Vec<CompactTaskNote>,
}

/// Null-free algebraic snapshot of the current session context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionContextSnapshot {
    Active(Box<ActiveSessionContext>),
    Empty { reason: String, remediation: String },
}

/// Full outcome including compact snapshot and deterministic next steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionContextOutcome {
    pub snapshot: SessionContextSnapshot,
    pub next_steps: Vec<NextStepRecommendation>,
}

/// Constructs a valid empty session context without requiring a database connection.
pub fn empty_session_context(reason: impl Into<String>) -> SessionContextOutcome {
    SessionContextOutcome {
        snapshot: SessionContextSnapshot::Empty {
            reason: reason.into(),
            remediation: NO_ACTIVE_CYCLE_REMEDIATION.to_string(),
        },
        next_steps: NextStepResolver::for_no_active_cycle(),
    }
}

/// Builds a compact session context snapshot from the active cycle, tasks, and tactical notes.
pub fn build_session_context_snapshot(
    repo: &dyn CycleEvidenceRepositoryPort,
    has_spec_populated: bool,
    has_task_files: bool,
    notes_limit: usize,
) -> Result<SessionContextOutcome, DomainViolation> {
    let ActiveCycleLookup::Found(cycle) = repo.find_active_cycle()? else {
        return Ok(empty_session_context("No active SDD cycle found."));
    };

    let tasks = repo.list_atomic_tasks(&cycle.cycle_id).unwrap_or_default();
    let focus_task = select_focus_task(&tasks);
    let completed_tasks = tasks
        .iter()
        .filter(|t| t.tdd_lifecycle_state.is_committed())
        .count();

    let effective_limit = if notes_limit == 0 {
        DEFAULT_CONTEXT_NOTES_LIMIT
    } else {
        notes_limit
    };
    let notes = load_relevant_notes(repo, &cycle.cycle_id, focus_task.task_id(), effective_limit);
    let has_tasks = !tasks.is_empty() || has_task_files;
    let next_steps =
        NextStepResolver::for_cycle_status(&cycle, &tasks, has_spec_populated, has_tasks);

    Ok(SessionContextOutcome {
        snapshot: SessionContextSnapshot::Active(Box::new(ActiveSessionContext {
            cycle_id: cycle.cycle_id.clone(),
            issue_ref: map_issue_ref(&cycle.issue_linkage),
            current_gate: cycle.current_gate.as_u8(),
            gate_label: cycle.current_gate.label().to_string(),
            lifecycle_status: map_cycle_status(cycle.lifecycle_status).to_string(),
            work_branch: cycle.work_branch.clone(),
            completed_tasks,
            total_tasks: tasks.len(),
            focus_task,
            recent_notes: notes.iter().map(CompactTaskNote::from).collect(),
        })),
        next_steps,
    })
}

fn load_relevant_notes(
    repo: &dyn CycleEvidenceRepositoryPort,
    cycle_id: &str,
    focus_task_id: Option<&str>,
    limit: usize,
) -> Vec<TaskExecutionNote> {
    let mut notes = match focus_task_id {
        Some(tid) => repo
            .list_task_notes(cycle_id, Some(tid), false, limit)
            .unwrap_or_default(),
        None => Vec::new(),
    };
    if notes.is_empty() {
        notes = repo
            .list_task_notes(cycle_id, None, false, limit)
            .unwrap_or_default();
    }
    notes.sort_by_key(|n| std::cmp::Reverse(n.note_id));
    if notes.len() > limit {
        notes.truncate(limit);
    }
    notes
}

fn select_focus_task(tasks: &[AtomicTask]) -> FocusTaskSelection {
    if tasks.is_empty() {
        return FocusTaskSelection::NoTasksPlanned;
    }

    let mut in_progress: Vec<(u8, &AtomicTask)> = tasks
        .iter()
        .filter_map(|task| in_progress_priority(task).map(|prio| (prio, task)))
        .collect();
    if !in_progress.is_empty() {
        in_progress.sort_by_key(|(prio, t)| (*prio, t.wave_index, t.task_id.as_str()));
        return FocusTaskSelection::InProgress(to_summary(in_progress[0].1, "in_progress"));
    }

    let mut pending: Vec<&AtomicTask> = tasks
        .iter()
        .filter(|task| task.tdd_lifecycle_state.is_awaiting_red())
        .collect();
    if !pending.is_empty() {
        pending.sort_by_key(|t| (t.wave_index, t.task_id.as_str()));
        return FocusTaskSelection::Pending(to_summary(pending[0], "pending"));
    }

    FocusTaskSelection::AllTasksCompleted {
        total_tasks: tasks.len(),
    }
}

fn in_progress_priority(task: &AtomicTask) -> Option<u8> {
    match &task.tdd_lifecycle_state {
        TddLifecycleState::RedVerified { .. } => Some(0),
        TddLifecycleState::GreenVerified { .. } => Some(1),
        TddLifecycleState::AwaitingRedPhase
            if matches!(
                task.worktree_allocation,
                WorktreeAllocation::Provisioned { .. }
            ) =>
        {
            Some(2)
        }
        _ => None,
    }
}

fn to_summary(task: &AtomicTask, selection_status: &str) -> CompactTaskSummary {
    let tdd_phase = match &task.tdd_lifecycle_state {
        TddLifecycleState::AwaitingRedPhase => "awaiting_red",
        TddLifecycleState::RedVerified { .. } => "red_verified",
        TddLifecycleState::GreenVerified { .. } => "green_verified",
        TddLifecycleState::Committed { .. } => "committed",
    };
    CompactTaskSummary {
        task_id: task.task_id.clone(),
        title: task.title.clone(),
        architectural_layer: task.architectural_layer.clone(),
        wave_index: task.wave_index,
        selection_status: selection_status.to_string(),
        tdd_phase: tdd_phase.to_string(),
        target_test_file: task.target_test_file.clone(),
    }
}

fn map_issue_ref(linkage: &IssueLinkage) -> ContextIssueRef {
    match linkage {
        IssueLinkage::LinkedIssue {
            issue_number,
            issue_url,
            board_column,
            ..
        } => ContextIssueRef::LinkedIssue {
            issue_number: *issue_number,
            issue_url: issue_url.clone(),
            board_column: board_column.as_str().to_string(),
        },
        IssueLinkage::UnlinkedLocalCycle { directory_slug } => ContextIssueRef::LocalCycle {
            feature_slug: directory_slug.clone(),
        },
    }
}

const fn map_cycle_status(status: CycleStatus) -> &'static str {
    match status {
        CycleStatus::Active => "ACTIVE",
        CycleStatus::Paused => "PAUSED",
        CycleStatus::CircuitBreakerTripped => "CIRCUIT_BREAKER_TRIPPED",
        CycleStatus::Certified => "CERTIFIED",
        CycleStatus::Merged => "MERGED",
    }
}
