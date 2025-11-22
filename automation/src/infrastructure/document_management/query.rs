//! Document Query Operations

use crate::infrastructure::document_management::{DocumentError, DocumentMetadata, DocumentResult, ProjectMetadataManager};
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

