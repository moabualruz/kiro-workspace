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

