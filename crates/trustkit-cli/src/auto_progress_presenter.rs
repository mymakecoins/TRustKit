// Executive progress presenter for `trustkit auto` / `tk auto`.
// Constitutional Principle I: Strict Hexagonal Isolation.
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use serde::Serialize;
use std::io::{self, Write};
use std::sync::Mutex;
use trustkit_core::auto_progress_entities::{AutoExecutionEvent, AutoProgressObserverPort};
use trustkit_core::entities::{emit_osc7501_to_stderr, osc7501_payload_from_auto_event};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct JsonAutoExecutionEvent {
    pub kind: String,
    pub message: String,
    pub lines: Vec<String>,
}

pub struct CliAutoProgressPresenter {
    json_mode: bool,
    recorded: Mutex<Vec<JsonAutoExecutionEvent>>,
}

impl CliAutoProgressPresenter {
    pub fn new(json_mode: bool) -> Self {
        Self {
            json_mode,
            recorded: Mutex::new(Vec::new()),
        }
    }

    pub fn recorded_events(&self) -> Vec<JsonAutoExecutionEvent> {
        self.recorded
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }
}

impl AutoProgressObserverPort for CliAutoProgressPresenter {
    fn on_event(&self, event: &AutoExecutionEvent) {
        let lines = event.format_executive_lines();
        let message = lines.first().cloned().unwrap_or_default();
        let record = JsonAutoExecutionEvent {
            kind: event.kind_code().to_string(),
            message,
            lines: lines.clone(),
        };

        if let Ok(mut guard) = self.recorded.lock() {
            guard.push(record);
        }

        if self.json_mode {
            let mut err = io::stderr().lock();
            for line in &lines {
                let _ = writeln!(err, "{line}");
            }
            let _ = err.flush();
        } else {
            let mut out = io::stdout().lock();
            for line in &lines {
                let _ = writeln!(out, "{line}");
            }
            let _ = out.flush();
        }

        let osc_payload = osc7501_payload_from_auto_event(event);
        emit_osc7501_to_stderr(&osc_payload);
    }
}
