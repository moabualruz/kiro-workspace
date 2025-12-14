#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use tempfile::TempDir;
    use tests::test_utils::create_test_container;

    #[test]
    fn test_validate_document_type() {
        // Create handler with DI (no dependencies needed for validation tests)
        let handler = DocumentCommandHandler::new();

        assert!(handler.validate_document_type("requirement").is_ok());
        assert!(handler.validate_document_type("diagram").is_ok());
        assert!(handler.validate_document_type("specification").is_ok());
        assert!(handler.validate_document_type("sample").is_ok());
        assert!(handler.validate_document_type("pattern").is_ok());
        assert!(handler.validate_document_type("invalid").is_err());
    }

    #[test]
    fn test_get_mime_type() {
        let handler = DocumentCommandHandler::new();

        assert_eq!(
            handler.get_mime_type("document.pdf").unwrap(),
            "application/pdf"
        );
        assert_eq!(
            handler.get_mime_type("requirements.md").unwrap(),
            "text/markdown"
        );
        assert_eq!(
            handler.get_mime_type("config.json").unwrap(),
            "application/json"
        );
        assert_eq!(
            handler.get_mime_type("config.yaml").unwrap(),
            "application/yaml"
        );
        assert_eq!(
            handler.get_mime_type("diagram.png").unwrap(),
            "image/png"
        );
        assert_eq!(
            handler.get_mime_type("diagram.svg").unwrap(),
            "image/svg+xml"
        );
        assert!(handler.get_mime_type("file.exe").is_err());
    }

    #[tokio::test]
    async fn test_upload_valid_document() {
        let handler = DocumentCommandHandler::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("requirements.md");
        
        // Create a test file
        let mut file = fs::File::create(&file_path).unwrap();
        file.write_all(b"# Requirements\n\nTest content").unwrap();

        let result = handler
            .upload(
                "proj-1",
                file_path.to_str().unwrap(),
                "requirement",
                Some("Test requirements".to_string()),
            )
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_upload_nonexistent_file() {
        let handler = DocumentCommandHandler::new();

        let result = handler
            .upload(
                "proj-1",
                "/nonexistent/file.md",
                "requirement",
                None,
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_upload_empty_file() {
        let handler = DocumentCommandHandler::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("empty.md");
        
        // Create an empty file
        fs::File::create(&file_path).unwrap();

        let result = handler
            .upload(
                "proj-1",
                file_path.to_str().unwrap(),
                "requirement",
                None,
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_upload_invalid_document_type() {
        let handler = DocumentCommandHandler::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.md");
        
        // Create a test file
        let mut file = fs::File::create(&file_path).unwrap();
        file.write_all(b"test content").unwrap();

        let result = handler
            .upload(
                "proj-1",
                file_path.to_str().unwrap(),
                "invalid_type",
                None,
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_upload_unsupported_file_format() {
        let handler = DocumentCommandHandler::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.exe");
        
        // Create a test file
        let mut file = fs::File::create(&file_path).unwrap();
        file.write_all(b"test content").unwrap();

        let result = handler
            .upload(
                "proj-1",
                file_path.to_str().unwrap(),
                "requirement",
                None,
            )
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_list_documents() {
        let handler = DocumentCommandHandler::new();

        let result = handler.list("proj-1", None).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_list_documents_with_filter() {
        let handler = DocumentCommandHandler::new();

        let result = handler
            .list("proj-1", Some("requirement".to_string()))
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_retrieve_document() {
        let handler = DocumentCommandHandler::new();

        let result = handler.retrieve("doc-123", None).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_retrieve_document_with_output() {
        let handler = DocumentCommandHandler::new();

        let result = handler
            .retrieve("doc-123", Some("/tmp/output.md".to_string()))
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_update_document() {
        let handler = DocumentCommandHandler::new();
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("updated.md");
        
        // Create a test file
        let mut file = fs::File::create(&file_path).unwrap();
        file.write_all(b"updated content").unwrap();

        let result = handler
            .update("doc-123", file_path.to_str().unwrap())
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_update_document_nonexistent_file() {
        let handler = DocumentCommandHandler::new();

        let result = handler
            .update("doc-123", "/nonexistent/file.md")
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_delete_document() {
        let handler = DocumentCommandHandler::new();

        let result = handler.delete("doc-123", true).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_audit_trail() {
        let handler = DocumentCommandHandler::new();

        let result = handler
            .audit_trail("proj-1", None, None, None)
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_audit_trail_with_filters() {
        let handler = DocumentCommandHandler::new();

        let result = handler
            .audit_trail(
                "proj-1",
                Some("2024-01-01".to_string()),
                Some("2024-12-31".to_string()),
                Some("upload".to_string()),
            )
            .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_document_handler_with_injected_storage() {
        // Create test container with mock storage provider
        let container = create_test_container().await.expect("Failed to create test container");
        let storage = container.get_storage_provider();

        // Create handler with injected storage
        let handler = DocumentCommandHandler::with_storage(storage);

        // Verify handler was created successfully
        assert!(handler.validate_document_type("requirement").is_ok());
    }
}

