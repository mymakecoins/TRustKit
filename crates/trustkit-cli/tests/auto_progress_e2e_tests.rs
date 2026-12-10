// E2E tests for `tk auto` executive progress events (human + JSON + stderr).
// Constitutional Principle III: Test-First & Anti-Cheat.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use assert_cmd::Command;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command as StdCommand;
use tempfile::tempdir;

const VALID_SPEC: &str = r#"# Especificacao: Feature Eventos

## 1. Product Trio

- **PM**: Feedback executivo em tempo real.
- **Tech Lead**: Eventos deterministicos no terminal e no JSON.
- **Design / QA**: Verificacao completa de eventos sem emojis.

## 2. Diagrama de Fluxo (Mermaid)

```mermaid
flowchart LR
    Gate0[Setup] --> Gate5[Gauntlet V2]
    Gate5 --> Gate6[Certificacao & Merge]
```

## 3. Criterios de Aceitacao (Gherkin)

### Cenario 1: Emissao de Eventos Executivos

- **Dado** uma especificacao valida com tarefas
- **Quando** o comando trustkit auto --json for executado
- **Entao** o JSON final deve conter o array events e o stderr deve conter os marcos executivos.

## 4. Matriz de Rastreabilidade

| Regra Negocio | Requisito Funcional | Tarefa | No Mermaid | Teste Unitario / Integracao | Evidencia / Verificacao |
| :--- | :--- | :--- | :--- | :--- | :--- |
| RN-001 | RF-001 | TASK-001 | Gate0 | tests/auto_progress_e2e_tests.rs | EV-001.json |
"#;

fn init_git_repo(path: &Path) {
    let run = |args: &[&str]| {
        let status = StdCommand::new("git")
            .args(args)
            .current_dir(path)
            .status()
            .expect("git failed");
        assert!(status.success());
    };
    run(&["init", "-b", "main"]);
    run(&["config", "user.email", "dev@example.com"]);
    run(&["config", "user.name", "Dev Tester"]);
    fs::create_dir_all(path.join("src")).expect("create src");
    fs::write(
        path.join("Cargo.toml"),
        r#"[package]
name = "dummy-events-app"
version = "0.1.0"
edition = "2021"

[lib]
path = "src/lib.rs"
"#,
    )
    .expect("write Cargo.toml");
    fs::write(path.join("src").join("lib.rs"), "pub fn ok() {}\n").expect("write lib.rs");
    run(&["add", "."]);
    run(&["commit", "-m", "chore: #11 initial commit"]);
    run(&["branch", "develop"]);
}

#[test]
fn test_auto_json_includes_executive_events_and_streams_to_stderr() {
    let dir = tempdir().expect("tempdir");
    let base_dir = dir.path();
    init_git_repo(base_dir);

    let spec_path = base_dir.join("docs").join("specs").join("feat-events");
    fs::create_dir_all(&spec_path).expect("create spec dir");
    fs::write(spec_path.join("spec.md"), VALID_SPEC).expect("write spec");

    let mut auto_cmd = Command::cargo_bin("trustkit").expect("trustkit binary");
    let assert = auto_cmd
        .current_dir(base_dir)
        .args([
            "auto",
            "--spec",
            "docs/specs/feat-events/spec.md",
            "--target",
            "develop",
            "--agent-cmd",
            "sh -c 'echo \"#[test] fn test_task_001_green() {}\" > \"$TRUSTKIT_TARGET_TEST_FILE\"'",
            "--json",
        ])
        .assert()
        .success()
        .code(0);

    let stdout_str = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    let stderr_str = String::from_utf8(assert.get_output().stderr.clone()).unwrap();
    let json_val: Value = serde_json::from_str(&stdout_str).expect("Valid JSON response expected");

    assert_eq!(json_val["verdict"], "PASS");
    let events = json_val["events"]
        .as_array()
        .expect("JSON output must include events array for LLM chat");
    assert!(
        events.iter().any(|e| e["kind"] == "tasks_created"),
        "events must include tasks_created"
    );
    assert!(
        events.iter().any(|e| e["kind"] == "task_started"),
        "events must include task_started"
    );
    assert!(
        events.iter().any(|e| e["kind"] == "task_completed"),
        "events must include task_completed"
    );
    assert!(
        stderr_str.contains("[tk auto]"),
        "stderr must stream live executive progress in --json mode"
    );
    assert!(
        !stderr_str.contains("\x1b]7501;"),
        "non-TTY stderr must not emit OSC 7501 unless explicitly enabled"
    );
}

#[test]
fn test_auto_json_with_osc7501_emits_telemetry_to_stderr_without_polluting_stdout() {
    let dir = tempdir().expect("tempdir");
    let base_dir = dir.path();
    init_git_repo(base_dir);

    let spec_path = base_dir.join("docs").join("specs").join("feat-events");
    fs::create_dir_all(&spec_path).expect("create spec dir");
    fs::write(spec_path.join("spec.md"), VALID_SPEC).expect("write spec");

    let mut auto_cmd = Command::cargo_bin("trustkit").expect("trustkit binary");
    let assert = auto_cmd
        .current_dir(base_dir)
        .env("TRUSTKIT_OSC7501", "1")
        .args([
            "auto",
            "--spec",
            "docs/specs/feat-events/spec.md",
            "--target",
            "develop",
            "--agent-cmd",
            "sh -c 'echo \"#[test] fn test_task_001_green() {}\" > \"$TRUSTKIT_TARGET_TEST_FILE\"'",
            "--json",
        ])
        .assert()
        .success()
        .code(0);

    let stdout_str = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    let stderr_str = String::from_utf8(assert.get_output().stderr.clone()).unwrap();

    assert!(
        !stdout_str.contains("\x1b]7501;"),
        "stdout JSON must never contain OSC 7501 sequences"
    );
    let json_val: Value = serde_json::from_str(&stdout_str).expect("Valid JSON response expected");
    assert_eq!(json_val["verdict"], "PASS");

    assert!(
        stderr_str.contains("\x1b]7501;"),
        "stderr must contain OSC 7501 telemetry when TRUSTKIT_OSC7501=1"
    );
    assert!(
        stderr_str.contains("state=working") && stderr_str.contains("app=trustkit"),
        "OSC 7501 telemetry must include working state and trustkit app"
    );
    assert!(
        stderr_str.contains("state=done"),
        "OSC 7501 telemetry must include done state upon completion"
    );
}
