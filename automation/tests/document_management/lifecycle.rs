#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_management::{
        audit::InMemoryAuditLogger, storage::MemoryStorage, DefaultDocumentManagementService,
        InMemoryProjectMetadataManager,
    };
    use std::sync::Arc;

    #[tokio::test]
    async fn test_list_documents() {
        let storage = Arc::new(MemoryStorage::new());
        let audit_logger = Arc::new(InMemoryAuditLogger::new());
        let metadata_manager = Arc::new(InMemoryProjectMetadataManager::new());
        let document_service = Arc::new(DefaultDocumentManagementService::new(
            storage,
            audit_logger.clone(),
        ));

        let lifecycle_manager = DefaultDocumentLifecycleManager::new(
            document_service.clone(),
            metadata_manager.clone(),
            audit_logger,
        );

        // Upload documents
        let metadata1 = document_service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                b"content1",
                "user-1",
            )
            .await
            .unwrap();

        let metadata2 = document_service
            .upload_document(
                "proj-1",
                "design.md",
                "specification",
                "text/markdown",
                b"content2",
                "user-1",
            )
            .await
            .unwrap();

        // Add to metadata manager
        metadata_manager
            .add_document_reference("proj-1", metadata1)
            .await
            .unwrap();
        metadata_manager
            .add_document_reference("proj-1", metadata2)
            .await
            .unwrap();

        // List documents
        let docs = lifecycle_manager.list_documents("proj-1").await.unwrap();
        assert_eq!(docs.len(), 2);
    }

    #[tokio::test]
    async fn test_update_document() {
        let storage = Arc::new(MemoryStorage::new());
        let audit_logger = Arc::new(InMemoryAuditLogger::new());
        let metadata_manager = Arc::new(InMemoryProjectMetadataManager::new());
        let document_service = Arc::new(DefaultDocumentManagementService::new(
            storage,
            audit_logger.clone(),
        ));

        let lifecycle_manager = DefaultDocumentLifecycleManager::new(
            document_service.clone(),
            metadata_manager.clone(),
            audit_logger,
        );

        // Upload document
        let metadata = document_service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                b"original content",
                "user-1",
            )
            .await
            .unwrap();

        // Add to metadata manager
        metadata_manager
            .add_document_reference("proj-1", metadata.clone())
            .await
            .unwrap();

        // Update document
        let updated = lifecycle_manager
            .update_document(&metadata.id, b"updated content", "user-1")
            .await
            .unwrap();

        assert_eq!(updated.size, 15); // "updated content" is 15 bytes
    }

    #[tokio::test]
    async fn test_delete_document() {
        let storage = Arc::new(MemoryStorage::new());
        let audit_logger = Arc::new(InMemoryAuditLogger::new());
        let metadata_manager = Arc::new(InMemoryProjectMetadataManager::new());
        let document_service = Arc::new(DefaultDocumentManagementService::new(
            storage,
            audit_logger.clone(),
        ));

        let lifecycle_manager = DefaultDocumentLifecycleManager::new(
            document_service.clone(),
            metadata_manager.clone(),
            audit_logger,
        );

        // Upload document
        let metadata = document_service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                b"content",
                "user-1",
            )
            .await
            .unwrap();

        // Add to metadata manager
        metadata_manager
            .add_document_reference("proj-1", metadata.clone())
            .await
            .unwrap();

        // Delete document
        let result = lifecycle_manager
            .delete_document(&metadata.id, "user-1")
            .await;
        assert!(result.is_ok());

        // Verify it's gone from metadata
        let docs = lifecycle_manager.list_documents("proj-1").await.unwrap();
        assert_eq!(docs.len(), 0);
    }

    #[tokio::test]
    async fn test_check_metadata_consistency() {
        let storage = Arc::new(MemoryStorage::new());
        let audit_logger = Arc::new(InMemoryAuditLogger::new());
        let metadata_manager = Arc::new(InMemoryProjectMetadataManager::new());
        let document_service = Arc::new(DefaultDocumentManagementService::new(
            storage,
            audit_logger.clone(),
        ));

        let lifecycle_manager = DefaultDocumentLifecycleManager::new(
            document_service.clone(),
            metadata_manager.clone(),
            audit_logger,
        );

        // Upload document
        let metadata = document_service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                b"content",
                "user-1",
            )
            .await
            .unwrap();

        // Add to metadata manager
        metadata_manager
            .add_document_reference("proj-1", metadata)
            .await
            .unwrap();

        // Check consistency
        let is_consistent = lifecycle_manager
            .check_metadata_consistency("proj-1")
            .await
            .unwrap();
        assert!(is_consistent);
    }

    #[tokio::test]
    async fn test_get_document_with_metadata() {
        let storage = Arc::new(MemoryStorage::new());
        let audit_logger = Arc::new(InMemoryAuditLogger::new());
        let metadata_manager = Arc::new(InMemoryProjectMetadataManager::new());
        let document_service = Arc::new(DefaultDocumentManagementService::new(
            storage,
            audit_logger.clone(),
        ));

        let lifecycle_manager = DefaultDocumentLifecycleManager::new(
            document_service.clone(),
            metadata_manager.clone(),
            audit_logger,
        );

        // Upload document
        let metadata = document_service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                b"content",
                "user-1",
            )
            .await
            .unwrap();

        // Get document with metadata
        let retrieved = lifecycle_manager
            .get_document_with_metadata(&metadata.id)
            .await
            .unwrap();

        assert_eq!(retrieved.id, metadata.id);
        assert_eq!(retrieved.name, "requirements.md");
    }
}

