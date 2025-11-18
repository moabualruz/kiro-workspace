//! Template caching system
//!
//! Provides in-memory caching of templates with versioning support.

use crate::generation::template::Template;
use crate::generation::{GenerationError, GenerationResult};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Template cache entry with metadata
#[derive(Debug, Clone)]
struct CacheEntry {
    /// Cached template
    template: Template,

    /// Cache timestamp (for TTL tracking)
    timestamp: std::time::SystemTime,

    /// Hit count for statistics
    hit_count: u64,
}

/// In-memory template cache with versioning support
pub struct TemplateCache {
    /// Cache storage: key is "name:version"
    cache: Arc<RwLock<HashMap<String, CacheEntry>>>,

    /// Maximum cache size (0 = unlimited)
    max_size: usize,

    /// Cache statistics
    stats: Arc<RwLock<CacheStats>>,
}

/// Cache statistics
#[derive(Debug, Clone, Default)]
pub struct CacheStats {
    /// Total cache hits
    pub hits: u64,

    /// Total cache misses
    pub misses: u64,

    /// Total evictions
    pub evictions: u64,

    /// Current cache size
    pub size: usize,
}

impl CacheStats {
    /// Get hit rate as percentage
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            0.0
        } else {
            (self.hits as f64 / total as f64) * 100.0
        }
    }
}

impl TemplateCache {
    /// Create new template cache
    pub fn new() -> Self {
        TemplateCache {
            cache: Arc::new(RwLock::new(HashMap::new())),
            max_size: 0, // unlimited
            stats: Arc::new(RwLock::new(CacheStats::default())),
        }
    }

    /// Create new template cache with size limit
    pub fn with_max_size(max_size: usize) -> Self {
        TemplateCache {
            cache: Arc::new(RwLock::new(HashMap::new())),
            max_size,
            stats: Arc::new(RwLock::new(CacheStats::default())),
        }
    }

    /// Get template from cache
    pub fn get(&self, name: &str, version: &str) -> GenerationResult<Option<Template>> {
        let key = format!("{}:{}", name, version);
        let mut cache = self
            .cache
            .write()
            .map_err(|e| GenerationError::internal(format!("Cache lock error: {}", e)))?;

        if let Some(entry) = cache.get_mut(&key) {
            entry.hit_count += 1;
            let mut stats = self
                .stats
                .write()
                .map_err(|e| GenerationError::internal(format!("Stats lock error: {}", e)))?;
            stats.hits += 1;
            Ok(Some(entry.template.clone()))
        } else {
            let mut stats = self
                .stats
                .write()
                .map_err(|e| GenerationError::internal(format!("Stats lock error: {}", e)))?;
            stats.misses += 1;
            Ok(None)
        }
    }

    /// Get template by name (latest version)
    pub fn get_latest(&self, name: &str) -> GenerationResult<Option<Template>> {
        let cache = self
            .cache
            .read()
            .map_err(|e| GenerationError::internal(format!("Cache lock error: {}", e)))?;

        let mut latest: Option<(String, &CacheEntry)> = None;

        for (key, entry) in cache.iter() {
            if key.starts_with(&format!("{}:", name)) {
                if let Some((_, latest_entry)) = &latest {
                    if compare_versions(&entry.template.version, &latest_entry.template.version) > 0
                    {
                        latest = Some((key.clone(), entry));
                    }
                } else {
                    latest = Some((key.clone(), entry));
                }
            }
        }

        if let Some((_, entry)) = latest {
            let mut stats = self
                .stats
                .write()
                .map_err(|e| GenerationError::internal(format!("Stats lock error: {}", e)))?;
            stats.hits += 1;
            Ok(Some(entry.template.clone()))
        } else {
            let mut stats = self
                .stats
                .write()
                .map_err(|e| GenerationError::internal(format!("Stats lock error: {}", e)))?;
            stats.misses += 1;
            Ok(None)
        }
    }

    /// Put template in cache
    pub fn put(&self, template: Template) -> GenerationResult<()> {
        let key = format!("{}:{}", template.name, template.version);
        let mut cache = self
            .cache
            .write()
            .map_err(|e| GenerationError::internal(format!("Cache lock error: {}", e)))?;

        // Check size limit
        if self.max_size > 0 && cache.len() >= self.max_size && !cache.contains_key(&key) {
            // Evict least recently used entry
            if let Some(lru_key) = Self::find_lru(&cache) {
                cache.remove(&lru_key);
                let mut stats = self
                    .stats
                    .write()
                    .map_err(|e| GenerationError::internal(format!("Stats lock error: {}", e)))?;
                stats.evictions += 1;
            }
        }

        cache.insert(
            key,
            CacheEntry {
                template,
                timestamp: std::time::SystemTime::now(),
                hit_count: 0,
            },
        );

        let mut stats = self
            .stats
            .write()
            .map_err(|e| GenerationError::internal(format!("Stats lock error: {}", e)))?;
        stats.size = cache.len();

        Ok(())
    }

    /// Invalidate template in cache
    pub fn invalidate(&self, name: &str, version: &str) -> GenerationResult<()> {
        let key = format!("{}:{}", name, version);
        let mut cache = self
            .cache
            .write()
            .map_err(|e| GenerationError::internal(format!("Cache lock error: {}", e)))?;

        cache.remove(&key);

        let mut stats = self
            .stats
            .write()
            .map_err(|e| GenerationError::internal(format!("Stats lock error: {}", e)))?;
        stats.size = cache.len();

        Ok(())
    }

    /// Invalidate all versions of a template
    pub fn invalidate_all(&self, name: &str) -> GenerationResult<()> {
        let mut cache = self
            .cache
            .write()
            .map_err(|e| GenerationError::internal(format!("Cache lock error: {}", e)))?;

        let keys_to_remove: Vec<String> = cache
            .keys()
            .filter(|k| k.starts_with(&format!("{}:", name)))
            .cloned()
            .collect();

        for key in keys_to_remove {
            cache.remove(&key);
        }

        let mut stats = self
            .stats
            .write()
            .map_err(|e| GenerationError::internal(format!("Stats lock error: {}", e)))?;
        stats.size = cache.len();

        Ok(())
    }

    /// Clear entire cache
    pub fn clear(&self) -> GenerationResult<()> {
        let mut cache = self
            .cache
            .write()
            .map_err(|e| GenerationError::internal(format!("Cache lock error: {}", e)))?;
        cache.clear();

        let mut stats = self
            .stats
            .write()
            .map_err(|e| GenerationError::internal(format!("Stats lock error: {}", e)))?;
        stats.size = 0;

        Ok(())
    }

    /// Get cache statistics
    pub fn stats(&self) -> GenerationResult<CacheStats> {
        let stats = self
            .stats
            .read()
            .map_err(|e| GenerationError::internal(format!("Stats lock error: {}", e)))?;
        Ok(stats.clone())
    }

    /// Get cache size
    pub fn size(&self) -> GenerationResult<usize> {
        let cache = self
            .cache
            .read()
            .map_err(|e| GenerationError::internal(format!("Cache lock error: {}", e)))?;
        Ok(cache.len())
    }

    /// Find least recently used entry
    fn find_lru(cache: &HashMap<String, CacheEntry>) -> Option<String> {
        cache
            .iter()
            .min_by_key(|(_, entry)| (entry.hit_count, entry.timestamp))
            .map(|(key, _)| key.clone())
    }
}

impl Default for TemplateCache {
    fn default() -> Self {
        Self::new()
    }
}

/// Compare two semantic versions
/// Returns: 1 if v1 > v2, -1 if v1 < v2, 0 if equal
fn compare_versions(v1: &str, v2: &str) -> i32 {
    let parts1: Vec<u32> = v1.split('.').filter_map(|p| p.parse().ok()).collect();
    let parts2: Vec<u32> = v2.split('.').filter_map(|p| p.parse().ok()).collect();

    for i in 0..3 {
        let p1 = parts1.get(i).copied().unwrap_or(0);
        let p2 = parts2.get(i).copied().unwrap_or(0);

        if p1 > p2 {
            return 1;
        } else if p1 < p2 {
            return -1;
        }
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_put_and_get() {
        let cache = TemplateCache::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        cache.put(template.clone()).unwrap();
        let retrieved = cache.get("test", "1.0.0").unwrap();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().name, "test");
    }

    #[test]
    fn test_cache_miss() {
        let cache = TemplateCache::new();
        let retrieved = cache.get("nonexistent", "1.0.0").unwrap();
        assert!(retrieved.is_none());
    }

    #[test]
    fn test_cache_get_latest() {
        let cache = TemplateCache::new();
        cache
            .put(Template::new("test", "1.0.0", "v1", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test", "2.0.0", "v2", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test", "1.5.0", "v1.5", "greeting"))
            .unwrap();

        let latest = cache.get_latest("test").unwrap();
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().version, "2.0.0");
    }

    #[test]
    fn test_cache_invalidate() {
        let cache = TemplateCache::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        cache.put(template).unwrap();
        cache.invalidate("test", "1.0.0").unwrap();

        let retrieved = cache.get("test", "1.0.0").unwrap();
        assert!(retrieved.is_none());
    }

    #[test]
    fn test_cache_invalidate_all() {
        let cache = TemplateCache::new();
        cache
            .put(Template::new("test", "1.0.0", "v1", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test", "2.0.0", "v2", "greeting"))
            .unwrap();

        cache.invalidate_all("test").unwrap();

        assert!(cache.get("test", "1.0.0").unwrap().is_none());
        assert!(cache.get("test", "2.0.0").unwrap().is_none());
    }

    #[test]
    fn test_cache_clear() {
        let cache = TemplateCache::new();
        cache
            .put(Template::new("test1", "1.0.0", "v1", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test2", "1.0.0", "v2", "greeting"))
            .unwrap();

        cache.clear().unwrap();

        assert_eq!(cache.size().unwrap(), 0);
    }

    #[test]
    fn test_cache_stats() {
        let cache = TemplateCache::new();
        let template = Template::new("test", "1.0.0", "Hello {{name}}", "greeting");

        cache.put(template).unwrap();
        cache.get("test", "1.0.0").unwrap();
        cache.get("test", "1.0.0").unwrap();
        cache.get("missing", "1.0.0").unwrap();

        let stats = cache.stats().unwrap();
        assert_eq!(stats.hits, 2);
        assert_eq!(stats.misses, 1);
    }

    #[test]
    fn test_cache_size_limit() {
        let cache = TemplateCache::with_max_size(2);
        cache
            .put(Template::new("test1", "1.0.0", "v1", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test2", "1.0.0", "v2", "greeting"))
            .unwrap();
        cache
            .put(Template::new("test3", "1.0.0", "v3", "greeting"))
            .unwrap();

        assert_eq!(cache.size().unwrap(), 2);
        let stats = cache.stats().unwrap();
        assert_eq!(stats.evictions, 1);
    }
}
