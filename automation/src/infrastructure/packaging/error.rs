//! Error types for packaging operations

use std::io;
use std::path::PathBuf;
use thiserror::Error;

/// Result type for packaging operations
pub type PackagingResult<T> = Result<T, PackagingError>;

/// Errors that can occur during packaging operations
#[derive(Error, Debug)]
pub enum PackagingError {
    /// Failed to create or access directory
    #[error("Directory error: {0}")]
    DirectoryError(String),

    /// Failed to create package
    #[error("Package creation failed: {0}")]
    PackageCreationError(String),

    /// Failed to compute or verify checksum
    #[error("Checksum error: {0}")]
    ChecksumError(String),

    /// Failed to verify reproducibility
    #[error("Reproducibility verification failed: {0}")]
    ReproducibilityError(String),

    /// Package validation failed
    #[error("Package validation failed: {0}")]
    ValidationError(String),

    /// File not found
    #[error("File not found: {}", .0.display())]
    FileNotFound(PathBuf),

    /// IO error
    #[error("IO error: {0}")]
    IoError(#[from] io::Error),

    /// Serialization error
    #[error("Serialization error: {0}")]
    SerializationError(String),

    /// Invalid platform
    #[error("Invalid platform: {0}")]
    InvalidPlatform(String),

    /// Missing required field
    #[error("Missing required field: {0}")]
    MissingField(String),

    /// Invalid configuration
    #[error("Invalid configuration: {0}")]
    InvalidConfiguration(String),
}

impl PackagingError {
    /// Create a directory error with context
    pub fn directory(msg: impl Into<String>) -> Self {
        PackagingError::DirectoryError(msg.into())
    }

    /// Create a package creation error with context
    pub fn package_creation(msg: impl Into<String>) -> Self {
        PackagingError::PackageCreationError(msg.into())
    }

    /// Create a checksum error with context
    pub fn checksum(msg: impl Into<String>) -> Self {
        PackagingError::ChecksumError(msg.into())
    }

    /// Create a reproducibility error with context
    pub fn reproducibility(msg: impl Into<String>) -> Self {
        PackagingError::ReproducibilityError(msg.into())
    }

    /// Create a validation error with context
    pub fn validation(msg: impl Into<String>) -> Self {
        PackagingError::ValidationError(msg.into())
    }

    /// Create a serialization error with context
    pub fn serialization(msg: impl Into<String>) -> Self {
        PackagingError::SerializationError(msg.into())
    }

    /// Create an invalid platform error
    pub fn invalid_platform(platform: impl Into<String>) -> Self {
        PackagingError::InvalidPlatform(platform.into())
    }

    /// Create a missing field error
    pub fn missing_field(field: impl Into<String>) -> Self {
        PackagingError::MissingField(field.into())
    }

    /// Create an invalid configuration error
    pub fn invalid_configuration(msg: impl Into<String>) -> Self {
        PackagingError::InvalidConfiguration(msg.into())
    }

    /// Create a file not found error
    pub fn file_not_found(path: impl Into<std::path::PathBuf>) -> Self {
        PackagingError::FileNotFound(path.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_construction() {
        let err = PackagingError::directory("test directory error");
        assert!(matches!(err, PackagingError::DirectoryError(_)));

        let err = PackagingError::package_creation("test package error");
        assert!(matches!(err, PackagingError::PackageCreationError(_)));

        let err = PackagingError::checksum("test checksum error");
        assert!(matches!(err, PackagingError::ChecksumError(_)));

        let err = PackagingError::reproducibility("test reproducibility error");
        assert!(matches!(err, PackagingError::ReproducibilityError(_)));

        let err = PackagingError::validation("test validation error");
        assert!(matches!(err, PackagingError::ValidationError(_)));

        let err = PackagingError::serialization("test serialization error");
        assert!(matches!(err, PackagingError::SerializationError(_)));

        let err = PackagingError::invalid_platform("unknown");
        assert!(matches!(err, PackagingError::InvalidPlatform(_)));

        let err = PackagingError::missing_field("name");
        assert!(matches!(err, PackagingError::MissingField(_)));

        let err = PackagingError::invalid_configuration("bad config");
        assert!(matches!(err, PackagingError::InvalidConfiguration(_)));
    }

    #[test]
    fn test_error_display() {
        let err = PackagingError::directory("test error");
        let msg = err.to_string();
        assert!(msg.contains("Directory error"));
        assert!(msg.contains("test error"));
    }
}
