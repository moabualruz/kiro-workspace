#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_metadata() -> VersionedMetadata {
        let mut content = HashMap::new();
        content.insert("name".to_string(), serde_json::json!("test-project"));
        content.insert("version".to_string(), serde_json::json!("1.0.0"));
        VersionedMetadata::new(content)
    }

    #[test]
    fn test_submit_update() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata, "Add entity")
            .unwrap();

        assert!(!op_id.is_empty());
        assert_eq!(handler.list_pending_operations("project1").len(), 1);
    }

    #[test]
    fn test_operation_status() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata, "Add entity")
            .unwrap();

        let status = handler.get_operation_status(&op_id).unwrap();
        assert_eq!(status, UpdateOperationStatus::Pending);
    }

    #[test]
    fn test_get_operation() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata.clone(), "Add entity")
            .unwrap();

        let operation = handler.get_operation(&op_id).unwrap();
        assert_eq!(operation.project_id, "project1");
        assert_eq!(operation.developer, "dev1");
        assert_eq!(operation.reason, "Add entity");
    }

    #[test]
    fn test_commit_operation() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata.clone(), "Add entity")
            .unwrap();

        let committed = handler.commit_operation(&op_id).unwrap();
        assert_eq!(
            committed.content.get("name"),
            Some(&serde_json::json!("test-project"))
        );

        let status = handler.get_operation_status(&op_id).unwrap();
        assert_eq!(status, UpdateOperationStatus::Committed);
    }

    #[test]
    fn test_rollback_operation() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata, "Add entity")
            .unwrap();

        handler.rollback_operation(&op_id).unwrap();

        let status = handler.get_operation_status(&op_id).unwrap();
        assert_eq!(status, UpdateOperationStatus::RolledBack);
    }

    #[test]
    #[ignore]
    fn test_list_operations() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();

        handler
            .submit_update("project1", "dev1", 1, metadata.clone(), "Add entity")
            .unwrap();
        handler
            .submit_update("project1", "dev2", 1, metadata.clone(), "Add field")
            .unwrap();
        handler
            .submit_update("project2", "dev1", 1, metadata, "Add entity")
            .unwrap();

        let project1_ops = handler.list_pending_operations("project1");
        assert_eq!(project1_ops.len(), 2);

        let project2_ops = handler.list_pending_operations("project2");
        assert_eq!(project2_ops.len(), 1);
    }

    #[test]
    fn test_cleanup_completed_operations() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata, "Add entity")
            .unwrap();

        handler.commit_operation(&op_id).unwrap();

        // Cleanup with 0 second max age should remove completed operations
        handler.cleanup_completed_operations(0);

        let all_ops = handler.get_project_operations("project1");
        assert_eq!(all_ops.len(), 0);
    }
}

