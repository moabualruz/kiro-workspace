#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_version_creation() {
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

        let version = DocumentVersion::new(1, metadata, "user-1");
        assert_eq!(version.version_number, 1);
        assert_eq!(version.created_by, "user-1");
    }

    #[test]
    fn test_version_history_add() {
        let mut history = DocumentVersionHistory::new("doc-1");
        assert_eq!(history.current_version, 0);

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

        let version = DocumentVersion::new(1, metadata, "user-1");
        history.add_version(version).unwrap();

        assert_eq!(history.current_version, 1);
        assert!(history.get_current_version().is_some());
    }

    #[test]
    fn test_version_history_validation() {
        let mut history = DocumentVersionHistory::new("doc-1");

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

        let version = DocumentVersion::new(1, metadata, "user-1");
        history.add_version(version).unwrap();

        assert!(history.validate().is_ok());
    }

    #[test]
    fn test_version_comparison() {
        let mut history = DocumentVersionHistory::new("doc-1");

        let metadata1 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "checksum1",
        );

        let metadata2 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            2048,
            "user-1",
            "/storage/doc-1",
            "checksum2",
        );

        history.add_version(DocumentVersion::new(1, metadata1, "user-1")).unwrap();
        history.add_version(DocumentVersion::new(2, metadata2, "user-1")).unwrap();

        let comparison = history.compare_versions(1, 2).unwrap();
        assert_eq!(comparison.version1_number, 1);
        assert_eq!(comparison.version2_number, 2);
        assert_eq!(comparison.size_difference, 1024);
        assert!(!comparison.checksums_match);
    }

    #[tokio::test]
    async fn test_versioning_manager() {
        let manager = DefaultDocumentVersioningManager::new();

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

        let version = manager
            .create_version("doc-1", metadata, "user-1", Some("Initial version"))
            .await
            .unwrap();

        assert_eq!(version.version_number, 1);

        let count = manager.get_version_count("doc-1").await.unwrap();
        assert_eq!(count, 1);

        let retrieved = manager.get_current_version("doc-1").await.unwrap();
        assert_eq!(retrieved.version_number, 1);
    }

    #[tokio::test]
    async fn test_versioning_manager_rollback() {
        let manager = DefaultDocumentVersioningManager::new();

        // Create version 1
        let metadata1 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "checksum1",
        );

        manager
            .create_version("doc-1", metadata1, "user-1", Some("Version 1"))
            .await
            .unwrap();

        // Create version 2
        let metadata2 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            2048,
            "user-1",
            "/storage/doc-1",
            "checksum2",
        );

        manager
            .create_version("doc-1", metadata2, "user-1", Some("Version 2"))
            .await
            .unwrap();

        // Rollback to version 1
        let rollback = manager
            .rollback_to_version("doc-1", 1, "user-1")
            .await
            .unwrap();

        assert_eq!(rollback.version_number, 3);
        assert!(rollback.change_description.as_ref().unwrap().contains("Rollback"));

        let count = manager.get_version_count("doc-1").await.unwrap();
        assert_eq!(count, 3);
    }
}

