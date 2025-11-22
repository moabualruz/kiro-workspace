#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manual_rollback_request() {
        let request = ManualRollbackRequest::new(
            RollbackScope::Project,
            "snapshot-123".to_string(),
            "Fix generation error".to_string(),
            "developer@example.com".to_string(),
        );

        assert_eq!(request.scope, RollbackScope::Project);
        assert_eq!(request.snapshot_id, "snapshot-123");
        assert!(!request.id.is_empty());
    }

    #[test]
    fn test_manual_rollback_request_with_project() {
        let request = ManualRollbackRequest::new(
            RollbackScope::Project,
            "snapshot-123".to_string(),
            "Fix generation error".to_string(),
            "developer@example.com".to_string(),
        )
        .with_project("my-project".to_string());

        assert_eq!(request.project, Some("my-project".to_string()));
    }

    #[test]
    fn test_manual_rollback_executor() {
        let executor = ManualRollbackExecutor::new();
        assert_eq!(executor.get_rollback_count(), 0);
        assert_eq!(executor.get_pending_request_count(), 0);
    }

    #[test]
    fn test_manual_rollback_statistics() {
        let stats = ManualRollbackStatistics::new();
        assert_eq!(stats.total_rollbacks, 0);
        assert_eq!(stats.get_success_rate(), 0.0);
    }

    #[test]
    fn test_rollback_preview() {
        let mut current_files = HashMap::new();
        current_files.insert("file1.txt".to_string(), "hash1".to_string());

        let mut previous_files = HashMap::new();
        previous_files.insert("file1.txt".to_string(), "hash2".to_string());

        let current_snapshot = Snapshot::new(
            "test-project".to_string(),
            crate::workflow::WorkflowPhase::Generation,
            current_files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let previous_snapshot = Snapshot::new(
            "test-project".to_string(),
            crate::workflow::WorkflowPhase::Validation,
            previous_files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let request = ManualRollbackRequest::new(
            RollbackScope::Project,
            "snapshot-123".to_string(),
            "Fix generation error".to_string(),
            "developer@example.com".to_string(),
        );

        let executor = ManualRollbackExecutor::new();
        let preview = executor
            .create_preview(&request, &current_snapshot, &previous_snapshot)
            .unwrap();

        assert_eq!(preview.files_to_restore.len(), 1);
    }
}

