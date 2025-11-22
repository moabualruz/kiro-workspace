//! Boilerplate caching for performance optimization

use crate::infrastructure::boilerplate_management::{BoilerplateMetadata, BoilerplateResult};
use lru::LruCache;
use std::num::NonZeroUsize;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Boilerplate cache configuration
#[derive(Debug, Clone)]
pub struct BoilerplateCacheConfig {
    /// Maximum number of boilerplates to cache
    pub max_boilerplates: usize,
    /// Enable caching
    pub enabled: bool,
}

impl Default for BoilerplateCacheConfig {
    fn default() -> Self {
        BoilerplateCacheConfig {
            max_boilerplates: 100,
            enabled: true,
        }
    }
}

/// Boilerplate cache for performance optimization
pub struct BoilerplateCache {
    config: BoilerplateCacheConfig,
    cache: Arc<RwLock<LruCache<String, BoilerplateMetadata>>>,
}

impl BoilerplateCache {
    /// Create new boilerplate cache
    pub fn new(config: BoilerplateCacheConfig) -> Self {
        let max = NonZeroUsize::new(config.max_boilerplates)
            .unwrap_or(NonZeroUsize::new(100).unwrap());
        
        BoilerplateCache {
            config,
            cache: Arc::new(RwLock::new(LruCache::new(max))),
        }
    }

    /// Cache boilerplate metadata
    pub async fn cache(&self, metadata: BoilerplateMetadata) -> BoilerplateResult<()> {
        if !self.config.enabled {
            return Ok(());
        }

        let mut cache = self.cache.write().await;
        cache.put(metadata.id.clone(), metadata);
        Ok(())
    }

    /// Get cached boilerplate
    pub async fn get(&self, id: &str) -> Option<BoilerplateMetadata> {
        if !self.config.enabled {
            return None;
        }

        let mut cache = self.cache.write().await;
        cache.get(id).cloned()
    }

    /// Invalidate cache entry
    pub async fn invalidate(&self, id: &str) {
        let mut cache = self.cache.write().await;
        cache.pop(id);
    }

    /// Clear all cache entries
    pub async fn clear(&self) {
        let mut cache = self.cache.write().await;
        cache.clear();
    }

    /// Get cache size
    pub async fn size(&self) -> usize {
        let cache = self.cache.read().await;
        cache.len()
    }
}

