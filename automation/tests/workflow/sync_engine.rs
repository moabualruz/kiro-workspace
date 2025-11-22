#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::operation_queue::OperationType;

    #[test]
    fn test_sync_engine_creation() {
        let engine = SynchronizationEngine::new();
        assert_eq!(engine.get_conflicts().len(), 0);
        assert!(engine.is_sync_complete());
    }

    #[test]
    fn test_sync_operation_no_conflicts() {
        let mut engine = SynchronizationEngine::new();
        let operation = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        let result = engine.sync_operation(&operation);
        assert!(result.success);
        assert_eq!(result.conflicts.len(), 0);
    }

    #[test]
    #[ignore]
    fn test_sync_statistics() {
        let mut engine = SynchronizationEngine::new();
        let operation = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        engine.sync_operation(&operation);
        let stats = engine.get_statistics();
        assert_eq!(stats.total_operations, 1);
        assert_eq!(stats.successful_syncs, 1);
    }

    #[test]
    fn test_conflict_type_display() {
        assert_eq!(
            ConflictType::VersionMismatch.to_string(),
            "Version Mismatch"
        );
        assert_eq!(
            ConflictType::MetadataModified.to_string(),
            "Metadata Modified"
        );
        assert_eq!(ConflictType::FileModified.to_string(), "File Modified");
        assert_eq!(
            ConflictType::AlreadyCompleted.to_string(),
            "Already Completed"
        );
    }

    #[test]
    fn test_resolution_strategy_display() {
        assert_eq!(ResolutionStrategy::LocalFirst.to_string(), "Local First");
        assert_eq!(ResolutionStrategy::RemoteFirst.to_string(), "Remote First");
        assert_eq!(ResolutionStrategy::Merge.to_string(), "Merge");
        assert_eq!(ResolutionStrategy::Manual.to_string(), "Manual");
    }

    #[test]
    fn test_process_multiple_operations() {
        let mut engine = SynchronizationEngine::new();
        let mut operations = Vec::new();

        for i in 0..3 {
            operations.push(QueuedOperation::new(
                format!("op{}", i),
                OperationType::Generate,
                "project1".to_string(),
                "{}".to_string(),
            ));
        }

        let results = engine.process_queued_operations(operations);
        assert_eq!(results.len(), 3);
        assert_eq!(engine.get_statistics().total_operations, 3);
    }

    #[test]
    fn test_validate_local_changes() {
        let engine = SynchronizationEngine::new();
        let operation = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        assert!(engine.validate_local_changes(&operation));
    }

    #[test]
    fn test_merge_metadata() {
        let engine = SynchronizationEngine::new();
        let local = r#"{"version": "1.0"}"#;
        let remote = r#"{"version": "1.1"}"#;

        let result = engine.merge_metadata(local, remote);
        assert!(result.is_ok());
    }

    #[test]
    fn test_sync_complete() {
        let engine = SynchronizationEngine::new();
        assert!(engine.is_sync_complete());
    }
}

