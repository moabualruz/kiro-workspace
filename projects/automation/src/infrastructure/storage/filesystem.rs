//! File system abstraction layer
//!
//! Provides a trait-based abstraction for file system operations,
//! enabling support for local file system, in-memory, and cloud storage backends.
//!
//! All file operations are validated using PathValidator to prevent directory traversal attacks.

#![allow(dead_code)]

use crate::infrastructure::security::PathValidator;
use crate::infrastructure::storage::{StorageError, StorageResult};
use async_trait::async_trait;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// File system abstraction trait
#[async_trait]
pub trait FileSystem: Send + Sync {
    /// Read file contents
    async fn read(&self, path: &Path) -> StorageResult<Vec<u8>>;

    /// Write file contents (creates or overwrites)
    async fn write(&self, path: &Path, content: &[u8]) -> StorageResult<()>;

    /// Check if file exists
    async fn exists(&self, path: &Path) -> StorageResult<bool>;

    /// Delete file
    async fn delete(&self, path: &Path) -> StorageResult<()>;

    /// List directory contents
    async fn list_dir(&self, path: &Path) -> StorageResult<Vec<PathBuf>>;

    /// Create directory (creates parent directories if needed)
    async fn create_dir(&self, path: &Path) -> StorageResult<()>;

    /// Delete directory (recursive)
    async fn delete_dir(&self, path: &Path) -> StorageResult<()>;

    /// Copy file
    async fn copy(&self, from: &Path, to: &Path) -> StorageResult<()>;

    /// Get file metadata
    async fn metadata(&self, path: &Path) -> StorageResult<FileMetadata>;

    /// Atomic write: write to temp file, then rename
    async fn atomic_write(&self, path: &Path, content: &[u8]) -> StorageResult<()>;
}

/// File metadata
#[derive(Debug, Clone)]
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

/// Local file system implementation with path validation
pub struct LocalFileSystem {
    /// Path validator for security
    validator: Option<Arc<PathValidator>>,
}

impl LocalFileSystem {
    /// Create a new local file system without path validation
    pub fn new() -> Self {
        LocalFileSystem { validator: None }
    }

    /// Create a new local file system with path validation
    pub fn with_validator(validator: PathValidator) -> Self {
        LocalFileSystem {
            validator: Some(Arc::new(validator)),
        }
    }

    /// Validate a path if validator is configured
    fn validate_path(&self, path: &Path) -> StorageResult<PathBuf> {
        if let Some(validator) = &self.validator {
            let path_str = path.to_str().ok_or_else(|| {
                StorageError::InvalidPath("Path contains invalid UTF-8".to_string())
            })?;
            validator
                .validate_path(path_str)
                .map_err(|e| StorageError::SecurityError(e.to_string()))
        } else {
            Ok(path.to_path_buf())
        }
    }
}

impl Default for LocalFileSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl FileSystem for LocalFileSystem {
    async fn read(&self, path: &Path) -> StorageResult<Vec<u8>> {
        let validated_path = self.validate_path(path)?;
        tokio::fs::read(&validated_path)
            .await
            .map_err(StorageError::Io)
    }

    async fn write(&self, path: &Path, content: &[u8]) -> StorageResult<()> {
        let validated_path = self.validate_path(path)?;

        // Ensure parent directory exists
        if let Some(parent) = validated_path.parent() {
            if !parent.as_os_str().is_empty() {
                tokio::fs::create_dir_all(parent).await?;
            }
        }

        tokio::fs::write(&validated_path, content)
            .await
            .map_err(StorageError::Io)
    }

    async fn exists(&self, path: &Path) -> StorageResult<bool> {
        let validated_path = self.validate_path(path)?;
        Ok(validated_path.exists())
    }

    async fn delete(&self, path: &Path) -> StorageResult<()> {
        let validated_path = self.validate_path(path)?;

        if !self.exists(path).await? {
            return Err(StorageError::file_not_found(
                validated_path.display().to_string(),
            ));
        }

        tokio::fs::remove_file(&validated_path)
            .await
            .map_err(StorageError::Io)
    }

    async fn list_dir(&self, path: &Path) -> StorageResult<Vec<PathBuf>> {
        let validated_path = self.validate_path(path)?;

        if !self.exists(path).await? {
            return Err(StorageError::directory_not_found(
                validated_path.display().to_string(),
            ));
        }

        let mut entries = Vec::new();
        let mut dir = tokio::fs::read_dir(&validated_path)
            .await
            .map_err(StorageError::Io)?;

        while let Some(entry) = dir.next_entry().await.map_err(StorageError::Io)? {
            entries.push(entry.path());
        }

        Ok(entries)
    }

    async fn create_dir(&self, path: &Path) -> StorageResult<()> {
        let validated_path = self.validate_path(path)?;
        tokio::fs::create_dir_all(&validated_path)
            .await
            .map_err(StorageError::Io)
    }

    async fn delete_dir(&self, path: &Path) -> StorageResult<()> {
        let validated_path = self.validate_path(path)?;

        if !self.exists(path).await? {
            return Err(StorageError::directory_not_found(
                validated_path.display().to_string(),
            ));
        }

        tokio::fs::remove_dir_all(&validated_path)
            .await
            .map_err(StorageError::Io)
    }

    async fn copy(&self, from: &Path, to: &Path) -> StorageResult<()> {
        let validated_from = self.validate_path(from)?;
        let validated_to = self.validate_path(to)?;

        if !self.exists(from).await? {
            return Err(StorageError::file_not_found(
                validated_from.display().to_string(),
            ));
        }

        // Ensure parent directory exists
        if let Some(parent) = validated_to.parent() {
            if !parent.as_os_str().is_empty() {
                self.create_dir(parent).await?;
            }
        }

        tokio::fs::copy(&validated_from, &validated_to)
            .await
            .map_err(StorageError::Io)?;

        Ok(())
    }

    async fn metadata(&self, path: &Path) -> StorageResult<FileMetadata> {
        let validated_path = self.validate_path(path)?;
        let meta = tokio::fs::metadata(&validated_path)
            .await
            .map_err(StorageError::Io)?;

        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);

        Ok(FileMetadata {
            size: meta.len(),
            is_dir: meta.is_dir(),
            modified,
            permissions: 0o644, // Default permissions
        })
    }

    async fn atomic_write(&self, path: &Path, content: &[u8]) -> StorageResult<()> {
        let validated_path = self.validate_path(path)?;

        // Create temp file in same directory for atomic rename
        let temp_path = if let Some(parent) = validated_path.parent() {
            parent.join(format!(".tmp-{}", uuid::Uuid::new_v4()))
        } else {
            PathBuf::from(format!(".tmp-{}", uuid::Uuid::new_v4()))
        };

        // Write to temp file
        self.write(&temp_path, content).await?;

        // Atomic rename
        tokio::fs::rename(&temp_path, &validated_path)
            .await
            .map_err(|e| {
                // Clean up temp file on error
                let _ = std::fs::remove_file(&temp_path);
                StorageError::Io(e)
            })?;

        Ok(())
    }
}
