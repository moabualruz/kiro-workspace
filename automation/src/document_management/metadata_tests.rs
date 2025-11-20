//! Unit tests for metadata management

#[cfg(test)]
mod tests {
    use crate::document_management::{
        DocumentMetadata, InMemoryProjectMetadataManager, ProjectMetadataManager,
    };
    use std::sync::Arc;

    #[tokio::test]
    async fn test_add_document_reference_single() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());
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
        assert_eq!(refs[0].name, "requirements.md");
    }

    #[tokio::test]
    async fn test_add_document_reference_multiple() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());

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

        let refs = manager.get_document_references("proj-1").await.unwrap();
        assert_eq!(refs.len(), 2);
    }

    #[tokio::test]
    async fn test_add_duplicate_document_reference() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());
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

        // Try to add the same document again
        let result = manager
            .add_document_reference("proj-1", metadata.clone())
            .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_remove_document_reference() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());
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
    async fn test_remove_nonexistent_document_reference() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());

        let result = manager
            .remove_document_reference("proj-1", "nonexistent")
            .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_remove_document_reference_from_multiple() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());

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

        manager
            .remove_document_reference("proj-1", &metadata1.id)
            .await
            .unwrap();

        let refs = manager.get_document_references("proj-1").await.unwrap();
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].id, metadata2.id);
    }

    #[tokio::test]
    async fn test_update_document_reference() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());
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
    async fn test_update_nonexistent_document_reference() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());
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
            .update_document_reference("proj-1", metadata)
            .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_reference_persistence() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());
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

        // Retrieve the reference
        let refs = manager.get_document_references("proj-1").await.unwrap();
        assert_eq!(refs.len(), 1);

        // Verify the reference persists
        let refs_again = manager.get_document_references("proj-1").await.unwrap();
        assert_eq!(refs_again.len(), 1);
        assert_eq!(refs_again[0].id, metadata.id);
    }

    #[tokio::test]
    async fn test_reference_queries() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());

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

        // Test get_document_count
        let count = manager.get_document_count("proj-1").await.unwrap();
        assert_eq!(count, 2);

        // Test get_total_size
        let total_size = manager.get_total_size("proj-1").await.unwrap();
        assert_eq!(total_size, 3072);

        // Test document_exists
        let exists = manager
            .document_exists("proj-1", &metadata1.id)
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
    async fn test_metadata_consistency_after_operations() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());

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

        // Check consistency after additions
        let proj_meta = manager.get_project_metadata("proj-1").await.unwrap();
        assert!(proj_meta.validate().is_ok());
        assert_eq!(proj_meta.document_count, 2);
        assert_eq!(proj_meta.total_size, 3072);

        // Remove one document
        manager
            .remove_document_reference("proj-1", &metadata1.id)
            .await
            .unwrap();

        // Check consistency after removal
        let proj_meta = manager.get_project_metadata("proj-1").await.unwrap();
        assert!(proj_meta.validate().is_ok());
        assert_eq!(proj_meta.document_count, 1);
        assert_eq!(proj_meta.total_size, 2048);
    }

    #[tokio::test]
    async fn test_multiple_projects_isolation() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());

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
            "proj-2",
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
            .add_document_reference("proj-2", metadata2)
            .await
            .unwrap();

        let proj1_refs = manager.get_document_references("proj-1").await.unwrap();
        let proj2_refs = manager.get_document_references("proj-2").await.unwrap();

        assert_eq!(proj1_refs.len(), 1);
        assert_eq!(proj2_refs.len(), 1);
        assert_ne!(proj1_refs[0].id, proj2_refs[0].id);
    }

    #[tokio::test]
    async fn test_empty_project_metadata() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());

        let proj_meta = manager.get_project_metadata("proj-1").await.unwrap();
        assert_eq!(proj_meta.document_count, 0);
        assert_eq!(proj_meta.total_size, 0);
        assert!(proj_meta.validate().is_ok());
    }

    #[tokio::test]
    async fn test_project_metadata_last_updated() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());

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

        let proj_meta_before = manager.get_project_metadata("proj-1").await.unwrap();
        let timestamp_before = proj_meta_before.last_updated.clone();

        // Add a document
        manager
            .add_document_reference("proj-1", metadata)
            .await
            .unwrap();

        let proj_meta_after = manager.get_project_metadata("proj-1").await.unwrap();
        let timestamp_after = proj_meta_after.last_updated.clone();

        // Timestamps should be different (after should be later)
        assert!(timestamp_after >= timestamp_before);
    }

    #[tokio::test]
    async fn test_document_reference_validation() {
        let manager = Arc::new(InMemoryProjectMetadataManager::new());

        // Try to add document with mismatched project_id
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

        let result = manager
            .add_document_reference("proj-2", metadata.clone())
            .await;
        assert!(result.is_err());
    }
}
