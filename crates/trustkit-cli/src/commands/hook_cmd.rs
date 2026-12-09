// Handlers for `trustkit hook` lifecycle subcommands (pre-tool, session-start, prompt-submit, stop).
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::cli_contract::{PreToolArgs, SessionHookArgs, StopHookArgs};
use crate::error_handler::DomainOutcome;
use crate::presenter::Presenter;
use crate::session_hook_presenter::SessionHookPresenter;
use std::path::Path;
use trustkit_core::entities::{
    evaluate_prompt_submit_hook, evaluate_prompt_submit_without_db, evaluate_session_start_hook,
    evaluate_session_start_without_db, evaluate_stop_hook, evaluate_stop_without_db,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::CycleEvidenceRepositoryPort;
use trustkit_core::special_cases::ActiveCycleLookup;
use trustkit_core::use_cases::inspect_pre_tool_command::{self, InspectPreToolCommandRequest};
use trustkit_db::sqlite_adapter::SqliteWalRepositoryAdapter;

pub fn execute_pre_tool(
    args: &PreToolArgs,
    json_mode: bool,
) -> Result<DomainOutcome, DomainViolation> {
    let req = InspectPreToolCommandRequest {
        command: args.command.clone(),
    };

    let outcome = inspect_pre_tool_command::execute(req)?;
    let rendered = Presenter::render_hook_pre_tool(&outcome.evaluated_command, json_mode);
    println!("{rendered}");

    Ok(DomainOutcome::Success)
}

pub fn execute_session_start(
    args: &SessionHookArgs,
    json_mode: bool,
) -> Result<DomainOutcome, DomainViolation> {
    execute_session_start_in_dir(Path::new("."), args.notes_limit, json_mode || args.json)
}

pub fn execute_session_start_in_dir(
    base_dir: &Path,
    notes_limit: usize,
    json_mode: bool,
) -> Result<DomainOutcome, DomainViolation> {
    let db_path = base_dir.join(".trustkit").join("state.db");
    let outcome = if !db_path.exists() {
        evaluate_session_start_without_db()
    } else {
        let repo = SqliteWalRepositoryAdapter::open(&db_path)?;
        let (has_spec, has_tasks) = inspect_cycle_files(base_dir, &repo)?;
        evaluate_session_start_hook(&repo, has_spec, has_tasks, notes_limit)?
    };
    println!("{}", SessionHookPresenter::render(&outcome, json_mode));
    Ok(DomainOutcome::Success)
}

pub fn execute_prompt_submit(
    args: &SessionHookArgs,
    json_mode: bool,
) -> Result<DomainOutcome, DomainViolation> {
    execute_prompt_submit_in_dir(Path::new("."), args.notes_limit, json_mode || args.json)
}

pub fn execute_prompt_submit_in_dir(
    base_dir: &Path,
    notes_limit: usize,
    json_mode: bool,
) -> Result<DomainOutcome, DomainViolation> {
    let db_path = base_dir.join(".trustkit").join("state.db");
    let outcome = if !db_path.exists() {
        evaluate_prompt_submit_without_db()
    } else {
        let repo = SqliteWalRepositoryAdapter::open(&db_path)?;
        let (has_spec, has_tasks) = inspect_cycle_files(base_dir, &repo)?;
        evaluate_prompt_submit_hook(&repo, has_spec, has_tasks, notes_limit)?
    };
    println!("{}", SessionHookPresenter::render(&outcome, json_mode));
    Ok(DomainOutcome::Success)
}

pub fn execute_stop(
    args: &StopHookArgs,
    json_mode: bool,
) -> Result<DomainOutcome, DomainViolation> {
    execute_stop_in_dir(
        Path::new("."),
        args.stop_hook_active,
        json_mode || args.json,
    )
}

pub fn execute_stop_in_dir(
    base_dir: &Path,
    stop_hook_active: bool,
    json_mode: bool,
) -> Result<DomainOutcome, DomainViolation> {
    let db_path = base_dir.join(".trustkit").join("state.db");
    let outcome = if !db_path.exists() {
        evaluate_stop_without_db()
    } else {
        let repo = SqliteWalRepositoryAdapter::open(&db_path)?;
        let (has_spec, has_tasks) = inspect_cycle_files(base_dir, &repo)?;
        evaluate_stop_hook(&repo, has_spec, has_tasks, stop_hook_active)?
    };
    println!("{}", SessionHookPresenter::render(&outcome, json_mode));
    Ok(DomainOutcome::Success)
}

fn inspect_cycle_files(
    base_dir: &Path,
    repo: &SqliteWalRepositoryAdapter,
) -> Result<(bool, bool), DomainViolation> {
    match repo.find_active_cycle()? {
        ActiveCycleLookup::Found(cycle) => {
            let has_spec = std::fs::metadata(base_dir.join(&cycle.spec_file_path))
                .map(|m| m.len() > 0)
                .unwrap_or(false);
            let has_tasks = std::fs::read_dir(base_dir.join(&cycle.spec_dir).join("tasks"))
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .any(|e| {
                    e.file_name()
                        .to_str()
                        .is_some_and(|n| n.starts_with("TASK-") && n.ends_with(".md"))
                });
            Ok((has_spec, has_tasks))
        }
        ActiveCycleLookup::NoActiveCycle => Ok((false, false)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execute_pre_tool_safe_command() {
        let args = PreToolArgs {
            command: "cargo test".to_string(),
            json: true,
        };
        let res = execute_pre_tool(&args, true);
        assert!(res.is_ok());
    }

    #[test]
    fn test_execute_pre_tool_blocked_command() {
        let args = PreToolArgs {
            command: "git stash".to_string(),
            json: true,
        };
        let res = execute_pre_tool(&args, true);
        assert!(res.is_err());
        assert_eq!(res.unwrap_err().posix_exit_code(), 4);
    }
}
