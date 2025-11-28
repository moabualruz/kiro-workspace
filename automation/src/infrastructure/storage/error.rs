//! Storage error types

#![allow(dead_code)]

use thiserror::Error;

/// Result type for storage operations
pub type StorageResult<T> = Result<T, StorageError>;

/// Storage error types
#[derive(Error, Debug)]
pub enum StorageError {
    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Directory not found: {0}")]
    DirectoryNotFound(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Backup failed: {0}")]
    BackupFailed(String),

    #[error("Restore failed: {0}")]
    RestoreFailed(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Security error: {0}")]
    SecurityError(String),

    #[error("Invalid path: {0}")]
    InvalidPath(String),
}

impl StorageError {
    /// Create a file not found error
    pub fn file_not_found(msg: impl Into<String>) -> Self {
        StorageError::FileNotFound(msg.into())
    }

    /// Create a directory not found error
    pub fn directory_not_found(msg: impl Into<String>) -> Self {
        StorageError::DirectoryNotFound(msg.into())
    }

    /// Create a permission denied error
    pub fn permission_denied(msg: impl Into<String>) -> Self {
        StorageError::PermissionDenied(msg.into())
    }

    /// Create a backup failed error
    pub fn backup_failed(msg: impl Into<String>) -> Self {
        StorageError::BackupFailed(msg.into())
    }

    /// Create a restore failed error
    pub fn restore_failed(msg: impl Into<String>) -> Self {
        StorageError::RestoreFailed(msg.into())
    }

    /// Create an internal error
    pub fn internal(msg: impl Into<String>) -> Self {
        StorageError::Internal(msg.into())
    }

    /// Create a security error
    pub fn security_error(msg: impl Into<String>) -> Self {
        StorageError::SecurityError(msg.into())
    }

    /// Create an invalid path error
    pub fn invalid_path(msg: impl Into<String>) -> Self {
        StorageError::InvalidPath(msg.into())
    }
}
