//! Template caching system
//!
//! Provides in-memory caching of templates with versioning support.

use crate::infrastructure::generation::template::Template;
use crate::infrastructure::generation::{GenerationError, GenerationResult};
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
            .map(|(key, _)| key)
            .cloned()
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

    // Use iterator-based approach with modern Rust patterns
    (0..3)
        .find_map(|i| {
            let p1 = parts1.get(i).copied().unwrap_or(0);
            let p2 = parts2.get(i).copied().unwrap_or(0);
            match p1.cmp(&p2) {
                std::cmp::Ordering::Greater => Some(1),
                std::cmp::Ordering::Less => Some(-1),
                std::cmp::Ordering::Equal => None,
            }
        })
        .unwrap_or(0)
}
