#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deleted_document_soft_delete() {
        let metadata = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        let deleted = DeletedDocument::new(metadata, DeletionType::Soft, "user-1");

        assert_eq!(deleted.deletion_type, "soft");
        assert!(deleted.is_recoverable);
        assert!(deleted.retention_days.is_some());
        assert!(deleted.expires_at.is_some());
        assert!(!deleted.is_expired());
    }

    #[test]
    fn test_deleted_document_hard_delete() {
        let metadata = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        let deleted = DeletedDocument::new(metadata, DeletionType::Hard, "user-1");

        assert_eq!(deleted.deletion_type, "hard");
        assert!(!deleted.is_recoverable);
        assert!(deleted.retention_days.is_none());
        assert!(deleted.expires_at.is_none());
    }

    #[test]
    fn test_deletion_policy_creation() {
        let policy = DeletionPolicy::new("proj-1", DeletionType::Soft);

        assert_eq!(policy.soft_delete_retention_days, 30);
        assert!(policy.require_deletion_reason);
        assert!(policy.create_backup);
        assert!(policy.is_active);
    }

    #[tokio::test]
    async fn test_deletion_manager() {
        use crate::document_management::audit::InMemoryAuditLogger;

        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let manager = DefaultDocumentDeletionManager::new(audit_logger);

        let deleted = manager
            .delete_document("doc-1", DeletionType::Soft, "user-1", Some("Inactive"))
            .await
            .unwrap();

        assert!(deleted.is_recoverable);

        let retrieved = manager
            .get_deletion_record(&deleted.deletion_id)
            .await
            .unwrap();

        assert_eq!(retrieved.deletion_id, deleted.deletion_id);
    }

    #[tokio::test]
    async fn test_deletion_policy_management() {
        use crate::document_management::audit::InMemoryAuditLogger;

        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let manager = DefaultDocumentDeletionManager::new(audit_logger);

        let policy = DeletionPolicy::new("proj-1", DeletionType::Soft);
        manager.create_deletion_policy(policy).await.unwrap();

        let retrieved = manager.get_deletion_policy("proj-1").await.unwrap();
        assert_eq!(retrieved.soft_delete_retention_days, 30);
    }
}

