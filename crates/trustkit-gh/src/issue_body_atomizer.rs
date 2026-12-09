// Deterministic AST/Markdown extractor for GitHub Issue body (TASK-004, RN-004, RF-004).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::path::Path;
use trustkit_core::entities::{AtomicTaskDraft, AtomizationSource};
use trustkit_core::errors::DomainViolation;
use trustkit_core::ports::TaskAtomizerPort;

#[derive(Debug, Default, Clone)]
pub struct IssueBodyAtomizer;

struct TableTaskRow {
    rn: String,
    rf: String,
    task_id: String,
    node: String,
    test_file: String,
    evidence: String,
    title: String,
}

impl IssueBodyAtomizer {
    pub fn new() -> Self {
        Self
    }

    pub fn atomize_issue(
        issue_number: u64,
        issue_title: &str,
        body_markdown: &str,
    ) -> Result<Vec<AtomicTaskDraft>, DomainViolation> {
        Self::atomize_issue_in_dir(issue_number, issue_title, body_markdown, Path::new("."))
    }

    /// Atomizes a GitHub issue into atomic tasks using `repo_root` to detect the target test stack.
    pub fn atomize_issue_in_dir(
        issue_number: u64,
        issue_title: &str,
        body_markdown: &str,
        repo_root: &Path,
    ) -> Result<Vec<AtomicTaskDraft>, DomainViolation> {
        let (given, when, then) = parse_gherkin_scenario(body_markdown);
        let table_rows = parse_table_tasks(body_markdown);

        if !table_rows.is_empty() {
            let mut drafts = Vec::with_capacity(table_rows.len());
            for (idx, row) in table_rows.into_iter().enumerate() {
                let task_num = idx + 1;
                let layer = infer_layer(&row.test_file);
                let expected = infer_expected_files(&row.test_file);
                let rn = if row.rn.is_empty() {
                    format!("RN-{issue_number}-{task_num:02}")
                } else {
                    row.rn
                };
                let rf = if row.rf.is_empty() {
                    format!("RF-{issue_number}-{task_num:02}")
                } else {
                    row.rf
                };
                let ev = if row.evidence.is_empty() {
                    format!("EV-{task_num:03}-issue-{issue_number}.json")
                } else {
                    row.evidence
                };

                drafts.push(AtomicTaskDraft {
                    task_id: row.task_id.clone(),
                    title: row.title,
                    architectural_layer: layer,
                    depends_on: vec![],
                    expected_files: expected,
                    target_test_file: row.test_file,
                    context_summary: format!(
                        "{} (GitHub Issue #{issue_number}) atendendo {rn} e {rf}.",
                        row.node
                    ),
                    given_clause: given.clone(),
                    when_clause: when.clone(),
                    then_clause: then.clone(),
                    business_rule_id: rn,
                    functional_req_id: rf,
                    mermaid_node: row.node,
                    evidence_artifact: ev,
                });
            }
            drafts.sort_by(|a, b| a.task_id.cmp(&b.task_id));
            return Ok(drafts);
        }

        let checklist = parse_checklist_tasks(body_markdown);
        if !checklist.is_empty() {
            let mut drafts = Vec::with_capacity(checklist.len());
            for (idx, (task_id, title)) in checklist.into_iter().enumerate() {
                let task_num = idx + 1;
                let rn = format!("RN-{issue_number}-{task_num:02}");
                let rf = format!("RF-{issue_number}-{task_num:02}");
                let ev = format!("EV-{task_num:03}-issue-{issue_number}.json");
                let issue_context = format!("{issue_title}\n{title}\n{body_markdown}");
                let test_file = default_test_file_for_repo(
                    repo_root,
                    &task_id.to_lowercase().replace('-', "_"),
                    &issue_context,
                );
                let layer = infer_layer(&test_file);
                let expected = infer_expected_files(&test_file);

                drafts.push(AtomicTaskDraft {
                    task_id,
                    title: title.clone(),
                    architectural_layer: layer,
                    depends_on: vec![],
                    expected_files: expected,
                    target_test_file: test_file,
                    context_summary: format!("{title} (GitHub Issue #{issue_number})"),
                    given_clause: given.clone(),
                    when_clause: when.clone(),
                    then_clause: then.clone(),
                    business_rule_id: rn,
                    functional_req_id: rf,
                    mermaid_node: "IssueTask".to_string(),
                    evidence_artifact: ev,
                });
            }
            drafts.sort_by(|a, b| a.task_id.cmp(&b.task_id));
            return Ok(drafts);
        }

        let task_id = "TASK-001".to_string();
        let issue_context = format!("{issue_title}\n{body_markdown}");
        let test_file =
            default_test_file_for_repo(repo_root, &format!("issue_{issue_number}"), &issue_context);
        let layer = infer_layer(&test_file);
        let expected = infer_expected_files(&test_file);
        let draft = AtomicTaskDraft {
            task_id,
            title: issue_title.to_string(),
            architectural_layer: layer,
            depends_on: vec![],
            expected_files: expected,
            target_test_file: test_file,
            context_summary: format!("{issue_title} (GitHub Issue #{issue_number})"),
            given_clause: given,
            when_clause: when,
            then_clause: then,
            business_rule_id: format!("RN-{issue_number}"),
            functional_req_id: format!("RF-{issue_number}"),
            mermaid_node: "GitHubIssue".to_string(),
            evidence_artifact: format!("EV-001-issue-{issue_number}.json"),
        };

        Ok(vec![draft])
    }
}

impl TaskAtomizerPort for IssueBodyAtomizer {
    fn atomize_source(
        &self,
        source: &AtomizationSource,
    ) -> Result<Vec<AtomicTaskDraft>, DomainViolation> {
        match source {
            AtomizationSource::GitHubIssueBody {
                issue_number,
                title,
                body_markdown,
            } => Self::atomize_issue(*issue_number, title, body_markdown),
            AtomizationSource::SpecificationMarkdown {
                markdown_content,
                spec_path,
            } => Self::atomize_issue(0, spec_path, markdown_content),
        }
    }
}

fn parse_table_tasks(markdown: &str) -> Vec<TableTaskRow> {
    let mut rows = Vec::new();
    for line in markdown.lines().map(str::trim) {
        if !line.contains('|') || !line.contains("TASK-") {
            continue;
        }
        let cols: Vec<&str> = line
            .split('|')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if cols.len() < 3 {
            continue;
        }

        let mut rn = String::new();
        let mut rf = String::new();
        let mut task_id = String::new();
        let mut node = String::new();
        let mut test_file = String::new();
        let mut evidence = String::new();

        for col in &cols {
            if col.starts_with("RN-") {
                rn = col.to_string();
            } else if col.starts_with("RF-") {
                rf = col.to_string();
            } else if col.starts_with("TASK-") {
                task_id = col.to_string();
            } else if is_supported_test_file(col) {
                test_file = col.to_string();
            } else if col.ends_with(".json") {
                evidence = col.to_string();
            } else if node.is_empty() {
                node = col.to_string();
            }
        }

        if !task_id.is_empty() {
            let title = if node.is_empty() {
                format!("Task {task_id}")
            } else {
                node.clone()
            };
            rows.push(TableTaskRow {
                rn,
                rf,
                task_id,
                node,
                test_file,
                evidence,
                title,
            });
        }
    }
    rows
}

fn parse_checklist_tasks(markdown: &str) -> Vec<(String, String)> {
    let mut items = Vec::new();
    for line in markdown.lines().map(str::trim) {
        let is_checklist = line.starts_with("- [ ] TASK-")
            || line.starts_with("- [x] TASK-")
            || line.starts_with("* [ ] TASK-");
        if is_checklist {
            let after_box = if let Some(pos) = line.find("TASK-") {
                &line[pos..]
            } else {
                continue;
            };
            if let Some((id_part, title_part)) = after_box.split_once(':') {
                items.push((id_part.trim().to_string(), title_part.trim().to_string()));
            } else {
                items.push((after_box.trim().to_string(), after_box.trim().to_string()));
            }
        }
    }
    items
}

fn parse_gherkin_scenario(markdown: &str) -> (String, String, String) {
    let mut given = String::new();
    let mut when = String::new();
    let mut then = String::new();

    for line in markdown.lines().map(str::trim) {
        if line.starts_with("- **Dado**")
            || line.starts_with("**Dado**")
            || line.starts_with("Given ")
        {
            given = clean_clause(line);
        } else if line.starts_with("- **Quando**")
            || line.starts_with("**Quando**")
            || line.starts_with("When ")
        {
            when = clean_clause(line);
        } else if line.starts_with("- **Entao**")
            || line.starts_with("**Entao**")
            || line.starts_with("Then ")
        {
            then = clean_clause(line);
        }
    }

    if given.is_empty() {
        given = "a valid GitHub Issue payload".to_string();
    }
    if when.is_empty() {
        when = "issue body is processed by atomizer".to_string();
    }
    if then.is_empty() {
        then = "derived tasks maintain issue traceability".to_string();
    }

    (given, when, then)
}

fn clean_clause(raw: &str) -> String {
    raw.trim_start_matches('-')
        .trim_start_matches('*')
        .trim()
        .trim_start_matches("**Dado**")
        .trim_start_matches("**Quando**")
        .trim_start_matches("**Entao**")
        .trim_start_matches("Given")
        .trim_start_matches("When")
        .trim_start_matches("Then")
        .trim_start_matches(':')
        .trim()
        .to_string()
}

fn infer_layer(path: &str) -> String {
    if path.contains("trustkit-core") {
        "CORE".to_string()
    } else if path.contains("trustkit-db") {
        "DB".to_string()
    } else if path.contains("trustkit-gh") {
        "GH".to_string()
    } else if path.contains("trustkit-ast") {
        "AST".to_string()
    } else if path.contains("trustkit-orch") {
        "ORCH".to_string()
    } else if path.contains("trustkit-cli") {
        "CLI".to_string()
    } else {
        "GH".to_string()
    }
}

fn is_supported_test_file(col: &str) -> bool {
    let lower = col.to_ascii_lowercase();
    lower.ends_with(".rs")
        || lower.ends_with(".ts")
        || lower.ends_with(".tsx")
        || lower.ends_with(".js")
        || lower.ends_with(".mjs")
        || lower.ends_with(".py")
        || lower.ends_with(".go")
}

fn default_test_file_for_repo(repo_root: &Path, stem: &str, issue_context: &str) -> String {
    if repo_root.join("Cargo.toml").exists() {
        if let Some(member) = resolve_cargo_workspace_member(repo_root, issue_context) {
            return format!("{member}/tests/{stem}_tests.rs");
        }
        return format!("tests/{stem}_tests.rs");
    }
    if repo_root.join("package.json").exists() || repo_root.join("tsconfig.json").exists() {
        let pkg_raw = std::fs::read_to_string(repo_root.join("package.json")).unwrap_or_default();
        let is_ts = repo_root.join("tsconfig.json").exists()
            || pkg_raw.contains("\"typescript\"")
            || pkg_raw.contains("\"tsx\"")
            || pkg_raw.contains("\"vitest\"")
            || pkg_raw.contains("\"ts-node\"")
            || pkg_raw.contains(".ts");
        return if is_ts {
            format!("tests/{stem}.test.ts")
        } else {
            format!("tests/{stem}.test.mjs")
        };
    }
    if repo_root.join("pyproject.toml").exists()
        || repo_root.join("pytest.ini").exists()
        || repo_root.join("requirements.txt").exists()
    {
        return format!("tests/test_{stem}.py");
    }
    if repo_root.join("go.mod").exists() {
        return format!("tests/{stem}_test.go");
    }
    format!("tests/{stem}_tests.rs")
}

/// Resolves the target workspace member relative path when `repo_root/Cargo.toml`
/// defines a Cargo virtual workspace (`[workspace]` without `[package]`).
fn resolve_cargo_workspace_member(repo_root: &Path, issue_context: &str) -> Option<String> {
    let manifest = std::fs::read_to_string(repo_root.join("Cargo.toml")).ok()?;
    if !has_toml_section(&manifest, "workspace") || has_toml_section(&manifest, "package") {
        return None;
    }

    let excludes = parse_toml_string_array(&manifest, "workspace", "exclude");
    let raw_members = parse_toml_string_array(&manifest, "workspace", "members");
    let members = expand_workspace_members(repo_root, &raw_members, &excludes);
    if members.is_empty() {
        return None;
    }

    let context_lower = issue_context.to_ascii_lowercase();
    let best_match = members
        .iter()
        .filter_map(|member| {
            let pkg_name = read_package_name(&repo_root.join(member).join("Cargo.toml"))
                .unwrap_or_else(|| {
                    Path::new(member)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or(member)
                        .to_string()
                });
            let dir_name = Path::new(member)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or(member);
            let score = score_member_match(&context_lower, member, &pkg_name, dir_name);
            (score > 0).then_some((score, member.as_str()))
        })
        .max_by_key(|(score, _)| *score)
        .map(|(_, member)| member.to_string());

    if best_match.is_some() {
        return best_match;
    }

    let default_members = parse_toml_string_array(&manifest, "workspace", "default-members");
    for candidate in default_members {
        let normalized = normalize_rel_path(&candidate);
        if members.iter().any(|m| m == &normalized) {
            return Some(normalized);
        }
    }

    members.into_iter().next()
}

fn has_toml_section(toml: &str, section: &str) -> bool {
    let expected = format!("[{section}]");
    toml.lines().any(|line| {
        let trimmed = line.split('#').next().unwrap_or("").trim();
        trimmed == expected
    })
}

fn parse_toml_string_array(toml: &str, section: &str, key: &str) -> Vec<String> {
    let target_section = format!("[{section}]");
    let mut in_section = false;
    let mut collecting = false;
    let mut collected = String::new();

    for line in toml.lines() {
        let clean = strip_toml_comment(line).trim();
        if clean.is_empty() {
            continue;
        }
        if clean.starts_with('[') && !collecting {
            in_section = clean == target_section;
            continue;
        }
        if !in_section {
            continue;
        }
        if !collecting {
            if let Some((lhs, rhs)) = clean.split_once('=')
                && lhs.trim() == key
            {
                collecting = true;
                collected.push_str(rhs);
                if rhs.contains(']') {
                    break;
                }
            }
        } else {
            collected.push(' ');
            collected.push_str(clean);
            if clean.contains(']') {
                break;
            }
        }
    }

    extract_quoted_strings(&collected)
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_double = false;
    let mut in_single = false;
    for (idx, ch) in line.char_indices() {
        match ch {
            '"' if !in_single => in_double = !in_double,
            '\'' if !in_double => in_single = !in_single,
            '#' if !in_double && !in_single => return &line[..idx],
            _ => {}
        }
    }
    line
}

fn extract_quoted_strings(raw: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '"' || ch == '\'' {
            let quote = ch;
            let mut item = String::new();
            for next in chars.by_ref() {
                if next == quote {
                    break;
                }
                item.push(next);
            }
            if !item.is_empty() {
                items.push(item);
            }
        }
    }
    items
}

fn expand_workspace_members(
    repo_root: &Path,
    patterns: &[String],
    excludes: &[String],
) -> Vec<String> {
    let normalized_excludes: Vec<String> = excludes.iter().map(|e| normalize_rel_path(e)).collect();
    let mut members = Vec::new();

    for pattern in patterns {
        let norm = normalize_rel_path(pattern);
        if let Some(prefix) = norm.strip_suffix("/*") {
            let parent = repo_root.join(prefix);
            if let Ok(entries) = std::fs::read_dir(parent) {
                let mut subdirs: Vec<String> = entries
                    .flatten()
                    .filter_map(|entry| {
                        let path = entry.path();
                        if path.is_dir() && path.join("Cargo.toml").exists() {
                            let name = entry.file_name().to_string_lossy().to_string();
                            let rel = if prefix.is_empty() {
                                name
                            } else {
                                format!("{prefix}/{name}")
                            };
                            Some(rel)
                        } else {
                            None
                        }
                    })
                    .collect();
                subdirs.sort();
                for sub in subdirs {
                    if !normalized_excludes.iter().any(|ex| ex == &sub) && !members.contains(&sub) {
                        members.push(sub);
                    }
                }
            }
        } else if !norm.is_empty()
            && !normalized_excludes.iter().any(|ex| ex == &norm)
            && repo_root.join(&norm).join("Cargo.toml").exists()
            && !members.contains(&norm)
        {
            members.push(norm);
        }
    }

    members
}

fn normalize_rel_path(raw: &str) -> String {
    raw.trim()
        .replace('\\', "/")
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_string()
}

fn read_package_name(manifest_path: &Path) -> Option<String> {
    let content = std::fs::read_to_string(manifest_path).ok()?;
    let mut in_package = false;
    for line in content.lines() {
        let clean = strip_toml_comment(line).trim();
        if clean.is_empty() {
            continue;
        }
        if clean.starts_with('[') {
            in_package = clean == "[package]";
            continue;
        }
        if in_package
            && let Some((lhs, rhs)) = clean.split_once('=')
            && lhs.trim() == "name"
        {
            return extract_quoted_strings(rhs).into_iter().next();
        }
    }
    None
}

fn score_member_match(
    context_lower: &str,
    member_path: &str,
    pkg_name: &str,
    dir_name: &str,
) -> usize {
    let member_lower = member_path.to_ascii_lowercase();
    if context_lower.contains(&member_lower) {
        return 1000 + member_lower.len();
    }
    let pkg_lower = pkg_name.to_ascii_lowercase();
    let pkg_snake = pkg_lower.replace('-', "_");
    if context_lower.contains(&pkg_lower) || context_lower.contains(&pkg_snake) {
        return 100 + pkg_lower.len();
    }
    let dir_lower = dir_name.to_ascii_lowercase();
    if dir_lower != pkg_lower && context_lower.contains(&dir_lower) {
        return 100 + dir_lower.len();
    }
    0
}

fn infer_expected_files(test_file: &str) -> Vec<String> {
    if test_file.contains("/tests/") && test_file.ends_with("_tests.rs") {
        let src_file = test_file
            .replace("/tests/", "/src/")
            .replace("_tests.rs", ".rs");
        vec![src_file, test_file.to_string()]
    } else {
        vec![test_file.to_string()]
    }
}
