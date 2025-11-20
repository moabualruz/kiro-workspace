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
            let mut cache = self.cache.lock().unwrap();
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

        // Load from disk
        let content = std::fs::read_to_string(&path)?;

        // Update cache
        {
            let mut cache = self.cache.lock().unwrap();

            // Evict least recently used entry if cache is full
            if cache.len() >= self.max_entries {
                if let Some(lru_key) = cache
                    .iter()
                    .min_by_key(|(_, entry)| entry.hit_count)
                    .map(|(k, _)| k.clone())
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

        Ok(content)
    }

    /// Clear all cached entries
    pub fn clear(&self) {
        self.cache.lock().unwrap().clear();
    }

    /// Get cache statistics
    ///
    /// # Returns
    ///
    /// A tuple of (total_entries, total_hits)
    pub fn stats(&self) -> (usize, u64) {
        let cache = self.cache.lock().unwrap();
        let total_entries = cache.len();
        let total_hits = cache.values().map(|e| e.hit_count).sum();
        (total_entries, total_hits)
    }

    /// Get the number of cached entries
    pub fn len(&self) -> usize {
        self.cache.lock().unwrap().len()
    }

    /// Check if cache is empty
    pub fn is_empty(&self) -> bool {
        self.cache.lock().unwrap().is_empty()
    }

    /// Invalidate a specific cache entry
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the snapshot file to invalidate
    pub fn invalidate(&self, path: &Path) {
        self.cache.lock().unwrap().remove(path);
    }
}

impl Default for SnapshotCache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::NamedTempFile;
    use std::io::Write;

    #[test]
    fn test_snapshot_cache_creation() {
        let cache = SnapshotCache::new();
        assert!(cache.is_empty());
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn test_snapshot_cache_with_capacity() {
        let cache = SnapshotCache::with_capacity(100);
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn test_snapshot_cache_load_and_cache() {
        let cache = SnapshotCache::new();
        
        // Create a temporary file
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test snapshot content").expect("Failed to write to temp file");
        let path = temp_file.path();

        // First load - should read from disk
        let content1 = cache.get_or_load(path).expect("Failed to load snapshot");
        assert!(content1.contains("Test snapshot content"));
        assert_eq!(cache.len(), 1);

        // Second load - should come from cache
        let content2 = cache.get_or_load(path).expect("Failed to load snapshot");
        assert_eq!(content1, content2);
        assert_eq!(cache.len(), 1);

        // Verify cache stats
        let (entries, hits) = cache.stats();
        assert_eq!(entries, 1);
        assert_eq!(hits, 2); // 1 from first load + 1 from second load
    }

    #[test]
    fn test_snapshot_cache_invalidation_on_modification() {
        let cache = SnapshotCache::new();
        
        // Create a temporary file
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Original content").expect("Failed to write to temp file");
        let path = temp_file.path();

        // Load original content
        let content1 = cache.get_or_load(path).expect("Failed to load snapshot");
        assert!(content1.contains("Original content"));

        // Modify the file
        std::thread::sleep(std::time::Duration::from_millis(10)); // Ensure time difference
        fs::write(path, "Modified content").expect("Failed to write modified content");

        // Load again - should detect modification and reload
        let content2 = cache.get_or_load(path).expect("Failed to load snapshot");
        assert!(content2.contains("Modified content"));
        assert!(!content2.contains("Original content"));
    }

    #[test]
    fn test_snapshot_cache_clear() {
        let cache = SnapshotCache::new();
        
        // Create a temporary file
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content").expect("Failed to write to temp file");
        let path = temp_file.path();

        // Load into cache
        cache.get_or_load(path).expect("Failed to load snapshot");
        assert_eq!(cache.len(), 1);

        // Clear cache
        cache.clear();
        assert_eq!(cache.len(), 0);
        assert!(cache.is_empty());
    }

    #[test]
    fn test_snapshot_cache_invalidate() {
        let cache = SnapshotCache::new();
        
        // Create a temporary file
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content").expect("Failed to write to temp file");
        let path = temp_file.path();

        // Load into cache
        cache.get_or_load(path).expect("Failed to load snapshot");
        assert_eq!(cache.len(), 1);

        // Invalidate specific entry
        cache.invalidate(path);
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn test_snapshot_cache_capacity_limit() {
        let cache = SnapshotCache::with_capacity(2);
        
        // Create three temporary files
        let mut temp_file1 = NamedTempFile::new().expect("Failed to create temp file 1");
        writeln!(temp_file1, "Content 1").expect("Failed to write to temp file 1");
        let path1 = temp_file1.path().to_path_buf();

        let mut temp_file2 = NamedTempFile::new().expect("Failed to create temp file 2");
        writeln!(temp_file2, "Content 2").expect("Failed to write to temp file 2");
        let path2 = temp_file2.path().to_path_buf();

        let mut temp_file3 = NamedTempFile::new().expect("Failed to create temp file 3");
        writeln!(temp_file3, "Content 3").expect("Failed to write to temp file 3");
        let path3 = temp_file3.path().to_path_buf();

        // Load all three - third should evict first (LRU)
        cache.get_or_load(&path1).expect("Failed to load snapshot 1");
        cache.get_or_load(&path2).expect("Failed to load snapshot 2");
        cache.get_or_load(&path3).expect("Failed to load snapshot 3");

        // Cache should have at most 2 entries
        assert!(cache.len() <= 2);
    }

    #[test]
    fn test_snapshot_cache_stats() {
        let cache = SnapshotCache::new();
        
        // Create a temporary file
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content").expect("Failed to write to temp file");
        let path = temp_file.path();

        // Load multiple times
        cache.get_or_load(path).expect("Failed to load snapshot");
        cache.get_or_load(path).expect("Failed to load snapshot");
        cache.get_or_load(path).expect("Failed to load snapshot");

        let (entries, hits) = cache.stats();
        assert_eq!(entries, 1);
        assert_eq!(hits, 3);
    }

    #[test]
    fn test_snapshot_cache_nonexistent_file() {
        let cache = SnapshotCache::new();
        let path = Path::new("/nonexistent/path/to/snapshot.snap");

        let result = cache.get_or_load(path);
        assert!(result.is_err());
    }
}
