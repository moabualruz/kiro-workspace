//! Caching for embeddings and summaries

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use serde::{Deserialize, Serialize};

/// Cached embedding vector
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedEmbedding {
    /// Content hash
    pub content_hash: String,
    /// Embedding vector
    pub vector: Vec<f32>,
}

/// Cache for embeddings
pub struct EmbeddingsCache {
    cache: Arc<RwLock<HashMap<String, CachedEmbedding>>>,
}

impl EmbeddingsCache {
    /// Create a new embeddings cache
    pub fn new() -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Get cached embedding
    pub fn get(&self, content_hash: &str) -> Option<Vec<f32>> {
        self.cache
            .read()
            .ok()
            .and_then(|cache| cache.get(content_hash).map(|e| e.vector.clone()))
    }

    /// Store embedding in cache
    pub fn set(&self, content_hash: String, vector: Vec<f32>) {
        if let Ok(mut cache) = self.cache.write() {
            cache.insert(
                content_hash.clone(),
                CachedEmbedding {
                    content_hash,
                    vector,
                },
            );
        }
    }

    /// Clear the cache
    pub fn clear(&self) {
        if let Ok(mut cache) = self.cache.write() {
            cache.clear();
        }
    }

    /// Get cache size
    pub fn size(&self) -> usize {
        self.cache.read().map(|c| c.len()).unwrap_or(0)
    }
}

impl Default for EmbeddingsCache {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for EmbeddingsCache {
    fn clone(&self) -> Self {
        Self {
            cache: Arc::clone(&self.cache),
        }
    }
}

/// Cached summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedSummary {
    /// Content hash
    pub content_hash: String,
    /// Summary text
    pub summary: String,
    /// Original token count
    pub original_tokens: usize,
    /// Summary token count
    pub summary_tokens: usize,
}

/// Cache for summaries
pub struct SummaryCache {
    cache: Arc<RwLock<HashMap<String, CachedSummary>>>,
}

impl SummaryCache {
    /// Create a new summary cache
    pub fn new() -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Get cached summary
    pub fn get(&self, content_hash: &str) -> Option<(String, usize)> {
        self.cache
            .read()
            .ok()
            .and_then(|cache| {
                cache
                    .get(content_hash)
                    .map(|s| (s.summary.clone(), s.summary_tokens))
            })
    }

    /// Store summary in cache
    pub fn set(
        &self,
        content_hash: String,
        summary: String,
        original_tokens: usize,
        summary_tokens: usize,
    ) {
        if let Ok(mut cache) = self.cache.write() {
            cache.insert(
                content_hash.clone(),
                CachedSummary {
                    content_hash,
                    summary,
                    original_tokens,
                    summary_tokens,
                },
            );
        }
    }

    /// Clear the cache
    pub fn clear(&self) {
        if let Ok(mut cache) = self.cache.write() {
            cache.clear();
        }
    }

    /// Get cache size
    pub fn size(&self) -> usize {
        self.cache.read().map(|c| c.len()).unwrap_or(0)
    }

    /// Get total tokens saved by summaries
    pub fn total_tokens_saved(&self) -> usize {
        self.cache
            .read()
            .map(|cache| {
                cache
                    .values()
                    .map(|s| s.original_tokens.saturating_sub(s.summary_tokens))
                    .sum()
            })
            .unwrap_or(0)
    }
}

impl Default for SummaryCache {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for SummaryCache {
    fn clone(&self) -> Self {
        Self {
            cache: Arc::clone(&self.cache),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embeddings_cache_set_and_get() {
        let cache = EmbeddingsCache::new();
        let vector = vec![0.1, 0.2, 0.3];
        cache.set("hash1".to_string(), vector.clone());

        let retrieved = cache.get("hash1").unwrap();
        assert_eq!(retrieved, vector);
    }

    #[test]
    fn test_embeddings_cache_miss() {
        let cache = EmbeddingsCache::new();
        assert!(cache.get("nonexistent").is_none());
    }

    #[test]
    fn test_embeddings_cache_clear() {
        let cache = EmbeddingsCache::new();
        cache.set("hash1".to_string(), vec![0.1, 0.2]);
        assert_eq!(cache.size(), 1);

        cache.clear();
        assert_eq!(cache.size(), 0);
    }

    #[test]
    fn test_summary_cache_set_and_get() {
        let cache = SummaryCache::new();
        cache.set(
            "hash1".to_string(),
            "This is a summary".to_string(),
            100,
            25,
        );

        let (summary, tokens) = cache.get("hash1").unwrap();
        assert_eq!(summary, "This is a summary");
        assert_eq!(tokens, 25);
    }

    #[test]
    fn test_summary_cache_tokens_saved() {
        let cache = SummaryCache::new();
        cache.set("hash1".to_string(), "summary1".to_string(), 100, 25);
        cache.set("hash2".to_string(), "summary2".to_string(), 80, 20);

        let saved = cache.total_tokens_saved();
        assert_eq!(saved, 135); // (100-25) + (80-20)
    }
}
