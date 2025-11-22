#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_in_memory_persistence() {
        let persistence = InMemoryPersistence::new();
        let state = WorkflowState::new(
            WorkflowId::generate(),
            "test-project".to_string(),
            "developer@example.com".to_string(),
        );

        persistence.save_state(&state).unwrap();
        let loaded = persistence.load_state(&state.workflow_id).unwrap();

        assert_eq!(loaded.workflow_id, state.workflow_id);
        assert_eq!(loaded.project_name, state.project_name);
    }

    #[test]
    fn test_workflow_events() {
        let persistence = InMemoryPersistence::new();
        let workflow_id = WorkflowId::generate();

        let event = WorkflowEvent::new(
            workflow_id.clone(),
            "phase_transition".to_string(),
            "system".to_string(),
        )
        .with_data("from_phase".to_string(), serde_json::json!("Request"))
        .with_data("to_phase".to_string(), serde_json::json!("Analysis"));

        persistence.save_event(&event).unwrap();
        let events = persistence.load_events(&workflow_id).unwrap();

        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event_type, "phase_transition");
    }

    #[test]
    fn test_workflow_snapshots() {
        let persistence = InMemoryPersistence::new();
        let workflow_id = WorkflowId::generate();
        let state = WorkflowState::new(
            workflow_id.clone(),
            "test-project".to_string(),
            "developer@example.com".to_string(),
        );

        let snapshot = WorkflowSnapshot::new(workflow_id.clone(), state)
            .with_description("After analysis phase".to_string());

        persistence.save_snapshot(&snapshot).unwrap();
        let loaded = persistence.load_snapshot(&snapshot.snapshot_id).unwrap();

        assert_eq!(loaded.snapshot_id, snapshot.snapshot_id);
        assert_eq!(loaded.description, Some("After analysis phase".to_string()));
    }
}

