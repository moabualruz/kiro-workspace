//! Error types for release operations.

use thiserror::Error;

/// Result type for release operations.
pub type ReleaseResult<T> = Result<T, ReleaseError>;

/// Errors that can occur during release operations.
#[derive(Debug, Error)]
pub enum ReleaseError {
    /// Version mismatch between tag and Cargo.toml
    #[error("Version mismatch: expected {expected}, found {found}")]
    VersionMismatch { expected: String, found: String },

    /// Tag already exists in repository
    #[error("Tag already exists: {0}")]
    TagAlreadyExists(String),

    /// Commit not found in repository
    #[error("Commit not found: {0}")]
    CommitNotFound(String),

    /// Invalid semantic version format
    #[error("Invalid semantic version format: {0}")]
    InvalidVersionFormat(String),

    /// Git operation failed
    #[error("Git operation failed: {0}")]
    GitOperationFailed(String),

    /// IO error during release operation
    #[error("IO error: {0}")]
    IoError(String),

    /// Verification failed
    #[error("Verification failed: {0}")]
    VerificationFailed(String),

    /// Tag verification failed
    #[error("Tag verification failed: {0}")]
    TagVerificationFailed(String),

    /// Remote push failed
    #[error("Failed to push tag to remote: {0}")]
    RemotePushFailed(String),
}

impl From<std::io::Error> for ReleaseError {
    fn from(err: std::io::Error) -> Self {
        ReleaseError::IoError(err.to_string())
    }
}
