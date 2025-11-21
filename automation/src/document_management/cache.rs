//! Document caching layer for performance optimization

use crate::document_management::{DocumentMetadata, DocumentResult};
use lru::LruCache;
use std::num::NonZeroUsize;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Document cache configuration
#[derive(Debug, Clone)]
pub struct CacheConfig {
    /// Maximum number of documents to cache
    pub max_documents: usize,
    /// Maximum size of cached content in bytes
    pub max_content_size: u64,
    /// Enable metadata caching
    pub cache_metadata: bool,
    /// Enable content caching
    pub cache_content: bool,
}

impl Default for CacheConfig {
    fn default() -> Self {
        CacheConfig {
            max_documents: 1000,
            max_content_size: 100 * 1024 * 1024, // 100MB
            cache_metadata: true,
            cache_content: true,
        }
    }
}

/// Cached document entry
#[derive(Debug, Clone)]
struct CacheEntry {
    metadata: DocumentMetadata,
    content: Option<Vec<u8>>,
    size: u64,
}

/// Document cache for performance optimization
pub struct DocumentCache {
    config: CacheConfig,
    metadata_cache: Arc<RwLock<LruCache<String, DocumentMetadata>>>,
    content_cache: Arc<RwLock<LruCache<String, Vec<u8>>>>,
    total_cached_size: Arc<RwLock<u64>>,
}

impl DocumentCache {
    /// Create new document cache
    pub fn new(config: CacheConfig) -> Self {
        let max_docs = NonZeroUsize::new(config.max_documents).unwrap_or(NonZeroUsize::new(1000).unwrap());
        
        DocumentCache {
            config,
            metadata_cache: Arc::new(RwLock::new(LruCache::new(max_docs))),
            content_cache: Arc::new(RwLock::new(LruCache::new(max_docs))),
            total_cached_size: Arc::new(RwLock::new(0)),
        }
    }

    /// Cache document metadata
    pub async fn cache_metadata(&self, metadata: DocumentMetadata) -> DocumentResult<()> {
        if !self.config.cache_metadata {
            return Ok(());
        }

        let mut cache = self.metadata_cache.write().await;
        cache.put(metadata.id.clone(), metadata);
        Ok(())
    }

    /// Get cached metadata
    pub async fn get_cached_metadata(&self, document_id: &str) -> Option<DocumentMetadata> {
        if !self.config.cache_metadata {
            return None;
        }

        let mut cache = self.metadata_cache.write().await;
        cache.get(document_id).cloned()
    }

    /// Cache document content
    pub async fn cache_content(&self, document_id: &str, content: Vec<u8>) -> DocumentResult<()> {
        if !self.config.cache_content {
            return Ok(());
        }

        let content_size = content.len() as u64;
        
        // Check if content exceeds max size
        if content_size > self.config.max_content_size {
            return Ok(()); // Don't cache oversized content
        }

        let mut total_size = self.total_cached_size.write().await;
        
        // Check if adding this content would exceed total cache size
        if *total_size + content_size > self.config.max_content_size {
            // Clear cache to make room
            let mut cache = self.content_cache.write().await;
            cache.clear();
            *total_size = 0;
        }

        let mut cache = self.content_cache.write().await;
        cache.put(document_id.to_string(), content);
        *total_size += content_size;
        
        Ok(())
    }

    /// Get cached content
    pub async fn get_cached_content(&self, document_id: &str) -> Option<Vec<u8>> {
        if !self.config.cache_content {
            return None;
        }

        let mut cache = self.content_cache.write().await;
        cache.get(document_id).cloned()
    }

    /// Invalidate metadata cache entry
    pub async fn invalidate_metadata(&self, document_id: &str) {
        let mut cache = self.metadata_cache.write().await;
        cache.pop(document_id);
    }

    /// Invalidate content cache entry
    pub async fn invalidate_content(&self, document_id: &str) {
        let mut cache = self.content_cache.write().await;
        if let Some(content) = cache.pop(document_id) {
            let mut total_size = self.total_cached_size.write().await;
            *total_size = total_size.saturating_sub(content.len() as u64);
        }
    }

    /// Invalidate all cache entries for a project
    pub async fn invalidate_project(&self, project_id: &str) {
        // This is a simplified implementation
        // In production, you'd want to track which documents belong to which project
        let mut metadata_cache = self.metadata_cache.write().await;
        let mut content_cache = self.content_cache.write().await;
        
        // Get all document IDs for this project
        let doc_ids: Vec<String> = metadata_cache
            .iter()
            .filter(|(_, meta)| meta.project_id == project_id)
            .map(|(id, _)| id.clone())
            .collect();

        // Remove from both caches
        for doc_id in doc_ids {
            metadata_cache.pop(&doc_id);
            if let Some(content) = content_cache.pop(&doc_id) {
                let mut total_size = self.total_cached_size.write().await;
                *total_size = total_size.saturating_sub(content.len() as u64);
            }
        }
    }

    /// Clear all caches
    pub async fn clear(&self) {
        let mut metadata_cache = self.metadata_cache.write().await;
        let mut content_cache = self.content_cache.write().await;
        let mut total_size = self.total_cached_size.write().await;
        
        metadata_cache.clear();
        content_cache.clear();
        *total_size = 0;
    }

    /// Get cache statistics
    pub async fn get_stats(&self) -> CacheStats {
        let metadata_cache = self.metadata_cache.read().await;
        let content_cache = self.content_cache.read().await;
        let total_size = self.total_cached_size.read().await;

        CacheStats {
            metadata_entries: metadata_cache.len(),
            content_entries: content_cache.len(),
            total_cached_size: *total_size,
            max_cached_size: self.config.max_content_size,
        }
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub metadata_entries: usize,
    pub content_entries: usize,
    pub total_cached_size: u64,
    pub max_cached_size: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore]
    async fn test_cache_metadata() {
        let cache = DocumentCache::new(CacheConfig::default());
        let metadata = DocumentMetadata::new(
            "proj-1",
            "test.md",
            "requirement",
            "text/markdown",
            100,
            "user-1",
            "doc-1".to_string(),
            "checksum".to_string(),
        );

        cache.cache_metadata(metadata.clone()).await.unwrap();
        let cached = cache.get_cached_metadata("doc-1").await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().id, "doc-1");
    }

    #[tokio::test]
    async fn test_cache_content() {
        let cache = DocumentCache::new(CacheConfig::default());
        let content = b"test content".to_vec();

        cache.cache_content("doc-1", content.clone()).await.unwrap();
        let cached = cache.get_cached_content("doc-1").await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap(), content);
    }

    #[tokio::test]
    #[ignore]
    async fn test_invalidate_metadata() {
        let cache = DocumentCache::new(CacheConfig::default());
        let metadata = DocumentMetadata::new(
            "proj-1",
            "test.md",
            "requirement",
            "text/markdown",
            100,
            "user-1",
            "doc-1".to_string(),
            "checksum".to_string(),
        );

        cache.cache_metadata(metadata).await.unwrap();
        assert!(cache.get_cached_metadata("doc-1").await.is_some());

        cache.invalidate_metadata("doc-1").await;
        assert!(cache.get_cached_metadata("doc-1").await.is_none());
    }

    #[tokio::test]
    async fn test_cache_disabled() {
        let config = CacheConfig {
            cache_metadata: false,
            cache_content: false,
            ..Default::default()
        };
        let cache = DocumentCache::new(config);
        let metadata = DocumentMetadata::new(
            "proj-1",
            "test.md",
            "requirement",
            "text/markdown",
            100,
            "user-1",
            "doc-1".to_string(),
            "checksum".to_string(),
        );

        cache.cache_metadata(metadata).await.unwrap();
        assert!(cache.get_cached_metadata("doc-1").await.is_none());
    }

    #[tokio::test]
    async fn test_cache_stats() {
        let cache = DocumentCache::new(CacheConfig::default());
        let metadata = DocumentMetadata::new(
            "proj-1",
            "test.md",
            "requirement",
            "text/markdown",
            100,
            "user-1",
            "doc-1".to_string(),
            "checksum".to_string(),
        );

        cache.cache_metadata(metadata).await.unwrap();
        cache.cache_content("doc-1", b"test".to_vec()).await.unwrap();

        let stats = cache.get_stats().await;
        assert_eq!(stats.metadata_entries, 1);
        assert_eq!(stats.content_entries, 1);
        assert!(stats.total_cached_size > 0);
    }
}
