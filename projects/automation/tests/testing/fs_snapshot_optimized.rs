#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::{NamedTempFile, TempDir};
    use std::io::Write;

    #[test]
    fn test_hash_file_streaming() {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content for hashing").expect("Failed to write to temp file");
        let path = temp_file.path();

        let hash = hash_file_streaming(path).expect("Failed to hash file");
        assert!(!hash.is_empty());
        assert_eq!(hash.len(), 64); // SHA256 hex is 64 characters
    }

    #[test]
    fn test_hash_file_streaming_consistency() {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Consistent content").expect("Failed to write to temp file");
        let path = temp_file.path();

        let hash1 = hash_file_streaming(path).expect("Failed to hash file");
        let hash2 = hash_file_streaming(path).expect("Failed to hash file");
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_is_text_file_optimized() {
        assert!(is_text_file_optimized(Path::new("test.rs")));
        assert!(is_text_file_optimized(Path::new("config.json")));
        assert!(is_text_file_optimized(Path::new("README.md")));
        assert!(!is_text_file_optimized(Path::new("image.png")));
        assert!(!is_text_file_optimized(Path::new("binary.bin")));
    }

    #[test]
    fn test_read_file_optimized() {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content").expect("Failed to write to temp file");
        let path = temp_file.path();

        let content = read_file_optimized(path, 1024).expect("Failed to read file");
        assert!(!content.is_empty());
    }

    #[test]
    fn test_read_file_optimized_size_limit() {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content").expect("Failed to write to temp file");
        let path = temp_file.path();

        // Try to read with very small limit
        let result = read_file_optimized(path, 1);
        assert!(result.is_err());
    }

    #[test]
    fn test_collect_dir_entries() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let root = temp_dir.path();

        // Create some test files
        fs::write(root.join("file1.txt"), "content1").expect("Failed to write file1");
        fs::write(root.join("file2.txt"), "content2").expect("Failed to write file2");
        fs::create_dir(root.join("subdir")).expect("Failed to create subdir");

        let entries = collect_dir_entries(root).expect("Failed to collect entries");
        assert_eq!(entries.len(), 3);

        // Verify entries are sorted
        let mut sorted_entries = entries.clone();
        sorted_entries.sort();
        assert_eq!(entries, sorted_entries);
    }

    #[test]
    fn test_file_metadata_optimized() {
        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        writeln!(temp_file, "Test content").expect("Failed to write to temp file");
        let path = temp_file.path();

        let metadata = FileMetadataOptimized::from_path(path).expect("Failed to get metadata");
        assert!(metadata.is_file);
        assert!(!metadata.is_dir);
        assert!(metadata.size > 0);
    }

    #[test]
    fn test_snapshot_capture_config_default() {
        let config = SnapshotCaptureConfig::default();
        assert_eq!(config.max_memory_file_size, 1024 * 1024);
        assert!(config.validate);
        assert_eq!(config.batch_size, 100);
    }
}

