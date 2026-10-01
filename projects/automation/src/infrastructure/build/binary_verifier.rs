//! Binary verification system for validating compiled artifacts.
//!
//! This module provides functionality to verify that compiled binaries are
//! correct and functional by checking file integrity and executing basic
//! functionality tests.

use crate::infrastructure::build::cross_platform::BuildTarget;
use std::path::Path;
use std::process::Command;
use thiserror::Error;

/// Errors that can occur during binary verification.
#[derive(Debug, Error)]
pub enum BinaryVerificationError {
    /// Binary file not found
    #[error("Binary file not found at {0}")]
    BinaryNotFound(String),

    /// Binary file is corrupted or unreadable
    #[error("Binary file is corrupted or unreadable: {0}")]
    BinaryCorrupted(String),

    /// Functionality test failed
    #[error("Functionality test failed for {binary}: {reason}")]
    FunctionalityTestFailed { binary: String, reason: String },

    /// Failed to execute binary
    #[error("Failed to execute binary: {0}")]
    ExecutionError(String),

    /// IO error during verification
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Result of verifying a single binary.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BinaryVerificationResult {
    /// Name of the target that was verified
    pub target_name: String,

    /// Whether the binary file exists and is readable
    pub binary_exists: bool,

    /// Size of the binary file in bytes
    pub binary_size: u64,

    /// Whether the --version test passed
    pub version_test_passed: bool,

    /// Whether the --help test passed
    pub help_test_passed: bool,

    /// Any errors encountered during verification
    pub errors: Vec<String>,

    /// Overall verification status
    pub verified: bool,
}

impl BinaryVerificationResult {
    /// Creates a new verification result.
    pub fn new(target_name: String) -> Self {
        Self {
            target_name,
            binary_exists: false,
            binary_size: 0,
            version_test_passed: false,
            help_test_passed: false,
            errors: Vec::new(),
            verified: false,
        }
    }

    /// Marks the verification as successful if all checks passed.
    pub fn finalize(&mut self) {
        self.verified = self.binary_exists
            && self.binary_size > 0
            && (self.version_test_passed || self.help_test_passed);
    }

    /// Adds an error message to the verification result.
    pub fn add_error(&mut self, error: String) {
        self.errors.push(error);
    }
}

/// Trait for verifying compiled binaries.
pub trait BinaryVerifier {
    /// Verifies a binary file for integrity and functionality.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the binary file
    /// * `target` - The build target this binary was compiled for
    ///
    /// # Returns
    ///
    /// A verification result, or an error if verification cannot be performed.
    fn verify_binary(
        &self,
        path: &Path,
        target: &BuildTarget,
    ) -> Result<BinaryVerificationResult, BinaryVerificationError>;

    /// Verifies binary file integrity (size > 0, readable).
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the binary file
    ///
    /// # Returns
    ///
    /// The file size in bytes, or an error if the file is corrupted or unreadable.
    fn verify_file_integrity(&self, path: &Path) -> Result<u64, BinaryVerificationError>;

    /// Runs the --version test on a binary.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the binary file
    ///
    /// # Returns
    ///
    /// `Ok(true)` if the test passed, `Ok(false)` if it failed, or an error if execution failed.
    fn run_version_test(&self, path: &Path) -> Result<bool, BinaryVerificationError>;

    /// Runs the --help test on a binary.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the binary file
    ///
    /// # Returns
    ///
    /// `Ok(true)` if the test passed, `Ok(false)` if it failed, or an error if execution failed.
    fn run_help_test(&self, path: &Path) -> Result<bool, BinaryVerificationError>;
}

/// Default implementation of BinaryVerifier.
pub struct DefaultBinaryVerifier;

impl DefaultBinaryVerifier {
    /// Creates a new binary verifier.
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultBinaryVerifier {
    fn default() -> Self {
        Self::new()
    }
}

impl BinaryVerifier for DefaultBinaryVerifier {
    fn verify_binary(
        &self,
        path: &Path,
        target: &BuildTarget,
    ) -> Result<BinaryVerificationResult, BinaryVerificationError> {
        let mut result = BinaryVerificationResult::new(target.name.clone());

        // An empty or unreadable binary still exists; record that before the integrity check
        if let Ok(metadata) = std::fs::metadata(path) {
            result.binary_exists = metadata.is_file();
            result.binary_size = metadata.len();
        }

        // Check file integrity
        match self.verify_file_integrity(path) {
            Ok(size) => {
                result.binary_exists = true;
                result.binary_size = size;
            },
            Err(e) => {
                result.add_error(format!("File integrity check failed: {}", e));
                result.finalize();
                return Ok(result);
            },
        }

        // Run version test
        match self.run_version_test(path) {
            Ok(passed) => {
                result.version_test_passed = passed;
                if !passed {
                    result.add_error("--version test failed".to_string());
                }
            },
            Err(e) => {
                result.add_error(format!("--version test error: {}", e));
            },
        }

        // Run help test
        match self.run_help_test(path) {
            Ok(passed) => {
                result.help_test_passed = passed;
                if !passed {
                    result.add_error("--help test failed".to_string());
                }
            },
            Err(e) => {
                result.add_error(format!("--help test error: {}", e));
            },
        }

        result.finalize();
        Ok(result)
    }

    fn verify_file_integrity(&self, path: &Path) -> Result<u64, BinaryVerificationError> {
        // Check if file exists
        if !path.exists() {
            return Err(BinaryVerificationError::BinaryNotFound(
                path.display().to_string(),
            ));
        }

        // Get file metadata
        let metadata = std::fs::metadata(path).map_err(|e| {
            BinaryVerificationError::BinaryCorrupted(format!("Cannot read metadata: {}", e))
        })?;

        // Check file size
        let size = metadata.len();
        if size == 0 {
            return Err(BinaryVerificationError::BinaryCorrupted(
                "Binary file is empty (size = 0)".to_string(),
            ));
        }

        // Check if file is readable
        if metadata.permissions().readonly() {
            // On some systems, readonly doesn't prevent execution, so we don't fail here
        }

        Ok(size)
    }

    fn run_version_test(&self, path: &Path) -> Result<bool, BinaryVerificationError> {
        let output = Command::new(path).arg("--version").output().map_err(|e| {
            BinaryVerificationError::ExecutionError(format!("Failed to execute binary: {}", e))
        })?;

        // Test passes if the command succeeds and produces output
        Ok(output.status.success() && !output.stdout.is_empty())
    }

    fn run_help_test(&self, path: &Path) -> Result<bool, BinaryVerificationError> {
        let output = Command::new(path).arg("--help").output().map_err(|e| {
            BinaryVerificationError::ExecutionError(format!("Failed to execute binary: {}", e))
        })?;

        // Test passes if the command succeeds and produces output
        Ok(output.status.success() && !output.stdout.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verification_result_creation() {
        let result = BinaryVerificationResult::new("linux-x86_64".to_string());
        assert_eq!(result.target_name, "linux-x86_64");
        assert!(!result.binary_exists);
        assert_eq!(result.binary_size, 0);
        assert!(!result.version_test_passed);
        assert!(!result.help_test_passed);
        assert!(result.errors.is_empty());
        assert!(!result.verified);
    }

    #[test]
    fn test_verification_result_add_error() {
        let mut result = BinaryVerificationResult::new("linux-x86_64".to_string());
        result.add_error("Test error".to_string());
        assert_eq!(result.errors.len(), 1);
        assert_eq!(result.errors[0], "Test error");
    }

    #[test]
    fn test_verification_result_finalize_success() {
        let mut result = BinaryVerificationResult::new("linux-x86_64".to_string());
        result.binary_exists = true;
        result.binary_size = 1024;
        result.version_test_passed = true;
        result.finalize();
        assert!(result.verified);
    }

    #[test]
    fn test_verification_result_finalize_no_binary() {
        let mut result = BinaryVerificationResult::new("linux-x86_64".to_string());
        result.binary_exists = false;
        result.binary_size = 0;
        result.version_test_passed = true;
        result.finalize();
        assert!(!result.verified);
    }

    #[test]
    fn test_verification_result_finalize_zero_size() {
        let mut result = BinaryVerificationResult::new("linux-x86_64".to_string());
        result.binary_exists = true;
        result.binary_size = 0;
        result.version_test_passed = true;
        result.finalize();
        assert!(!result.verified);
    }

    #[test]
    fn test_verification_result_finalize_no_tests_passed() {
        let mut result = BinaryVerificationResult::new("linux-x86_64".to_string());
        result.binary_exists = true;
        result.binary_size = 1024;
        result.version_test_passed = false;
        result.help_test_passed = false;
        result.finalize();
        assert!(!result.verified);
    }

    #[test]
    fn test_verification_result_finalize_help_test_passed() {
        let mut result = BinaryVerificationResult::new("linux-x86_64".to_string());
        result.binary_exists = true;
        result.binary_size = 1024;
        result.help_test_passed = true;
        result.finalize();
        assert!(result.verified);
    }

    #[test]
    fn test_verification_result_serialization() {
        let mut result = BinaryVerificationResult::new("linux-x86_64".to_string());
        result.binary_exists = true;
        result.binary_size = 2048;
        result.version_test_passed = true;
        result.verified = true;

        let json = serde_json::to_string(&result).expect("serialization failed");
        let deserialized: BinaryVerificationResult =
            serde_json::from_str(&json).expect("deserialization failed");

        assert_eq!(deserialized.target_name, "linux-x86_64");
        assert_eq!(deserialized.binary_size, 2048);
        assert!(deserialized.version_test_passed);
        assert!(deserialized.verified);
    }

    #[test]
    fn test_default_binary_verifier_creation() {
        let verifier = DefaultBinaryVerifier::new();
        let _verifier2 = DefaultBinaryVerifier;
        // Just verify they can be created
        let _ = verifier;
    }

    #[test]
    fn test_verify_file_integrity_nonexistent() {
        let verifier = DefaultBinaryVerifier::new();
        let result = verifier.verify_file_integrity(Path::new("/nonexistent/path/to/binary"));
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_file_integrity_empty_file() {
        use std::fs::File;
        use tempfile::NamedTempFile;

        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let verifier = DefaultBinaryVerifier::new();
        let result = verifier.verify_file_integrity(temp_file.path());
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_file_integrity_valid_file() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let mut temp_file = NamedTempFile::new().expect("Failed to create temp file");
        temp_file
            .write_all(b"test content")
            .expect("Failed to write to temp file");
        temp_file.flush().expect("Failed to flush temp file");

        let verifier = DefaultBinaryVerifier::new();
        let result = verifier.verify_file_integrity(temp_file.path());
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 12); // "test content" is 12 bytes
    }
}
