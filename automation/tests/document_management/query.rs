#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_management::{DocumentMetadata, InMemoryProjectMetadataManager};
    use std::sync::Arc;

    #[tokio::test]
    async fn test_get_documents_for_generation() {
        let metadata_manager = Arc::new(InMemoryProjectMetadataManager::new());
        let query_manager = DefaultDocumentQueryManager::new(metadata_manager.clone());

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

        metadata_manager
            .add_document_reference("proj-1", metadata1)
            .await
            .unwrap();
        metadata_manager
            .add_document_reference("proj-1", metadata2)
            .await
            .unwrap();

        let docs = query_manager
            .get_documents_for_generation("proj-1")
            .await
            .unwrap();
        assert_eq!(docs.len(), 2);
    }

    #[tokio::test]
    async fn test_filter_by_type() {
        let metadata_manager = Arc::new(InMemoryProjectMetadataManager::new());
        let query_manager = DefaultDocumentQueryManager::new(metadata_manager.clone());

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

        metadata_manager
            .add_document_reference("proj-1", metadata1)
            .await
            .unwrap();
        metadata_manager
            .add_document_reference("proj-1", metadata2)
            .await
            .unwrap();

        let requirements = query_manager
            .filter_by_type("proj-1", "requirement")
            .await
            .unwrap();
        assert_eq!(requirements.len(), 1);
        assert_eq!(requirements[0].document_type, "requirement");

        let specs = query_manager
            .filter_by_type("proj-1", "specification")
            .await
            .unwrap();
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].document_type, "specification");
    }

    #[tokio::test]
    async fn test_search_by_name() {
        let metadata_manager = Arc::new(InMemoryProjectMetadataManager::new());
        let query_manager = DefaultDocumentQueryManager::new(metadata_manager.clone());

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

        metadata_manager
            .add_document_reference("proj-1", metadata1)
            .await
            .unwrap();
        metadata_manager
            .add_document_reference("proj-1", metadata2)
            .await
            .unwrap();

        let results = query_manager
            .search_by_name("proj-1", "requirements")
            .await
            .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "requirements.md");

        let results = query_manager
            .search_by_name("proj-1", ".md")
            .await
            .unwrap();
        assert_eq!(results.len(), 2);
    }

    #[tokio::test]
    async fn test_get_paginated_documents() {
        let metadata_manager = Arc::new(InMemoryProjectMetadataManager::new());
        let query_manager = DefaultDocumentQueryManager::new(metadata_manager.clone());

        // Add 5 documents
        for i in 0..5 {
            let metadata = DocumentMetadata::new(
                "proj-1",
                &format!("doc-{}.md", i),
                "requirement",
                "text/markdown",
                1024,
                "user-1",
                &format!("/storage/doc-{}", i),
                &format!("checksum-{}", i),
            );
            metadata_manager
                .add_document_reference("proj-1", metadata)
                .await
                .unwrap();
        }

        let page1 = query_manager
            .get_paginated_documents("proj-1", PaginationParams::new(0, 2))
            .await
            .unwrap();
        assert_eq!(page1.items.len(), 2);
        assert_eq!(page1.total, 5);
        assert_eq!(page1.total_pages, 3);
        assert!(page1.has_next());
        assert!(!page1.has_previous());

        let page2 = query_manager
            .get_paginated_documents("proj-1", PaginationParams::new(1, 2))
            .await
            .unwrap();
        assert_eq!(page2.items.len(), 2);
        assert!(page2.has_next());
        assert!(page2.has_previous());

        let page3 = query_manager
            .get_paginated_documents("proj-1", PaginationParams::new(2, 2))
            .await
            .unwrap();
        assert_eq!(page3.items.len(), 1);
        assert!(!page3.has_next());
        assert!(page3.has_previous());
    }

    #[tokio::test]
    async fn test_get_sorted_by_date() {
        let metadata_manager = Arc::new(InMemoryProjectMetadataManager::new());
        let query_manager = DefaultDocumentQueryManager::new(metadata_manager.clone());

        let metadata1 = DocumentMetadata::new(
            "proj-1",
            "doc1.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        // Create a second document with a slightly later timestamp
        let mut metadata2 = DocumentMetadata::new(
            "proj-1",
            "doc2.md",
            "specification",
            "text/markdown",
            2048,
            "user-1",
            "/storage/doc-2",
            "def456",
        );
        // Simulate a later upload time
        metadata2.uploaded_at = chrono::Utc::now()
            .checked_add_signed(chrono::Duration::seconds(10))
            .unwrap()
            .to_rfc3339();

        metadata_manager
            .add_document_reference("proj-1", metadata1.clone())
            .await
            .unwrap();
        metadata_manager
            .add_document_reference("proj-1", metadata2.clone())
            .await
            .unwrap();

        let sorted = query_manager
            .get_sorted_by_date("proj-1")
            .await
            .unwrap();
        assert_eq!(sorted.len(), 2);
        // Most recent should be first
        assert_eq!(sorted[0].name, "doc2.md");
        assert_eq!(sorted[1].name, "doc1.md");
    }

    #[tokio::test]
    async fn test_get_sorted_by_size() {
        let metadata_manager = Arc::new(InMemoryProjectMetadataManager::new());
        let query_manager = DefaultDocumentQueryManager::new(metadata_manager.clone());

        let metadata1 = DocumentMetadata::new(
            "proj-1",
            "small.md",
            "requirement",
            "text/markdown",
            512,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        let metadata2 = DocumentMetadata::new(
            "proj-1",
            "large.md",
            "specification",
            "text/markdown",
            4096,
            "user-1",
            "/storage/doc-2",
            "def456",
        );

        metadata_manager
            .add_document_reference("proj-1", metadata1)
            .await
            .unwrap();
        metadata_manager
            .add_document_reference("proj-1", metadata2)
            .await
            .unwrap();

        let sorted = query_manager
            .get_sorted_by_size("proj-1")
            .await
            .unwrap();
        assert_eq!(sorted.len(), 2);
        // Largest should be first
        assert_eq!(sorted[0].name, "large.md");
        assert_eq!(sorted[1].name, "small.md");
    }
}

