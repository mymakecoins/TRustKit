// Handler for `trustkit context slice` (TASK-014).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).

use crate::cli_contract::ContextSliceArgs;
use crate::error_handler::DomainOutcome;
use serde::Serialize;
use std::path::Path;
use trustkit_ast::{GraphContextSlicer, TreeSitterAstAuditorAdapter};
use trustkit_core::entities::{
    DEFAULT_STATUS_NOTES_LIMIT, GraphTraversalOutcome, TaskExecutionNote, TraversalMode,
};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::{CycleEvidenceRepositoryPort, StructuralGraphRepositoryPort};
use trustkit_core::special_cases::ActiveCycleLookup;
use trustkit_core::use_cases::slice_ast_context::{self, SliceAstContextRequest};
use trustkit_db::{GraphSqliteRepository, SqliteWalRepositoryAdapter};

#[derive(Debug, Clone, Serialize)]
pub struct JsonContextTaskNote {
    pub note_id: u64,
    pub task_id: String,
    pub kind: String,
    pub message: String,
    pub created_at: String,
}

impl From<&TaskExecutionNote> for JsonContextTaskNote {
    fn from(note: &TaskExecutionNote) -> Self {
        Self {
            note_id: note.note_id,
            task_id: note.task_id.clone(),
            kind: note.kind.as_str().to_string(),
            message: note.message.clone(),
            created_at: note.created_at.clone(),
        }
    }
}

#[derive(Debug, Serialize)]
pub struct JsonContextSliceResponse {
    pub status: String,
    pub target_files: Vec<String>,
    pub preserved_symbols: Vec<String>,
    pub total_lines: usize,
    pub sliced_content: String,
    #[serde(default)]
    pub active_task_notes: Vec<JsonContextTaskNote>,
}

fn load_active_task_notes() -> Vec<TaskExecutionNote> {
    let db_path = Path::new(".trustkit").join("state.db");
    if !db_path.exists() {
        return Vec::new();
    }
    let Ok(repo) = SqliteWalRepositoryAdapter::open(&db_path) else {
        return Vec::new();
    };
    let Ok(ActiveCycleLookup::Found(cycle)) = repo.find_active_cycle() else {
        return Vec::new();
    };
    repo.list_task_notes(&cycle.cycle_id, None, false, DEFAULT_STATUS_NOTES_LIMIT)
        .unwrap_or_default()
}

fn append_notes_to_ascii(content: &str, notes: &[TaskExecutionNote]) -> String {
    if notes.is_empty() {
        return content.to_string();
    }
    let mut out = content.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str("--- ACTIVE TASK NOTES ---\n");
    for note in notes {
        out.push_str(&format!(
            "#{} [{}][{}] {}\n",
            note.note_id,
            note.task_id,
            note.kind.label(),
            note.message
        ));
    }
    out
}

pub fn execute(args: &ContextSliceArgs, json_mode: bool) -> Result<DomainOutcome, DomainViolation> {
    let mut targets = args.files.clone();
    if let Some(single) = &args.file
        && !targets.contains(single)
    {
        targets.push(single.clone());
    }

    if targets.is_empty() {
        return Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: "context_slice".to_string(),
            details: "No target file specified. Provide --file <PATH> or --files <PATHS...>"
                .to_string(),
        });
    }

    if args.mode.is_some() || args.hops.is_some() {
        let root = args.file.as_deref().unwrap_or(targets[0].as_str());
        let mode = args
            .mode
            .as_deref()
            .map(TraversalMode::from_str_label)
            .unwrap_or(TraversalMode::Bfs);
        let hops = args.hops.unwrap_or(1);
        let budget = args.budget.unwrap_or(100);

        let (nodes, edges) = if let Ok(repo) = GraphSqliteRepository::open_from_root(Path::new("."))
        {
            (
                repo.load_nodes().unwrap_or_default(),
                repo.load_edges().unwrap_or_default(),
            )
        } else {
            (Vec::new(), Vec::new())
        };

        let outcome =
            GraphContextSlicer::new().slice_graph(&nodes, &edges, root, mode, hops, budget);
        let (sliced_content, visited_nodes, total_lines) = match outcome {
            GraphTraversalOutcome::VisitedSlice(s) => {
                (s.sliced_content, s.visited_nodes, s.consumed_lines)
            }
            GraphTraversalOutcome::EmptyGraphSlice => (String::new(), targets.clone(), 0),
        };

        let active_notes = load_active_task_notes();
        if json_mode {
            let resp = JsonContextSliceResponse {
                status: "CONTEXT_SLICED".to_string(),
                target_files: visited_nodes,
                preserved_symbols: Vec::new(),
                total_lines,
                sliced_content,
                active_task_notes: active_notes.iter().map(JsonContextTaskNote::from).collect(),
            };
            if let Ok(json_str) = serde_json::to_string_pretty(&resp) {
                println!("{json_str}");
            }
        } else {
            println!("{}", append_notes_to_ascii(&sliced_content, &active_notes));
        }
        return Ok(DomainOutcome::Success);
    }

    let slicer = TreeSitterAstAuditorAdapter::new();
    let request = SliceAstContextRequest {
        target_files: targets,
        symbol_filters: args.symbols.clone(),
        max_line_budget: args.budget.unwrap_or(0),
    };

    let outcome = slice_ast_context::execute(request, &slicer)?;

    let active_notes = load_active_task_notes();
    if json_mode {
        let response = JsonContextSliceResponse {
            status: "CONTEXT_SLICED".to_string(),
            target_files: outcome.target_files,
            preserved_symbols: outcome.preserved_symbols,
            total_lines: outcome.total_lines,
            sliced_content: outcome.sliced_content,
            active_task_notes: active_notes.iter().map(JsonContextTaskNote::from).collect(),
        };
        if let Ok(json_str) = serde_json::to_string_pretty(&response) {
            println!("{json_str}");
        }
    } else {
        println!(
            "{}",
            append_notes_to_ascii(&outcome.sliced_content, &active_notes)
        );
    }

    Ok(DomainOutcome::Success)
}
