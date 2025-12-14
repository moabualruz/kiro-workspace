#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::InMemoryPersistence;

    struct MockPhaseHandler {
        phase: WorkflowPhase,
    }

    impl PhaseHandler for MockPhaseHandler {
        fn phase(&self) -> WorkflowPhase {
            self.phase
        }

        fn execute(&mut self, _context: &PhaseContext) -> WorkflowResult<PhaseOutput> {
            Ok(PhaseOutput::new(self.phase))
        }
    }

    #[test]
    fn test_workflow_creation() {
        let persistence = Arc::new(InMemoryPersistence::new());
        let mut engine = WorkflowEngine::new(persistence);

        let workflow_id = engine
            .start_workflow(
                "test-project".to_string(),
                "Add User entity".to_string(),
                "developer@example.com".to_string(),
            )
            .unwrap();

        let state = engine.get_workflow_state(&workflow_id).unwrap();
        assert_eq!(state.project_name, "test-project");
        assert_eq!(state.current_phase, WorkflowPhase::Request);
    }

    #[test]
    fn test_workflow_pause_resume() {
        let persistence = Arc::new(InMemoryPersistence::new());
        let mut engine = WorkflowEngine::new(persistence);

        let workflow_id = engine
            .start_workflow(
                "test-project".to_string(),
                "Add User entity".to_string(),
                "developer@example.com".to_string(),
            )
            .unwrap();

        engine.pause_workflow(&workflow_id).unwrap();
        let state = engine.get_workflow_state(&workflow_id).unwrap();
        assert_eq!(state.status, WorkflowStatus::Paused);

        engine.resume_workflow(&workflow_id).unwrap();
        let state = engine.get_workflow_state(&workflow_id).unwrap();
        assert_eq!(state.status, WorkflowStatus::InProgress);
    }

    #[test]
    fn test_workflow_cancellation() {
        let persistence = Arc::new(InMemoryPersistence::new());
        let mut engine = WorkflowEngine::new(persistence);

        let workflow_id = engine
            .start_workflow(
                "test-project".to_string(),
                "Add User entity".to_string(),
                "developer@example.com".to_string(),
            )
            .unwrap();

        engine.cancel_workflow(&workflow_id).unwrap();
        let state = engine.get_workflow_state(&workflow_id).unwrap();
        assert_eq!(state.status, WorkflowStatus::Cancelled);
    }

    #[test]
    fn test_snapshot_creation_and_restore() {
        let persistence = Arc::new(InMemoryPersistence::new());
        let mut engine = WorkflowEngine::new(persistence);

        let workflow_id = engine
            .start_workflow(
                "test-project".to_string(),
                "Add User entity".to_string(),
                "developer@example.com".to_string(),
            )
            .unwrap();

        let snapshot_id = engine
            .create_snapshot(&workflow_id, Some("Initial state".to_string()))
            .unwrap();

        let restored_id = engine.restore_from_snapshot(&snapshot_id).unwrap();
        assert_eq!(restored_id, workflow_id);
    }
}

