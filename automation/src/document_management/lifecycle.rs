//! Document Lifecycle Management

use crate::document_management::{
    AuditLogger, DocumentError, DocumentManagementService, DocumentMetadata, DocumentResult,
    ProjectMetadataManager,
};
use async_trait::async_trait;

/// Document lifecycle manager trait
#[async_trait]
pub trait DocumentLifecycleManager: Send + Sync {
    /// List documents for a project with metadata
    async fn list_documents(&self, project_id: &str) -> DocumentResult<Vec<DocumentMetadata>>;

    /// Update document (replace with new version)
    async fn update_document(
        &self,
        document_id: &str,
        content: &[u8],
        updated_by: &str,
    ) -> DocumentResult<DocumentMetadata>;

    /// Delete document from metadata
    async fn delete_document(&self, document_id: &str, deleted_by: &str) -> DocumentResult<()>;

    /// Check metadata consistency for a project
    async fn check_metadata_consistency(&self, project_id: &str) -> DocumentResult<bool>;

    /// Get document by ID with full metadata
    async fn get_document_with_metadata(
        &self,
        document_id: &str,
    ) -> DocumentResult<DocumentMetadata>;
}

/// Default document lifecycle manager implementation
pub struct DefaultDocumentLifecycleManager {
    document_service: std::sync::Arc<dyn DocumentManagementService>,
    metadata_manager: std::sync::Arc<dyn ProjectMetadataManager>,
    audit_logger: std::sync::Arc<dyn AuditLogger>,
}

impl DefaultDocumentLifecycleManager {
    /// Create new document lifecycle manager
    pub fn new(
        document_service: std::sync::Arc<dyn DocumentManagementService>,
        metadata_manager: std::sync::Arc<dyn ProjectMetadataManager>,
        audit_logger: std::sync::Arc<dyn AuditLogger>,
    ) -> Self {
        DefaultDocumentLifecycleManager {
            document_service,
            metadata_manager,
            audit_logger,
        }
    }
}

#[async_trait]
impl DocumentLifecycleManager for DefaultDocumentLifecycleManager {
    async fn list_documents(&self, project_id: &str) -> DocumentResult<Vec<DocumentMetadata>> {
        self.metadata_manager
            .get_document_references(project_id)
            .await
    }

    async fn update_document(
        &self,
        document_id: &str,
        content: &[u8],
        updated_by: &str,
    ) -> DocumentResult<DocumentMetadata> {
        // Get existing metadata to find project_id
        let old_metadata = self
            .document_service
            .get_document_metadata(document_id)
            .await?;

        // Update document in service
        let new_metadata = self
            .document_service
            .update_document(document_id, content, updated_by)
            .await?;

        // Update metadata in manager
        self.metadata_manager
            .update_document_reference(&old_metadata.project_id, new_metadata.clone())
            .await?;

        // Log update event
        self.audit_logger
            .log_access(document_id, &old_metadata.project_id, updated_by)
            .await?;

        Ok(new_metadata)
    }

    async fn delete_document(&self, document_id: &str, deleted_by: &str) -> DocumentResult<()> {
        // Get metadata to find project_id
        let metadata = self
            .document_service
            .get_document_metadata(document_id)
            .await?;

        // Remove from metadata manager
        self.metadata_manager
            .remove_document_reference(&metadata.project_id, document_id)
            .await?;

        // Delete from service
        self.document_service
            .delete_document(document_id, deleted_by)
            .await?;

        // Log deletion event
        self.audit_logger
            .log_deletion(document_id, &metadata.project_id, deleted_by)
            .await?;

        Ok(())
    }

    async fn check_metadata_consistency(&self, project_id: &str) -> DocumentResult<bool> {
        let project_metadata = self
            .metadata_manager
            .get_project_metadata(project_id)
            .await?;

        // Validate the metadata structure
        match project_metadata.validate() {
            Ok(()) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    async fn get_document_with_metadata(
        &self,
        document_id: &str,
    ) -> DocumentResult<DocumentMetadata> {
        self.document_service
            .get_document_metadata(document_id)
            .await
    }
}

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
