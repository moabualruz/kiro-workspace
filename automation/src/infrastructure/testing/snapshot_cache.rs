//! Snapshot caching for performance optimization
//!
//! This module provides in-memory caching of parsed snapshots to reduce I/O overhead
//! and improve test performance. The cache automatically invalidates entries when
//! snapshot files are modified.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

/// Cache entry containing snapshot content and metadata
#[derive(Debug, Clone)]
struct CacheEntry {
    /// The cached snapshot content
    content: String,
    /// File modification time when cached
    modified_time: SystemTime,
    /// Number of times this entry was accessed
    hit_count: u64,
}

/// In-memory snapshot cache with automatic invalidation
///
/// This cache stores parsed snapshot content in memory to avoid repeated disk I/O.
/// Cache entries are automatically invalidated when the underlying snapshot file
/// is modified, ensuring consistency.
///
/// # Examples
///
/// ```ignore
/// use automation::testing::SnapshotCache;
/// use std::path::Path;
///
/// let cache = SnapshotCache::new();
/// let snapshot = cache.get_or_load(Path::new("tests/snapshots/test.snap"))?;
/// ```
pub struct SnapshotCache {
    /// In-memory cache mapping file paths to cached entries
    cache: Mutex<HashMap<PathBuf, CacheEntry>>,
    /// Maximum number of entries to keep in cache
    max_entries: usize,
}

impl SnapshotCache {
    /// Create a new snapshot cache with default settings
    ///
    /// Default maximum entries: 1000
    pub fn new() -> Self {
        Self::with_capacity(1000)
    }

    /// Create a new snapshot cache with specified capacity
    ///
    /// # Arguments
    ///
    /// * `max_entries` - Maximum number of entries to keep in cache
    pub fn with_capacity(max_entries: usize) -> Self {
        Self {
            cache: Mutex::new(HashMap::new()),
            max_entries,
        }
    }

    /// Get a snapshot from cache or load it from disk
    ///
    /// If the snapshot is in cache and the file hasn't been modified, returns
    /// the cached content. Otherwise, loads from disk and updates the cache.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the snapshot file
    ///
    /// # Returns
    ///
    /// The snapshot content as a string
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be read
    pub fn get_or_load(&self, path: &Path) -> std::io::Result<String> {
        let path = path.to_path_buf();

        // Check if file exists and get its modification time
        let metadata = std::fs::metadata(&path)?;
        let modified_time = metadata.modified()?;

        // Try to get from cache
        {
            if let Ok(mut cache) = self.cache.lock() {
                if let Some(entry) = cache.get_mut(&path) {
                    // Check if cache entry is still valid
                    if entry.modified_time == modified_time {
                        entry.hit_count += 1;
                        return Ok(entry.content.clone());
                    } else {
                        // File was modified, remove stale entry
                        cache.remove(&path);
                    }
                }
            }
        }

        // Load from disk
        let content = std::fs::read_to_string(&path)?;

        // Update cache
        {
            if let Ok(mut cache) = self.cache.lock() {
                // Evict least recently used entry if cache is full
                if cache.len() >= self.max_entries {
                    if let Some(lru_key) = cache
                        .iter()
                        .min_by_key(|(_, entry)| entry.hit_count)
                        .map(|(k, _)| k)
                        .cloned()
                    {
                        cache.remove(&lru_key);
                    }
                }

                cache.insert(
                    path,
                    CacheEntry {
                        content: content.clone(),
                        modified_time,
                        hit_count: 1,
                    },
                );
            }
        }

        Ok(content)
    }

    /// Clear all cached entries
    pub fn clear(&self) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.clear();
        }
    }

    /// Get cache statistics
    ///
    /// # Returns
    ///
    /// A tuple of (total_entries, total_hits)
    pub fn stats(&self) -> (usize, u64) {
        self.cache
            .lock()
            .map(|cache| {
                let total_entries = cache.len();
                let total_hits = cache.values().map(|e| e.hit_count).sum();
                (total_entries, total_hits)
            })
            .unwrap_or((0, 0))
    }

    /// Get the number of cached entries
    pub fn len(&self) -> usize {
        self.cache
            .lock()
            .map(|cache| cache.len())
            .unwrap_or(0)
    }

    /// Check if cache is empty
    pub fn is_empty(&self) -> bool {
        self.cache
            .lock()
            .map(|cache| cache.is_empty())
            .unwrap_or(true)
    }

    /// Invalidate a specific cache entry
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the snapshot file to invalidate
    pub fn invalidate(&self, path: &Path) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.remove(path);
        }
    }
}

impl Default for SnapshotCache {
    fn default() -> Self {
        Self::new()
    }
}
