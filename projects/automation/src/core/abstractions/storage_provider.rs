//! Storage provider abstraction
//!
//! Defines the trait-based abstraction for storage operations.
//! This allows high-level modules to depend on the abstraction rather than
//! concrete implementations like `LocalFileSystem`.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Error type for storage operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageProviderError {
    /// Error message
    pub message: String,
    /// Error code for categorization
    pub code: String,
}

impl StorageProviderError {
    /// Create a new storage provider error
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }

    /// Create a file not found error
    pub fn file_not_found(path: impl Into<String>) -> Self {
        Self::new("FILE_NOT_FOUND", format!("File not found: {}", path.into()))
    }

    /// Create a directory not found error
    pub fn directory_not_found(path: impl Into<String>) -> Self {
        Self::new(
            "DIRECTORY_NOT_FOUND",
            format!("Directory not found: {}", path.into()),
        )
    }

    /// Create an IO error
    pub fn io_error(message: impl Into<String>) -> Self {
        Self::new("IO_ERROR", message)
    }

    /// Create a permission error
    pub fn permission_denied(path: impl Into<String>) -> Self {
        Self::new(
            "PERMISSION_DENIED",
            format!("Permission denied: {}", path.into()),
        )
    }

    /// Create an invalid path error
    pub fn invalid_path(path: impl Into<String>) -> Self {
        Self::new("INVALID_PATH", format!("Invalid path: {}", path.into()))
    }
}

impl std::fmt::Display for StorageProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl std::error::Error for StorageProviderError {}

/// Result type for storage operations
pub type StorageProviderResult<T> = Result<T, StorageProviderError>;

/// File metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    /// File size in bytes
    pub size: u64,
    /// Is directory
    pub is_dir: bool,
    /// Last modified timestamp (seconds since epoch)
    pub modified: u64,
    /// File permissions (Unix-style)
    pub permissions: u32,
}

/// Trait abstraction for storage operations
///
/// This trait defines the contract for storage operations, allowing high-level modules
/// to depend on this abstraction rather than concrete implementations.
///
/// # Example
///
/// ```ignore
/// use crate::core::abstractions::StorageProvider;
/// use std::sync::Arc;
/// use std::path::Path;
///
/// async fn save_file(
///     storage: Arc<dyn StorageProvider>,
///     path: &str,
///     content: &[u8],
/// ) -> Result<(), Box<dyn std::error::Error>> {
///     storage.write(Path::new(path), content).await?;
///     Ok(())
/// }
/// ```
#[async_trait]
pub trait StorageProvider: Send + Sync {
    /// Read file contents
    ///
    /// Reads the entire contents of a file into memory.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to read
    ///
    /// # Returns
    ///
    /// Returns the file contents as a byte vector.
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if:
    /// - File does not exist
    /// - Permission is denied
    /// - IO error occurs
    async fn read(&self, path: &Path) -> StorageProviderResult<Vec<u8>>;

    /// Write file contents
    ///
    /// Writes content to a file, creating it if it doesn't exist or overwriting if it does.
    /// Creates parent directories as needed.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to write
    /// * `content` - Content to write
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if:
    /// - Permission is denied
    /// - IO error occurs
    /// - Path is invalid
    async fn write(&self, path: &Path, content: &[u8]) -> StorageProviderResult<()>;

    /// Check if file exists
    ///
    /// Checks whether a file or directory exists at the given path.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to check
    ///
    /// # Returns
    ///
    /// Returns `true` if the path exists, `false` otherwise.
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if IO error occurs.
    async fn exists(&self, path: &Path) -> StorageProviderResult<bool>;

    /// Delete file
    ///
    /// Deletes a file at the given path.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to delete
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if:
    /// - File does not exist
    /// - Permission is denied
    /// - IO error occurs
    async fn delete(&self, path: &Path) -> StorageProviderResult<()>;

    /// List directory contents
    ///
    /// Lists all entries in a directory.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the directory
    ///
    /// # Returns
    ///
    /// Returns a vector of paths for all entries in the directory.
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if:
    /// - Directory does not exist
    /// - Permission is denied
    /// - IO error occurs
    async fn list_dir(&self, path: &Path) -> StorageProviderResult<Vec<String>>;

    /// Create directory
    ///
    /// Creates a directory at the given path, creating parent directories as needed.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the directory to create
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if:
    /// - Permission is denied
    /// - IO error occurs
    /// - Path is invalid
    async fn create_dir(&self, path: &Path) -> StorageProviderResult<()>;

    /// Delete directory
    ///
    /// Deletes a directory and all its contents recursively.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the directory to delete
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if:
    /// - Directory does not exist
    /// - Permission is denied
    /// - IO error occurs
    async fn delete_dir(&self, path: &Path) -> StorageProviderResult<()>;

    /// Copy file
    ///
    /// Copies a file from one location to another.
    /// Creates parent directories as needed.
    ///
    /// # Arguments
    ///
    /// * `from` - Source file path
    /// * `to` - Destination file path
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if:
    /// - Source file does not exist
    /// - Permission is denied
    /// - IO error occurs
    async fn copy(&self, from: &Path, to: &Path) -> StorageProviderResult<()>;

    /// Get file metadata
    ///
    /// Retrieves metadata about a file or directory.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file or directory
    ///
    /// # Returns
    ///
    /// Returns file metadata including size, modification time, and permissions.
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if:
    /// - Path does not exist
    /// - Permission is denied
    /// - IO error occurs
    async fn metadata(&self, path: &Path) -> StorageProviderResult<FileMetadata>;

    /// Atomic write
    ///
    /// Writes content to a file atomically by writing to a temporary file
    /// and then renaming it. This ensures that the file is either completely
    /// written or not written at all.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to write
    /// * `content` - Content to write
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if:
    /// - Permission is denied
    /// - IO error occurs
    /// - Path is invalid
    async fn atomic_write(&self, path: &Path, content: &[u8]) -> StorageProviderResult<()>;

    /// Read file as string
    ///
    /// Reads a file and converts it to a UTF-8 string.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to read
    ///
    /// # Returns
    ///
    /// Returns the file contents as a string.
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if:
    /// - File does not exist
    /// - File is not valid UTF-8
    /// - IO error occurs
    async fn read_string(&self, path: &Path) -> StorageProviderResult<String> {
        let bytes = self.read(path).await?;
        String::from_utf8(bytes)
            .map_err(|e| StorageProviderError::io_error(format!("Invalid UTF-8: {}", e)))
    }

    /// Write string to file
    ///
    /// Writes a string to a file, creating it if it doesn't exist or overwriting if it does.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the file to write
    /// * `content` - String content to write
    ///
    /// # Errors
    ///
    /// Returns `StorageProviderError` if:
    /// - Permission is denied
    /// - IO error occurs
    async fn write_string(&self, path: &Path, content: &str) -> StorageProviderResult<()> {
        self.write(path, content.as_bytes()).await
    }
}
