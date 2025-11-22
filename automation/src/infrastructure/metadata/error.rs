//! Metadata error types
//!
//! Defines error types for metadata operations.

use thiserror::Error;

/// Result type for metadata operations
pub type MetadataResult<T> = Result<T, MetadataError>;

/// Metadata error types
#[derive(Error, Debug)]
pub enum MetadataError {
    #[error("Metadata not found: {0}")]
    NotFound(String),

    #[error("Metadata already exists: {0}")]
    AlreadyExists(String),

    #[error("Invalid metadata: {0}")]
    Invalid(String),

    #[error("Metadata version mismatch: expected {expected}, got {actual}")]
    VersionMismatch { expected: String, actual: String },

    #[error("Metadata corruption detected: {0}")]
    Corrupted(String),

    #[error("Atomic transaction failed: {0}")]
    TransactionFailed(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl MetadataError {
    /// Create a not found error
    pub fn not_found(msg: impl Into<String>) -> Self {
        MetadataError::NotFound(msg.into())
    }

    /// Create an already exists error
    pub fn already_exists(msg: impl Into<String>) -> Self {
        MetadataError::AlreadyExists(msg.into())
    }

    /// Create an invalid error
    pub fn invalid(msg: impl Into<String>) -> Self {
        MetadataError::Invalid(msg.into())
    }

    /// Create a corrupted error
    pub fn corrupted(msg: impl Into<String>) -> Self {
        MetadataError::Corrupted(msg.into())
    }

    /// Create a transaction failed error
    pub fn transaction_failed(msg: impl Into<String>) -> Self {
        MetadataError::TransactionFailed(msg.into())
    }

    /// Create a serialization error
    pub fn serialization(msg: impl Into<String>) -> Self {
        MetadataError::Serialization(msg.into())
    }

    /// Create an internal error
    pub fn internal(msg: impl Into<String>) -> Self {
        MetadataError::Internal(msg.into())
    }

    /// Create a conflict error
    pub fn conflict(msg: impl Into<String>) -> Self {
        MetadataError::Invalid(msg.into())
    }

    /// Create an IO error
    pub fn io_error(msg: impl Into<String>) -> Self {
        MetadataError::Internal(msg.into())
    }

    /// Create a serialization error
    pub fn serialization_error(msg: impl Into<String>) -> Self {
        MetadataError::Serialization(msg.into())
    }
}
