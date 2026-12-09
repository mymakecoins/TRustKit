// Compact dual-audience presenter for `tk context` and `tk status --compact` (Issue #76).
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::next_step_presenter::{JsonNextStep, NextStepPresenter};
use serde::Serialize;
use trustkit_core::entities::{
    CompactTaskSummary, ContextIssueRef, FocusTaskSelection, SessionContextOutcome,
    SessionContextSnapshot,
};

const MAX_COMPACT_NOTE_CHARS: usize = 120;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind")]
pub enum JsonContextIssueRef {
    #[serde(rename = "LINKED_ISSUE")]
    LinkedIssue {
        issue_number: u64,
        issue_url: String,
        board_column: String,
    },
    #[serde(rename = "LOCAL_CYCLE")]
    LocalCycle { feature_slug: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind")]
pub enum JsonFocusTaskSelection {
    #[serde(rename = "IN_PROGRESS")]
    InProgress {
        task_id: String,
        title: String,
        architectural_layer: String,
        wave_index: u32,
        selection_status: String,
        tdd_phase: String,
        target_test_file: String,
    },
    #[serde(rename = "PENDING")]
    Pending {
        task_id: String,
        title: String,
        architectural_layer: String,
        wave_index: u32,
        selection_status: String,
        tdd_phase: String,
        target_test_file: String,
    },
    #[serde(rename = "ALL_TASKS_COMPLETED")]
    AllTasksCompleted { total_tasks: usize },
    #[serde(rename = "NO_TASKS_PLANNED")]
    NoTasksPlanned,
}

#[derive(Debug, Clone, Serialize)]
pub struct JsonCompactTaskNote {
    pub note_id: u64,
    pub task_id: String,
    pub kind: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind")]
pub enum JsonSessionContextState {
    #[serde(rename = "ACTIVE_CYCLE")]
    ActiveCycle {
        cycle_id: String,
        issue_ref: JsonContextIssueRef,
        current_gate: u8,
        gate_label: String,
        lifecycle_status: String,
        work_branch: String,
        completed_tasks: usize,
        total_tasks: usize,
        focus_task: Box<JsonFocusTaskSelection>,
        recent_notes: Vec<JsonCompactTaskNote>,
    },
    #[serde(rename = "NO_ACTIVE_CYCLE")]
    NoActiveCycle { reason: String, remediation: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct JsonCompactContextResponse {
    pub verdict: String,
    pub mode: String,
    pub context_state: JsonSessionContextState,
    pub next_steps: Vec<JsonNextStep>,
}

pub struct CompactContextPresenter;

impl CompactContextPresenter {
    pub fn render(outcome: &SessionContextOutcome, json_mode: bool) -> String {
        if json_mode || std::env::var("TRUSTKIT_AGENT_MODE").as_deref() == Ok("1") {
            Self::render_json(outcome)
        } else {
            Self::render_ascii(outcome)
        }
    }

    fn render_json(outcome: &SessionContextOutcome) -> String {
        let context_state = match &outcome.snapshot {
            SessionContextSnapshot::Active(ctx) => {
                let issue_ref = match &ctx.issue_ref {
                    ContextIssueRef::LinkedIssue {
                        issue_number,
                        issue_url,
                        board_column,
                    } => JsonContextIssueRef::LinkedIssue {
                        issue_number: *issue_number,
                        issue_url: issue_url.clone(),
                        board_column: board_column.clone(),
                    },
                    ContextIssueRef::LocalCycle { feature_slug } => {
                        JsonContextIssueRef::LocalCycle {
                            feature_slug: feature_slug.clone(),
                        }
                    }
                };

                let focus_task = match &ctx.focus_task {
                    FocusTaskSelection::InProgress(t) => to_json_task(t, true),
                    FocusTaskSelection::Pending(t) => to_json_task(t, false),
                    FocusTaskSelection::AllTasksCompleted { total_tasks } => {
                        JsonFocusTaskSelection::AllTasksCompleted {
                            total_tasks: *total_tasks,
                        }
                    }
                    FocusTaskSelection::NoTasksPlanned => JsonFocusTaskSelection::NoTasksPlanned,
                };

                let recent_notes = ctx
                    .recent_notes
                    .iter()
                    .map(|n| JsonCompactTaskNote {
                        note_id: n.note_id,
                        task_id: n.task_id.clone(),
                        kind: n.kind.as_str().to_string(),
                        message: n.message.clone(),
                    })
                    .collect();

                JsonSessionContextState::ActiveCycle {
                    cycle_id: ctx.cycle_id.clone(),
                    issue_ref,
                    current_gate: ctx.current_gate,
                    gate_label: ctx.gate_label.clone(),
                    lifecycle_status: ctx.lifecycle_status.clone(),
                    work_branch: ctx.work_branch.clone(),
                    completed_tasks: ctx.completed_tasks,
                    total_tasks: ctx.total_tasks,
                    focus_task: Box::new(focus_task),
                    recent_notes,
                }
            }
            SessionContextSnapshot::Empty {
                reason,
                remediation,
            } => JsonSessionContextState::NoActiveCycle {
                reason: reason.clone(),
                remediation: remediation.clone(),
            },
        };

        let payload = JsonCompactContextResponse {
            verdict: "PASS".to_string(),
            mode: "COMPACT_CONTEXT".to_string(),
            context_state,
            next_steps: NextStepPresenter::to_json_vec(&outcome.next_steps),
        };

        serde_json::to_string_pretty(&payload)
            .unwrap_or_else(|_| "{\"verdict\":\"FAIL\"}".to_string())
    }

    fn render_ascii(outcome: &SessionContextOutcome) -> String {
        let mut out = match &outcome.snapshot {
            SessionContextSnapshot::Active(ctx) => {
                let issue_label = match &ctx.issue_ref {
                    ContextIssueRef::LinkedIssue {
                        issue_number,
                        board_column,
                        ..
                    } => format!("issue:#{issue_number} ({board_column})"),
                    ContextIssueRef::LocalCycle { feature_slug } => {
                        format!("local:{feature_slug}")
                    }
                };
                let task_line = match &ctx.focus_task {
                    FocusTaskSelection::InProgress(t) | FocusTaskSelection::Pending(t) => format!(
                        "{} [{}/{}] {} (wave {}, {}/{} done)",
                        t.task_id,
                        t.selection_status,
                        t.tdd_phase,
                        truncate_ascii(&t.title, 60),
                        t.wave_index,
                        ctx.completed_tasks,
                        ctx.total_tasks
                    ),
                    FocusTaskSelection::AllTasksCompleted { total_tasks } => {
                        format!("ALL_COMPLETED ({total_tasks}/{total_tasks} tasks committed)")
                    }
                    FocusTaskSelection::NoTasksPlanned => "NO_TASKS_PLANNED".to_string(),
                };

                let mut buf = format!(
                    "[PASS] [GATE-{}] Context: {} | {} | status:{}\nTask   : {}",
                    ctx.current_gate, ctx.cycle_id, issue_label, ctx.lifecycle_status, task_line
                );

                if !ctx.recent_notes.is_empty() {
                    buf.push_str("\nNotes  :");
                    for note in &ctx.recent_notes {
                        buf.push_str(&format!(
                            "\n  - #{} [{}][{}] {}",
                            note.note_id,
                            note.task_id,
                            note.kind.label(),
                            truncate_ascii(&note.message, MAX_COMPACT_NOTE_CHARS)
                        ));
                    }
                }
                buf
            }
            SessionContextSnapshot::Empty {
                reason,
                remediation,
            } => format!(
                "[PASS] No active SDD cycle found.\nReason : {reason}\nAction : {remediation}"
            ),
        };

        out.push_str(&NextStepPresenter::render_ascii_block(&outcome.next_steps));
        out
    }
}

fn to_json_task(task: &CompactTaskSummary, in_progress: bool) -> JsonFocusTaskSelection {
    if in_progress {
        JsonFocusTaskSelection::InProgress {
            task_id: task.task_id.clone(),
            title: task.title.clone(),
            architectural_layer: task.architectural_layer.clone(),
            wave_index: task.wave_index,
            selection_status: task.selection_status.clone(),
            tdd_phase: task.tdd_phase.clone(),
            target_test_file: task.target_test_file.clone(),
        }
    } else {
        JsonFocusTaskSelection::Pending {
            task_id: task.task_id.clone(),
            title: task.title.clone(),
            architectural_layer: task.architectural_layer.clone(),
            wave_index: task.wave_index,
            selection_status: task.selection_status.clone(),
            tdd_phase: task.tdd_phase.clone(),
            target_test_file: task.target_test_file.clone(),
        }
    }
}

fn truncate_ascii(text: &str, max_chars: usize) -> String {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.chars().count() <= max_chars {
        return clean;
    }
    let keep = max_chars.saturating_sub(3);
    let prefix: String = clean.chars().take(keep).collect();
    format!("{prefix}...")
}
