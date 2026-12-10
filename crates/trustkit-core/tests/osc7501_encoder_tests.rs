// Tests for OSC 7501 telemetry encoder (TASK-002).
// Constitutional Principle I: Zero external dependencies (std only in core).
// Constitutional Principle II: Absolute Prohibition of NULL.
// Constitutional Principle IV: Zero Panic.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use trustkit_core::auto_progress_entities::{AutoExecutionEvent, TaskExecutionStage};
use trustkit_core::entities::{
    Osc7501Payload, encode_osc7501, osc7501_payload_from_auto_event, should_emit_osc7501_for_env,
};
use trustkit_core::errors::DomainViolation;

#[test]
fn test_encode_osc7501_nominal() {
    let payload = Osc7501Payload {
        state: "working".to_string(),
        id: "task-001".to_string(),
        kind: "".to_string(),
        progress: Some(45),
        app: "trustkit".to_string(),
        title: "Building".to_string(),
        msg: "Compiling crates".to_string(),
    };

    let encoded = encode_osc7501(&payload).expect("Should encode nominal payload");
    assert!(encoded.starts_with("\x1b]7501;"));
    assert!(encoded.ends_with("\x1b\\"));
    assert!(encoded.contains("state=working"));
    assert!(encoded.contains("id=task-001"));
    assert!(encoded.contains("progress=45"));
    assert!(encoded.contains("app=trustkit"));
}

#[test]
fn test_encode_osc7501_blocked() {
    let payload = Osc7501Payload {
        state: "blocked".to_string(),
        id: "task-002".to_string(),
        kind: "permission".to_string(),
        progress: None,
        app: "trustkit".to_string(),
        title: "Waiting approval".to_string(),
        msg: "Run command".to_string(),
    };

    let encoded = encode_osc7501(&payload).expect("Should encode blocked payload");
    assert!(encoded.contains("state=blocked"));
    assert!(encoded.contains("kind=permission"));
    assert!(!encoded.contains("progress="));
}

#[test]
fn test_encode_osc7501_rejects_emojis() {
    let payload = Osc7501Payload {
        state: "working".to_string(),
        id: "task-003".to_string(),
        kind: "".to_string(),
        progress: Some(10),
        app: "trustkit".to_string(),
        title: "Test with emoji 🚀".to_string(),
        msg: "Message".to_string(),
    };

    let result = encode_osc7501(&payload);
    assert!(matches!(
        result,
        Err(DomainViolation::AstIntegrityOrInvariantViolation { .. })
    ));
}

#[test]
fn test_should_emit_osc7501_for_env_respects_tty_and_overrides() {
    assert!(!should_emit_osc7501_for_env(false, None));
    assert!(should_emit_osc7501_for_env(true, None));
    assert!(should_emit_osc7501_for_env(false, Some("1")));
    assert!(should_emit_osc7501_for_env(false, Some("true")));
    assert!(!should_emit_osc7501_for_env(true, Some("0")));
    assert!(!should_emit_osc7501_for_env(true, Some("false")));
}

#[test]
fn test_osc7501_payload_from_auto_event_maps_stages_and_completion() {
    let stage_event = AutoExecutionEvent::TaskStageUpdated {
        scope_label: "M01-F01".to_string(),
        task_id: "TASK-001".to_string(),
        stage: TaskExecutionStage::RedVerified,
    };
    let stage_payload = osc7501_payload_from_auto_event(&stage_event);
    assert_eq!(stage_payload.state, "working");
    assert_eq!(stage_payload.kind, "stage");
    assert_eq!(stage_payload.id, "TASK-001");
    assert_eq!(stage_payload.progress, Some(30));
    assert_eq!(stage_payload.app, "trustkit");

    let done_event = AutoExecutionEvent::FeatureCompleted {
        feature_id: "M01-F01".to_string(),
    };
    let done_payload = osc7501_payload_from_auto_event(&done_event);
    assert_eq!(done_payload.state, "done");
    assert_eq!(done_payload.id, "M01-F01");
    assert_eq!(done_payload.progress, Some(100));

    let gate_done = AutoExecutionEvent::GateCleared {
        gate_number: 6,
        summary: "Certified".to_string(),
    };
    let gate_payload = osc7501_payload_from_auto_event(&gate_done);
    assert_eq!(gate_payload.state, "done");
    assert_eq!(gate_payload.progress, Some(100));
}
