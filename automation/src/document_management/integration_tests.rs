//! Integration Tests for Document Management

#[cfg(test)]
mod tests {
    use crate::document_management::{
        audit::InMemoryAuditLogger,
        service::DefaultDocumentManagementService,
        storage::MemoryStorage,
        DocumentManagementService,
    };
    use std::sync::Arc;

    async fn setup_service() -> DefaultDocumentManagementService {
        let storage = Arc::new(MemoryStorage::new());
        let audit_logger = Arc::new(InMemoryAuditLogger::new());
        DefaultDocumentManagementService::new(storage, audit_logger)
    }

    #[tokio::test]
    async fn test_upload_and_retrieve_workflow() {
        let service = setup_service().await;

        // Upload document
        let content = b"# Requirements\n\nTest requirements";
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

        // Retrieve document
        let doc = service.get_document(&metadata.id).await.unwrap();
        assert_eq!(doc.content, content);
        assert_eq!(doc.metadata.name, "requirements.md");
    }

    #[tokio::test]
    async fn test_multiple_documents_workflow() {
        let service = setup_service().await;

        // Upload multiple documents
        let doc1 = service
            .upload_document(
                "proj-1",
                "requirements.md",
                "requirement",
                "text/markdown",
                b"requirements",
                "user-1",
            )
            .await
            .unwrap();

        let doc2 = service
            .upload_document(
                "proj-1",
                "design.md",
                "specification",
                "text/markdown",
                b"design",
                "user-1",
            )
            .await
            .unwrap();

        // List documents
        let docs = service.list_documents("proj-1").await.unwrap();
        assert_eq!(docs.len(), 2);

        // Verify both documents are present
        let ids: Vec<_> = docs.iter().map(|d| d.id.clone()).collect();
        assert!(ids.contains(&doc1.id));
        assert!(ids.contains(&doc2.id));
    }

    #[tokio::test]
    async fn test_document_lifecycle_workflow() {
        let service = setup_service().await;

        // Upload
        let metadata = service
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

        // Update
        let updated = service
            .update_document(&metadata.id, b"updated content", "user-1")
            .await
            .unwrap();

        assert_eq!(updated.size, 15); // "updated content" is 15 bytes

        // Retrieve updated
        let doc = service.get_document(&metadata.id).await.unwrap();
        assert_eq!(doc.content, b"updated content");

        // Delete
        service.delete_document(&metadata.id, "user-1").await.unwrap();

        // Verify deleted
        let result = service.get_document_metadata(&metadata.id).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_validation_workflow() {
        let service = setup_service().await;

        // Try to upload empty file
        let result = service
            .upload_document(
                "proj-1",
                "empty.md",
                "requirement",
                "text/markdown",
                b"",
                "user-1",
            )
            .await;
        assert!(result.is_err());

        // Try to upload with invalid MIME type
        let result = service
            .upload_document(
                "proj-1",
                "malware.exe",
                "requirement",
                "application/exe",
                b"content",
                "user-1",
            )
            .await;
        assert!(result.is_err());

        // Try to upload with invalid name
        let result = service
            .upload_document(
                "proj-1",
                "",
                "requirement",
                "text/markdown",
                b"content",
                "user-1",
            )
            .await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_project_isolation() {
        let service = setup_service().await;

        // Upload to project 1
        service
            .upload_document(
                "proj-1",
                "doc1.md",
                "requirement",
                "text/markdown",
                b"content1",
                "user-1",
            )
            .await
            .unwrap();

        // Upload to project 2
        service
            .upload_document(
                "proj-2",
                "doc2.md",
                "requirement",
                "text/markdown",
                b"content2",
                "user-1",
            )
            .await
            .unwrap();

        // List documents for project 1
        let docs1 = service.list_documents("proj-1").await.unwrap();
        assert_eq!(docs1.len(), 1);
        assert_eq!(docs1[0].name, "doc1.md");

        // List documents for project 2
        let docs2 = service.list_documents("proj-2").await.unwrap();
        assert_eq!(docs2.len(), 1);
        assert_eq!(docs2[0].name, "doc2.md");
    }

    #[tokio::test]
    async fn test_checksum_validation() {
        let service = setup_service().await;

        let content = b"test content for checksum";
        let metadata = service
            .upload_document(
                "proj-1",
                "test.md",
                "requirement",
                "text/markdown",
                content,
                "user-1",
            )
            .await
            .unwrap();

        // Retrieve and verify checksum
        let doc = service.get_document(&metadata.id).await.unwrap();
        assert!(doc.validate_checksum().is_ok());
    }

    #[tokio::test]
    async fn test_metadata_consistency() {
        let service = setup_service().await;

        // Upload document
        let metadata = service
            .upload_document(
                "proj-1",
                "test.md",
                "requirement",
                "text/markdown",
                b"content",
                "user-1",
            )
            .await
            .unwrap();

        // Verify metadata
        assert!(!metadata.id.is_empty());
        assert_eq!(metadata.project_id, "proj-1");
        assert_eq!(metadata.name, "test.md");
        assert_eq!(metadata.size, 7); // "content" is 7 bytes
        assert!(!metadata.checksum.is_empty());
        assert!(!metadata.uploaded_at.is_empty());
    }

    #[tokio::test]
    async fn test_concurrent_uploads() {
        let service = Arc::new(setup_service().await);

        let mut handles = vec![];

        for i in 0..5 {
            let service_clone = Arc::clone(&service);
            let handle = tokio::spawn(async move {
                service_clone
                    .upload_document(
                        "proj-1",
                        &format!("doc-{}.md", i),
                        "requirement",
                        "text/markdown",
                        format!("content-{}", i).as_bytes(),
                        "user-1",
                    )
                    .await
            });
            handles.push(handle);
        }

        for handle in handles {
            let result = handle.await.unwrap();
            assert!(result.is_ok());
        }

        // Verify all documents were uploaded
        let docs = service.list_documents("proj-1").await.unwrap();
        assert_eq!(docs.len(), 5);
    }

    #[tokio::test]
    async fn test_document_types() {
        let service = setup_service().await;

        let types = vec!["requirement", "diagram", "specification", "sample", "pattern"];

        for doc_type in types {
            let metadata = service
                .upload_document(
                    "proj-1",
                    &format!("{}.md", doc_type),
                    doc_type,
                    "text/markdown",
                    b"content",
                    "user-1",
                )
                .await
                .unwrap();

            assert_eq!(metadata.document_type, doc_type);
        }

        let docs = service.list_documents("proj-1").await.unwrap();
        assert_eq!(docs.len(), 5);
    }

    #[tokio::test]
    async fn test_mime_types() {
        let service = setup_service().await;

        let mime_types = vec![
            ("application/pdf", "requirements.pdf"),
            ("text/markdown", "design.md"),
            ("application/json", "config.json"),
            ("image/png", "diagram.png"),
        ];

        for (mime_type, filename) in mime_types {
            let metadata = service
                .upload_document(
                    "proj-1",
                    filename,
                    "requirement",
                    mime_type,
                    b"content",
                    "user-1",
                )
                .await
                .unwrap();

            assert_eq!(metadata.mime_type, mime_type);
        }

        let docs = service.list_documents("proj-1").await.unwrap();
        assert_eq!(docs.len(), 4);
    }
}
