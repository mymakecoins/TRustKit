// Red Test Scaffolder (TASK-005 / TASK-003 RF-M7-03).
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::fs;
use std::path::{Path, PathBuf};
use trustkit_core::errors::DomainViolation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScaffoldingTarget {
    pub task_id: String,
    pub target_test_file: String,
    pub criteria_summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncidentFixtureTarget {
    pub cycle_id: String,
    pub task_id: String,
    pub target_test_file: String,
    pub criteria_summary: String,
    pub sanitized_payload_json: String,
    pub blake3_digest: String,
    pub impacted_symbols: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScaffoldedIncidentFixture {
    pub fixture_path: PathBuf,
    pub test_file_path: PathBuf,
    pub fixture_relative_path: String,
    pub blake3_digest: String,
}

pub struct RedTestScaffolder;
pub struct IncidentRedFixtureScaffolder;

impl RedTestScaffolder {
    pub fn scaffold(
        worktree_root: &Path,
        target: &ScaffoldingTarget,
    ) -> Result<PathBuf, DomainViolation> {
        require_non_empty(
            &target.task_id,
            "RN-005",
            "task_id",
            "Provide a valid task identifier like TASK-005",
        )?;
        require_non_empty(
            &target.target_test_file,
            "RN-005",
            "target_test_file",
            "Provide a relative path for target_test_file",
        )?;

        let full_path = worktree_root.join(&target.target_test_file);
        if full_path.exists() {
            return Ok(full_path);
        }

        ensure_parent_dir(&full_path)?;
        let content = render_red_test_content(worktree_root, target, None);
        write_file_checked(&full_path, &content)?;
        Ok(full_path)
    }

    /// Appends a failing RED contract test to an existing test file if not already present.
    pub fn append_red_contract_if_missing(
        worktree_root: &Path,
        target: &ScaffoldingTarget,
    ) -> Result<bool, DomainViolation> {
        Self::append_contract_internal(worktree_root, target, None)
    }

    /// Appends a failing RED contract test, falling back to a cycle-scoped name if the task contract already exists.
    pub fn append_scoped_red_contract_if_missing(
        worktree_root: &Path,
        target: &ScaffoldingTarget,
        scope_id: &str,
    ) -> Result<bool, DomainViolation> {
        Self::append_contract_internal(worktree_root, target, Some(scope_id))
    }

    fn append_contract_internal(
        worktree_root: &Path,
        target: &ScaffoldingTarget,
        scope_id: Option<&str>,
    ) -> Result<bool, DomainViolation> {
        let full_path = worktree_root.join(&target.target_test_file);
        if !full_path.exists() {
            Self::scaffold(worktree_root, target)?;
            return Ok(true);
        }

        let existing = fs::read_to_string(&full_path).map_err(|err| {
            DomainViolation::InfrastructureBoundaryFault {
                subsystem: "red_test_scaffolder".to_string(),
                details: format!(
                    "Failed to read existing test file '{}': {}",
                    full_path.display(),
                    err
                ),
            }
        })?;

        let clean_task_id = target.task_id.trim();
        let base_suffix = clean_task_id.to_lowercase().replace('-', "_");
        let base_marker = format!("TASK RED ASSERTION: {clean_task_id}");
        let base_exists = existing.contains(&base_marker)
            || existing.contains(&format!("test_{base_suffix}_red_phase_contract"));

        let (fn_suffix, marker) = if !base_exists {
            (base_suffix, base_marker)
        } else if let Some(scope) = scope_id.map(str::trim).filter(|s| !s.is_empty()) {
            let scope_slug: String = scope
                .to_ascii_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            let scoped_suffix = format!("{base_suffix}_{scope_slug}");
            let scoped_marker = format!("{base_marker}:{scope}");
            if existing.contains(&scoped_marker)
                || existing.contains(&format!("test_{scoped_suffix}_red_phase_contract"))
            {
                return Ok(false);
            }
            (scoped_suffix, scoped_marker)
        } else {
            return Ok(false);
        };

        let criteria_escaped = target.criteria_summary.replace('"', "\\\"");
        let lower_path = target.target_test_file.to_ascii_lowercase();
        let snippet = if lower_path.ends_with(".py") {
            format!(
                "\n\ndef test_{fn_suffix}_red_phase_contract():\n    # Criterios: \"{criteria_escaped}\"\n    assert False, \"{marker} not implemented yet\"\n"
            )
        } else if lower_path.ends_with(".go") {
            format!(
                "\nfunc Test_{fn_suffix}(t *testing.T) {{\n    // Criterios: \"{criteria_escaped}\"\n    t.Fatalf(\"{marker} not implemented yet\")\n}}\n"
            )
        } else if lower_path.ends_with(".ts")
            || lower_path.ends_with(".tsx")
            || lower_path.ends_with(".js")
            || lower_path.ends_with(".mjs")
        {
            format!("\n// {marker}\nthrow new Error('{marker} not implemented yet');\n")
        } else {
            format!(
                "\n#[test]\nfn test_{fn_suffix}_red_phase_contract() {{\n    // Criterios: \"{criteria_escaped}\"\n    panic!(\"{marker} not implemented yet\");\n}}\n"
            )
        };

        let mut updated = existing;
        if !updated.ends_with('\n') {
            updated.push('\n');
        }
        updated.push_str(&snippet);

        fs::write(&full_path, updated).map_err(|err| {
            DomainViolation::InfrastructureBoundaryFault {
                subsystem: "red_test_scaffolder".to_string(),
                details: format!(
                    "Failed to append RED contract to '{}': {}",
                    full_path.display(),
                    err
                ),
            }
        })?;

        Ok(true)
    }
}

impl IncidentRedFixtureScaffolder {
    pub fn fixture_relative_path(cycle_id: &str) -> String {
        format!("tests/fixtures/incidents/{}.json", cycle_id.trim())
    }

    pub fn scaffold_with_fixture(
        worktree_root: &Path,
        target: &IncidentFixtureTarget,
    ) -> Result<ScaffoldedIncidentFixture, DomainViolation> {
        let clean_cycle = require_non_empty(
            &target.cycle_id,
            "RN-M7-03",
            "cycle_id",
            "Provide a valid cycle identifier",
        )?;
        if clean_cycle.contains('/') || clean_cycle.contains('\\') || clean_cycle.contains("..") {
            return Err(invariant_err(
                "RN-M7-03",
                "cycle_id contains unsafe path characters",
                "Use a flat cycle identifier without path separators",
            ));
        }
        require_non_empty(
            &target.task_id,
            "RN-M7-03",
            "task_id",
            "Provide a valid task identifier",
        )?;
        require_non_empty(
            &target.target_test_file,
            "RN-M7-03",
            "target_test_file",
            "Provide a relative path for target_test_file",
        )?;
        require_non_empty(
            &target.sanitized_payload_json,
            "RN-M7-03",
            "sanitized_payload_json",
            "Provide sanitized incident JSON payload",
        )?;

        let computed_digest = blake3::hash(target.sanitized_payload_json.as_bytes())
            .to_hex()
            .to_string();
        let provided_digest = target.blake3_digest.trim();
        let sealed_digest = if provided_digest.is_empty() {
            computed_digest
        } else if provided_digest != computed_digest {
            return Err(invariant_err(
                "RN-M7-03",
                "blake3_digest mismatch against sanitized_payload_json",
                "Recompute BLAKE3 digest from the sanitized fixture payload",
            ));
        } else {
            provided_digest.to_string()
        };

        let fixture_relative_path = Self::fixture_relative_path(clean_cycle);
        let fixture_path = worktree_root.join(&fixture_relative_path);
        ensure_parent_dir(&fixture_path)?;
        write_file_checked(&fixture_path, &target.sanitized_payload_json)?;

        let test_file_path = worktree_root.join(&target.target_test_file);
        if !test_file_path.exists() {
            ensure_parent_dir(&test_file_path)?;
            let base_target = ScaffoldingTarget {
                task_id: target.task_id.clone(),
                target_test_file: target.target_test_file.clone(),
                criteria_summary: target.criteria_summary.clone(),
            };
            let fixture_ctx = FixtureBinding {
                relative_path: &fixture_relative_path,
                blake3_digest: &sealed_digest,
                impacted_symbols: &target.impacted_symbols,
            };
            let content = render_red_test_content(worktree_root, &base_target, Some(&fixture_ctx));
            write_file_checked(&test_file_path, &content)?;
        }

        Ok(ScaffoldedIncidentFixture {
            fixture_path,
            test_file_path,
            fixture_relative_path,
            blake3_digest: sealed_digest,
        })
    }
}

struct FixtureBinding<'a> {
    relative_path: &'a str,
    blake3_digest: &'a str,
    impacted_symbols: &'a [String],
}

fn require_non_empty<'a>(
    value: &'a str,
    invariant_id: &str,
    field: &str,
    remediation: &str,
) -> Result<&'a str, DomainViolation> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(invariant_err(
            invariant_id,
            &format!("{field} cannot be empty"),
            remediation,
        ));
    }
    Ok(trimmed)
}

fn invariant_err(invariant_id: &str, reason: &str, remediation: &str) -> DomainViolation {
    DomainViolation::AstIntegrityOrInvariantViolation {
        invariant_id: invariant_id.to_string(),
        intercepted_command: "scaffold_red_test".to_string(),
        reason: reason.to_string(),
        remediation: remediation.to_string(),
    }
}

fn ensure_parent_dir(path: &Path) -> Result<(), DomainViolation> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| DomainViolation::InfrastructureBoundaryFault {
            subsystem: "red_test_scaffolder".to_string(),
            details: format!(
                "Failed to create directory structure for '{}': {}",
                parent.display(),
                err
            ),
        })?;
    }
    Ok(())
}

fn write_file_checked(path: &Path, content: &str) -> Result<(), DomainViolation> {
    fs::write(path, content).map_err(|err| DomainViolation::InfrastructureBoundaryFault {
        subsystem: "red_test_scaffolder".to_string(),
        details: format!(
            "Failed to write scaffolded file '{}': {}",
            path.display(),
            err
        ),
    })
}

fn render_red_test_content(
    worktree_root: &Path,
    target: &ScaffoldingTarget,
    fixture: Option<&FixtureBinding<'_>>,
) -> String {
    let clean_task_id = target.task_id.trim();
    let fn_suffix = clean_task_id.to_lowercase().replace('-', "_");
    let criteria_escaped = target.criteria_summary.replace('"', "\\\"");
    let lower_path = target.target_test_file.to_ascii_lowercase();
    let symbols_comment = fixture
        .filter(|f| !f.impacted_symbols.is_empty())
        .map(|f| f.impacted_symbols.join(", "))
        .unwrap_or_else(|| "none".to_string());

    if lower_path.ends_with(".ts")
        || lower_path.ends_with(".tsx")
        || lower_path.ends_with(".js")
        || lower_path.ends_with(".mjs")
    {
        let pkg_raw = fs::read_to_string(worktree_root.join("package.json")).unwrap_or_default();
        let fixture_header = fixture
            .map(|f| format!("import {{ readFileSync }} from 'node:fs';\nconst INCIDENT_FIXTURE_PATH = '{}';\nconst INCIDENT_FIXTURE_BLAKE3 = '{}';\n// Impacted symbols: {}\n", f.relative_path, f.blake3_digest, symbols_comment))
            .unwrap_or_default();
        let fixture_load = fixture
            .map(|_| "    const payload = readFileSync(INCIDENT_FIXTURE_PATH, 'utf8');\n    if (!payload.length) throw new Error('Empty incident fixture');\n")
            .unwrap_or_default();
        if pkg_raw.contains("\"vitest\"") {
            return format!(
                "// Integration test for {clean_task_id}.\n// Generated by RedTestScaffolder.\nimport {{ describe, it }} from 'vitest';\n{fixture_header}\ndescribe('{clean_task_id}', () => {{\n  it('red phase contract', () => {{\n    // Criterios: \"{criteria_escaped}\"\n{fixture_load}    throw new Error('TASK RED ASSERTION: {clean_task_id} not implemented yet');\n  }});\n}});\n"
            );
        } else if pkg_raw.contains("\"jest\"") {
            return format!(
                "// Integration test for {clean_task_id}.\n// Generated by RedTestScaffolder.\n{fixture_header}describe('{clean_task_id}', () => {{\n  it('red phase contract', () => {{\n    // Criterios: \"{criteria_escaped}\"\n{fixture_load}    throw new Error('TASK RED ASSERTION: {clean_task_id} not implemented yet');\n  }});\n}});\n"
            );
        }
        return format!(
            "// Integration test for {clean_task_id}.\n// Generated by RedTestScaffolder.\nimport test from 'node:test';\nimport assert from 'node:assert/strict';\n{fixture_header}\ntest('{clean_task_id} red phase contract', () => {{\n  // Criterios: \"{criteria_escaped}\"\n{fixture_load}  assert.fail('TASK RED ASSERTION: {clean_task_id} not implemented yet');\n}});\n"
        );
    }
    if lower_path.ends_with(".py") {
        let fixture_body = fixture
            .map(|f| format!("INCIDENT_FIXTURE_PATH = \"{}\"\nINCIDENT_FIXTURE_BLAKE3 = \"{}\"\n# Impacted symbols: {}\n\n", f.relative_path, f.blake3_digest, symbols_comment))
            .unwrap_or_default();
        let fixture_load = fixture
            .map(|_| "    payload = open(INCIDENT_FIXTURE_PATH, \"r\", encoding=\"utf-8\").read()\n    assert len(payload) > 0\n")
            .unwrap_or_default();
        return format!(
            "# Integration test for {clean_task_id}.\n# Generated by RedTestScaffolder.\n{fixture_body}def test_{fn_suffix}_red_phase_contract():\n    # Criterios: \"{criteria_escaped}\"\n{fixture_load}    assert False, \"TASK RED ASSERTION: {clean_task_id} not implemented yet\"\n"
        );
    }
    if lower_path.ends_with(".go") {
        let fixture_body = fixture
            .map(|f| format!("const incidentFixturePath = \"{}\"\nconst incidentFixtureBlake3 = \"{}\"\n// Impacted symbols: {}\n\n", f.relative_path, f.blake3_digest, symbols_comment))
            .unwrap_or_default();
        return format!(
            "// Integration test for {clean_task_id}.\npackage tests\n\nimport \"testing\"\n\n{fixture_body}func Test_{fn_suffix}(t *testing.T) {{\n\t// Criterios: \"{criteria_escaped}\"\n\tt.Fatalf(\"TASK RED ASSERTION: {clean_task_id} not implemented yet\")\n}}\n"
        );
    }

    let fixture_consts = fixture
        .map(|f| format!("\nconst INCIDENT_FIXTURE_PATH: &str = \"{}\";\nconst INCIDENT_FIXTURE_BLAKE3: &str = \"{}\";\n// Impacted symbols: {}\n", f.relative_path, f.blake3_digest, symbols_comment))
        .unwrap_or_default();
    let fixture_load = fixture
        .map(|_| "    let payload = std::fs::read_to_string(INCIDENT_FIXTURE_PATH).expect(\"incident fixture must exist\");\n    assert!(!payload.is_empty());\n")
        .unwrap_or_default();
    format!(
        "// Integration test for {clean_task_id}.\n// Generated by RedTestScaffolder.\n// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.\n{fixture_consts}\n#[test]\nfn test_{fn_suffix}_red_phase_contract() {{\n    // Criterios: \"{criteria_escaped}\"\n{fixture_load}    panic!(\"TASK RED ASSERTION: {clean_task_id} not implemented yet\");\n}}\n"
    )
}
