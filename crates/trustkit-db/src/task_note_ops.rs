// Database operations for ephemeral tactical TaskExecutionNote persistence.
// Constitutional Principle II: Absolute Prohibition of NULL & Special Cases.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use rusqlite::{Connection, Row, params};
use trustkit_core::entities::{TaskExecutionNote, TaskNoteKind};
use trustkit_core::errors::DomainViolation;

fn map_row_to_task_note(row: &Row<'_>) -> rusqlite::Result<TaskExecutionNote> {
    let note_id: i64 = row.get(0)?;
    let cycle_id: String = row.get(1)?;
    let task_id: String = row.get(2)?;
    let kind_raw: String = row.get(3)?;
    let message: String = row.get(4)?;
    let is_archived_int: i64 = row.get(5)?;
    let created_at: String = row.get(6)?;

    let kind = TaskNoteKind::parse(&kind_raw).map_err(|_| {
        rusqlite::Error::FromSqlConversionFailure(
            3,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("Invalid task note kind: {kind_raw}"),
            )),
        )
    })?;

    Ok(TaskExecutionNote {
        note_id: u64::try_from(note_id).unwrap_or(0),
        cycle_id,
        task_id,
        kind,
        message,
        is_archived: is_archived_int != 0,
        created_at,
    })
}

pub fn append_task_note(
    conn: &Connection,
    note: &TaskExecutionNote,
) -> Result<u64, DomainViolation> {
    conn.execute(
        "INSERT INTO task_execution_notes (cycle_id, task_id, note_kind, message, is_archived, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            note.cycle_id,
            note.task_id,
            note.kind.as_str(),
            note.message,
            i64::from(note.is_archived),
            note.created_at,
        ],
    )
    .map_err(|e| DomainViolation::InfrastructureBoundaryFault {
        subsystem: "sqlite_task_notes".to_string(),
        details: format!(
            "Failed inserting tactical note for task '{}' in cycle '{}': {e}",
            note.task_id, note.cycle_id
        ),
    })?;

    Ok(u64::try_from(conn.last_insert_rowid()).unwrap_or(0))
}

pub fn list_task_notes(
    conn: &Connection,
    cycle_id: &str,
    task_id: Option<&str>,
    include_archived: bool,
    limit: usize,
) -> Result<Vec<TaskExecutionNote>, DomainViolation> {
    let limit_clause = if limit > 0 {
        format!(" LIMIT {limit}")
    } else {
        String::new()
    };
    let archive_clause = if include_archived {
        ""
    } else {
        " AND is_archived = 0"
    };

    let sql = if task_id.is_some() {
        format!(
            "SELECT note_id, cycle_id, task_id, note_kind, message, is_archived, created_at
             FROM task_execution_notes
             WHERE cycle_id = ?1 AND task_id = ?2{archive_clause}
             ORDER BY note_id DESC{limit_clause}"
        )
    } else {
        format!(
            "SELECT note_id, cycle_id, task_id, note_kind, message, is_archived, created_at
             FROM task_execution_notes
             WHERE cycle_id = ?1{archive_clause}
             ORDER BY note_id DESC{limit_clause}"
        )
    };

    let mut stmt =
        conn.prepare(&sql)
            .map_err(|e| DomainViolation::InfrastructureBoundaryFault {
                subsystem: "sqlite_task_notes".to_string(),
                details: format!("Prepare list_task_notes failed: {e}"),
            })?;

    let rows = match task_id {
        Some(tid) => stmt.query_map(params![cycle_id, tid], map_row_to_task_note),
        None => stmt.query_map(params![cycle_id], map_row_to_task_note),
    }
    .map_err(|e| DomainViolation::InfrastructureBoundaryFault {
        subsystem: "sqlite_task_notes".to_string(),
        details: format!("Query list_task_notes failed: {e}"),
    })?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| DomainViolation::InfrastructureBoundaryFault {
            subsystem: "sqlite_task_notes".to_string(),
            details: format!("Row mapping failed for task notes: {e}"),
        })
}

pub fn archive_task_notes(
    conn: &Connection,
    cycle_id: &str,
    task_id: Option<&str>,
) -> Result<usize, DomainViolation> {
    let updated = match task_id {
        Some(tid) => conn.execute(
            "UPDATE task_execution_notes
             SET is_archived = 1
             WHERE cycle_id = ?1 AND task_id = ?2 AND is_archived = 0",
            params![cycle_id, tid],
        ),
        None => conn.execute(
            "UPDATE task_execution_notes
             SET is_archived = 1
             WHERE cycle_id = ?1 AND is_archived = 0",
            params![cycle_id],
        ),
    }
    .map_err(|e| DomainViolation::InfrastructureBoundaryFault {
        subsystem: "sqlite_task_notes".to_string(),
        details: format!("Archive task notes failed: {e}"),
    })?;

    Ok(updated)
}
