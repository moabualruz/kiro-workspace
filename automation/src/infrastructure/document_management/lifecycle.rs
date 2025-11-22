//! Document Lifecycle Management

use crate::infrastructure::document_management::{
    AuditLogger, DocumentManagementService, DocumentMetadata, DocumentResult,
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

