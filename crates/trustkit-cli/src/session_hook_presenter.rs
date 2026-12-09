// Dual-audience presenter for `trustkit hook session-start|prompt-submit|stop` (Issue #78).
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::next_step_presenter::{JsonNextStep, NextStepPresenter};
use serde::Serialize;
use trustkit_core::entities::SessionHookOutcome;

#[derive(Debug, Clone, Serialize)]
pub struct JsonSessionHookResponse {
    pub verdict: String,
    pub hook_event: String,
    pub decision: String,
    pub has_active_cycle: bool,
    pub cycle_id: String,
    pub additional_context: String,
    pub reason: String,
    pub in_progress_tasks: Vec<String>,
    pub pending_tasks: Vec<String>,
    pub next_steps: Vec<JsonNextStep>,
}

pub struct SessionHookPresenter;

impl SessionHookPresenter {
    pub fn render(outcome: &SessionHookOutcome, json_mode: bool) -> String {
        if json_mode || std::env::var("TRUSTKIT_AGENT_MODE").as_deref() == Ok("1") {
            Self::render_json(outcome)
        } else {
            Self::render_ascii(outcome)
        }
    }

    fn render_json(outcome: &SessionHookOutcome) -> String {
        let payload = JsonSessionHookResponse {
            verdict: outcome.decision.verdict().to_string(),
            hook_event: outcome.hook_event.event_name().to_string(),
            decision: outcome.decision.as_str().to_string(),
            has_active_cycle: outcome.has_active_cycle,
            cycle_id: outcome.cycle_id.clone(),
            additional_context: outcome.additional_context.clone(),
            reason: outcome.reason.clone(),
            in_progress_tasks: outcome.in_progress_tasks.clone(),
            pending_tasks: outcome.pending_tasks.clone(),
            next_steps: NextStepPresenter::to_json_vec(&outcome.next_steps),
        };
        serde_json::to_string_pretty(&payload)
            .unwrap_or_else(|_| "{\"verdict\":\"FAIL\"}".to_string())
    }

    fn render_ascii(outcome: &SessionHookOutcome) -> String {
        let event = outcome.hook_event.event_name();
        if !outcome.has_active_cycle {
            return format!("[PASS] {event}: {}", outcome.reason);
        }

        let headline = if outcome.additional_context.is_empty() {
            format!(
                "[{}] {event}: {}",
                outcome.decision.verdict(),
                outcome.reason
            )
        } else {
            format!(
                "[{}] {}",
                outcome.decision.verdict(),
                outcome.additional_context
            )
        };
        format!(
            "{headline}{}",
            NextStepPresenter::render_ascii_block(&outcome.next_steps)
        )
    }
}
