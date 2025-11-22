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

