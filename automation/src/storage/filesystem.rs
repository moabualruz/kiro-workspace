//! File system abstraction layer
//!
//! Provides a trait-based abstraction for file system operations,
//! enabling support for local file system, in-memory, and cloud storage backends.

use crate::storage::{StorageError, StorageResult};
use async_trait::async_trait;
use std::path::{Path, PathBuf};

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

/// Local file system implementation
pub struct LocalFileSystem;

#[async_trait]
impl FileSystem for LocalFileSystem {
    async fn read(&self, path: &Path) -> StorageResult<Vec<u8>> {
        tokio::fs::read(path).await.map_err(|e| StorageError::Io(e))
    }

    async fn write(&self, path: &Path, content: &[u8]) -> StorageResult<()> {
        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                tokio::fs::create_dir_all(parent).await?;
            }
        }

        tokio::fs::write(path, content)
            .await
            .map_err(|e| StorageError::Io(e))
    }

    async fn exists(&self, path: &Path) -> StorageResult<bool> {
        Ok(path.exists())
    }

    async fn delete(&self, path: &Path) -> StorageResult<()> {
        if !self.exists(path).await? {
            return Err(StorageError::file_not_found(path.display().to_string()));
        }

        tokio::fs::remove_file(path)
            .await
            .map_err(|e| StorageError::Io(e))
    }

    async fn list_dir(&self, path: &Path) -> StorageResult<Vec<PathBuf>> {
        if !self.exists(path).await? {
            return Err(StorageError::directory_not_found(
                path.display().to_string(),
            ));
        }

        let mut entries = Vec::new();
        let mut dir = tokio::fs::read_dir(path)
            .await
            .map_err(|e| StorageError::Io(e))?;

        while let Some(entry) = dir.next_entry().await.map_err(|e| StorageError::Io(e))? {
            entries.push(entry.path());
        }

        Ok(entries)
    }

    async fn create_dir(&self, path: &Path) -> StorageResult<()> {
        tokio::fs::create_dir_all(path)
            .await
            .map_err(|e| StorageError::Io(e))
    }

    async fn delete_dir(&self, path: &Path) -> StorageResult<()> {
        if !self.exists(path).await? {
            return Err(StorageError::directory_not_found(
                path.display().to_string(),
            ));
        }

        tokio::fs::remove_dir_all(path)
            .await
            .map_err(|e| StorageError::Io(e))
    }

    async fn copy(&self, from: &Path, to: &Path) -> StorageResult<()> {
        if !self.exists(from).await? {
            return Err(StorageError::file_not_found(from.display().to_string()));
        }

        // Ensure parent directory exists
        if let Some(parent) = to.parent() {
            if !parent.as_os_str().is_empty() {
                self.create_dir(parent).await?;
            }
        }

        tokio::fs::copy(from, to)
            .await
            .map_err(|e| StorageError::Io(e))?;

        Ok(())
    }

    async fn metadata(&self, path: &Path) -> StorageResult<FileMetadata> {
        let meta = tokio::fs::metadata(path)
            .await
            .map_err(|e| StorageError::Io(e))?;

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
        // Create temp file in same directory for atomic rename
        let temp_path = if let Some(parent) = path.parent() {
            parent.join(format!(".tmp-{}", uuid::Uuid::new_v4()))
        } else {
            PathBuf::from(format!(".tmp-{}", uuid::Uuid::new_v4()))
        };

        // Write to temp file
        self.write(&temp_path, content).await?;

        // Atomic rename
        tokio::fs::rename(&temp_path, path).await.map_err(|e| {
            // Clean up temp file on error
            let _ = std::fs::remove_file(&temp_path);
            StorageError::Io(e)
        })?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_write_and_read() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        let content = b"Hello, World!";
        fs.write(&file_path, content).await.unwrap();

        let read_content = fs.read(&file_path).await.unwrap();
        assert_eq!(read_content, content);
    }

    #[tokio::test]
    async fn test_exists() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        assert!(!fs.exists(&file_path).await.unwrap());

        fs.write(&file_path, b"test").await.unwrap();
        assert!(fs.exists(&file_path).await.unwrap());
    }

    #[tokio::test]
    async fn test_delete() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        fs.write(&file_path, b"test").await.unwrap();
        assert!(fs.exists(&file_path).await.unwrap());

        fs.delete(&file_path).await.unwrap();
        assert!(!fs.exists(&file_path).await.unwrap());
    }

    #[tokio::test]
    async fn test_create_dir() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();
        let dir_path = temp_dir.path().join("subdir");

        fs.create_dir(&dir_path).await.unwrap();
        assert!(dir_path.exists());
    }

    #[tokio::test]
    async fn test_list_dir() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();

        fs.write(&temp_dir.path().join("file1.txt"), b"1")
            .await
            .unwrap();
        fs.write(&temp_dir.path().join("file2.txt"), b"2")
            .await
            .unwrap();

        let entries = fs.list_dir(temp_dir.path()).await.unwrap();
        assert_eq!(entries.len(), 2);
    }

    #[tokio::test]
    async fn test_atomic_write() {
        let fs = LocalFileSystem;
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        fs.atomic_write(&file_path, b"atomic").await.unwrap();
        let content = fs.read(&file_path).await.unwrap();
        assert_eq!(content, b"atomic");
    }
}
