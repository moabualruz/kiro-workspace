#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_state_creation() {
        let state = WorkflowState::new(
            WorkflowId::generate(),
            "test-project".to_string(),
            "developer@example.com".to_string(),
        );

        assert_eq!(state.current_phase, WorkflowPhase::Request);
        assert_eq!(state.status, WorkflowStatus::InProgress);
        assert_eq!(state.phase_history.len(), 0);
        assert!(state.is_active());
    }

    #[test]
    fn test_phase_transition() {
        let mut state = WorkflowState::new(
            WorkflowId::generate(),
            "test-project".to_string(),
            "developer@example.com".to_string(),
        );

        state.transition_to(WorkflowPhase::Analysis, "Starting analysis".to_string());

        assert_eq!(state.current_phase, WorkflowPhase::Analysis);
        assert_eq!(state.phase_history.len(), 1);
        assert_eq!(state.completed_phases(), 1);
    }

    #[test]
    fn test_workflow_completion() {
        let mut state = WorkflowState::new(
            WorkflowId::generate(),
            "test-project".to_string(),
            "developer@example.com".to_string(),
        );

        state.mark_completed();

        assert_eq!(state.status, WorkflowStatus::Completed);
        assert!(state.completed_at.is_some());
        assert!(!state.is_active());
    }

    #[test]
    fn test_workflow_failure() {
        let mut state = WorkflowState::new(
            WorkflowId::generate(),
            "test-project".to_string(),
            "developer@example.com".to_string(),
        );

        state.mark_failed("Generation failed".to_string());

        assert_eq!(state.status, WorkflowStatus::Failed);
        assert_eq!(state.failure_reason, Some("Generation failed".to_string()));
        assert!(!state.is_active());
    }

    #[test]
    fn test_workflow_pause_resume() {
        let mut state = WorkflowState::new(
            WorkflowId::generate(),
            "test-project".to_string(),
            "developer@example.com".to_string(),
        );

        state.mark_paused();
        assert_eq!(state.status, WorkflowStatus::Paused);
        assert!(!state.is_active());

        state.resume();
        assert_eq!(state.status, WorkflowStatus::InProgress);
        assert!(state.is_active());
    }
}

