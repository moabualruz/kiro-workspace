//! Project Metadata Manager for document references

use crate::document_management::{DocumentError, DocumentMetadata, DocumentResult, ProjectDocumentMetadata};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Project metadata manager trait
#[async_trait]
pub trait ProjectMetadataManager: Send + Sync {
    /// Add document reference to project metadata
    async fn add_document_reference(
        &self,
        project_id: &str,
        metadata: DocumentMetadata,
    ) -> DocumentResult<()>;

    /// Remove document reference from project metadata
    async fn remove_document_reference(
        &self,
        project_id: &str,
        document_id: &str,
    ) -> DocumentResult<()>;

    /// Get all document references for a project
    async fn get_document_references(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>>;

    /// Update document reference in project metadata
    async fn update_document_reference(
        &self,
        project_id: &str,
        metadata: DocumentMetadata,
    ) -> DocumentResult<()>;

    /// Get project document metadata
    async fn get_project_metadata(
        &self,
        project_id: &str,
    ) -> DocumentResult<ProjectDocumentMetadata>;

    /// Check if document exists in project
    async fn document_exists(
        &self,
        project_id: &str,
        document_id: &str,
    ) -> DocumentResult<bool>;

    /// Get document count for project
    async fn get_document_count(&self, project_id: &str) -> DocumentResult<usize>;

    /// Get total size of all documents in project
    async fn get_total_size(&self, project_id: &str) -> DocumentResult<u64>;
}

/// In-memory implementation of ProjectMetadataManager
pub struct InMemoryProjectMetadataManager {
    /// Project metadata storage: project_id -> ProjectDocumentMetadata
    metadata: Arc<RwLock<HashMap<String, ProjectDocumentMetadata>>>,
}

impl InMemoryProjectMetadataManager {
    /// Create new in-memory project metadata manager
    pub fn new() -> Self {
        InMemoryProjectMetadataManager {
            metadata: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Get or create project metadata
    async fn get_or_create_project_metadata(
        &self,
        project_id: &str,
    ) -> ProjectDocumentMetadata {
        let mut metadata = self.metadata.write().await;
        metadata
            .entry(project_id.to_string())
            .or_insert_with(ProjectDocumentMetadata::new)
            .clone()
    }
}

impl Default for InMemoryProjectMetadataManager {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ProjectMetadataManager for InMemoryProjectMetadataManager {
    async fn add_document_reference(
        &self,
        project_id: &str,
        metadata: DocumentMetadata,
    ) -> DocumentResult<()> {
        // Validate metadata
        metadata.validate()?;

        // Validate project_id matches
        if metadata.project_id != project_id {
            return Err(DocumentError::validation_error(
                "Document project_id does not match provided project_id",
            ));
        }

        let mut metadata_store = self.metadata.write().await;
        let project_metadata = metadata_store
            .entry(project_id.to_string())
            .or_insert_with(ProjectDocumentMetadata::new);

        // Check for duplicate
        if project_metadata.get_reference(&metadata.id).is_some() {
            return Err(DocumentError::validation_error(
                "Document already exists in project metadata",
            ));
        }

        project_metadata.add_reference(metadata);
        Ok(())
    }

    async fn remove_document_reference(
        &self,
        project_id: &str,
        document_id: &str,
    ) -> DocumentResult<()> {
        let mut metadata_store = self.metadata.write().await;

        if let Some(project_metadata) = metadata_store.get_mut(project_id) {
            if project_metadata.remove_reference(document_id).is_some() {
                return Ok(());
            }
        }

        Err(DocumentError::not_found(format!(
            "Document {} not found in project {}",
            document_id, project_id
        )))
    }

    async fn get_document_references(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>> {
        let metadata_store = self.metadata.read().await;

        if let Some(project_metadata) = metadata_store.get(project_id) {
            Ok(project_metadata.references.clone())
        } else {
            Ok(Vec::new())
        }
    }

    async fn update_document_reference(
        &self,
        project_id: &str,
        metadata: DocumentMetadata,
    ) -> DocumentResult<()> {
        // Validate metadata
        metadata.validate()?;

        // Validate project_id matches
        if metadata.project_id != project_id {
            return Err(DocumentError::validation_error(
                "Document project_id does not match provided project_id",
            ));
        }

        let mut metadata_store = self.metadata.write().await;

        if let Some(project_metadata) = metadata_store.get_mut(project_id) {
            // Find and update the reference
            if let Some(pos) = project_metadata
                .references
                .iter()
                .position(|d| d.id == metadata.id)
            {
                let old_size = project_metadata.references[pos].size;
                project_metadata.total_size = project_metadata.total_size.saturating_sub(old_size);
                project_metadata.total_size += metadata.size;
                project_metadata.references[pos] = metadata;
                project_metadata.last_updated = chrono::Utc::now().to_rfc3339();
                return Ok(());
            }
        }

        Err(DocumentError::not_found(format!(
            "Document {} not found in project {}",
            metadata.id, project_id
        )))
    }

    async fn get_project_metadata(
        &self,
        project_id: &str,
    ) -> DocumentResult<ProjectDocumentMetadata> {
        let metadata_store = self.metadata.read().await;

        Ok(metadata_store
            .get(project_id)
            .cloned()
            .unwrap_or_else(ProjectDocumentMetadata::new))
    }

    async fn document_exists(
        &self,
        project_id: &str,
        document_id: &str,
    ) -> DocumentResult<bool> {
        let metadata_store = self.metadata.read().await;

        if let Some(project_metadata) = metadata_store.get(project_id) {
            Ok(project_metadata.get_reference(document_id).is_some())
        } else {
            Ok(false)
        }
    }

    async fn get_document_count(&self, project_id: &str) -> DocumentResult<usize> {
        let metadata_store = self.metadata.read().await;

        Ok(metadata_store
            .get(project_id)
            .map(|p| p.document_count)
            .unwrap_or(0))
    }

    async fn get_total_size(&self, project_id: &str) -> DocumentResult<u64> {
        let metadata_store = self.metadata.read().await;

        Ok(metadata_store
            .get(project_id)
            .map(|p| p.total_size)
            .unwrap_or(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_add_document_reference() {
        let manager = InMemoryProjectMetadataManager::new();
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

        let result = manager
            .add_document_reference("proj-1", metadata.clone())
            .await;
        assert!(result.is_ok());

        let refs = manager.get_document_references("proj-1").await.unwrap();
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].id, metadata.id);
    }

    #[tokio::test]
    async fn test_remove_document_reference() {
        let manager = InMemoryProjectMetadataManager::new();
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

        manager
            .add_document_reference("proj-1", metadata.clone())
            .await
            .unwrap();

        let result = manager
            .remove_document_reference("proj-1", &metadata.id)
            .await;
        assert!(result.is_ok());

        let refs = manager.get_document_references("proj-1").await.unwrap();
        assert_eq!(refs.len(), 0);
    }

    #[tokio::test]
    async fn test_update_document_reference() {
        let manager = InMemoryProjectMetadataManager::new();
        let mut metadata = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        manager
            .add_document_reference("proj-1", metadata.clone())
            .await
            .unwrap();

        // Update the document
        metadata.size = 2048;
        metadata.checksum = "def456".to_string();

        let result = manager
            .update_document_reference("proj-1", metadata.clone())
            .await;
        assert!(result.is_ok());

        let refs = manager.get_document_references("proj-1").await.unwrap();
        assert_eq!(refs[0].size, 2048);
        assert_eq!(refs[0].checksum, "def456");
    }

    #[tokio::test]
    async fn test_document_exists() {
        let manager = InMemoryProjectMetadataManager::new();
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

        manager
            .add_document_reference("proj-1", metadata.clone())
            .await
            .unwrap();

        let exists = manager
            .document_exists("proj-1", &metadata.id)
            .await
            .unwrap();
        assert!(exists);

        let not_exists = manager
            .document_exists("proj-1", "nonexistent")
            .await
            .unwrap();
        assert!(!not_exists);
    }

    #[tokio::test]
    async fn test_get_document_count() {
        let manager = InMemoryProjectMetadataManager::new();

        let metadata1 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        let metadata2 = DocumentMetadata::new(
            "proj-1",
            "design.md",
            "specification",
            "text/markdown",
            2048,
            "user-1",
            "/storage/doc-2",
            "def456",
        );

        manager
            .add_document_reference("proj-1", metadata1)
            .await
            .unwrap();
        manager
            .add_document_reference("proj-1", metadata2)
            .await
            .unwrap();

        let count = manager.get_document_count("proj-1").await.unwrap();
        assert_eq!(count, 2);
    }

    #[tokio::test]
    async fn test_get_total_size() {
        let manager = InMemoryProjectMetadataManager::new();

        let metadata1 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        let metadata2 = DocumentMetadata::new(
            "proj-1",
            "design.md",
            "specification",
            "text/markdown",
            2048,
            "user-1",
            "/storage/doc-2",
            "def456",
        );

        manager
            .add_document_reference("proj-1", metadata1)
            .await
            .unwrap();
        manager
            .add_document_reference("proj-1", metadata2)
            .await
            .unwrap();

        let total_size = manager.get_total_size("proj-1").await.unwrap();
        assert_eq!(total_size, 3072);
    }

    #[tokio::test]
    async fn test_get_project_metadata() {
        let manager = InMemoryProjectMetadataManager::new();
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

        manager
            .add_document_reference("proj-1", metadata)
            .await
            .unwrap();

        let proj_meta = manager.get_project_metadata("proj-1").await.unwrap();
        assert_eq!(proj_meta.document_count, 1);
        assert_eq!(proj_meta.total_size, 1024);
    }

    #[tokio::test]
    async fn test_metadata_consistency() {
        let manager = InMemoryProjectMetadataManager::new();

        let metadata1 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        let metadata2 = DocumentMetadata::new(
            "proj-1",
            "design.md",
            "specification",
            "text/markdown",
            2048,
            "user-1",
            "/storage/doc-2",
            "def456",
        );

        manager
            .add_document_reference("proj-1", metadata1.clone())
            .await
            .unwrap();
        manager
            .add_document_reference("proj-1", metadata2.clone())
            .await
            .unwrap();

        let proj_meta = manager.get_project_metadata("proj-1").await.unwrap();
        assert!(proj_meta.validate().is_ok());

        manager
            .remove_document_reference("proj-1", &metadata1.id)
            .await
            .unwrap();

        let proj_meta = manager.get_project_metadata("proj-1").await.unwrap();
        assert!(proj_meta.validate().is_ok());
        assert_eq!(proj_meta.document_count, 1);
        assert_eq!(proj_meta.total_size, 2048);
    }
}
