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

