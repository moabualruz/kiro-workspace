//! Document Management Service

use crate::document_management::{
    AuditLogger, DocumentContent, DocumentError, DocumentMetadata, DocumentResult, DocumentStorage,
    DocumentValidator,
};
use async_trait::async_trait;
use sha2::{Digest, Sha256};

/// Document management service trait
#[async_trait]
pub trait DocumentManagementService: Send + Sync {
    /// Upload a document
    async fn upload_document(
        &self,
        project_id: &str,
        name: &str,
        document_type: &str,
        mime_type: &str,
        content: &[u8],
        uploaded_by: &str,
    ) -> DocumentResult<DocumentMetadata>;

    /// Get document
    async fn get_document(&self, document_id: &str) -> DocumentResult<DocumentContent>;

    /// Get document metadata
    async fn get_document_metadata(&self, document_id: &str) -> DocumentResult<DocumentMetadata>;

    /// List documents for project
    async fn list_documents(&self, project_id: &str) -> DocumentResult<Vec<DocumentMetadata>>;

    /// Delete document
    async fn delete_document(&self, document_id: &str, deleted_by: &str) -> DocumentResult<()>;

    /// Update document
    async fn update_document(
        &self,
        document_id: &str,
        content: &[u8],
        updated_by: &str,
    ) -> DocumentResult<DocumentMetadata>;
}

/// Default document management service implementation
pub struct DefaultDocumentManagementService {
    storage: std::sync::Arc<dyn DocumentStorage>,
    validator: DocumentValidator,
    audit_logger: std::sync::Arc<dyn AuditLogger>,
    metadata_store: std::sync::Arc<tokio::sync::Mutex<std::collections::HashMap<String, DocumentMetadata>>>,
}

impl DefaultDocumentManagementService {
    /// Create new document management service
    pub fn new(
        storage: std::sync::Arc<dyn DocumentStorage>,
        audit_logger: std::sync::Arc<dyn AuditLogger>,
    ) -> Self {
        DefaultDocumentManagementService {
            storage,
            validator: DocumentValidator::new(),
            audit_logger,
            metadata_store: std::sync::Arc::new(tokio::sync::Mutex::new(
                std::collections::HashMap::new(),
            )),
        }
    }

    /// Create with custom validator
    pub fn with_validator(mut self, validator: DocumentValidator) -> Self {
        self.validator = validator;
        self
    }

    /// Calculate SHA-256 checksum
    fn calculate_checksum(content: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(content);
        format!("{:x}", hasher.finalize())
    }
}

#[async_trait]
impl DocumentManagementService for DefaultDocumentManagementService {
    async fn upload_document(
        &self,
        project_id: &str,
        name: &str,
        document_type: &str,
        mime_type: &str,
        content: &[u8],
        uploaded_by: &str,
    ) -> DocumentResult<DocumentMetadata> {
        // Validate inputs
        self.validator.validate_name(name)?;
        self.validator.validate_format(mime_type)?;
        self.validator.validate_size(content.len() as u64)?;
        self.validator.validate_content(content)?;

        // Create metadata
        let checksum = Self::calculate_checksum(content);
        let metadata = DocumentMetadata::new(
            project_id,
            name,
            document_type,
            mime_type,
            content.len() as u64,
            uploaded_by,
            format!("doc-{}", uuid::Uuid::new_v4()),
            checksum,
        );

        // Store document
        self.storage
            .store(&metadata.id, content)
            .await?;

        // Store metadata
        self.metadata_store
            .lock()
            .await
            .insert(metadata.id.clone(), metadata.clone());

        // Log audit event
        self.audit_logger
            .log_upload(&metadata.id, project_id, uploaded_by)
            .await?;

        Ok(metadata)
    }

    async fn get_document(&self, document_id: &str) -> DocumentResult<DocumentContent> {
        // Get metadata
        let metadata = self.get_document_metadata(document_id).await?;

        // Retrieve content
        let content = self.storage.retrieve(document_id).await?;

        // Create document content
        let doc_content = DocumentContent::new(metadata, content);

        // Validate checksum
        doc_content.validate_checksum()?;

        Ok(doc_content)
    }

    async fn get_document_metadata(&self, document_id: &str) -> DocumentResult<DocumentMetadata> {
        self.metadata_store
            .lock()
            .await
            .get(document_id)
            .cloned()
            .ok_or_else(|| DocumentError::not_found(document_id))
    }

    async fn list_documents(&self, project_id: &str) -> DocumentResult<Vec<DocumentMetadata>> {
        let store = self.metadata_store.lock().await;
        let documents: Vec<DocumentMetadata> = store
            .values()
            .filter(|d| d.project_id == project_id)
            .cloned()
            .collect();
        Ok(documents)
    }

    async fn delete_document(&self, document_id: &str, deleted_by: &str) -> DocumentResult<()> {
        // Get metadata to find project_id
        let metadata = self.get_document_metadata(document_id).await?;

        // Delete from storage
        self.storage.delete(document_id).await?;

        // Remove metadata
        self.metadata_store.lock().await.remove(document_id);

        // Log audit event
        self.audit_logger
            .log_deletion(document_id, &metadata.project_id, deleted_by)
            .await?;

        Ok(())
    }

    async fn update_document(
        &self,
        document_id: &str,
        content: &[u8],
        updated_by: &str,
    ) -> DocumentResult<DocumentMetadata> {
        // Get existing metadata
        let mut metadata = self.get_document_metadata(document_id).await?;

        // Validate new content
        self.validator.validate_size(content.len() as u64)?;
        self.validator.validate_content(content)?;

        // Update storage
        self.storage.delete(document_id).await?;
        self.storage.store(document_id, content).await?;

        // Update metadata
        metadata.size = content.len() as u64;
        metadata.checksum = Self::calculate_checksum(content);
        metadata.updated_at = chrono::Utc::now().to_rfc3339();

        // Store updated metadata
        self.metadata_store
            .lock()
            .await
            .insert(document_id.to_string(), metadata.clone());

        // Log audit event
        self.audit_logger
            .log_access(document_id, &metadata.project_id, updated_by)
            .await?;

        Ok(metadata)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_management::storage::MemoryStorage;
    use crate::document_management::audit::InMemoryAuditLogger;

    #[tokio::test]
    async fn test_upload_document() {
        let storage = std::sync::Arc::new(MemoryStorage::new());
        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let service = DefaultDocumentManagementService::new(storage, audit_logger);

        let content = b"test content";
        let metadata = service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                content,
                "user-1",
            )
            .await
            .unwrap();

        assert_eq!(metadata.project_id, "proj-1");
        assert_eq!(metadata.name, "requirements.md");
        assert_eq!(metadata.size, content.len() as u64);
    }

    #[tokio::test]
    async fn test_get_document() {
        let storage = std::sync::Arc::new(MemoryStorage::new());
        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let service = DefaultDocumentManagementService::new(storage, audit_logger);

        let content = b"test content";
        let metadata = service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                content,
                "user-1",
            )
            .await
            .unwrap();

        let doc = service.get_document(&metadata.id).await.unwrap();
        assert_eq!(doc.content, content);
    }

    #[tokio::test]
    async fn test_list_documents() {
        let storage = std::sync::Arc::new(MemoryStorage::new());
        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let service = DefaultDocumentManagementService::new(storage, audit_logger);

        service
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

        service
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

        let docs = service.list_documents("proj-1").await.unwrap();
        assert_eq!(docs.len(), 2);
    }

    #[tokio::test]
    async fn test_delete_document() {
        let storage = std::sync::Arc::new(MemoryStorage::new());
        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let service = DefaultDocumentManagementService::new(storage, audit_logger);

        let metadata = service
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

        service
            .delete_document(&metadata.id, "user-1")
            .await
            .unwrap();

        let result = service.get_document_metadata(&metadata.id).await;
        assert!(result.is_err());
    }
}
