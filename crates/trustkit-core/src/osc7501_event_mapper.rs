// Maps `AutoExecutionEvent` domain events into OSC 7501 telemetry payloads.
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VI: Focused Modular Clean Code (< 250 LOC).
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use crate::auto_progress_entities::{AutoExecutionEvent, TaskExecutionStage};
use crate::osc7501_encoder::Osc7501Payload;

fn stage_progress_percent(stage: TaskExecutionStage) -> u8 {
    match stage {
        TaskExecutionStage::WorktreeProvisioned => 15,
        TaskExecutionStage::RedVerified => 30,
        TaskExecutionStage::BuilderDispatched => 50,
        TaskExecutionStage::GreenVerified => 75,
        TaskExecutionStage::CodeReviewed => 90,
        TaskExecutionStage::CommittedAndMerged => 100,
    }
}

fn build_payload(
    state: &str,
    id: String,
    kind: &str,
    progress: Option<u8>,
    title: String,
    msg: String,
) -> Osc7501Payload {
    Osc7501Payload {
        state: state.to_string(),
        id,
        kind: kind.to_string(),
        progress,
        app: "trustkit".to_string(),
        title,
        msg,
    }
}

/// Maps an executive `AutoExecutionEvent` into an emoji-free `Osc7501Payload`.
pub fn osc7501_payload_from_auto_event(event: &AutoExecutionEvent) -> Osc7501Payload {
    match event {
        AutoExecutionEvent::MilestoneFeaturesCreated {
            milestone_id,
            features,
        } => build_payload(
            "working",
            milestone_id.clone(),
            "milestone",
            None,
            format!("Milestone {milestone_id}"),
            format!("{} features planned", features.len()),
        ),
        AutoExecutionEvent::FeatureStarted { feature_id, title } => build_payload(
            "working",
            feature_id.clone(),
            "feature",
            Some(0),
            feature_id.clone(),
            title.clone(),
        ),
        AutoExecutionEvent::TasksCreated {
            scope_label,
            waves_count,
            tasks,
        } => build_payload(
            "working",
            scope_label.clone(),
            "tasks",
            None,
            scope_label.clone(),
            format!("{waves_count} waves, {} tasks", tasks.len()),
        ),
        AutoExecutionEvent::WaveStarted {
            wave_index,
            total_waves,
        } => {
            let pct = (*wave_index as usize * 100)
                .checked_div(*total_waves)
                .unwrap_or(0)
                .min(100) as u8;
            build_payload(
                "working",
                format!("wave-{wave_index}"),
                "wave",
                Some(pct),
                format!("Wave {wave_index}/{total_waves}"),
                format!("Running wave {wave_index} of {total_waves}"),
            )
        }
        AutoExecutionEvent::TaskStarted {
            scope_label,
            task_id,
            title,
            wave_index,
        } => build_payload(
            "working",
            task_id.clone(),
            "task",
            None,
            format!("{scope_label} {task_id}"),
            format!("[W{wave_index}] {title}"),
        ),
        AutoExecutionEvent::TaskStageUpdated {
            scope_label,
            task_id,
            stage,
        } => build_payload(
            "working",
            task_id.clone(),
            "stage",
            Some(stage_progress_percent(*stage)),
            format!("{scope_label} {task_id}"),
            format!("Stage {}", stage.as_str()),
        ),
        AutoExecutionEvent::TaskCompleted {
            scope_label,
            task_id,
            commit_sha,
        } => {
            let short_sha: String = commit_sha.chars().take(7).collect();
            build_payload(
                "working",
                task_id.clone(),
                "task",
                Some(100),
                format!("{scope_label} {task_id}"),
                format!("Completed {short_sha}"),
            )
        }
        AutoExecutionEvent::FeatureCompleted { feature_id } => build_payload(
            "done",
            feature_id.clone(),
            "feature",
            Some(100),
            feature_id.clone(),
            "Feature completed".to_string(),
        ),
        AutoExecutionEvent::GateCleared {
            gate_number,
            summary,
        } => {
            let state = if *gate_number >= 6 { "done" } else { "working" };
            let pct = ((*gate_number as u16 * 100) / 6).min(100) as u8;
            build_payload(
                state,
                format!("gate-{gate_number}"),
                "gate",
                Some(pct),
                format!("Gate {gate_number}"),
                summary.clone(),
            )
        }
    }
}
