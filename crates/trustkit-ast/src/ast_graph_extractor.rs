// AST graph extractor for Rust, TypeScript/JS and WikiLinks (TASK-002).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).

use std::fs;
use std::path::Path;
use trustkit_core::entities::{
    EdgeConfidence, EdgeRelationKind, GraphNodeKind, ModuleDepthMetric, SeamClassification,
    StructuralEdge, StructuralNode,
};
use trustkit_core::errors::DomainViolation;

use crate::knowledge_link_extractor::{extract_frontmatter_and_body, extract_wikilinks};
use crate::module_depth_analyzer::ModuleDepthAnalyzer;
use crate::rust_graph_extractor::RustGraphExtractor;
use crate::ts_graph_extractor::TsGraphExtractor;

#[derive(Debug, Default, Clone, Copy)]
pub struct AstGraphExtractor;

impl AstGraphExtractor {
    pub const fn new() -> Self {
        Self
    }

    pub fn extract_from_source(
        &self,
        file_path: &str,
        content: &str,
    ) -> (Vec<StructuralNode>, Vec<StructuralEdge>) {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();
        let layer = detect_layer(file_path);

        if is_markdown(file_path) {
            Self::extract_markdown(file_path, content, &layer, &mut nodes, &mut edges);
        } else if is_rust(file_path) {
            Self::add_file_node(file_path, &layer, &mut nodes);
            RustGraphExtractor::extract(file_path, content, &layer, &mut nodes, &mut edges);
        } else if is_typescript_or_js(file_path) {
            Self::add_file_node(file_path, &layer, &mut nodes);
            TsGraphExtractor::extract(file_path, content, &layer, &mut nodes, &mut edges);
        } else {
            Self::add_file_node(file_path, &layer, &mut nodes);
        }

        (nodes, edges)
    }

    pub fn extract_from_in_memory_files(
        &self,
        files: &[(String, String)],
    ) -> (Vec<StructuralNode>, Vec<StructuralEdge>) {
        let mut all_nodes = Vec::new();
        let mut all_edges = Vec::new();

        for (path, content) in files {
            let (nodes, edges) = self.extract_from_source(path, content);
            all_nodes.extend(nodes);
            all_edges.extend(edges);
        }

        (all_nodes, all_edges)
    }

    pub fn extract_from_files(
        &self,
        file_paths: &[String],
    ) -> Result<(Vec<StructuralNode>, Vec<StructuralEdge>), DomainViolation> {
        let mut all_nodes = Vec::new();
        let mut all_edges = Vec::new();

        for path in file_paths {
            let content = fs::read_to_string(path).map_err(|e| {
                DomainViolation::InfrastructureBoundaryFault {
                    subsystem: "ast_graph_extractor".into(),
                    details: format!("Failed reading file '{path}': {e}"),
                }
            })?;

            let (nodes, edges) = self.extract_from_source(path, &content);
            all_nodes.extend(nodes);
            all_edges.extend(edges);
        }

        Ok((all_nodes, all_edges))
    }

    pub fn classify_seams(
        &self,
        nodes: &[StructuralNode],
        edges: &[StructuralEdge],
    ) -> Vec<SeamClassification> {
        ModuleDepthAnalyzer::new().classify_seams(nodes, edges)
    }

    pub fn extract_module_depths_from_in_memory_files(
        &self,
        files: &[(String, String)],
    ) -> Vec<ModuleDepthMetric> {
        let analyzer = ModuleDepthAnalyzer::new();
        files
            .iter()
            .map(|(path, content)| analyzer.evaluate_source_depth(path, content))
            .collect()
    }

    fn add_file_node(file_path: &str, layer: &str, nodes: &mut Vec<StructuralNode>) {
        let label = Path::new(file_path)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(file_path);

        nodes.push(StructuralNode::new(
            file_path,
            label,
            GraphNodeKind::CodeFile,
            file_path,
            layer,
        ));
    }

    fn extract_markdown(
        file_path: &str,
        content: &str,
        layer: &str,
        nodes: &mut Vec<StructuralNode>,
        edges: &mut Vec<StructuralEdge>,
    ) {
        let note = extract_frontmatter_and_body(content);
        let label = if note.title.is_empty() {
            Path::new(file_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(file_path)
                .to_string()
        } else {
            note.title
        };

        nodes.push(StructuralNode::new(
            file_path,
            label,
            GraphNodeKind::KnowledgeNote,
            file_path,
            layer,
        ));

        let wikilinks = extract_wikilinks(file_path, &note.body);
        for link in wikilinks {
            edges.push(StructuralEdge::new(
                file_path,
                link.target_slug,
                EdgeRelationKind::WikiLinksTo,
                EdgeConfidence::Extracted,
                file_path,
            ));
        }
    }
}

pub fn detect_layer(file_path: &str) -> String {
    let lower = file_path.to_ascii_lowercase();
    if lower.contains("trustkit-core") || lower.contains("/core/") {
        "CORE".to_string()
    } else if lower.contains("trustkit-ast") || lower.contains("/ast/") {
        "AST".to_string()
    } else if lower.contains("trustkit-db") || lower.contains("/db/") {
        "DB".to_string()
    } else if lower.contains("trustkit-orch") || lower.contains("/orch/") {
        "ORCH".to_string()
    } else if lower.contains("trustkit-gh") || lower.contains("/gh/") {
        "GH".to_string()
    } else if lower.contains("trustkit-cli") || lower.contains("/cli/") {
        "CLI".to_string()
    } else if lower.contains(".trustkit/wiki") || lower.contains("/wiki/") {
        "WIKI".to_string()
    } else if lower.contains("specs/") {
        "SPEC".to_string()
    } else {
        "CODE".to_string()
    }
}

fn is_rust(path: &str) -> bool {
    path.ends_with(".rs")
}

fn is_typescript_or_js(path: &str) -> bool {
    path.ends_with(".ts")
        || path.ends_with(".tsx")
        || path.ends_with(".js")
        || path.ends_with(".jsx")
}

fn is_markdown(path: &str) -> bool {
    path.ends_with(".md")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StacktraceFrame {
    pub file_path: String,
    pub line: u32,
    pub column: u32,
    pub symbol: String,
    pub architectural_layer: String,
}

impl StacktraceFrame {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"file_path\":\"{}\",\"line\":{},\"column\":{},\"symbol\":\"{}\",\"architectural_layer\":\"{}\"}}",
            escape_json(&self.file_path),
            self.line,
            self.column,
            escape_json(&self.symbol),
            escape_json(&self.architectural_layer)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappedStacktraceGraph {
    pub frames: Vec<StacktraceFrame>,
    pub matched_nodes: Vec<StructuralNode>,
    pub related_edges: Vec<StructuralEdge>,
    pub impacted_layers: Vec<String>,
}

impl MappedStacktraceGraph {
    pub fn to_json(&self) -> String {
        let frames_json: Vec<String> = self.frames.iter().map(StacktraceFrame::to_json).collect();
        let nodes_json: Vec<String> = self
            .matched_nodes
            .iter()
            .map(StructuralNode::to_json)
            .collect();
        let edges_json: Vec<String> = self
            .related_edges
            .iter()
            .map(StructuralEdge::to_json)
            .collect();
        let layers_json: Vec<String> = self
            .impacted_layers
            .iter()
            .map(|l| format!("\"{}\"", escape_json(l)))
            .collect();
        format!(
            "{{\"frames\":[{}],\"matched_nodes\":[{}],\"related_edges\":[{}],\"impacted_layers\":[{}]}}",
            frames_json.join(","),
            nodes_json.join(","),
            edges_json.join(","),
            layers_json.join(",")
        )
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct StacktraceAstGraphMapper;

impl StacktraceAstGraphMapper {
    pub const fn new() -> Self {
        Self
    }

    pub fn parse_frames(&self, stacktrace: &str) -> Vec<StacktraceFrame> {
        let mut frames = Vec::new();
        let mut pending_symbol = String::new();

        for raw_line in stacktrace.lines() {
            let trimmed = raw_line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(sym) = parse_rust_backtrace_symbol_line(trimmed) {
                pending_symbol = sym;
                continue;
            }
            if let Some(mut frame) =
                parse_v8_frame(trimmed).or_else(|| parse_generic_frame(trimmed))
            {
                if frame.symbol.is_empty() && !pending_symbol.is_empty() {
                    frame.symbol = std::mem::take(&mut pending_symbol);
                } else {
                    pending_symbol.clear();
                }
                frames.push(frame);
            }
        }

        frames
    }

    pub fn map_to_graph(
        &self,
        stacktrace: &str,
        nodes: &[StructuralNode],
        edges: &[StructuralEdge],
    ) -> MappedStacktraceGraph {
        let mut frames = self.parse_frames(stacktrace);
        let mut matched_nodes: Vec<StructuralNode> = Vec::new();
        let mut impacted_layers: Vec<String> = Vec::new();

        for frame in &mut frames {
            for node in nodes {
                if !paths_match(&frame.file_path, &node.source_file) {
                    continue;
                }
                if node.kind == GraphNodeKind::CodeFile {
                    frame.architectural_layer = node.architectural_layer.clone();
                    push_unique_node(&mut matched_nodes, node);
                } else if node.kind == GraphNodeKind::PublicSymbol
                    && !frame.symbol.is_empty()
                    && symbol_matches(&frame.symbol, &node.label)
                {
                    push_unique_node(&mut matched_nodes, node);
                }
            }
            push_unique_str(&mut impacted_layers, &frame.architectural_layer);
        }

        for node in &matched_nodes {
            push_unique_str(&mut impacted_layers, &node.architectural_layer);
        }

        let mut related_edges: Vec<StructuralEdge> = Vec::new();
        for edge in edges {
            let touches_matched = matched_nodes
                .iter()
                .any(|n| n.node_id == edge.source_id || n.node_id == edge.target_id);
            if touches_matched
                && !related_edges.iter().any(|e| {
                    e.source_id == edge.source_id
                        && e.target_id == edge.target_id
                        && e.relation == edge.relation
                })
            {
                related_edges.push(edge.clone());
            }
        }

        MappedStacktraceGraph {
            frames,
            matched_nodes,
            related_edges,
            impacted_layers,
        }
    }

    pub fn map_with_extractor(
        &self,
        stacktrace: &str,
        files: &[(String, String)],
    ) -> MappedStacktraceGraph {
        let (nodes, edges) = AstGraphExtractor::new().extract_from_in_memory_files(files);
        self.map_to_graph(stacktrace, &nodes, &edges)
    }
}

fn parse_rust_backtrace_symbol_line(trimmed: &str) -> Option<String> {
    let (idx_part, rest) = trimmed.split_once(':')?;
    if idx_part.is_empty() || !idx_part.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let sym = rest.trim();
    if sym.is_empty()
        || has_supported_source_ext(sym)
        || [".rs:", ".ts:", ".tsx:", ".js:", ".jsx:"]
            .iter()
            .any(|ext| sym.contains(ext))
    {
        return None;
    }
    Some(sym.to_string())
}

fn parse_v8_frame(trimmed: &str) -> Option<StacktraceFrame> {
    let open_paren = trimmed.rfind('(')?;
    let close_paren = trimmed.rfind(')')?;
    if close_paren <= open_paren {
        return None;
    }
    let location = &trimmed[open_paren + 1..close_paren];
    let (file_path, line, column) = parse_location_token(location)?;
    let mut prefix = trimmed[..open_paren].trim();
    if let Some((idx, rest)) = prefix.split_once(':')
        && !idx.is_empty()
        && idx.chars().all(|c| c.is_ascii_digit())
    {
        prefix = rest.trim();
    }
    let without_at = prefix.strip_prefix("at ").unwrap_or(prefix).trim();
    let symbol = without_at
        .strip_prefix("async ")
        .unwrap_or(without_at)
        .trim()
        .to_string();

    Some(StacktraceFrame {
        architectural_layer: detect_layer(&file_path),
        file_path,
        line,
        column,
        symbol,
    })
}

fn parse_generic_frame(trimmed: &str) -> Option<StacktraceFrame> {
    for raw_token in trimmed.split_whitespace() {
        let token = raw_token.trim_matches(|c| matches!(c, '\'' | '"' | ',' | ')' | '('));
        if let Some((file_path, line, column)) = parse_location_token(token) {
            return Some(StacktraceFrame {
                architectural_layer: detect_layer(&file_path),
                file_path,
                line,
                column,
                symbol: String::new(),
            });
        }
    }
    None
}

fn parse_location_token(token: &str) -> Option<(String, u32, u32)> {
    let cleaned = token.trim_end_matches(':');
    let (prefix, last) = cleaned.rsplit_once(':')?;
    let last_num = last.parse::<u32>().ok()?;

    if let Some((path_part, mid)) = prefix.rsplit_once(':')
        && let Ok(line_num) = mid.parse::<u32>()
    {
        let normalized = normalize_path(path_part);
        if has_supported_source_ext(&normalized) {
            return Some((normalized, line_num, last_num));
        }
    }

    let normalized = normalize_path(prefix);
    if has_supported_source_ext(&normalized) {
        return Some((normalized, last_num, 0));
    }
    None
}

fn normalize_path(path: &str) -> String {
    let replaced = path.replace('\\', "/");
    replaced.strip_prefix("./").unwrap_or(&replaced).to_string()
}

fn has_supported_source_ext(path: &str) -> bool {
    is_rust(path) || is_typescript_or_js(path)
}

fn paths_match(frame_path: &str, node_path: &str) -> bool {
    frame_path == node_path
        || frame_path.ends_with(&format!("/{node_path}"))
        || node_path.ends_with(&format!("/{frame_path}"))
}

fn symbol_matches(frame_symbol: &str, node_label: &str) -> bool {
    frame_symbol == node_label
        || frame_symbol.split("::").any(|seg| seg == node_label)
        || frame_symbol.split('.').any(|seg| seg == node_label)
}

fn push_unique_node(target: &mut Vec<StructuralNode>, node: &StructuralNode) {
    if !target.iter().any(|n| n.node_id == node.node_id) {
        target.push(node.clone());
    }
}

fn push_unique_str(target: &mut Vec<String>, value: &str) {
    if !target.iter().any(|s| s == value) {
        target.push(value.to_string());
    }
}

fn escape_json(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}
