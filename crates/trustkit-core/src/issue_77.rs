// Tactical ephemeral execution diary entities and use cases (Issue #77 / TASK-001).
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::errors::DomainViolation;
use crate::invariants_policy::{contains_ai_trailer, contains_prohibited_emoji};
use crate::ports::CycleEvidenceRepositoryPort;
use std::fmt;

/// Default maximum number of active tactical notes surfaced in status/context summaries.
pub const DEFAULT_STATUS_NOTES_LIMIT: usize = 5;

/// Classification of a tactical execution note attached to an atomic task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskNoteKind {
    Error,
    Attempt,
    Decision,
}

impl TaskNoteKind {
    /// Parses a case-insensitive tactical note kind (`error`, `attempt`, `decision`).
    pub fn parse(raw: &str) -> Result<Self, DomainViolation> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "error" => Ok(Self::Error),
            "attempt" => Ok(Self::Attempt),
            "decision" => Ok(Self::Decision),
            other => Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "task_note".to_string(),
                details: format!(
                    "Invalid task note kind '{other}'. Expected one of: error, attempt, decision"
                ),
            }),
        }
    }

    /// Canonical lowercase serialization identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Attempt => "attempt",
            Self::Decision => "decision",
        }
    }

    /// Uppercase display label for ASCII terminal rendering.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Attempt => "ATTEMPT",
            Self::Decision => "DECISION",
        }
    }
}

impl fmt::Display for TaskNoteKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Ephemeral tactical execution note bound to an active SDD cycle and atomic task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskExecutionNote {
    pub note_id: u64,
    pub cycle_id: String,
    pub task_id: String,
    pub kind: TaskNoteKind,
    pub message: String,
    pub is_archived: bool,
    pub created_at: String,
}

impl TaskExecutionNote {
    /// Constructs and validates a new active tactical execution note.
    pub fn new(
        cycle_id: impl Into<String>,
        task_id: impl Into<String>,
        kind: TaskNoteKind,
        message: impl Into<String>,
        created_at: impl Into<String>,
    ) -> Result<Self, DomainViolation> {
        let cycle_id = cycle_id.into();
        let task_id = task_id.into();
        let message = message.into();
        let created_at = created_at.into();

        if cycle_id.trim().is_empty() {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "task_note".to_string(),
                details: "cycle_id cannot be empty for a tactical task note".to_string(),
            });
        }
        if task_id.trim().is_empty() {
            return Err(DomainViolation::TddLifecycleViolation {
                task_id: "UNKNOWN".to_string(),
                reason: "task_id cannot be empty for a tactical task note".to_string(),
            });
        }
        let trimmed_msg = message.trim();
        if trimmed_msg.is_empty() {
            return Err(DomainViolation::TddLifecycleViolation {
                task_id,
                reason: "Tactical task note message cannot be empty".to_string(),
            });
        }
        if contains_prohibited_emoji(trimmed_msg) {
            return Err(DomainViolation::AstIntegrityOrInvariantViolation {
                invariant_id: "RN-007".to_string(),
                intercepted_command: "tk task note".to_string(),
                reason: "Prohibited Unicode emoji detected in task note message".to_string(),
                remediation: "Use plain ASCII text without emojis".to_string(),
            });
        }
        if contains_ai_trailer(trimmed_msg) {
            return Err(DomainViolation::AstIntegrityOrInvariantViolation {
                invariant_id: "RN-013".to_string(),
                intercepted_command: "tk task note".to_string(),
                reason: "AI attribution trailer detected in task note message".to_string(),
                remediation: "Remove AI co-authorship or generation trailers".to_string(),
            });
        }

        let resolved_ts = if created_at.trim().is_empty() {
            "1970-01-01T00:00:00Z".to_string()
        } else {
            created_at
        };

        Ok(Self {
            note_id: 0,
            cycle_id: cycle_id.trim().to_string(),
            task_id: task_id.trim().to_string(),
            kind,
            message: trimmed_msg.to_string(),
            is_archived: false,
            created_at: resolved_ts,
        })
    }

    /// Marks the note as archived once its owning task or cycle closes.
    pub fn archive(&mut self) {
        self.is_archived = true;
    }
}

/// Request payload to record a tactical execution note for an existing atomic task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordTaskNoteRequest {
    pub cycle_id: String,
    pub task_id: String,
    pub kind: TaskNoteKind,
    pub message: String,
    pub now_iso: String,
}

/// Records a tactical execution note after verifying that `task_id` exists in `cycle_id`.
pub fn record_task_note(
    req: RecordTaskNoteRequest,
    repo: &dyn CycleEvidenceRepositoryPort,
) -> Result<TaskExecutionNote, DomainViolation> {
    let mut note = TaskExecutionNote::new(
        req.cycle_id,
        req.task_id,
        req.kind,
        req.message,
        req.now_iso,
    )?;

    let task = repo.find_atomic_task(&note.cycle_id, &note.task_id)?;
    if task.is_none() {
        return Err(DomainViolation::TddLifecycleViolation {
            task_id: note.task_id.clone(),
            reason: format!(
                "Atomic task '{}' not found in cycle '{}'",
                note.task_id, note.cycle_id
            ),
        });
    }

    let note_id = repo.append_task_note(&note)?;
    note.note_id = note_id;
    Ok(note)
}

/// Lists tactical execution notes for a cycle (optionally filtered by task), ordered newest first.
pub fn query_task_notes(
    cycle_id: &str,
    task_id: Option<&str>,
    include_archived: bool,
    limit: usize,
    repo: &dyn CycleEvidenceRepositoryPort,
) -> Result<Vec<TaskExecutionNote>, DomainViolation> {
    if cycle_id.trim().is_empty() {
        return Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: "task_note".to_string(),
            details: "cycle_id cannot be empty when querying tactical task notes".to_string(),
        });
    }
    let normalized_task = task_id.map(str::trim).filter(|s| !s.is_empty());
    let mut notes =
        repo.list_task_notes(cycle_id.trim(), normalized_task, include_archived, limit)?;
    notes.sort_by_key(|n| std::cmp::Reverse(n.note_id));
    if limit > 0 && notes.len() > limit {
        notes.truncate(limit);
    }
    Ok(notes)
}
