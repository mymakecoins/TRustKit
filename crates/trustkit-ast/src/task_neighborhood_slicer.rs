// AST Neighborhood Slicer for Gate 4 Atomic Task Expected Files (TASK-002 / RN-002 / RF-002).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Resilient Error Handling & Zero-Panic Policy.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use trustkit_core::entities::{
    ContextSliceRequest, StructuralEdge, StructuralNode, TaskAstFileSlice,
};

use crate::ast_graph_extractor::AstGraphExtractor;
use crate::context_slicer::AstContextSlicer;

pub const DEFAULT_TASK_NEIGHBORHOOD_LINE_BUDGET: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskNeighborhoodRequest {
    pub expected_files: Vec<String>,
    pub target_test_file: String,
    pub max_line_budget: usize,
    pub include_target_test: bool,
}

impl TaskNeighborhoodRequest {
    pub fn new(expected_files: Vec<String>, target_test_file: impl Into<String>) -> Self {
        Self {
            expected_files,
            target_test_file: target_test_file.into(),
            max_line_budget: DEFAULT_TASK_NEIGHBORHOOD_LINE_BUDGET,
            include_target_test: true,
        }
    }

    pub fn with_max_line_budget(mut self, max_line_budget: usize) -> Self {
        self.max_line_budget = max_line_budget;
        self
    }

    pub fn with_include_target_test(mut self, include_target_test: bool) -> Self {
        self.include_target_test = include_target_test;
        self
    }

    pub fn candidate_files(&self) -> Vec<String> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for f in &self.expected_files {
            let trimmed = f.trim();
            if !trimmed.is_empty() && seen.insert(trimmed.to_string()) {
                out.push(trimmed.to_string());
            }
        }
        let test_trimmed = self.target_test_file.trim();
        if self.include_target_test
            && !test_trimmed.is_empty()
            && seen.insert(test_trimmed.to_string())
        {
            out.push(test_trimmed.to_string());
        }
        out
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct TaskNeighborhoodSlicer {
    ast_slicer: AstContextSlicer,
}

impl TaskNeighborhoodSlicer {
    pub const fn new() -> Self {
        Self {
            ast_slicer: AstContextSlicer::new(),
        }
    }

    pub fn slice_for_worktree(
        &self,
        worktree_root: &Path,
        req: &TaskNeighborhoodRequest,
    ) -> Vec<TaskAstFileSlice> {
        self.slice_with_graph(worktree_root, req, &[], &[])
    }

    pub fn slice_with_graph(
        &self,
        worktree_root: &Path,
        req: &TaskNeighborhoodRequest,
        nodes: &[StructuralNode],
        edges: &[StructuralEdge],
    ) -> Vec<TaskAstFileSlice> {
        let candidates = req.candidate_files();
        if candidates.is_empty() {
            return Vec::new();
        }

        let total_budget = if req.max_line_budget == 0 {
            DEFAULT_TASK_NEIGHBORHOOD_LINE_BUDGET
        } else {
            req.max_line_budget
        };

        let mut local_nodes = Vec::new();
        let mut local_edges = Vec::new();
        let mut file_contents: Vec<(String, String)> = Vec::new();

        for rel_path in &candidates {
            let full_path = worktree_root.join(rel_path);
            let content_opt = fs::read_to_string(&full_path).ok().or_else(|| {
                let direct = Path::new(rel_path);
                if direct.is_file() {
                    fs::read_to_string(direct).ok()
                } else {
                    None
                }
            });

            if let Some(content) = content_opt {
                if nodes.is_empty() && edges.is_empty() {
                    let (n, e) = AstGraphExtractor::new().extract_from_source(rel_path, &content);
                    local_nodes.extend(n);
                    local_edges.extend(e);
                }
                file_contents.push((rel_path.clone(), content));
            }
        }

        if file_contents.is_empty() {
            return Vec::new();
        }

        let active_nodes = if nodes.is_empty() {
            &local_nodes
        } else {
            nodes
        };
        let active_edges = if edges.is_empty() {
            &local_edges
        } else {
            edges
        };

        let mut remaining_budget = total_budget;
        let files_left = file_contents.len();
        let mut slices = Vec::with_capacity(files_left);

        for (idx, (rel_path, content)) in file_contents.into_iter().enumerate() {
            if remaining_budget == 0 {
                break;
            }
            let remaining_files = files_left.saturating_sub(idx).max(1);
            let per_file_budget = (remaining_budget / remaining_files)
                .max(1)
                .min(remaining_budget);

            let slice_req = ContextSliceRequest {
                target_files: vec![rel_path.clone()],
                symbol_filters: Vec::new(),
                max_line_budget: per_file_budget,
            };
            let sliced = self.ast_slicer.slice_code(&rel_path, &content, &slice_req);
            let bounded_lines: Vec<&str> = sliced
                .sliced_content
                .lines()
                .take(per_file_budget)
                .collect();
            let used_lines = bounded_lines.len().max(1);
            let bounded_content = bounded_lines.join("\n");
            remaining_budget = remaining_budget.saturating_sub(used_lines);

            let (callers, callees) =
                Self::resolve_file_neighborhood(&rel_path, active_nodes, active_edges);

            slices.push(
                TaskAstFileSlice::new(rel_path, bounded_content)
                    .with_callers(callers)
                    .with_callees(callees),
            );
        }

        slices
    }

    fn resolve_file_neighborhood(
        file_path: &str,
        nodes: &[StructuralNode],
        edges: &[StructuralEdge],
    ) -> (Vec<String>, Vec<String>) {
        let file_node_ids: HashSet<&str> = nodes
            .iter()
            .filter(|n| n.source_file == file_path)
            .map(|n| n.node_id.as_str())
            .collect();

        let mut callers = Vec::new();
        let mut callees = Vec::new();

        for edge in edges {
            let is_outgoing = edge.source_file == file_path
                || edge.source_id == file_path
                || file_node_ids.contains(edge.source_id.as_str());
            let is_incoming =
                edge.target_id == file_path || file_node_ids.contains(edge.target_id.as_str());

            if is_outgoing && edge.target_id != file_path {
                callees.push(edge.target_id.clone());
            }
            if is_incoming && edge.source_id != file_path && edge.source_file != file_path {
                callers.push(edge.source_id.clone());
            }
        }

        callers.sort();
        callers.dedup();
        callees.sort();
        callees.dedup();

        (callers, callees)
    }
}
