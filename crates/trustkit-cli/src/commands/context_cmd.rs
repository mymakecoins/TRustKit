// Handler for `trustkit context` compact session reinjection (Issue #76).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::cli_spec_args::ContextArgs;
use crate::compact_context_presenter::CompactContextPresenter;
use crate::error_handler::DomainOutcome;
use std::path::Path;
use trustkit_core::entities::{build_session_context_snapshot, empty_session_context};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::CycleEvidenceRepositoryPort;
use trustkit_core::special_cases::ActiveCycleLookup;
use trustkit_db::sqlite_adapter::SqliteWalRepositoryAdapter;

fn has_populated_file(path: &Path) -> bool {
    std::fs::metadata(path)
        .map(|m| m.len() > 0)
        .unwrap_or(false)
}

fn has_task_files(tasks_dir: &Path) -> bool {
    std::fs::read_dir(tasks_dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| {
            e.file_name()
                .to_str()
                .is_some_and(|n| n.starts_with("TASK-") && n.ends_with(".md"))
        })
}

pub fn execute(args: &ContextArgs, json_mode: bool) -> Result<DomainOutcome, DomainViolation> {
    execute_in_dir(Path::new("."), args.notes_limit, json_mode || args.json)
}

pub fn execute_in_dir(
    base_dir: &Path,
    notes_limit: usize,
    json_mode: bool,
) -> Result<DomainOutcome, DomainViolation> {
    let db_path = base_dir.join(".trustkit").join("state.db");
    let outcome = if !db_path.exists() {
        empty_session_context("No .trustkit/state.db found in workspace.")
    } else {
        let repo = SqliteWalRepositoryAdapter::open(&db_path)?;
        let (has_spec, has_tasks) = match repo.find_active_cycle()? {
            ActiveCycleLookup::Found(cycle) => (
                has_populated_file(&base_dir.join(&cycle.spec_file_path)),
                has_task_files(&base_dir.join(&cycle.spec_dir).join("tasks")),
            ),
            ActiveCycleLookup::NoActiveCycle => (false, false),
        };
        build_session_context_snapshot(&repo, has_spec, has_tasks, notes_limit)?
    };

    let rendered = CompactContextPresenter::render(&outcome, json_mode);
    println!("{rendered}");

    Ok(DomainOutcome::Success)
}
