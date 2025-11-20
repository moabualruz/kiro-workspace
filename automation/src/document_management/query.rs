//! Document Query Operations

use crate::document_management::{DocumentError, DocumentMetadata, DocumentResult, ProjectMetadataManager};
use async_trait::async_trait;

/// Pagination parameters
#[derive(Debug, Clone)]
pub struct PaginationParams {
    /// Page number (0-indexed)
    pub page: usize,
    /// Items per page
    pub per_page: usize,
}

impl PaginationParams {
    /// Create new pagination parameters
    pub fn new(page: usize, per_page: usize) -> Self {
        PaginationParams { page, per_page }
    }

    /// Get default pagination (page 0, 20 items per page)
    pub fn default() -> Self {
        PaginationParams {
            page: 0,
            per_page: 20,
        }
    }

    /// Calculate offset
    pub fn offset(&self) -> usize {
        self.page * self.per_page
    }
}

/// Paginated result
#[derive(Debug, Clone)]
pub struct PaginatedResult<T> {
    /// Items in this page
    pub items: Vec<T>,
    /// Total number of items
    pub total: usize,
    /// Current page
    pub page: usize,
    /// Items per page
    pub per_page: usize,
    /// Total pages
    pub total_pages: usize,
}

impl<T> PaginatedResult<T> {
    /// Create new paginated result
    pub fn new(items: Vec<T>, total: usize, page: usize, per_page: usize) -> Self {
        let total_pages = (total + per_page - 1) / per_page;
        PaginatedResult {
            items,
            total,
            page,
            per_page,
            total_pages,
        }
    }

    /// Check if there's a next page
    pub fn has_next(&self) -> bool {
        self.page < self.total_pages - 1
    }

    /// Check if there's a previous page
    pub fn has_previous(&self) -> bool {
        self.page > 0
    }
}

/// Document query manager trait
#[async_trait]
pub trait DocumentQueryManager: Send + Sync {
    /// Get documents for generation
    async fn get_documents_for_generation(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>>;

    /// Filter documents by type
    async fn filter_by_type(
        &self,
        project_id: &str,
        document_type: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>>;

    /// Search documents by name
    async fn search_by_name(
        &self,
        project_id: &str,
        query: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>>;

    /// Get paginated documents
    async fn get_paginated_documents(
        &self,
        project_id: &str,
        pagination: PaginationParams,
    ) -> DocumentResult<PaginatedResult<DocumentMetadata>>;

    /// Get documents by type with pagination
    async fn get_paginated_by_type(
        &self,
        project_id: &str,
        document_type: &str,
        pagination: PaginationParams,
    ) -> DocumentResult<PaginatedResult<DocumentMetadata>>;

    /// Get documents sorted by upload date (newest first)
    async fn get_sorted_by_date(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>>;

    /// Get documents sorted by size (largest first)
    async fn get_sorted_by_size(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>>;
}

/// Default document query manager implementation
pub struct DefaultDocumentQueryManager {
    metadata_manager: std::sync::Arc<dyn ProjectMetadataManager>,
}

impl DefaultDocumentQueryManager {
    /// Create new document query manager
    pub fn new(metadata_manager: std::sync::Arc<dyn ProjectMetadataManager>) -> Self {
        DefaultDocumentQueryManager { metadata_manager }
    }
}

#[async_trait]
impl DocumentQueryManager for DefaultDocumentQueryManager {
    async fn get_documents_for_generation(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>> {
        // Get all documents for the project
        self.metadata_manager
            .get_document_references(project_id)
            .await
    }

    async fn filter_by_type(
        &self,
        project_id: &str,
        document_type: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>> {
        let documents = self
            .metadata_manager
            .get_document_references(project_id)
            .await?;

        let filtered: Vec<DocumentMetadata> = documents
            .into_iter()
            .filter(|d| d.document_type.to_lowercase() == document_type.to_lowercase())
            .collect();

        Ok(filtered)
    }

    async fn search_by_name(
        &self,
        project_id: &str,
        query: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>> {
        let documents = self
            .metadata_manager
            .get_document_references(project_id)
            .await?;

        let query_lower = query.to_lowercase();
        let results: Vec<DocumentMetadata> = documents
            .into_iter()
            .filter(|d| d.name.to_lowercase().contains(&query_lower))
            .collect();

        Ok(results)
    }

    async fn get_paginated_documents(
        &self,
        project_id: &str,
        pagination: PaginationParams,
    ) -> DocumentResult<PaginatedResult<DocumentMetadata>> {
        let documents = self
            .metadata_manager
            .get_document_references(project_id)
            .await?;

        let total = documents.len();
        let offset = pagination.offset();

        if offset >= total && total > 0 {
            return Err(DocumentError::validation_error(
                "Page number out of range",
            ));
        }

        let items: Vec<DocumentMetadata> = documents
            .into_iter()
            .skip(offset)
            .take(pagination.per_page)
            .collect();

        Ok(PaginatedResult::new(
            items,
            total,
            pagination.page,
            pagination.per_page,
        ))
    }

    async fn get_paginated_by_type(
        &self,
        project_id: &str,
        document_type: &str,
        pagination: PaginationParams,
    ) -> DocumentResult<PaginatedResult<DocumentMetadata>> {
        let filtered = self
            .filter_by_type(project_id, document_type)
            .await?;

        let total = filtered.len();
        let offset = pagination.offset();

        if offset >= total && total > 0 {
            return Err(DocumentError::validation_error(
                "Page number out of range",
            ));
        }

        let items: Vec<DocumentMetadata> = filtered
            .into_iter()
            .skip(offset)
            .take(pagination.per_page)
            .collect();

        Ok(PaginatedResult::new(
            items,
            total,
            pagination.page,
            pagination.per_page,
        ))
    }

    async fn get_sorted_by_date(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>> {
        let mut documents = self
            .metadata_manager
            .get_document_references(project_id)
            .await?;

        // Sort by uploaded_at in descending order (newest first)
        documents.sort_by(|a, b| b.uploaded_at.cmp(&a.uploaded_at));

        Ok(documents)
    }

    async fn get_sorted_by_size(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DocumentMetadata>> {
        let mut documents = self
            .metadata_manager
            .get_document_references(project_id)
            .await?;

        // Sort by size in descending order (largest first)
        documents.sort_by(|a, b| b.size.cmp(&a.size));

        Ok(documents)
    }
}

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
