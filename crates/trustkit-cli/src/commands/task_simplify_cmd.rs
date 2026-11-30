// Handler for `trustkit task simplify` (TASK-003 / RF-M3-03).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::cli_gate_args::TaskSimplifyArgs;
use crate::error_handler::DomainOutcome;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use trustkit_ast::fowler_smells_lexical::AstUnslopAndDeduplicationAuditor;
use trustkit_ast::module_depth_analyzer::ModuleDepthAnalyzer;
use trustkit_core::entities::GateVerdict;
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::CycleEvidenceRepositoryPort;
use trustkit_core::special_cases::ActiveCycleLookup;
use trustkit_db::sqlite_adapter::SqliteWalRepositoryAdapter;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SimplifySmellFinding {
    pub file: String,
    pub line: u32,
    pub summary: String,
    pub recommendation: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SimplifyShallowModule {
    pub file_path: String,
    pub public_surface_units: usize,
    pub internal_implementation_units: usize,
    pub depth_ratio_bps: u32,
    pub classification: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct TaskSimplifyReport {
    pub verdict: String,
    pub task_id: String,
    pub files_scanned: usize,
    pub smells_count: usize,
    pub shallow_modules_count: usize,
    pub findings: Vec<SimplifySmellFinding>,
    pub shallow_modules: Vec<SimplifyShallowModule>,
}

fn collect_rust_files_in_dir(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name != "target" && name != ".git" && name != "node_modules" {
                collect_rust_files_in_dir(&path, out);
            }
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn resolve_target_files(
    args: &TaskSimplifyArgs,
    db_path: &Path,
) -> Result<Vec<PathBuf>, DomainViolation> {
    if let Some(target_path) = &args.path {
        let p = PathBuf::from(target_path);
        if !p.exists() {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "task_simplify".to_string(),
                details: format!("Target path '{target_path}' does not exist"),
            });
        }
        let mut files = Vec::new();
        if p.is_dir() {
            collect_rust_files_in_dir(&p, &mut files);
        } else {
            files.push(p);
        }
        return Ok(files);
    }

    if !db_path.exists() {
        return Err(DomainViolation::InfrastructureBoundaryFault {
            subsystem: "task_simplify".to_string(),
            details:
                "No active SDD cycle found in state.db. Run 'trustkit init' first or pass --path."
                    .to_string(),
        });
    }

    let repo = SqliteWalRepositoryAdapter::open(db_path)?;
    let active_cycle = match repo.find_active_cycle()? {
        ActiveCycleLookup::Found(cycle) => *cycle,
        ActiveCycleLookup::NoActiveCycle => {
            return Err(DomainViolation::InfrastructureBoundaryFault {
                subsystem: "task_simplify".to_string(),
                details: "No active SDD cycle found. Run 'trustkit init' first or pass --path."
                    .to_string(),
            });
        }
    };

    let task = repo
        .find_atomic_task(&active_cycle.cycle_id, &args.task_id)?
        .ok_or_else(|| DomainViolation::TddLifecycleViolation {
            task_id: args.task_id.clone(),
            reason: format!(
                "Atomic task '{}' not found in cycle '{}'",
                args.task_id, active_cycle.cycle_id
            ),
        })?;

    let mut files = Vec::new();
    for f in &task.expected_files {
        let p = PathBuf::from(f);
        if p.exists() && p.extension().and_then(|e| e.to_str()) == Some("rs") {
            files.push(p);
        }
    }
    if files.is_empty() && !task.target_test_file.is_empty() {
        let p = PathBuf::from(&task.target_test_file);
        if p.exists() {
            files.push(p);
        }
    }
    Ok(files)
}

pub fn audit_paths(
    task_id: &str,
    paths: &[PathBuf],
) -> Result<TaskSimplifyReport, DomainViolation> {
    let mut loaded: Vec<(String, String)> = Vec::new();
    for path in paths {
        let content =
            fs::read_to_string(path).map_err(|e| DomainViolation::InfrastructureBoundaryFault {
                subsystem: "task_simplify".to_string(),
                details: format!("Failed to read '{}': {e}", path.display()),
            })?;
        loaded.push((path.to_string_lossy().to_string(), content));
    }

    let source_refs: Vec<(&str, &str)> = loaded
        .iter()
        .map(|(p, c)| (p.as_str(), c.as_str()))
        .collect();

    let auditor = AstUnslopAndDeduplicationAuditor::new();
    let smell_result = auditor.audit_sources(&[], &source_refs);

    let depth_analyzer = ModuleDepthAnalyzer::new();
    let mut shallow_modules = Vec::new();
    for (file_path, content) in &loaded {
        let metric = depth_analyzer.evaluate_source_depth(file_path, content);
        if metric.classification.is_shallow() {
            shallow_modules.push(SimplifyShallowModule {
                file_path: metric.file_path,
                public_surface_units: metric.public_surface_units,
                internal_implementation_units: metric.internal_implementation_units,
                depth_ratio_bps: metric.depth_ratio_bps,
                classification: metric.classification.as_str().to_string(),
            });
        }
    }

    let findings: Vec<SimplifySmellFinding> = smell_result
        .findings
        .into_iter()
        .map(|f| SimplifySmellFinding {
            file: f.file,
            line: f.line,
            summary: f.summary,
            recommendation: f.recommendation,
        })
        .collect();

    let smells_count = findings.len();
    let shallow_modules_count = shallow_modules.len();
    let verdict = if smell_result.verdict == GateVerdict::Pass && shallow_modules_count == 0 {
        "PASS".to_string()
    } else {
        "FAIL".to_string()
    };

    Ok(TaskSimplifyReport {
        verdict,
        task_id: task_id.to_string(),
        files_scanned: loaded.len(),
        smells_count,
        shallow_modules_count,
        findings,
        shallow_modules,
    })
}

pub fn execute_simplify_with_db(
    args: &TaskSimplifyArgs,
    json_mode: bool,
    db_path: &Path,
) -> Result<DomainOutcome, DomainViolation> {
    let files = resolve_target_files(args, db_path)?;
    let report = audit_paths(&args.task_id, &files)?;

    if json_mode || args.json {
        let serialized = serde_json::to_string(&report).map_err(|e| {
            DomainViolation::InfrastructureBoundaryFault {
                subsystem: "task_simplify".to_string(),
                details: format!("Failed to serialize simplify report: {e}"),
            }
        })?;
        println!("{serialized}");
    } else {
        println!(
            "[trustkit] Task Simplify ({}): {} ({} files, {} smells, {} shallow modules)",
            report.task_id,
            report.verdict,
            report.files_scanned,
            report.smells_count,
            report.shallow_modules_count
        );
    }

    Ok(DomainOutcome::Success)
}
