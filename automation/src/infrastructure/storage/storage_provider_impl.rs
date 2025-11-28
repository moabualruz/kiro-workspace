//! StorageProvider trait implementation
//!
//! This module provides the implementation of the StorageProvider trait
//! for storage operations, enabling dependency injection.

use crate::core::abstractions::storage_provider::{
    FileMetadata, StorageProvider, StorageProviderError, StorageProviderResult,
};
use crate::infrastructure::storage::filesystem::{FileSystem, LocalFileSystem};
use async_trait::async_trait;
use std::path::Path;

/// Wrapper to make file system storage implement StorageProvider
pub struct StorageProviderAdapter {
    filesystem: Box<dyn FileSystem>,
}

impl StorageProviderAdapter {
    /// Create a new StorageProvider adapter with local file system
    pub fn new() -> Self {
        Self {
            filesystem: Box::new(LocalFileSystem::new()),
        }
    }

    /// Create a new StorageProvider adapter with custom file system
    pub fn with_filesystem(filesystem: Box<dyn FileSystem>) -> Self {
        Self { filesystem }
    }
}

impl Default for StorageProviderAdapter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl StorageProvider for StorageProviderAdapter {
    async fn read(&self, path: &Path) -> StorageProviderResult<Vec<u8>> {
        self.filesystem
            .read(path)
            .await
            .map_err(|e| StorageProviderError::io_error(format!("{}", e)))
    }

    async fn write(&self, path: &Path, content: &[u8]) -> StorageProviderResult<()> {
        self.filesystem
            .write(path, content)
            .await
            .map_err(|e| StorageProviderError::io_error(format!("{}", e)))
    }

    async fn exists(&self, path: &Path) -> StorageProviderResult<bool> {
        self.filesystem
            .exists(path)
            .await
            .map_err(|e| StorageProviderError::io_error(format!("{}", e)))
    }

    async fn delete(&self, path: &Path) -> StorageProviderResult<()> {
        self.filesystem
            .delete(path)
            .await
            .map_err(|e| StorageProviderError::io_error(format!("{}", e)))
    }

    async fn list_dir(&self, path: &Path) -> StorageProviderResult<Vec<String>> {
        let entries = self
            .filesystem
            .list_dir(path)
            .await
            .map_err(|e| StorageProviderError::io_error(format!("{}", e)))?;

        Ok(entries
            .into_iter()
            .filter_map(|p| p.to_str().map(|s| s.to_string()))
            .collect())
    }

    async fn create_dir(&self, path: &Path) -> StorageProviderResult<()> {
        self.filesystem
            .create_dir(path)
            .await
            .map_err(|e| StorageProviderError::io_error(format!("{}", e)))
    }

    async fn delete_dir(&self, path: &Path) -> StorageProviderResult<()> {
        self.filesystem
            .delete_dir(path)
            .await
            .map_err(|e| StorageProviderError::io_error(format!("{}", e)))
    }

    async fn copy(&self, from: &Path, to: &Path) -> StorageProviderResult<()> {
        self.filesystem
            .copy(from, to)
            .await
            .map_err(|e| StorageProviderError::io_error(format!("{}", e)))
    }

    async fn metadata(&self, path: &Path) -> StorageProviderResult<FileMetadata> {
        let meta = self
            .filesystem
            .metadata(path)
            .await
            .map_err(|e| StorageProviderError::io_error(format!("{}", e)))?;

        Ok(FileMetadata {
            size: meta.size,
            is_dir: meta.is_dir,
            modified: meta.modified,
            permissions: meta.permissions,
        })
    }

    async fn atomic_write(&self, path: &Path, content: &[u8]) -> StorageProviderResult<()> {
        self.filesystem
            .atomic_write(path, content)
            .await
            .map_err(|e| StorageProviderError::io_error(format!("{}", e)))
    }
}
