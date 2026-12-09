// Handlers for `trustkit task note` and `trustkit task notes` (Issue #77).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::cli_gate_args::{TaskNoteArgs, TaskNotesArgs};
use crate::error_handler::DomainOutcome;
use crate::next_step_presenter::{JsonNextStep, NextStepPresenter};
use serde::Serialize;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use trustkit_core::entities::{
    NextStepResolver, RecordTaskNoteRequest, TaskExecutionNote, TaskNoteKind, query_task_notes,
    record_task_note,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::CycleEvidenceRepositoryPort;
use trustkit_core::special_cases::ActiveCycleLookup;
use trustkit_db::sqlite_adapter::SqliteWalRepositoryAdapter;

#[derive(Debug, Clone, Serialize)]
pub struct JsonTaskNoteItem {
    pub note_id: u64,
    pub cycle_id: String,
    pub task_id: String,
    pub kind: String,
    pub message: String,
    pub is_archived: bool,
    pub created_at: String,
}

impl From<&TaskExecutionNote> for JsonTaskNoteItem {
    fn from(note: &TaskExecutionNote) -> Self {
        Self {
            note_id: note.note_id,
            cycle_id: note.cycle_id.clone(),
            task_id: note.task_id.clone(),
            kind: note.kind.as_str().to_string(),
            message: note.message.clone(),
            is_archived: note.is_archived,
            created_at: note.created_at.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct JsonTaskNoteResponse {
    pub verdict: String,
    pub note: JsonTaskNoteItem,
    pub next_steps: Vec<JsonNextStep>,
}

#[derive(Debug, Clone, Serialize)]
pub struct JsonTaskNotesResponse {
    pub verdict: String,
    pub cycle_id: String,
    pub task_filter: String,
    pub include_archived: bool,
    pub notes_count: usize,
    pub notes: Vec<JsonTaskNoteItem>,
    pub next_steps: Vec<JsonNextStep>,
}

fn current_timestamp_secs() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{now}")
}

fn open_active_cycle_repo(
    db_path: &Path,
    subsystem: &str,
) -> Result<(SqliteWalRepositoryAdapter, String), DomainViolation> {
    if !db_path.exists() {
        return Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: subsystem.to_string(),
            details: "No active SDD cycle found in state.db. Run 'trustkit init' first."
                .to_string(),
        });
    }

    let repo = SqliteWalRepositoryAdapter::open(db_path)?;
    let active_cycle = match repo.find_active_cycle()? {
        ActiveCycleLookup::Found(cycle) => *cycle,
        ActiveCycleLookup::NoActiveCycle => {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: subsystem.to_string(),
                details: "No active SDD cycle found. Run 'trustkit init' first.".to_string(),
            });
        }
    };

    Ok((repo, active_cycle.cycle_id))
}

pub fn execute_note_with_db(
    args: &TaskNoteArgs,
    json_mode: bool,
    db_path: &Path,
) -> Result<DomainOutcome, DomainViolation> {
    let (repo, cycle_id) = open_active_cycle_repo(db_path, "task_note")?;
    let note = record_task_note(
        RecordTaskNoteRequest {
            cycle_id,
            task_id: args.task.clone(),
            kind: TaskNoteKind::from(args.kind),
            message: args.message.clone(),
            now_iso: current_timestamp_secs(),
        },
        &repo,
    )?;

    let steps = NextStepResolver::for_task_note(&note.task_id);
    if json_mode || args.json {
        let payload = JsonTaskNoteResponse {
            verdict: "PASS".to_string(),
            note: JsonTaskNoteItem::from(&note),
            next_steps: NextStepPresenter::to_json_vec(&steps),
        };
        let rendered = serde_json::to_string_pretty(&payload)
            .unwrap_or_else(|_| "{\"verdict\":\"FAIL\"}".to_string());
        println!("{rendered}");
    } else {
        let mut out = format!(
            "[PASS] Recorded tactical {} note #{} for {} ({})\nMessage: {}",
            note.kind.as_str(),
            note.note_id,
            note.task_id,
            note.cycle_id,
            note.message
        );
        out.push_str(&NextStepPresenter::render_ascii_block(&steps));
        println!("{out}");
    }

    Ok(DomainOutcome::Success)
}

pub fn execute_notes_with_db(
    args: &TaskNotesArgs,
    json_mode: bool,
    db_path: &Path,
) -> Result<DomainOutcome, DomainViolation> {
    let (repo, cycle_id) = open_active_cycle_repo(db_path, "task_notes")?;
    let task_filter = args
        .task
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let notes = query_task_notes(&cycle_id, task_filter, args.all, args.limit, &repo)?;
    let steps = NextStepResolver::for_task_notes(task_filter);

    if json_mode || args.json {
        let items: Vec<JsonTaskNoteItem> = notes.iter().map(JsonTaskNoteItem::from).collect();
        let payload = JsonTaskNotesResponse {
            verdict: "PASS".to_string(),
            cycle_id,
            task_filter: task_filter.unwrap_or("ALL").to_string(),
            include_archived: args.all,
            notes_count: items.len(),
            notes: items,
            next_steps: NextStepPresenter::to_json_vec(&steps),
        };
        let rendered = serde_json::to_string_pretty(&payload)
            .unwrap_or_else(|_| "{\"verdict\":\"FAIL\"}".to_string());
        println!("{rendered}");
    } else {
        let filter_label = task_filter.unwrap_or("ALL");
        let mut out = format!(
            "[PASS] Tactical Task Notes (cycle: {}, task: {}, count: {})\n",
            cycle_id,
            filter_label,
            notes.len()
        );
        if notes.is_empty() {
            out.push_str("  No tactical notes recorded.\n");
        } else {
            for note in &notes {
                let archive_tag = if note.is_archived { " [ARCHIVED]" } else { "" };
                out.push_str(&format!(
                    "  #{} [{}][{}]{} {}\n",
                    note.note_id,
                    note.task_id,
                    note.kind.label(),
                    archive_tag,
                    note.message
                ));
            }
        }
        out.push_str(&NextStepPresenter::render_ascii_block(&steps));
        println!("{out}");
    }

    Ok(DomainOutcome::Success)
}
