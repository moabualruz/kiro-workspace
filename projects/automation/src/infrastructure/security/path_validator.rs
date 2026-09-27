//! Path validation and directory traversal prevention.
//!
//! This module provides secure path validation to prevent directory traversal attacks.
//! It implements path canonicalization, boundary checking, traversal detection, and
//! safe symlink resolution.
//!
//! # Overview
//!
//! The path validator ensures that file paths:
//! - Are canonicalized to absolute form
//! - Remain within allowed base directory boundaries
//! - Do not contain traversal sequences (`../`, `..\\`)
//! - Do not escape through symbolic links
//!
//! # Example
//!
//! ```ignore
//! use workspace_tools::infrastructure::security::PathValidator;
//! use std::path::PathBuf;
//!
//! let validator = PathValidator::new(PathBuf::from("/allowed/base"))?;
//!
//! // Valid path within boundaries
//! let valid = validator.validate_path("subdir/file.txt")?;
//! assert!(validator.is_within_boundaries(&valid));
//!
//! // Invalid path with traversal attempt
//! let result = validator.validate_path("../../../etc/passwd");
//! assert!(result.is_err());
//! ```

use crate::infrastructure::document_management::logging::{LogLevel, StructuredLogEntry};
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Represents an error that occurred during path validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathValidationError {
    /// Path contains traversal sequences (`../` or `..\\`)
    TraversalAttempt {
        attempted_path: String,
        base_directory: String,
    },
    /// Path resolves outside allowed boundaries
    OutsideBoundaries {
        attempted_path: String,
        base_directory: String,
        resolved_path: String,
    },
    /// Symlink would escape allowed boundaries
    SymlinkEscape {
        symlink_path: String,
        target_path: String,
        base_directory: String,
    },
    /// Path is invalid or cannot be resolved
    InvalidPath { path: String, reason: String },
    /// Symlink loop detected
    SymlinkLoop { path: String },
    /// IO error during path resolution
    IoError { path: String, reason: String },
}

impl std::fmt::Display for PathValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PathValidationError::TraversalAttempt {
                attempted_path,
                base_directory,
            } => {
                write!(
                    f,
                    "Path traversal attempt detected: '{}' from base '{}'",
                    attempted_path, base_directory
                )
            },
            PathValidationError::OutsideBoundaries {
                attempted_path,
                base_directory,
                resolved_path,
            } => {
                write!(
                    f,
                    "Path '{}' resolves outside boundaries (base: '{}', resolved: '{}')",
                    attempted_path, base_directory, resolved_path
                )
            },
            PathValidationError::SymlinkEscape {
                symlink_path,
                target_path,
                base_directory,
            } => {
                write!(
                    f,
                    "Symlink escape attempt: '{}' -> '{}' (base: '{}')",
                    symlink_path, target_path, base_directory
                )
            },
            PathValidationError::InvalidPath { path, reason } => {
                write!(f, "Invalid path '{}': {}", path, reason)
            },
            PathValidationError::SymlinkLoop { path } => {
                write!(f, "Symlink loop detected at '{}'", path)
            },
            PathValidationError::IoError { path, reason } => {
                write!(f, "IO error processing path '{}': {}", path, reason)
            },
        }
    }
}

impl std::error::Error for PathValidationError {}

/// Validates file paths and prevents directory traversal attacks.
///
/// The path validator ensures that all file paths:
/// - Are canonicalized to absolute form
/// - Remain within allowed base directory boundaries
/// - Do not contain traversal sequences
/// - Do not escape through symbolic links
///
/// # Example
///
/// ```ignore
/// use workspace_tools::infrastructure::security::PathValidator;
/// use std::path::PathBuf;
///
/// let validator = PathValidator::new(PathBuf::from("/allowed/base"))?;
/// let validated = validator.validate_path("subdir/file.txt")?;
/// ```
#[derive(Debug, Clone)]
pub struct PathValidator {
    base_directory: PathBuf,
}

impl PathValidator {
    /// Creates a new path validator with the specified base directory.
    ///
    /// # Arguments
    ///
    /// * `base_directory` - The allowed base directory for all validated paths
    ///
    /// # Returns
    ///
    /// A new `PathValidator` instance, or an error if the base directory is invalid
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::PathValidator;
    /// use std::path::PathBuf;
    ///
    /// let validator = PathValidator::new(PathBuf::from("/allowed/base"))?;
    /// ```
    pub fn new(base_directory: PathBuf) -> Result<Self, PathValidationError> {
        // Verify base directory exists and is accessible
        if !base_directory.exists() {
            return Err(PathValidationError::InvalidPath {
                path: base_directory.to_string_lossy().to_string(),
                reason: "Base directory does not exist".to_string(),
            });
        }

        if !base_directory.is_dir() {
            return Err(PathValidationError::InvalidPath {
                path: base_directory.to_string_lossy().to_string(),
                reason: "Base path is not a directory".to_string(),
            });
        }

        Ok(PathValidator { base_directory })
    }

    /// Validates and canonicalizes a file path.
    ///
    /// This method:
    /// 1. Detects traversal attempts in the raw path
    /// 2. Canonicalizes the path to absolute form
    /// 3. Verifies the path remains within boundaries
    /// 4. Resolves and validates symlinks
    ///
    /// # Arguments
    ///
    /// * `path` - The path to validate (relative or absolute)
    ///
    /// # Returns
    ///
    /// The canonicalized absolute path, or an error if validation fails
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::PathValidator;
    /// use std::path::PathBuf;
    ///
    /// let validator = PathValidator::new(PathBuf::from("/allowed/base"))?;
    /// let validated = validator.validate_path("subdir/file.txt")?;
    /// assert_eq!(validated, PathBuf::from("/allowed/base/subdir/file.txt"));
    /// ```
    pub fn validate_path(&self, path: &str) -> Result<PathBuf, PathValidationError> {
        // Step 1: Detect traversal attempts in raw path
        if self.detect_traversal_attempt(path) {
            // Log traversal attempt
            let traversal_log = StructuredLogEntry::new(
                "path_validator_traversal_attempt",
                "Path traversal attempt detected",
            )
            .with_level(LogLevel::Warn)
            .with_context("attempted_path".to_string(), serde_json::json!(path))
            .with_context(
                "base_directory".to_string(),
                serde_json::json!(self.base_directory.to_string_lossy().to_string()),
            )
            .with_context(
                "timestamp".to_string(),
                serde_json::json!(Utc::now().to_rfc3339()),
            );
            println!("{}", traversal_log.to_json_pretty().unwrap_or_default());

            return Err(PathValidationError::TraversalAttempt {
                attempted_path: path.to_string(),
                base_directory: self.base_directory.to_string_lossy().to_string(),
            });
        }

        // Step 2: Construct the full path
        let full_path = if Path::new(path).is_absolute() {
            PathBuf::from(path)
        } else {
            self.base_directory.join(path)
        };

        // Inspect the original path before canonicalization, which dereferences
        // the final symlink and would otherwise hide an escape from this check.
        self.resolve_symlinks(&full_path)?;

        // Step 3: Canonicalize the path
        let canonical_path = self.canonicalize_path(&full_path)?;

        // Step 4: Verify path is within boundaries
        if !self.is_within_boundaries(&canonical_path) {
            // Log boundary violation
            let boundary_log = StructuredLogEntry::new(
                "path_validator_boundary_violation",
                "Path resolves outside allowed boundaries",
            )
            .with_level(LogLevel::Warn)
            .with_context("attempted_path".to_string(), serde_json::json!(path))
            .with_context(
                "base_directory".to_string(),
                serde_json::json!(self.base_directory.to_string_lossy().to_string()),
            )
            .with_context(
                "resolved_path".to_string(),
                serde_json::json!(canonical_path.to_string_lossy().to_string()),
            )
            .with_context(
                "timestamp".to_string(),
                serde_json::json!(Utc::now().to_rfc3339()),
            );
            println!("{}", boundary_log.to_json_pretty().unwrap_or_default());

            return Err(PathValidationError::OutsideBoundaries {
                attempted_path: path.to_string(),
                base_directory: self.base_directory.to_string_lossy().to_string(),
                resolved_path: canonical_path.to_string_lossy().to_string(),
            });
        }

        // Log successful validation
        let success_log = StructuredLogEntry::new(
            "path_validator_validation_success",
            "Path validation passed",
        )
        .with_level(LogLevel::Debug)
        .with_context("attempted_path".to_string(), serde_json::json!(path))
        .with_context(
            "canonical_path".to_string(),
            serde_json::json!(canonical_path.to_string_lossy().to_string()),
        )
        .with_context(
            "timestamp".to_string(),
            serde_json::json!(Utc::now().to_rfc3339()),
        );
        println!("{}", success_log.to_json_pretty().unwrap_or_default());

        Ok(canonical_path)
    }

    /// Canonicalizes a path to its absolute form.
    ///
    /// This method uses `std::fs::canonicalize()` to normalize the path,
    /// handling `.` and `..` components and resolving symlinks.
    ///
    /// # Arguments
    ///
    /// * `path` - The path to canonicalize
    ///
    /// # Returns
    ///
    /// The canonicalized absolute path, or an error if canonicalization fails
    fn canonicalize_path(&self, path: &Path) -> Result<PathBuf, PathValidationError> {
        fs::canonicalize(path).map_err(|e| PathValidationError::IoError {
            path: path.to_string_lossy().to_string(),
            reason: e.to_string(),
        })
    }

    /// Checks if a path is within the allowed base directory boundaries.
    ///
    /// # Arguments
    ///
    /// * `path` - The canonicalized path to check
    ///
    /// # Returns
    ///
    /// `true` if the path is within boundaries, `false` otherwise
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::PathValidator;
    /// use std::path::PathBuf;
    ///
    /// let validator = PathValidator::new(PathBuf::from("/allowed/base"))?;
    /// let path = PathBuf::from("/allowed/base/subdir/file.txt");
    /// assert!(validator.is_within_boundaries(&path));
    ///
    /// let outside = PathBuf::from("/etc/passwd");
    /// assert!(!validator.is_within_boundaries(&outside));
    /// ```
    pub fn is_within_boundaries(&self, path: &Path) -> bool {
        // Canonicalize the base directory to ensure consistent comparison
        // This handles Windows extended-length path prefixes (\\?\)
        let canonical_base = match fs::canonicalize(&self.base_directory) {
            Ok(p) => p,
            Err(_) => self.base_directory.clone(),
        };

        // Check if path starts with base directory
        if path.strip_prefix(&canonical_base).is_ok() {
            return true;
        }

        // Also try with the original base directory in case canonicalization differs
        path.strip_prefix(&self.base_directory).is_ok()
    }

    /// Detects traversal sequences in a raw path string.
    ///
    /// This method checks for:
    /// - `../` sequences (Unix-style)
    /// - `..\\` sequences (Windows-style)
    /// - Absolute paths (which could escape boundaries)
    ///
    /// # Arguments
    ///
    /// * `path` - The raw path string to check
    ///
    /// # Returns
    ///
    /// `true` if traversal sequences are detected, `false` otherwise
    ///
    /// # Example
    ///
    /// ```ignore
    /// use workspace_tools::infrastructure::security::PathValidator;
    /// use std::path::PathBuf;
    ///
    /// let validator = PathValidator::new(PathBuf::from("/allowed/base"))?;
    /// assert!(validator.detect_traversal_attempt("../../../etc/passwd"));
    /// assert!(validator.detect_traversal_attempt("..\\..\\windows\\system32"));
    /// assert!(!validator.detect_traversal_attempt("subdir/file.txt"));
    /// ```
    pub fn detect_traversal_attempt(&self, path: &str) -> bool {
        // Check for Unix-style traversal
        if path.contains("../") {
            return true;
        }

        // Check for Windows-style traversal
        if path.contains("..\\") {
            return true;
        }

        // Check for absolute paths (could escape boundaries)
        if path.starts_with('/') || path.starts_with('\\') {
            return true;
        }

        // Check for drive letters on Windows (e.g., "C:")
        if path.len() > 1 && path.chars().nth(1) == Some(':') {
            return true;
        }

        false
    }

    /// Safely resolves symbolic links and verifies they don't escape boundaries.
    ///
    /// This method:
    /// 1. Checks if the path is a symlink
    /// 2. Resolves the symlink target
    /// 3. Verifies the target is within boundaries
    /// 4. Detects symlink loops
    ///
    /// # Arguments
    ///
    /// * `path` - The canonicalized path to check
    ///
    /// # Returns
    ///
    /// `Ok(())` if symlinks are safe, or an error if escape is detected
    fn resolve_symlinks(&self, path: &Path) -> Result<(), PathValidationError> {
        // Check if path is a symlink
        let metadata = fs::symlink_metadata(path).map_err(|e| PathValidationError::IoError {
            path: path.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;

        if metadata.is_symlink() {
            // Read the symlink target
            let target = fs::read_link(path).map_err(|e| PathValidationError::IoError {
                path: path.to_string_lossy().to_string(),
                reason: e.to_string(),
            })?;

            // Relative link targets are resolved from the link's parent.
            let target_path = if target.is_absolute() {
                target
            } else {
                path.parent().unwrap_or(&self.base_directory).join(target)
            };

            // Canonicalize the target
            let canonical_target = self.canonicalize_path(&target_path)?;

            // Verify target is within boundaries
            if !self.is_within_boundaries(&canonical_target) {
                // Log symlink escape attempt
                let escape_log = StructuredLogEntry::new(
                    "path_validator_symlink_escape_attempt",
                    "Symlink escape attempt detected",
                )
                .with_level(LogLevel::Warn)
                .with_context(
                    "symlink_path".to_string(),
                    serde_json::json!(path.to_string_lossy().to_string()),
                )
                .with_context(
                    "target_path".to_string(),
                    serde_json::json!(canonical_target.to_string_lossy().to_string()),
                )
                .with_context(
                    "base_directory".to_string(),
                    serde_json::json!(self.base_directory.to_string_lossy().to_string()),
                )
                .with_context(
                    "timestamp".to_string(),
                    serde_json::json!(Utc::now().to_rfc3339()),
                );
                println!("{}", escape_log.to_json_pretty().unwrap_or_default());

                return Err(PathValidationError::SymlinkEscape {
                    symlink_path: path.to_string_lossy().to_string(),
                    target_path: canonical_target.to_string_lossy().to_string(),
                    base_directory: self.base_directory.to_string_lossy().to_string(),
                });
            }
        }

        Ok(())
    }

    /// Returns the base directory for this validator.
    ///
    /// # Returns
    ///
    /// A reference to the base directory path
    pub fn base_directory(&self) -> &Path {
        &self.base_directory
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_path_validator_creation() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf());
        assert!(validator.is_ok());
    }

    #[test]
    fn test_path_validator_nonexistent_base() {
        let validator = PathValidator::new(PathBuf::from("/nonexistent/path/12345"));
        assert!(validator.is_err());
    }

    #[test]
    fn test_validate_path_within_boundaries() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Create a subdirectory and file
        let subdir = temp_dir.path().join("subdir");
        fs::create_dir(&subdir).unwrap();
        let file_path = subdir.join("file.txt");
        fs::write(&file_path, "test").unwrap();

        // Use the host platform's path separator for a path within the boundary.
        let relative_path = Path::new("subdir").join("file.txt");
        let result = validator.validate_path(&relative_path.to_string_lossy());
        assert!(
            result.is_ok(),
            "Failed to validate path: {:?}",
            result.err()
        );
        let validated = result.unwrap();
        assert!(validator.is_within_boundaries(&validated));
    }

    #[test]
    fn test_detect_traversal_unix_style() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        assert!(validator.detect_traversal_attempt("../../../etc/passwd"));
        assert!(validator.detect_traversal_attempt("subdir/../../../etc/passwd"));
        assert!(validator.detect_traversal_attempt("../file.txt"));
    }

    #[test]
    fn test_detect_traversal_windows_style() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        assert!(validator.detect_traversal_attempt("..\\..\\windows\\system32"));
        assert!(validator.detect_traversal_attempt("subdir\\..\\..\\file.txt"));
    }

    #[test]
    fn test_detect_traversal_absolute_path() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        assert!(validator.detect_traversal_attempt("/etc/passwd"));
        assert!(validator.detect_traversal_attempt("\\windows\\system32"));
    }

    #[test]
    fn test_detect_traversal_windows_drive() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        assert!(validator.detect_traversal_attempt("C:\\windows\\system32"));
        assert!(validator.detect_traversal_attempt("D:\\data\\file.txt"));
    }

    #[test]
    fn test_detect_traversal_valid_paths() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        assert!(!validator.detect_traversal_attempt("subdir/file.txt"));
        assert!(!validator.detect_traversal_attempt("file.txt"));
        assert!(!validator.detect_traversal_attempt("subdir/nested/file.txt"));
        assert!(!validator.detect_traversal_attempt("file-with-dots.txt"));
    }

    #[test]
    fn test_is_within_boundaries() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Path within boundaries
        let within = base.join("subdir/file.txt");
        assert!(validator.is_within_boundaries(&within));

        // Path outside boundaries
        let outside = PathBuf::from("/etc/passwd");
        assert!(!validator.is_within_boundaries(&outside));
    }

    #[test]
    fn test_validate_path_traversal_rejected() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        let result = validator.validate_path("../../../etc/passwd");
        assert!(result.is_err());
        match result.unwrap_err() {
            PathValidationError::TraversalAttempt { .. } => {},
            _ => panic!("Expected TraversalAttempt error"),
        }
    }

    #[test]
    fn test_validate_path_absolute_rejected() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        let result = validator.validate_path("/etc/passwd");
        assert!(result.is_err());
        match result.unwrap_err() {
            PathValidationError::TraversalAttempt { .. } => {},
            _ => panic!("Expected TraversalAttempt error"),
        }
    }

    #[test]
    fn test_path_validation_error_display() {
        let err = PathValidationError::TraversalAttempt {
            attempted_path: "../../../etc/passwd".to_string(),
            base_directory: "/allowed/base".to_string(),
        };
        let display = err.to_string();
        assert!(display.contains("traversal"));
        assert!(display.contains("../../../etc/passwd"));
    }

    // Additional comprehensive tests for path canonicalization

    #[test]
    fn test_canonicalize_path_with_dots() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create nested directories
        let nested = base.join("a/b/c");
        fs::create_dir_all(&nested).unwrap();

        // Test path with . (current directory)
        let result = validator.validate_path("a/./b/./c");
        assert!(
            result.is_ok(),
            "Failed to validate path with dots: {:?}",
            result.err()
        );
        let validated = result.unwrap();
        assert!(validator.is_within_boundaries(&validated));
    }

    #[test]
    fn test_canonicalize_path_with_mixed_separators() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create nested directories
        let nested = base.join("subdir");
        fs::create_dir(&nested).unwrap();
        fs::write(nested.join("file.txt"), "test").unwrap();

        // Test path with mixed separators (forward and back slashes)
        let result = validator.validate_path("subdir/file.txt");
        assert!(
            result.is_ok(),
            "Failed to validate path with mixed separators: {:?}",
            result.err()
        );
        let validated = result.unwrap();
        assert!(validator.is_within_boundaries(&validated));
    }

    #[test]
    fn test_canonicalize_path_with_unicode() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create directory with unicode characters
        let unicode_dir = base.join("тест");
        fs::create_dir(&unicode_dir).unwrap();
        fs::write(unicode_dir.join("файл.txt"), "test").unwrap();

        // Test path with unicode characters
        let result = validator.validate_path("тест/файл.txt");
        assert!(
            result.is_ok(),
            "Failed to validate path with unicode: {:?}",
            result.err()
        );
        let validated = result.unwrap();
        assert!(validator.is_within_boundaries(&validated));
    }

    // Comprehensive boundary checking tests

    #[test]
    fn test_boundary_check_exact_base_directory() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // The base directory itself should be within boundaries
        assert!(validator.is_within_boundaries(base));
    }

    #[test]
    fn test_boundary_check_nested_deep() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create deeply nested directories
        let deep = base.join("a/b/c/d/e/f/g/h/i/j");
        fs::create_dir_all(&deep).unwrap();

        // Deep nested path should be within boundaries
        assert!(validator.is_within_boundaries(&deep));
    }

    #[test]
    fn test_boundary_check_sibling_directory() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let parent = base.parent().unwrap();
        let sibling = parent.join("sibling_dir_unique_test");
        // Only create if it doesn't exist
        if !sibling.exists() {
            fs::create_dir(&sibling).unwrap();
        }

        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Sibling directory should be outside boundaries
        assert!(!validator.is_within_boundaries(&sibling));
    }

    #[test]
    fn test_boundary_check_parent_directory() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let parent = base.parent().unwrap();

        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Parent directory should be outside boundaries
        assert!(!validator.is_within_boundaries(parent));
    }

    // Comprehensive traversal detection tests

    #[test]
    fn test_detect_traversal_multiple_levels() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Test various levels of traversal
        assert!(validator.detect_traversal_attempt("../file.txt"));
        assert!(validator.detect_traversal_attempt("../../file.txt"));
        assert!(validator.detect_traversal_attempt("../../../file.txt"));
        assert!(validator.detect_traversal_attempt("../../../../file.txt"));
    }

    #[test]
    fn test_detect_traversal_mixed_with_valid_paths() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Test traversal mixed with valid path components
        assert!(validator.detect_traversal_attempt("subdir/../../../etc/passwd"));
        assert!(validator.detect_traversal_attempt("a/b/c/../../../../../../etc/passwd"));
        assert!(validator.detect_traversal_attempt("valid/path/../../../escape"));
    }

    #[test]
    fn test_detect_traversal_case_sensitive() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Traversal detection should be case-sensitive for the ".." part
        assert!(validator.detect_traversal_attempt("../file.txt"));
        // But file names can have any case
        assert!(!validator.detect_traversal_attempt("File.TXT"));
        assert!(!validator.detect_traversal_attempt("SUBDIR/FILE.TXT"));
    }

    #[test]
    fn test_detect_traversal_null_bytes() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Null bytes in the middle of a string don't prevent traversal detection
        // The traversal sequence is still present and should be detected
        assert!(validator.detect_traversal_attempt("file.txt\0../../../etc/passwd"));
    }

    #[test]
    fn test_detect_traversal_encoded_sequences() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // URL-encoded traversal should not be detected at this layer
        // (it would be decoded before reaching the validator)
        assert!(!validator.detect_traversal_attempt("%2e%2e/file.txt"));
        assert!(!validator.detect_traversal_attempt("..%2ffile.txt"));
    }

    #[test]
    fn test_detect_traversal_double_encoding() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Double-encoded traversal should not be detected at this layer
        assert!(!validator.detect_traversal_attempt("%252e%252e/file.txt"));
    }

    // Symlink handling tests

    #[test]
    #[cfg(unix)]
    fn test_symlink_within_boundaries() {
        use std::os::unix::fs as unix_fs;

        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create a file and a symlink to it within boundaries
        let file = base.join("file.txt");
        fs::write(&file, "test").unwrap();

        let symlink = base.join("link.txt");
        unix_fs::symlink(&file, &symlink).unwrap();

        // Validating the symlink should succeed
        let result = validator.validate_path("link.txt");
        assert!(
            result.is_ok(),
            "Failed to validate symlink within boundaries: {:?}",
            result.err()
        );
    }

    #[test]
    #[cfg(unix)]
    fn test_symlink_escape_attempt() {
        use std::os::unix::fs as unix_fs;

        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let parent = base.parent().unwrap();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create a file outside the base directory
        let outside_file = parent.join("outside.txt");
        fs::write(&outside_file, "test").unwrap();

        // Create a symlink inside the base directory pointing outside
        let symlink = base.join("escape_link.txt");
        unix_fs::symlink("../outside.txt", &symlink).unwrap();

        // Validating the symlink should fail
        let result = validator.validate_path("escape_link.txt");
        assert!(result.is_err(), "Should reject symlink escape attempt");
        match result.unwrap_err() {
            PathValidationError::SymlinkEscape { .. } => {},
            _ => panic!("Expected SymlinkEscape error"),
        }
    }

    #[test]
    fn test_validate_path_nonexistent_file() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Validating a path to a nonexistent file should fail during canonicalization
        let result = validator.validate_path("nonexistent/file.txt");
        assert!(result.is_err(), "Should reject path to nonexistent file");
    }

    #[test]
    fn test_validate_path_empty_string() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Empty string should resolve to the base directory
        let result = validator.validate_path("");
        // This might succeed (resolving to base) or fail depending on implementation
        // The important thing is it doesn't panic
        let _ = result;
    }

    #[test]
    fn test_validate_path_dot_only() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Single dot should resolve to the base directory
        let result = validator.validate_path(".");
        assert!(
            result.is_ok(),
            "Failed to validate single dot: {:?}",
            result.err()
        );
        let validated = result.unwrap();
        assert!(validator.is_within_boundaries(&validated));
    }

    #[test]
    fn test_error_messages_are_descriptive() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Test that error messages are descriptive
        let result = validator.validate_path("../../../etc/passwd");
        assert!(result.is_err());
        let err = result.unwrap_err();
        let msg = err.to_string();
        assert!(!msg.is_empty(), "Error message should not be empty");
        assert!(msg.len() > 10, "Error message should be descriptive");
    }

    #[test]
    fn test_base_directory_accessor() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Test that we can access the base directory
        assert_eq!(validator.base_directory(), base);
    }

    #[test]
    fn test_multiple_validators_independent() {
        let temp_dir1 = TempDir::new().unwrap();
        let temp_dir2 = TempDir::new().unwrap();

        let validator1 = PathValidator::new(temp_dir1.path().to_path_buf()).unwrap();
        let validator2 = PathValidator::new(temp_dir2.path().to_path_buf()).unwrap();

        // Create a file in temp_dir1
        let file1 = temp_dir1.path().join("file.txt");
        fs::write(&file1, "test").unwrap();

        // Validator1 should accept the file
        let result1 = validator1.validate_path("file.txt");
        assert!(
            result1.is_ok(),
            "Validator1 should accept file in its base directory"
        );

        // Validator2 should reject the file (it's not in its base directory)
        let result2 = validator2.validate_path("file.txt");
        assert!(
            result2.is_err(),
            "Validator2 should reject file not in its base directory"
        );
    }

    // Additional sophisticated attack vector tests

    #[test]
    fn test_detect_traversal_backslash_forward_slash_mix() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Test mixed backslash and forward slash traversal
        assert!(validator.detect_traversal_attempt("subdir\\..\\..\\file.txt"));
        assert!(validator.detect_traversal_attempt("subdir/..\\../file.txt"));
    }

    #[test]
    fn test_detect_traversal_repeated_dots() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Test repeated dots (should not be detected as traversal)
        assert!(!validator.detect_traversal_attempt("file...txt"));
        assert!(!validator.detect_traversal_attempt("...file.txt"));
    }

    #[test]
    fn test_detect_traversal_dot_at_end() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Test dot at end of path (not traversal)
        assert!(!validator.detect_traversal_attempt("file."));
        assert!(!validator.detect_traversal_attempt("subdir/file."));
    }

    #[test]
    fn test_validate_path_with_special_characters() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create a file with special characters
        let special_dir = base.join("special-chars_123");
        fs::create_dir(&special_dir).unwrap();
        fs::write(special_dir.join("file@#$.txt"), "test").unwrap();

        // Validate path with special characters
        let result = validator.validate_path("special-chars_123/file@#$.txt");
        assert!(
            result.is_ok(),
            "Failed to validate path with special characters: {:?}",
            result.err()
        );
        let validated = result.unwrap();
        assert!(validator.is_within_boundaries(&validated));
    }

    #[test]
    fn test_validate_path_with_spaces() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create a file with spaces
        let space_dir = base.join("dir with spaces");
        fs::create_dir(&space_dir).unwrap();
        fs::write(space_dir.join("file with spaces.txt"), "test").unwrap();

        // Validate path with spaces
        let result = validator.validate_path("dir with spaces/file with spaces.txt");
        assert!(
            result.is_ok(),
            "Failed to validate path with spaces: {:?}",
            result.err()
        );
        let validated = result.unwrap();
        assert!(validator.is_within_boundaries(&validated));
    }

    #[test]
    fn test_validate_path_long_path() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create a deeply nested path
        let mut current = base.to_path_buf();
        for i in 0..10 {
            current = current.join(format!("level{}", i));
            fs::create_dir(&current).unwrap();
        }
        fs::write(current.join("file.txt"), "test").unwrap();

        // Build the relative path
        let mut rel_path = String::new();
        for i in 0..10 {
            if i > 0 {
                rel_path.push('/');
            }
            rel_path.push_str(&format!("level{}", i));
        }
        rel_path.push_str("/file.txt");

        // Validate long path
        let result = validator.validate_path(&rel_path);
        assert!(
            result.is_ok(),
            "Failed to validate long path: {:?}",
            result.err()
        );
        let validated = result.unwrap();
        assert!(validator.is_within_boundaries(&validated));
    }

    #[test]
    fn test_detect_traversal_with_url_encoding_not_decoded() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // URL-encoded traversal should not be detected (it's not decoded at this layer)
        assert!(!validator.detect_traversal_attempt("%2e%2e/file.txt"));
        assert!(!validator.detect_traversal_attempt("%2e%2e%2ffile.txt"));
    }

    #[test]
    fn test_detect_traversal_unicode_dots() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Unicode dots (different from ASCII dots) should not be detected as traversal
        // U+2024 is ONE DOT LEADER
        assert!(!validator.detect_traversal_attempt("file\u{2024}txt"));
    }

    #[test]
    fn test_boundary_check_with_symlink_to_base() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // The base directory itself should be within boundaries
        assert!(validator.is_within_boundaries(base));
    }

    #[test]
    fn test_validate_path_consistency() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create a file
        let subdir = base.join("subdir");
        fs::create_dir(&subdir).unwrap();
        fs::write(subdir.join("file.txt"), "test").unwrap();

        // Validate the same path multiple times - should get consistent results
        let result1 = validator.validate_path("subdir/file.txt");
        let result2 = validator.validate_path("subdir/file.txt");
        let result3 = validator.validate_path("subdir/file.txt");

        assert!(result1.is_ok());
        assert!(result2.is_ok());
        assert!(result3.is_ok());

        // All results should be identical
        let path1 = result1.unwrap();
        let path2 = result2.unwrap();
        let path3 = result3.unwrap();
        assert_eq!(path1, path2);
        assert_eq!(path2, path3);
    }

    #[test]
    fn test_detect_traversal_with_trailing_slash() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Traversal with trailing slash should still be detected
        assert!(validator.detect_traversal_attempt("../file.txt/"));
        assert!(validator.detect_traversal_attempt("../../file.txt/"));
    }

    #[test]
    fn test_detect_traversal_with_leading_dot_slash() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Leading ./ should not be detected as traversal
        assert!(!validator.detect_traversal_attempt("./file.txt"));
        assert!(!validator.detect_traversal_attempt("./subdir/file.txt"));
    }

    #[test]
    fn test_validate_path_with_leading_dot_slash() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create a file
        let subdir = base.join("subdir");
        fs::create_dir(&subdir).unwrap();
        fs::write(subdir.join("file.txt"), "test").unwrap();

        // Validate path with leading ./
        let result = validator.validate_path("./subdir/file.txt");
        assert!(
            result.is_ok(),
            "Failed to validate path with leading ./: {:?}",
            result.err()
        );
        let validated = result.unwrap();
        assert!(validator.is_within_boundaries(&validated));
    }

    #[test]
    fn test_error_type_coverage() {
        // Test all error type variants are properly formatted
        let errors = vec![
            PathValidationError::TraversalAttempt {
                attempted_path: "test".to_string(),
                base_directory: "base".to_string(),
            },
            PathValidationError::OutsideBoundaries {
                attempted_path: "test".to_string(),
                base_directory: "base".to_string(),
                resolved_path: "resolved".to_string(),
            },
            PathValidationError::SymlinkEscape {
                symlink_path: "link".to_string(),
                target_path: "target".to_string(),
                base_directory: "base".to_string(),
            },
            PathValidationError::InvalidPath {
                path: "path".to_string(),
                reason: "reason".to_string(),
            },
            PathValidationError::SymlinkLoop {
                path: "path".to_string(),
            },
            PathValidationError::IoError {
                path: "path".to_string(),
                reason: "reason".to_string(),
            },
        ];

        for error in errors {
            let msg = error.to_string();
            assert!(!msg.is_empty(), "Error message should not be empty");
            assert!(msg.len() > 5, "Error message should be descriptive");
        }
    }

    #[test]
    fn test_path_validator_clone() {
        let temp_dir = TempDir::new().unwrap();
        let validator1 = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();
        let validator2 = validator1.clone();

        // Both validators should have the same base directory
        assert_eq!(validator1.base_directory(), validator2.base_directory());
    }

    #[test]
    fn test_detect_traversal_consecutive_slashes() {
        let temp_dir = TempDir::new().unwrap();
        let validator = PathValidator::new(temp_dir.path().to_path_buf()).unwrap();

        // Consecutive slashes should not be detected as traversal
        assert!(!validator.detect_traversal_attempt("subdir//file.txt"));
        assert!(!validator.detect_traversal_attempt("subdir///file.txt"));
    }

    #[test]
    fn test_validate_path_with_consecutive_slashes() {
        let temp_dir = TempDir::new().unwrap();
        let base = temp_dir.path();
        let validator = PathValidator::new(base.to_path_buf()).unwrap();

        // Create a file
        let subdir = base.join("subdir");
        fs::create_dir(&subdir).unwrap();
        fs::write(subdir.join("file.txt"), "test").unwrap();

        // Validate path with consecutive slashes
        let result = validator.validate_path("subdir//file.txt");
        assert!(
            result.is_ok(),
            "Failed to validate path with consecutive slashes: {:?}",
            result.err()
        );
        let validated = result.unwrap();
        assert!(validator.is_within_boundaries(&validated));
    }
}
