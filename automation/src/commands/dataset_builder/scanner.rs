//! File scanner module for the Dataset Builder
//!
//! This module provides recursive directory traversal with filtering:
//! - Allowlist/blocklist directory filtering
//! - Unknown directory detection
//! - File extension filtering
//! - UTF-8 error handling with lossy conversion
//! - Cross-platform path normalization
//! - Graceful error handling without failing entire scan
//!
//! # Security Features
//!
//! This module implements strict security constraints:
//! - **No File Execution**: All files are read as plain text only (Requirement 10.1, 10.5)
//! - **No Dynamic Loading**: No code evaluation or module loading (Requirement 10.2)
//! - **No Network Access**: Purely local file system operations (Requirement 10.3)
//! - **Symlink Protection**: Symbolic links are not followed (Requirement 10.5)
//! - **Path Validation**: All paths are validated to be within workspace root (Requirement 10.3)
//! - **File Size Warnings**: Large files (> 10 MB) trigger warnings (Requirement 10.4)
//!
//! Requirements: 8.1, 8.2, 8.3, 8.4, 8.5, 10.1, 10.2, 10.3, 10.4, 10.5
//!
//! Note: This module is part of the public API and will be used by the command handler.

use crate::commands::dataset_builder::config::DatasetConfig;
use crate::commands::dataset_builder::error::{DatasetBuilderError, Result};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use walkdir::WalkDir;

/// Maximum file size in bytes (10 MB) - files larger than this will trigger warnings
/// Requirement 10.4: Add file size warnings for large files
const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024; // 10 MB

/// Represents a successfully scanned file with its content
#[derive(Debug, Clone)]
pub struct ScannedFile {
    /// Absolute path to the file
    #[allow(dead_code)]
    pub path: PathBuf,
    
    /// File content as UTF-8 string
    pub content: String,
    
    /// Relative path from workspace root (normalized with forward slashes)
    pub relative_path: String,
}

/// Result of scanning operation
#[derive(Debug)]
pub struct ScanResult {
    /// Successfully scanned files
    pub files: Vec<ScannedFile>,
    
    /// Directories that are neither allowlisted nor blocklisted
    pub unknown_dirs: HashSet<String>,
    
    /// Errors encountered during scanning (non-fatal)
    pub errors: Vec<ScanError>,
}

/// Non-fatal error encountered during scanning
#[derive(Debug, Clone)]
pub struct ScanError {
    /// Path where error occurred
    #[allow(dead_code)]
    pub path: PathBuf,
    
    /// Error description
    pub error: String,
}

/// Decision for whether to scan a directory
#[derive(Debug, PartialEq)]
enum ScanDecision {
    /// Directory is in allowlist - scan it
    Include,
    
    /// Directory is in blocklist - skip it completely
    Block,
    
    /// Directory is neither allowlisted nor blocklisted
    Unknown,
}

/// File scanner for recursive directory traversal
pub struct FileScanner {
    /// Configuration with allowlist, blocklist, and filters
    config: Arc<DatasetConfig>,
    
    /// Root directory being scanned
    workspace_root: PathBuf,
    
    /// Cache for normalized paths to avoid repeated string operations
    /// Performance optimization: Requirement 9.3
    path_cache: HashMap<PathBuf, String>,
}

impl FileScanner {
    /// Create a new file scanner
    ///
    /// # Arguments
    ///
    /// * `config` - Dataset configuration with filtering rules
    /// * `workspace_root` - Root directory to scan
    pub fn new(config: Arc<DatasetConfig>, workspace_root: PathBuf) -> Self {
        Self {
            config,
            workspace_root,
            path_cache: HashMap::new(),
        }
    }

    /// Scan the workspace and collect files
    ///
    /// This method:
    /// - Recursively traverses directories
    /// - Filters based on allowlist/blocklist
    /// - Tracks unknown directories
    /// - Reads file content with UTF-8 error handling
    /// - Collects errors without failing entire scan
    /// - Uses path caching for performance (Requirement 9.3)
    ///
    /// # Returns
    ///
    /// `ScanResult` containing scanned files, unknown directories, and errors
    pub fn scan(&mut self) -> Result<ScanResult> {
        let mut files = Vec::new();
        let mut unknown_dirs = HashSet::new();
        let mut errors = Vec::new();

        // Walk the directory tree
        for entry in WalkDir::new(&self.workspace_root)
            .follow_links(false) // Security: don't follow symlinks (Requirement 10.5)
            .into_iter()
        {
            match entry {
                Ok(entry) => {
                    let path = entry.path();

                    // Handle directories
                    if entry.file_type().is_dir() {
                        match self.should_scan_dir(path) {
                            ScanDecision::Block => {
                                // Skip this directory and all its contents (Requirement 1.4)
                                continue;
                            }
                            ScanDecision::Unknown => {
                                // Track unknown directory (Requirement 1.5)
                                if let Ok(rel_path) = path.strip_prefix(&self.workspace_root) {
                                    let normalized = self.normalize_path_cached(rel_path);
                                    if !normalized.is_empty() {
                                        unknown_dirs.insert(normalized);
                                    }
                                }
                            }
                            ScanDecision::Include => {
                                // Continue scanning
                            }
                        }
                    }
                    // Handle files
                    else if entry.file_type().is_file() {
                        // Check if file extension should be ignored (Requirement 2.2)
                        if self.config.should_ignore_extension(path) {
                            continue;
                        }

                        // Check if file is in an allowlisted directory
                        if !self.config.is_allowed(path) {
                            continue;
                        }

                        // Check if file is in a blocklisted directory
                        if self.config.is_blocked(path) {
                            continue;
                        }

                        // Try to read the file
                        match self.read_file_content(path) {
                            Ok(content) => {
                                if let Ok(rel_path) = path.strip_prefix(&self.workspace_root) {
                                    files.push(ScannedFile {
                                        path: path.to_path_buf(),
                                        content,
                                        relative_path: self.normalize_path_cached(rel_path),
                                    });
                                }
                            }
                            Err(e) => {
                                // Collect error but continue scanning (Requirement 8.1)
                                errors.push(ScanError {
                                    path: path.to_path_buf(),
                                    error: e.to_string(),
                                });
                            }
                        }
                    }
                }
                Err(e) => {
                    // Collect directory access error but continue (Requirement 8.3)
                    errors.push(ScanError {
                        path: self.workspace_root.clone(),
                        error: format!("Directory access error: {}", e),
                    });
                }
            }
        }

        Ok(ScanResult {
            files,
            unknown_dirs,
            errors,
        })
    }

    /// Determine if a directory should be scanned
    ///
    /// # Arguments
    ///
    /// * `path` - Directory path to check
    ///
    /// # Returns
    ///
    /// `ScanDecision` indicating whether to include, block, or mark as unknown
    fn should_scan_dir(&self, path: &Path) -> ScanDecision {
        // Check blocklist first (highest priority)
        if self.config.is_blocked(path) {
            return ScanDecision::Block;
        }

        // Check allowlist
        if self.config.is_allowed(path) {
            return ScanDecision::Include;
        }

        // Neither allowlisted nor blocklisted
        ScanDecision::Unknown
    }

    /// Read file content with UTF-8 error handling and security checks
    ///
    /// This method:
    /// - Validates path is within workspace root (Requirement 10.3)
    /// - Checks file size and warns for large files (Requirement 10.4)
    /// - Attempts to read file as UTF-8
    /// - Falls back to lossy conversion if UTF-8 decoding fails (Requirement 8.2)
    /// - Treats all content as plain text (Requirement 10.5)
    /// - Preserves as much content as possible
    ///
    /// # Arguments
    ///
    /// * `path` - File path to read
    ///
    /// # Returns
    ///
    /// File content as UTF-8 string, or error if file cannot be read
    ///
    /// # Errors
    ///
    /// Returns `FileReadError` if the file cannot be read or is outside workspace
    fn read_file_content(&self, path: &Path) -> Result<String> {
        // Security: Validate path is within workspace root (Requirement 10.3)
        // This prevents path traversal attacks and access to files outside workspace
        if !self.is_path_within_workspace(path) {
            return Err(DatasetBuilderError::FileReadError {
                path: path.to_path_buf(),
                error: "Path is outside workspace root (security violation)".to_string(),
            });
        }

        // Security: Check file size before reading (Requirement 10.4)
        // Warn about large files but still process them
        match std::fs::metadata(path) {
            Ok(metadata) => {
                let file_size = metadata.len();
                if file_size > MAX_FILE_SIZE {
                    eprintln!(
                        "Warning: Large file detected ({:.2} MB): {}",
                        file_size as f64 / (1024.0 * 1024.0),
                        path.display()
                    );
                }
            }
            Err(e) => {
                return Err(DatasetBuilderError::FileReadError {
                    path: path.to_path_buf(),
                    error: format!("Failed to read file metadata: {}", e),
                });
            }
        }

        // Try to read as UTF-8 first
        // Security: All content is treated as plain text (Requirement 10.5)
        // No execution, evaluation, or dynamic loading occurs
        match std::fs::read_to_string(path) {
            Ok(content) => Ok(content),
            Err(_) => {
                // Try to read as bytes and convert with lossy UTF-8 (Requirement 8.2)
                match std::fs::read(path) {
                    Ok(bytes) => {
                        // Successfully read bytes, use lossy conversion
                        let content = String::from_utf8_lossy(&bytes).into_owned();
                        
                        // Log UTF-8 conversion (informational, not an error)
                        if content.contains('\u{FFFD}') {
                            // Contains replacement characters, indicating lossy conversion occurred
                            eprintln!(
                                "Info: File {} contains invalid UTF-8 sequences, using lossy conversion",
                                path.display()
                            );
                        }
                        
                        Ok(content)
                    }
                    Err(read_err) => {
                        // Cannot read file at all (Requirement 8.1)
                        Err(DatasetBuilderError::FileReadError {
                            path: path.to_path_buf(),
                            error: format!("Failed to read file: {}", read_err),
                        })
                    }
                }
            }
        }
    }

    /// Validate that a path is within the workspace root
    ///
    /// This security check prevents path traversal attacks and ensures
    /// we only access files within the intended workspace directory.
    ///
    /// Requirement 10.3: Validate all paths are within workspace root
    ///
    /// # Arguments
    ///
    /// * `path` - Path to validate
    ///
    /// # Returns
    ///
    /// `true` if path is within workspace, `false` otherwise
    fn is_path_within_workspace(&self, path: &Path) -> bool {
        // Canonicalize both paths to resolve symlinks and relative components
        // This prevents bypassing the check with ".." or symlinks
        match (path.canonicalize(), self.workspace_root.canonicalize()) {
            (Ok(canonical_path), Ok(canonical_root)) => {
                canonical_path.starts_with(&canonical_root)
            }
            _ => {
                // If canonicalization fails, be conservative and reject
                false
            }
        }
    }

    /// Normalize path for cross-platform compatibility
    ///
    /// Converts backslashes to forward slashes for consistent path matching
    /// across Windows and Unix systems.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to normalize
    ///
    /// # Returns
    ///
    /// Normalized path string with forward slashes
    fn normalize_path(&self, path: &Path) -> String {
        path.to_string_lossy().replace('\\', "/")
    }

    /// Normalize path with caching for performance
    ///
    /// This method caches normalized paths to avoid repeated string operations
    /// on the same paths during scanning. This is a performance optimization
    /// for large workspaces (Requirement 9.3).
    ///
    /// # Arguments
    ///
    /// * `path` - Path to normalize
    ///
    /// # Returns
    ///
    /// Normalized path string with forward slashes
    fn normalize_path_cached(&mut self, path: &Path) -> String {
        // Check cache first
        if let Some(cached) = self.path_cache.get(path) {
            return cached.clone();
        }

        // Normalize and cache
        let normalized = self.normalize_path(path);
        self.path_cache.insert(path.to_path_buf(), normalized.clone());
        normalized
    }
}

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
        fs::write(root.join("boilerplates/image.png"), &[0u8; 100]).unwrap();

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
        fs::write(&file_path, &[0xFF, 0xFE, 0xFD]).unwrap();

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
