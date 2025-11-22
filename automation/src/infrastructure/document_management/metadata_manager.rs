//! Project Metadata Manager for document references

use crate::infrastructure::document_management::{DocumentError, DocumentMetadata, DocumentResult, ProjectDocumentMetadata};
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

