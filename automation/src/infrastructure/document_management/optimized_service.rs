//! Optimized document management service with caching and performance tracking

use crate::infrastructure::document_management::{
    AuditLogger, CacheConfig, DocumentCache, DocumentContent, DocumentError,
    DocumentManagementService, DocumentMetadata, DocumentResult, DocumentStorage,
    DocumentValidator, OperationTimer, PerformanceTracker,
};
use async_trait::async_trait;
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// Optimized document management service with caching
pub struct OptimizedDocumentManagementService {
    storage: Arc<dyn DocumentStorage>,
    validator: DocumentValidator,
    audit_logger: Arc<dyn AuditLogger>,
    metadata_store: Arc<tokio::sync::Mutex<std::collections::HashMap<String, DocumentMetadata>>>,
    cache: DocumentCache,
    performance_tracker: PerformanceTracker,
}

impl OptimizedDocumentManagementService {
    /// Create new optimized document management service
    pub fn new(storage: Arc<dyn DocumentStorage>, audit_logger: Arc<dyn AuditLogger>) -> Self {
        OptimizedDocumentManagementService {
            storage,
            validator: DocumentValidator::new(),
            audit_logger,
            metadata_store: Arc::new(tokio::sync::Mutex::new(std::collections::HashMap::new())),
            cache: DocumentCache::new(CacheConfig::default()),
            performance_tracker: PerformanceTracker::new(),
        }
    }

    /// Calculate SHA-256 checksum
    fn calculate_checksum(content: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(content);
        format!("{:x}", hasher.finalize())
    }

    /// Get performance metrics
    pub async fn get_performance_metrics(
        &self,
    ) -> crate::infrastructure::document_management::PerformanceMetrics {
        self.performance_tracker.get_metrics().await
    }

    /// Get cache statistics
    pub async fn get_cache_stats(&self) -> crate::infrastructure::document_management::CacheStats {
        self.cache.get_stats().await
    }

    /// Get performance report
    pub async fn get_performance_report(&self) -> String {
        self.performance_tracker.get_report().await
    }
}

#[async_trait]
impl DocumentManagementService for OptimizedDocumentManagementService {
    async fn upload_document(
        &self,
        project_id: &str,
        name: &str,
        document_type: &str,
        mime_type: &str,
        content: &[u8],
        uploaded_by: &str,
    ) -> DocumentResult<DocumentMetadata> {
        let timer = OperationTimer::start();

        // Validate inputs
        self.validator.validate_name(name)?;
        self.validator.validate_format(mime_type)?;
        self.validator.validate_size(content.len() as u64)?;
        self.validator.validate_content(content)?;

        // Create metadata
        let checksum = Self::calculate_checksum(content);
        let metadata = DocumentMetadata::new(
            project_id,
            name,
            document_type,
            mime_type,
            content.len() as u64,
            uploaded_by,
            format!("doc-{}", uuid::Uuid::new_v4()),
            checksum,
        );

        // Store document
        self.storage.store(&metadata.id, content).await?;

        // Store metadata
        self.metadata_store
            .lock()
            .await
            .insert(metadata.id.clone(), metadata.clone());

        // Cache metadata and content
        self.cache.cache_metadata(metadata.clone()).await?;
        self.cache
            .cache_content(&metadata.id, content.to_vec())
            .await?;

        // Log audit event
        self.audit_logger
            .log_upload(&metadata.id, project_id, uploaded_by)
            .await?;

        // Record performance
        let duration = timer.elapsed_ms();
        self.performance_tracker.record_upload(duration, true).await;

        Ok(metadata)
    }

    async fn get_document(&self, document_id: &str) -> DocumentResult<DocumentContent> {
        let timer = OperationTimer::start();

        // Try to get from cache first
        if let Some(cached_content) = self.cache.get_cached_content(document_id).await {
            let metadata = self.get_document_metadata(document_id).await?;
            let doc_content = DocumentContent::new(metadata, cached_content);
            doc_content.validate_checksum()?;

            let duration = timer.elapsed_ms();
            self.performance_tracker
                .record_download(duration, true)
                .await;
            return Ok(doc_content);
        }

        // Get metadata
        let metadata = self.get_document_metadata(document_id).await?;

        // Retrieve content from storage
        let content = self.storage.retrieve(document_id).await?;

        // Cache content for future access
        self.cache
            .cache_content(document_id, content.clone())
            .await?;

        // Create document content
        let doc_content = DocumentContent::new(metadata, content);

        // Validate checksum
        doc_content.validate_checksum()?;

        // Record performance
        let duration = timer.elapsed_ms();
        self.performance_tracker
            .record_download(duration, true)
            .await;

        Ok(doc_content)
    }

    async fn get_document_metadata(&self, document_id: &str) -> DocumentResult<DocumentMetadata> {
        let timer = OperationTimer::start();

        // Try cache first
        if let Some(cached_metadata) = self.cache.get_cached_metadata(document_id).await {
            let duration = timer.elapsed_ms();
            self.performance_tracker
                .record_metadata_query(duration, true)
                .await;
            return Ok(cached_metadata);
        }

        // Get from store
        let metadata = self
            .metadata_store
            .lock()
            .await
            .get(document_id)
            .cloned()
            .ok_or_else(|| DocumentError::not_found(document_id))?;

        // Cache for future access
        self.cache.cache_metadata(metadata.clone()).await?;

        let duration = timer.elapsed_ms();
        self.performance_tracker
            .record_metadata_query(duration, true)
            .await;

        Ok(metadata)
    }

    async fn list_documents(&self, project_id: &str) -> DocumentResult<Vec<DocumentMetadata>> {
        let timer = OperationTimer::start();

        let store = self.metadata_store.lock().await;
        let documents: Vec<DocumentMetadata> = store
            .values()
            .filter(|d| d.project_id == project_id)
            .cloned()
            .collect();

        let duration = timer.elapsed_ms();
        self.performance_tracker
            .record_metadata_query(duration, true)
            .await;

        Ok(documents)
    }

    async fn delete_document(&self, document_id: &str, deleted_by: &str) -> DocumentResult<()> {
        let timer = OperationTimer::start();

        // Get metadata to find project_id
        let metadata = self.get_document_metadata(document_id).await?;

        // Delete from storage
        self.storage.delete(document_id).await?;

        // Remove metadata
        self.metadata_store.lock().await.remove(document_id);

        // Invalidate cache
        self.cache.invalidate_metadata(document_id).await;
        self.cache.invalidate_content(document_id).await;

        // Log audit event
        self.audit_logger
            .log_deletion(document_id, &metadata.project_id, deleted_by)
            .await?;

        let duration = timer.elapsed_ms();
        self.performance_tracker
            .record_storage_operation(duration, true)
            .await;

        Ok(())
    }

    async fn update_document(
        &self,
        document_id: &str,
        content: &[u8],
        updated_by: &str,
    ) -> DocumentResult<DocumentMetadata> {
        let timer = OperationTimer::start();

        // Get existing metadata
        let mut metadata = self.get_document_metadata(document_id).await?;

        // Validate new content
        self.validator.validate_size(content.len() as u64)?;
        self.validator.validate_content(content)?;

        // Update storage
        self.storage.delete(document_id).await?;
        self.storage.store(document_id, content).await?;

        // Update metadata
        metadata.size = content.len() as u64;
        metadata.checksum = Self::calculate_checksum(content);
        metadata.updated_at = chrono::Utc::now().to_rfc3339();

        // Store updated metadata
        self.metadata_store
            .lock()
            .await
            .insert(document_id.to_string(), metadata.clone());

        // Update cache
        self.cache.cache_metadata(metadata.clone()).await?;
        self.cache
            .cache_content(document_id, content.to_vec())
            .await?;

        // Log audit event
        self.audit_logger
            .log_access(document_id, &metadata.project_id, updated_by)
            .await?;

        let duration = timer.elapsed_ms();
        self.performance_tracker
            .record_storage_operation(duration, true)
            .await;

        Ok(metadata)
    }
}
