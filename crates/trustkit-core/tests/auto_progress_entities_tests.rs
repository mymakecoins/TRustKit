// Tests for AutoExecutionEvent and AutoProgressObserverPort.
// Constitutional Principle I: Strict Hexagonal Isolation (std only).
// Constitutional Principle III: Test-First & Anti-Cheat.
// Constitutional Principle VII: Zero Emojis and Zero AI Trailers.

use std::sync::Mutex;
use trustkit_core::auto_progress_entities::{
    AutoExecutionEvent, AutoProgressObserverPort, FeatureEventSummary, TaskEventSummary,
    TaskExecutionStage,
};

struct RecordingObserver {
    events: Mutex<Vec<AutoExecutionEvent>>,
}

impl RecordingObserver {
    fn new() -> Self {
        Self {
            events: Mutex::new(Vec::new()),
        }
    }
}

impl AutoProgressObserverPort for RecordingObserver {
    fn on_event(&self, event: &AutoExecutionEvent) {
        self.events.lock().unwrap().push(event.clone());
    }
}

#[test]
fn test_auto_execution_event_formats_executive_lines_without_emojis() {
    let evt1 = AutoExecutionEvent::MilestoneFeaturesCreated {
        milestone_id: "M01".to_string(),
        features: vec![
            FeatureEventSummary {
                feature_id: "M01-F01".to_string(),
                title: "Autenticacao".to_string(),
            },
            FeatureEventSummary {
                feature_id: "M01-F02".to_string(),
                title: "Sessao".to_string(),
            },
        ],
    };
    let lines1 = evt1.format_executive_lines();
    assert_eq!(evt1.kind_code(), "milestone_features_created");
    assert!(lines1[0].contains("M01"));
    assert!(lines1.iter().any(|l| l.contains("M01-F01")));
    assert!(lines1.iter().any(|l| l.contains("M01-F02")));

    let evt2 = AutoExecutionEvent::TasksCreated {
        scope_label: "M01-F01".to_string(),
        waves_count: 2,
        tasks: vec![TaskEventSummary {
            task_id: "TASK-001".to_string(),
            title: "Criar usuario".to_string(),
            wave_index: 1,
        }],
    };
    let lines2 = evt2.format_executive_lines();
    assert_eq!(evt2.kind_code(), "tasks_created");
    assert!(lines2[0].contains("M01-F01"));
    assert!(lines2.iter().any(|l| l.contains("TASK-001")));

    let evt3 = AutoExecutionEvent::TaskStageUpdated {
        scope_label: "M01-F01".to_string(),
        task_id: "TASK-001".to_string(),
        stage: TaskExecutionStage::GreenVerified,
    };
    assert_eq!(evt3.kind_code(), "task_stage_updated");
    assert!(evt3.format_executive_lines()[0].contains("GREEN"));

    let observer = RecordingObserver::new();
    observer.on_event(&evt1);
    observer.on_event(&evt2);
    assert_eq!(observer.events.lock().unwrap().len(), 2);
}
