// Deterministic session lifecycle hook evaluation (Issue #78 / TASK-001).
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::entities::{
    ActiveSessionContext, AtomicTask, ContextIssueRef, CycleStatus, FocusTaskSelection,
    SessionContextOutcome, SessionContextSnapshot, TaskNoteKind, build_session_context_snapshot,
    empty_session_context,
};
use crate::errors::DomainViolation;
use crate::next_step_guidance::{NextStepRecommendation, NextStepResolver};
use crate::ports::CycleEvidenceRepositoryPort;
use crate::special_cases::{ActiveCycleLookup, TddLifecycleState, WorktreeAllocation};

/// Default tactical note limit surfaced by session lifecycle hooks.
pub const DEFAULT_HOOK_NOTES_LIMIT: usize = 3;

/// Claude/agent hook lifecycle event handled by `trustkit hook`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookEventKind {
    SessionStart,
    UserPromptSubmit,
    Stop,
}

impl HookEventKind {
    /// Canonical event name expected by agent hook harnesses.
    pub const fn event_name(self) -> &'static str {
        match self {
            Self::SessionStart => "SessionStart",
            Self::UserPromptSubmit => "UserPromptSubmit",
            Self::Stop => "Stop",
        }
    }
}

/// Deterministic decision emitted by session lifecycle hooks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookDecision {
    Allow,
    Warn,
    Block,
}

impl HookDecision {
    /// Lowercase machine-readable decision token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Warn => "warn",
            Self::Block => "block",
        }
    }

    /// Uppercase TRustKit verdict label.
    pub const fn verdict(self) -> &'static str {
        match self {
            Self::Allow => "PASS",
            Self::Warn => "WARN",
            Self::Block => "BLOCKED",
        }
    }
}

/// Null-free outcome for `session-start`, `prompt-submit`, and `stop` hooks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionHookOutcome {
    pub hook_event: HookEventKind,
    pub decision: HookDecision,
    pub has_active_cycle: bool,
    pub cycle_id: String,
    pub additional_context: String,
    pub reason: String,
    pub in_progress_tasks: Vec<String>,
    pub pending_tasks: Vec<String>,
    pub snapshot: SessionContextSnapshot,
    pub next_steps: Vec<NextStepRecommendation>,
}

/// Evaluates `SessionStart` when `.trustkit/state.db` is absent (zero noise, always allowed).
pub fn evaluate_session_start_without_db() -> SessionHookOutcome {
    without_db_outcome(HookEventKind::SessionStart, "session start")
}

/// Evaluates `SessionStart` to reinject compact cycle state and NEXT STEP guidance.
pub fn evaluate_session_start_hook(
    repo: &dyn CycleEvidenceRepositoryPort,
    has_spec_populated: bool,
    has_task_files: bool,
    notes_limit: usize,
) -> Result<SessionHookOutcome, DomainViolation> {
    evaluate_context_reinject_hook(
        HookEventKind::SessionStart,
        "session start",
        repo,
        has_spec_populated,
        has_task_files,
        notes_limit,
    )
}

/// Evaluates `UserPromptSubmit` when `.trustkit/state.db` is absent (zero noise, always allowed).
pub fn evaluate_prompt_submit_without_db() -> SessionHookOutcome {
    without_db_outcome(HookEventKind::UserPromptSubmit, "prompt submit")
}

/// Evaluates `UserPromptSubmit` to reinject ultra-lean operational focus and recent error notes.
pub fn evaluate_prompt_submit_hook(
    repo: &dyn CycleEvidenceRepositoryPort,
    has_spec_populated: bool,
    has_task_files: bool,
    notes_limit: usize,
) -> Result<SessionHookOutcome, DomainViolation> {
    evaluate_context_reinject_hook(
        HookEventKind::UserPromptSubmit,
        "prompt submit",
        repo,
        has_spec_populated,
        has_task_files,
        notes_limit,
    )
}

/// Evaluates `Stop` when `.trustkit/state.db` is absent (never blocks non-TRustKit sessions).
pub fn evaluate_stop_without_db() -> SessionHookOutcome {
    without_db_outcome(HookEventKind::Stop, "stop")
}

/// Evaluates `Stop` to block or warn on unfinished `in_progress` tasks or open cycles.
pub fn evaluate_stop_hook(
    repo: &dyn CycleEvidenceRepositoryPort,
    has_spec_populated: bool,
    has_task_files: bool,
    stop_hook_active: bool,
) -> Result<SessionHookOutcome, DomainViolation> {
    let ActiveCycleLookup::Found(cycle) = repo.find_active_cycle()? else {
        return Ok(no_cycle_outcome(
            HookEventKind::Stop,
            "No active SDD cycle; stop allowed.",
            empty_session_context("No active SDD cycle found."),
        ));
    };

    let ctx_outcome = build_session_context_snapshot(
        repo,
        has_spec_populated,
        has_task_files,
        DEFAULT_HOOK_NOTES_LIMIT,
    )?;
    if matches!(
        cycle.lifecycle_status,
        CycleStatus::Certified | CycleStatus::Merged
    ) {
        return Ok(SessionHookOutcome {
            hook_event: HookEventKind::Stop,
            decision: HookDecision::Allow,
            has_active_cycle: true,
            cycle_id: cycle.cycle_id,
            additional_context: String::new(),
            reason: "SDD cycle is already certified/closed; stop allowed.".to_string(),
            in_progress_tasks: Vec::new(),
            pending_tasks: Vec::new(),
            snapshot: ctx_outcome.snapshot,
            next_steps: ctx_outcome.next_steps,
        });
    }

    let mut tasks = repo.list_atomic_tasks(&cycle.cycle_id).unwrap_or_default();
    tasks.sort_by(|a, b| {
        a.wave_index
            .cmp(&b.wave_index)
            .then_with(|| a.task_id.cmp(&b.task_id))
    });
    let in_progress: Vec<String> = tasks
        .iter()
        .filter(|t| is_task_in_progress(t))
        .map(format_task_phase)
        .collect();
    let pending: Vec<String> = tasks
        .iter()
        .filter(|t| !is_task_in_progress(t) && t.tdd_lifecycle_state.is_awaiting_red())
        .map(|t| t.task_id.clone())
        .collect();
    let next_cmd = primary_command(&ctx_outcome.next_steps);

    let (decision, reason) = if !in_progress.is_empty() {
        let dec = if stop_hook_active {
            HookDecision::Warn
        } else {
            HookDecision::Block
        };
        (
            dec,
            format!(
                "Active SDD cycle '{}' has {} task(s) in_progress ({}). Update task state or run '{}' before finishing.",
                cycle.cycle_id,
                in_progress.len(),
                in_progress.join(", "),
                next_cmd
            ),
        )
    } else if !pending.is_empty() {
        (
            HookDecision::Warn,
            format!(
                "Active SDD cycle '{}' at Gate {} has {} pending task(s) ({}). Next: '{}'.",
                cycle.cycle_id,
                cycle.current_gate.as_u8(),
                pending.len(),
                pending.join(", "),
                next_cmd
            ),
        )
    } else {
        (
            HookDecision::Warn,
            format!(
                "Active SDD cycle '{}' is still open at Gate {}. Run '{}' to advance/close.",
                cycle.cycle_id,
                cycle.current_gate.as_u8(),
                next_cmd
            ),
        )
    };

    Ok(SessionHookOutcome {
        hook_event: HookEventKind::Stop,
        decision,
        has_active_cycle: true,
        cycle_id: cycle.cycle_id,
        additional_context: reason.clone(),
        reason,
        in_progress_tasks: in_progress,
        pending_tasks: pending,
        snapshot: ctx_outcome.snapshot,
        next_steps: ctx_outcome.next_steps,
    })
}

fn evaluate_context_reinject_hook(
    hook_event: HookEventKind,
    action_label: &str,
    repo: &dyn CycleEvidenceRepositoryPort,
    has_spec_populated: bool,
    has_task_files: bool,
    notes_limit: usize,
) -> Result<SessionHookOutcome, DomainViolation> {
    let ctx_outcome =
        build_session_context_snapshot(repo, has_spec_populated, has_task_files, notes_limit)?;
    let SessionContextSnapshot::Active(ref ctx) = ctx_outcome.snapshot else {
        return Ok(no_cycle_outcome(
            hook_event,
            &format!("No active SDD cycle; {action_label} allowed."),
            ctx_outcome,
        ));
    };

    let additional_context = format_reinject_context(hook_event, ctx, &ctx_outcome.next_steps);
    let reason = match hook_event {
        HookEventKind::SessionStart => format!(
            "Active SDD cycle '{}' context reinjected at Gate {}.",
            ctx.cycle_id, ctx.current_gate
        ),
        _ => format!(
            "Operational focus reinjected for cycle '{}' (Gate {}).",
            ctx.cycle_id, ctx.current_gate
        ),
    };

    Ok(SessionHookOutcome {
        hook_event,
        decision: HookDecision::Allow,
        has_active_cycle: true,
        cycle_id: ctx.cycle_id.clone(),
        additional_context,
        reason,
        in_progress_tasks: collect_focus_list(&ctx.focus_task, true),
        pending_tasks: collect_focus_list(&ctx.focus_task, false),
        snapshot: ctx_outcome.snapshot,
        next_steps: ctx_outcome.next_steps,
    })
}

fn without_db_outcome(hook_event: HookEventKind, action_label: &str) -> SessionHookOutcome {
    no_cycle_outcome(
        hook_event,
        &format!("No .trustkit/state.db found; {action_label} allowed."),
        empty_session_context("No .trustkit/state.db found in workspace."),
    )
}

fn no_cycle_outcome(
    hook_event: HookEventKind,
    reason: &str,
    empty: SessionContextOutcome,
) -> SessionHookOutcome {
    SessionHookOutcome {
        hook_event,
        decision: HookDecision::Allow,
        has_active_cycle: false,
        cycle_id: String::new(),
        additional_context: String::new(),
        reason: reason.to_string(),
        in_progress_tasks: Vec::new(),
        pending_tasks: Vec::new(),
        snapshot: empty.snapshot,
        next_steps: if empty.next_steps.is_empty() {
            NextStepResolver::for_no_active_cycle()
        } else {
            empty.next_steps
        },
    }
}

fn is_task_in_progress(task: &AtomicTask) -> bool {
    matches!(
        (&task.tdd_lifecycle_state, &task.worktree_allocation),
        (TddLifecycleState::RedVerified { .. }, _)
            | (TddLifecycleState::GreenVerified { .. }, _)
            | (
                TddLifecycleState::AwaitingRedPhase,
                WorktreeAllocation::Provisioned { .. }
            )
    )
}

fn format_task_phase(task: &AtomicTask) -> String {
    let phase = match &task.tdd_lifecycle_state {
        TddLifecycleState::AwaitingRedPhase => "awaiting_red",
        TddLifecycleState::RedVerified { .. } => "red_verified",
        TddLifecycleState::GreenVerified { .. } => "green_verified",
        TddLifecycleState::Committed { .. } => "committed",
    };
    format!("{} [{}]", task.task_id, phase)
}

fn collect_focus_list(focus: &FocusTaskSelection, want_in_progress: bool) -> Vec<String> {
    match (focus, want_in_progress) {
        (FocusTaskSelection::InProgress(t), true) => {
            vec![format!("{} [{}]", t.task_id, t.tdd_phase)]
        }
        (FocusTaskSelection::Pending(t), false) => vec![t.task_id.clone()],
        _ => Vec::new(),
    }
}

fn primary_command(steps: &[NextStepRecommendation]) -> &str {
    steps
        .first()
        .map(|s| s.command.as_str())
        .unwrap_or("trustkit status --json")
}

fn format_reinject_context(
    hook_event: HookEventKind,
    ctx: &ActiveSessionContext,
    steps: &[NextStepRecommendation],
) -> String {
    let task_str = match &ctx.focus_task {
        FocusTaskSelection::InProgress(t) | FocusTaskSelection::Pending(t) => {
            if hook_event == HookEventKind::SessionStart {
                format!(
                    "{} [{}/{}] ({}/{})",
                    t.task_id,
                    t.selection_status,
                    t.tdd_phase,
                    ctx.completed_tasks,
                    ctx.total_tasks
                )
            } else {
                format!("{} [{}/{}]", t.task_id, t.selection_status, t.tdd_phase)
            }
        }
        FocusTaskSelection::AllTasksCompleted { total_tasks } => {
            format!("ALL_COMPLETED ({total_tasks}/{total_tasks})")
        }
        FocusTaskSelection::NoTasksPlanned => "NO_TASKS_PLANNED".to_string(),
    };

    if hook_event == HookEventKind::SessionStart {
        let issue = match &ctx.issue_ref {
            ContextIssueRef::LinkedIssue { issue_number, .. } => format!("issue:#{issue_number}"),
            ContextIssueRef::LocalCycle { feature_slug } => format!("local:{feature_slug}"),
        };
        let mut out = format!(
            "[TRustKit SessionStart] cycle={} | {} | gate={} ({}) | task={} | next={}",
            ctx.cycle_id,
            issue,
            ctx.current_gate,
            ctx.gate_label,
            task_str,
            primary_command(steps)
        );
        if !ctx.recent_notes.is_empty() {
            let notes: Vec<String> = ctx
                .recent_notes
                .iter()
                .map(|n| format!("[{}][{}] {}", n.task_id, n.kind.label(), n.message))
                .collect();
            out.push_str(&format!(" | notes: {}", notes.join("; ")));
        }
        return out;
    }

    let mut out = format!(
        "[TRustKit Focus] cycle={} | gate={} | task={} | next={}",
        ctx.cycle_id,
        ctx.current_gate,
        task_str,
        primary_command(steps)
    );
    let error_notes: Vec<String> = ctx
        .recent_notes
        .iter()
        .filter(|n| n.kind == TaskNoteKind::Error)
        .map(|n| format!("{}: {}", n.task_id, n.message))
        .collect();
    if !error_notes.is_empty() {
        out.push_str(&format!(" | recent_errors={}", error_notes.join("; ")));
    }
    out
}
