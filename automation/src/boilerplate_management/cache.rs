//! Boilerplate caching for performance optimization

use crate::boilerplate_management::{BoilerplateMetadata, BoilerplateResult};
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

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cache_boilerplate() {
        let cache = BoilerplateCache::new(BoilerplateCacheConfig::default());
        let metadata = BoilerplateMetadata {
            id: "test-1".to_string(),
            name: "Test".to_string(),
            description: "Test boilerplate".to_string(),
            version: "1.0.0".to_string(),
            technology_stack: crate::boilerplate_management::TechnologyStack {
                language: "Rust".to_string(),
                framework: "Axum".to_string(),
                runtime: "Tokio".to_string(),
                package_manager: "Cargo".to_string(),
            },
            included_features: vec![],
            enterprise_features: vec![],
            documentation_url: "https://example.com".to_string(),
            path: "/path".to_string(),
        };

        cache.cache(metadata.clone()).await.unwrap();
        let cached = cache.get("test-1").await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().id, "test-1");
    }

    #[tokio::test]
    async fn test_cache_disabled() {
        let config = BoilerplateCacheConfig {
            enabled: false,
            ..Default::default()
        };
        let cache = BoilerplateCache::new(config);
        let metadata = BoilerplateMetadata {
            id: "test-1".to_string(),
            name: "Test".to_string(),
            description: "Test boilerplate".to_string(),
            version: "1.0.0".to_string(),
            technology_stack: crate::boilerplate_management::TechnologyStack {
                language: "Rust".to_string(),
                framework: "Axum".to_string(),
                runtime: "Tokio".to_string(),
                package_manager: "Cargo".to_string(),
            },
            included_features: vec![],
            enterprise_features: vec![],
            documentation_url: "https://example.com".to_string(),
            path: "/path".to_string(),
        };

        cache.cache(metadata).await.unwrap();
        assert!(cache.get("test-1").await.is_none());
    }
}
