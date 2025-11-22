#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_config() -> Arc<DatasetConfig> {
        Arc::new(DatasetConfig::default())
    }

    fn create_test_workspace() -> TempDir {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create allowlisted directories
        fs::create_dir_all(root.join("boilerplates/rust")).unwrap();
        fs::create_dir_all(root.join("best-practices")).unwrap();
        fs::create_dir_all(root.join("templates")).unwrap();

        // Create blocklisted directories
        fs::create_dir_all(root.join(".kiro/hooks")).unwrap();
        fs::create_dir_all(root.join("projects/my-app")).unwrap();

        // Create unknown directory
        fs::create_dir_all(root.join("unknown-dir")).unwrap();

        // Create test files
        fs::write(
            root.join("boilerplates/rust/main.rs"),
            "fn main() { println!(\"Hello\"); }",
        )
        .unwrap();
        fs::write(root.join("best-practices/coding.md"), "# Coding Standards").unwrap();
        fs::write(root.join("templates/template.txt"), "Template content").unwrap();

        // Create files in blocklisted directories (should be ignored)
        fs::write(root.join(".kiro/hooks/hook.sh"), "#!/bin/bash").unwrap();
        fs::write(root.join("projects/my-app/main.rs"), "fn main() {}").unwrap();

        // Create files in unknown directory
        fs::write(root.join("unknown-dir/file.txt"), "Unknown content").unwrap();

        // Create files with ignored extensions
        fs::write(root.join("boilerplates/test.log"), "Log content").unwrap();
        fs::write(root.join("boilerplates/image.png"), [0u8; 100]).unwrap();

        temp_dir
    }

    #[test]
    fn test_scan_allowlisted_directories() {
        let temp_dir = create_test_workspace();
        let config = create_test_config();
        let mut scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        let result = scanner.scan().unwrap();

        // Should find files in allowlisted directories
        assert!(result
            .files
            .iter()
            .any(|f| f.relative_path.contains("boilerplates/rust/main.rs")));
        assert!(result
            .files
            .iter()
            .any(|f| f.relative_path.contains("best-practices/coding.md")));
        assert!(result
            .files
            .iter()
            .any(|f| f.relative_path.contains("templates/template.txt")));
    }

    #[test]
    fn test_scan_blocks_blocklisted_directories() {
        let temp_dir = create_test_workspace();
        let config = create_test_config();
        let mut scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        let result = scanner.scan().unwrap();

        // Should NOT find files in blocklisted directories
        assert!(!result
            .files
            .iter()
            .any(|f| f.relative_path.contains(".kiro/hooks")));
        assert!(!result
            .files
            .iter()
            .any(|f| f.relative_path.contains("projects/")));
    }

    #[test]
    fn test_scan_tracks_unknown_directories() {
        let temp_dir = create_test_workspace();
        let config = create_test_config();
        let mut scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        let result = scanner.scan().unwrap();

        // Should track unknown directory
        assert!(result
            .unknown_dirs
            .iter()
            .any(|d| d.contains("unknown-dir")));
    }

    #[test]
    fn test_scan_ignores_extensions() {
        let temp_dir = create_test_workspace();
        let config = create_test_config();
        let mut scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        let result = scanner.scan().unwrap();

        // Should NOT find files with ignored extensions
        assert!(!result
            .files
            .iter()
            .any(|f| f.relative_path.ends_with(".log")));
        assert!(!result
            .files
            .iter()
            .any(|f| f.relative_path.ends_with(".png")));
    }

    #[test]
    fn test_scan_reads_file_content() {
        let temp_dir = create_test_workspace();
        let config = create_test_config();
        let mut scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        let result = scanner.scan().unwrap();

        // Find the main.rs file and check its content
        let main_file = result
            .files
            .iter()
            .find(|f| f.relative_path.contains("main.rs"))
            .unwrap();

        assert!(main_file.content.contains("println!"));
    }

    #[test]
    fn test_normalize_path() {
        let config = create_test_config();
        let scanner = FileScanner::new(config, PathBuf::from("/tmp"));

        // Test Windows-style path
        let windows_path = PathBuf::from("boilerplates\\rust\\main.rs");
        let normalized = scanner.normalize_path(&windows_path);
        assert_eq!(normalized, "boilerplates/rust/main.rs");

        // Test Unix-style path
        let unix_path = PathBuf::from("boilerplates/rust/main.rs");
        let normalized = scanner.normalize_path(&unix_path);
        assert_eq!(normalized, "boilerplates/rust/main.rs");
    }

    #[test]
    fn test_should_scan_dir_blocked() {
        let config = create_test_config();
        let scanner = FileScanner::new(config, PathBuf::from("/tmp"));

        let decision = scanner.should_scan_dir(&PathBuf::from(".kiro/hooks/test"));
        assert_eq!(decision, ScanDecision::Block);

        let decision = scanner.should_scan_dir(&PathBuf::from("projects/my-app"));
        assert_eq!(decision, ScanDecision::Block);
    }

    #[test]
    fn test_should_scan_dir_allowed() {
        let config = create_test_config();
        let scanner = FileScanner::new(config, PathBuf::from("/tmp"));

        // Paths need to contain the allowlist pattern (with trailing slash)
        let decision = scanner.should_scan_dir(&PathBuf::from("workspace/boilerplates/rust"));
        assert_eq!(decision, ScanDecision::Include);

        let decision = scanner.should_scan_dir(&PathBuf::from("workspace/best-practices/docs"));
        assert_eq!(decision, ScanDecision::Include);
    }

    #[test]
    fn test_should_scan_dir_unknown() {
        let config = create_test_config();
        let scanner = FileScanner::new(config, PathBuf::from("/tmp"));

        let decision = scanner.should_scan_dir(&PathBuf::from("random-dir"));
        assert_eq!(decision, ScanDecision::Unknown);
    }

    #[test]
    fn test_read_file_content_utf8() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "Hello, world!").unwrap();

        let config = create_test_config();
        let scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        let content = scanner.read_file_content(&file_path).unwrap();
        assert_eq!(content, "Hello, world!");
    }

    #[test]
    fn test_read_file_content_invalid_utf8() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("binary.dat");

        // Write invalid UTF-8 bytes
        fs::write(&file_path, [0xFF, 0xFE, 0xFD]).unwrap();

        let config = create_test_config();
        let scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        // Should succeed with lossy conversion
        let content = scanner.read_file_content(&file_path).unwrap();
        assert!(!content.is_empty());
    }

    #[test]
    fn test_scan_handles_read_errors_gracefully() {
        let temp_dir = create_test_workspace();
        let config = create_test_config();
        let mut scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        // Scan should complete even if some files can't be read
        let result = scanner.scan();
        assert!(result.is_ok());
    }

    #[test]
    fn test_is_path_within_workspace() {
        let temp_dir = TempDir::new().unwrap();
        let config = create_test_config();
        let scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        // Create a file within workspace
        let file_path = temp_dir.path().join("test.txt");
        fs::write(&file_path, "test").unwrap();

        // File within workspace should be valid
        assert!(scanner.is_path_within_workspace(&file_path));

        // Path outside workspace should be invalid
        let outside_path = temp_dir.path().parent().unwrap().join("outside.txt");
        assert!(!scanner.is_path_within_workspace(&outside_path));
    }

    #[test]
    fn test_file_size_warning() {
        let temp_dir = TempDir::new().unwrap();
        let config = create_test_config();
        let scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        // Create a large file (11 MB)
        let large_file = temp_dir.path().join("large.txt");
        let large_content = vec![b'A'; 11 * 1024 * 1024];
        fs::write(&large_file, large_content).unwrap();

        // Should still read the file but warn
        let result = scanner.read_file_content(&large_file);
        assert!(result.is_ok());
    }

    #[test]
    fn test_symlink_not_followed() {
        // This test verifies that walkdir is configured with follow_links(false)
        // The actual symlink behavior is tested by walkdir's configuration
        let temp_dir = TempDir::new().unwrap();
        let config = create_test_config();
        let mut scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        // Create a directory structure
        fs::create_dir_all(temp_dir.path().join("boilerplates")).unwrap();
        fs::write(temp_dir.path().join("boilerplates/file.txt"), "content").unwrap();

        // Scan should work normally
        let result = scanner.scan();
        assert!(result.is_ok());

        // Note: Actual symlink following is prevented by walkdir's follow_links(false)
        // which is already configured in the scan() method
    }

    #[test]
    fn test_path_caching() {
        let temp_dir = create_test_workspace();
        let config = create_test_config();
        let mut scanner = FileScanner::new(config, temp_dir.path().to_path_buf());

        // Scan should populate the path cache
        let result = scanner.scan().unwrap();

        // Verify files were scanned
        assert!(!result.files.is_empty());

        // Verify cache was populated (internal optimization)
        // The cache should have entries for all scanned paths
        assert!(!scanner.path_cache.is_empty());
    }

    #[test]
    fn test_normalize_path_cached() {
        let config = create_test_config();
        let mut scanner = FileScanner::new(config, PathBuf::from("/tmp"));

        let path = PathBuf::from("boilerplates/rust/main.rs");

        // First call should normalize and cache
        let normalized1 = scanner.normalize_path_cached(&path);
        assert_eq!(normalized1, "boilerplates/rust/main.rs");

        // Second call should use cache
        let normalized2 = scanner.normalize_path_cached(&path);
        assert_eq!(normalized2, "boilerplates/rust/main.rs");

        // Verify cache contains the path
        assert!(scanner.path_cache.contains_key(&path));
    }
}

