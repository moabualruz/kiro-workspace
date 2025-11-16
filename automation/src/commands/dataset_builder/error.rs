//! Error types for the Dataset Builder
//!
//! This module defines all error types that can occur during dataset generation.
//! It provides structured error handling with clear error messages and context.
//!
//! Requirements: 8.1, 8.2, 8.3, 8.4, 8.5

use std::path::PathBuf;
use thiserror::Error;

/// Main error type for the Dataset Builder
///
/// This enum represents all possible errors that can occur during dataset generation.
/// Errors are categorized by their source and severity:
/// - Configuration errors: Invalid or missing configuration (critical)
/// - Scan errors: Problems during directory traversal (recoverable)
/// - File read errors: Problems reading individual files (recoverable)
/// - Write errors: Problems writing output files (critical)
/// - IO errors: General I/O failures (critical)
///
/// Note: Some variants are part of the public API but not currently used in the implementation.
#[derive(Debug, Error)]
#[allow(dead_code)]
pub enum DatasetBuilderError {
    /// Failed to scan directory structure
    ///
    /// This error occurs when the directory traversal encounters a fatal problem
    /// that prevents scanning from continuing. Individual file read errors are
    /// collected separately and don't trigger this error.
    #[error("Failed to scan directory: {0}")]
    ScanError(String),

    /// Failed to read a specific file
    ///
    /// This error is non-fatal and is collected during scanning. The scan
    /// continues even when individual files cannot be read.
    ///
    /// Requirement 8.1: Graceful file read error handling
    #[error("Failed to read file {path}: {error}")]
    FileReadError {
        /// Path to the file that couldn't be read
        path: PathBuf,
        /// Description of the error
        error: String,
    },

    /// Failed to access a directory
    ///
    /// This error is non-fatal and is collected during scanning. The scan
    /// continues even when individual directories cannot be accessed.
    ///
    /// Requirement 8.3: Graceful directory access error handling
    #[error("Failed to access directory {path}: {error}")]
    DirectoryAccessError {
        /// Path to the directory that couldn't be accessed
        path: PathBuf,
        /// Description of the error
        error: String,
    },

    /// Failed to write output file
    ///
    /// This error is critical and causes the operation to fail immediately.
    /// If we can't write output files, the entire operation has failed.
    ///
    /// Requirement 8.5: Write errors fail fast
    #[error("Failed to write output file {path}: {error}")]
    WriteError {
        /// Path to the file that couldn't be written
        path: PathBuf,
        /// Description of the error
        error: String,
    },

    /// Invalid configuration
    ///
    /// This error occurs when the configuration file is invalid or contains
    /// incorrect values. This is a critical error that prevents startup.
    ///
    /// Requirement 11.8: Configuration validation
    #[error("Invalid configuration: {0}")]
    ConfigError(String),

    /// Configuration file parsing error
    ///
    /// This error occurs when the configuration file has invalid syntax
    /// (YAML or TOML parsing error).
    ///
    /// Requirement 11.8: Configuration file syntax errors
    #[error("Failed to parse configuration file {path}: {error}")]
    ConfigParseError {
        /// Path to the configuration file
        path: PathBuf,
        /// Description of the parsing error
        error: String,
    },

    /// Configuration file not found
    ///
    /// This error occurs when a configuration file is specified but doesn't exist.
    #[error("Configuration file not found: {0}")]
    ConfigNotFound(PathBuf),

    /// UTF-8 encoding error
    ///
    /// This error is informational and doesn't cause failure. The file content
    /// is converted using lossy UTF-8 conversion.
    ///
    /// Requirement 8.2: UTF-8 lossy conversion for invalid content
    #[error("UTF-8 encoding error in file {path}: using lossy conversion")]
    Utf8Error {
        /// Path to the file with encoding issues
        path: PathBuf,
    },

    /// General I/O error
    ///
    /// This wraps standard I/O errors that don't fit other categories.
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),

    /// JSON serialization error
    ///
    /// This error occurs when dataset entries cannot be serialized to JSON.
    #[error("Failed to serialize data: {0}")]
    SerializationError(#[from] serde_json::Error),

    /// Security violation error
    ///
    /// This error occurs when a security constraint is violated, such as:
    /// - Attempting to access files outside workspace root
    /// - Following symbolic links outside workspace
    /// - Path traversal attempts
    ///
    /// Requirements 10.1, 10.2, 10.3, 10.5: Security constraints
    #[error("Security violation: {0}")]
    SecurityError(String),
}

/// Result type alias for Dataset Builder operations
pub type Result<T> = std::result::Result<T, DatasetBuilderError>;

#[cfg(test)]
mod tests {
    use super::*;

    // Test helper methods - only available in tests
    impl DatasetBuilderError {
        fn is_recoverable(&self) -> bool {
            matches!(
                self,
                DatasetBuilderError::FileReadError { .. }
                    | DatasetBuilderError::DirectoryAccessError { .. }
                    | DatasetBuilderError::Utf8Error { .. }
            )
        }

        fn is_critical(&self) -> bool {
            !self.is_recoverable()
        }

        fn severity(&self) -> &'static str {
            match self {
                DatasetBuilderError::WriteError { .. }
                | DatasetBuilderError::ConfigError(_)
                | DatasetBuilderError::ConfigParseError { .. }
                | DatasetBuilderError::ConfigNotFound(_)
                | DatasetBuilderError::IoError(_)
                | DatasetBuilderError::SerializationError(_)
                | DatasetBuilderError::ScanError(_)
                | DatasetBuilderError::SecurityError(_) => "critical",

                DatasetBuilderError::FileReadError { .. }
                | DatasetBuilderError::DirectoryAccessError { .. } => "warning",

                DatasetBuilderError::Utf8Error { .. } => "info",
            }
        }
    }

    #[test]
    fn test_error_display() {
        let error = DatasetBuilderError::FileReadError {
            path: PathBuf::from("test.txt"),
            error: "Permission denied".to_string(),
        };
        assert!(error.to_string().contains("test.txt"));
        assert!(error.to_string().contains("Permission denied"));
    }

    #[test]
    fn test_error_is_recoverable() {
        let file_error = DatasetBuilderError::FileReadError {
            path: PathBuf::from("test.txt"),
            error: "Error".to_string(),
        };
        assert!(file_error.is_recoverable());

        let dir_error = DatasetBuilderError::DirectoryAccessError {
            path: PathBuf::from("dir"),
            error: "Error".to_string(),
        };
        assert!(dir_error.is_recoverable());

        let utf8_error = DatasetBuilderError::Utf8Error {
            path: PathBuf::from("test.txt"),
        };
        assert!(utf8_error.is_recoverable());
    }

    #[test]
    fn test_error_is_critical() {
        let write_error = DatasetBuilderError::WriteError {
            path: PathBuf::from("output.jsonl"),
            error: "Disk full".to_string(),
        };
        assert!(write_error.is_critical());

        let config_error = DatasetBuilderError::ConfigError("Invalid".to_string());
        assert!(config_error.is_critical());
    }

    #[test]
    fn test_error_severity() {
        let file_error = DatasetBuilderError::FileReadError {
            path: PathBuf::from("test.txt"),
            error: "Error".to_string(),
        };
        assert_eq!(file_error.severity(), "warning");

        let write_error = DatasetBuilderError::WriteError {
            path: PathBuf::from("output.jsonl"),
            error: "Error".to_string(),
        };
        assert_eq!(write_error.severity(), "critical");

        let utf8_error = DatasetBuilderError::Utf8Error {
            path: PathBuf::from("test.txt"),
        };
        assert_eq!(utf8_error.severity(), "info");
    }

    #[test]
    fn test_config_errors() {
        let parse_error = DatasetBuilderError::ConfigParseError {
            path: PathBuf::from("config.yaml"),
            error: "Invalid YAML".to_string(),
        };
        assert!(parse_error.to_string().contains("config.yaml"));
        assert!(parse_error.to_string().contains("Invalid YAML"));

        let not_found = DatasetBuilderError::ConfigNotFound(PathBuf::from("missing.yaml"));
        assert!(not_found.to_string().contains("missing.yaml"));
    }

    #[test]
    fn test_security_error() {
        let security_error = DatasetBuilderError::SecurityError(
            "Path traversal attempt detected".to_string()
        );
        assert!(security_error.to_string().contains("Security violation"));
        assert!(security_error.to_string().contains("Path traversal"));
        assert_eq!(security_error.severity(), "critical");
        assert!(security_error.is_critical());
    }
}
