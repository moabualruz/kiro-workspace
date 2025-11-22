#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_category_recovery_strategy() {
        let manager = ErrorRecoveryManager::new(PathBuf::from("/tmp"));

        assert_eq!(
            manager.determine_recovery_strategy(ErrorCategory::Transient),
            RecoveryStrategy::Retry
        );
        assert_eq!(
            manager.determine_recovery_strategy(ErrorCategory::Validation),
            RecoveryStrategy::Fallback
        );
        assert_eq!(
            manager.determine_recovery_strategy(ErrorCategory::Integrity),
            RecoveryStrategy::Rollback
        );
        assert_eq!(
            manager.determine_recovery_strategy(ErrorCategory::Permission),
            RecoveryStrategy::Manual
        );
    }

    #[test]
    fn test_snapshot_creation() {
        let files = HashMap::new();
        let metadata = serde_json::json!({});
        let configuration = serde_json::json!({});

        let snapshot = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            metadata,
            configuration,
        );

        assert_eq!(snapshot.project, "test-project");
        assert_eq!(snapshot.phase, WorkflowPhase::Generation);
        assert!(!snapshot.id.is_empty());
    }

    #[test]
    fn test_transaction_creation() {
        let files = HashMap::new();
        let metadata = serde_json::json!({});
        let configuration = serde_json::json!({});

        let state_before = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            metadata,
            configuration,
        );

        let transaction = Transaction::new(
            OperationType::Generation,
            "test-project".to_string(),
            "Generate CRUD endpoints".to_string(),
            state_before,
        );

        assert_eq!(transaction.operation_type, OperationType::Generation);
        assert_eq!(transaction.status, TransactionStatus::Pending);
        assert!(!transaction.rollback_available);
    }

    #[test]
    fn test_transaction_commit() {
        let files = HashMap::new();
        let metadata = serde_json::json!({});
        let configuration = serde_json::json!({});

        let state_before = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files.clone(),
            metadata.clone(),
            configuration.clone(),
        );

        let state_after = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Validation,
            files,
            metadata,
            configuration,
        );

        let mut transaction = Transaction::new(
            OperationType::Generation,
            "test-project".to_string(),
            "Generate CRUD endpoints".to_string(),
            state_before,
        );

        transaction.commit(state_after);

        assert_eq!(transaction.status, TransactionStatus::Committed);
        assert!(transaction.rollback_available);
        assert!(transaction.state_after.is_some());
    }

    #[test]
    #[ignore]
    fn test_integrity_check() {
        let mut check = IntegrityCheck::new();
        assert!(check.overall_valid);

        check.add_issue("Test issue".to_string());
        assert!(!check.overall_valid);
        assert_eq!(check.issues.len(), 1);
    }

    #[test]
    fn test_error_recovery_manager() {
        let mut manager = ErrorRecoveryManager::new(PathBuf::from("/tmp"));

        let files = HashMap::new();
        let metadata = serde_json::json!({});
        let configuration = serde_json::json!({});

        let snapshot_id = manager.create_snapshot(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            metadata,
            configuration,
        );

        assert_eq!(manager.get_snapshot_count(), 1);

        let snapshot = manager.get_snapshot(&snapshot_id).unwrap();
        assert_eq!(snapshot.project, "test-project");
    }
}

