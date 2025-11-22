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
            (Ok(canonical_path), Ok(canonical_root)) => canonical_path.starts_with(&canonical_root),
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
        self.path_cache
            .insert(path.to_path_buf(), normalized.clone());
        normalized
    }
}
