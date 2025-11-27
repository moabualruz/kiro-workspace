//! Mock implementation of StorageProvider trait
//!
//! Provides a configurable in-memory mock for testing storage operations
//! without requiring actual file system access.

use async_trait::async_trait;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use workspace_tools::core::abstractions::storage_provider::{
    FileMetadata, StorageProvider, StorageProviderError, StorageProviderResult,
};

/// In-memory file storage for mocking
#[derive(Clone, Debug)]
struct InMemoryFile {
    /// File content
    content: Vec<u8>,
    /// File metadata
    metadata: FileMetadata,
}

/// Mock implementation of StorageProvider trait
///
/// Stores files in memory for testing without file system access.
/// Allows configuring mock behavior for testing:
/// - Success/failure scenarios
/// - File existence checks
/// - Directory operations
/// - Metadata tracking
///
/// # Example
///
/// ```ignore
/// let mock = MockStorageProvider::new();
/// mock.write(Path::new("src/main.rs"), b"fn main() {}").await?;
///
/// let content = mock.read(Path::new("src/main.rs")).await?;
/// assert_eq!(content, b"fn main() {}");
/// ```
pub struct MockStorageProvider {
    /// In-memory file storage
    files: Arc<Mutex<HashMap<String, InMemoryFile>>>,
    /// Whether operations should fail
    should_fail: Arc<Mutex<bool>>,
    /// Error message to return on failure
    error_message: Arc<Mutex<String>>,
    /// Call count for tracking
    call_count: Arc<Mutex<usize>>,
}

impl MockStorageProvider {
    /// Create a new mock storage provider
    pub fn new() -> Self {
        Self {
            files: Arc::new(Mutex::new(HashMap::new())),
            should_fail: Arc::new(Mutex::new(false)),
            error_message: Arc::new(Mutex::new("Mock storage operation failed".to_string())),
            call_count: Arc::new(Mutex::new(0)),
        }
    }

    /// Set whether operations should fail
    pub fn set_should_fail(&self, should_fail: bool) {
        *self.should_fail.lock().unwrap() = should_fail;
    }

    /// Set the error message to return on failure
    pub fn set_error_message(&self, message: impl Into<String>) {
        *self.error_message.lock().unwrap() = message.into();
    }

    /// Pre-populate a file in storage
    pub fn add_file(&self, path: impl Into<String>, content: impl Into<Vec<u8>>) {
        let path_str = path.into();
        let content_vec = content.into();
        let file = InMemoryFile {
            metadata: FileMetadata {
                size: content_vec.len() as u64,
                is_dir: false,
                modified: 0,
                permissions: 0o644,
            },
            content: content_vec,
        };
        self.files.lock().unwrap().insert(path_str, file);
    }

    /// Pre-populate a directory in storage
    pub fn add_directory(&self, path: impl Into<String>) {
        let path_str = path.into();
        let file = InMemoryFile {
            metadata: FileMetadata {
                size: 0,
                is_dir: true,
                modified: 0,
                permissions: 0o755,
            },
            content: vec![],
        };
        self.files.lock().unwrap().insert(path_str, file);
    }

    /// Get the number of times any operation was called
    pub fn get_call_count(&self) -> usize {
        *self.call_count.lock().unwrap()
    }

    /// Reset call count
    pub fn reset_call_count(&self) {
        *self.call_count.lock().unwrap() = 0;
    }

    /// Get all stored files
    pub fn get_files(&self) -> Vec<String> {
        self.files.lock().unwrap().keys().cloned().collect()
    }

    /// Clear all stored files
    pub fn clear(&self) {
        self.files.lock().unwrap().clear();
    }

    /// Helper to normalize paths
    fn normalize_path(path: &Path) -> String {
        path.to_string_lossy().replace('\\', "/")
    }

    /// Helper to check if should fail
    fn check_fail(&self) -> StorageProviderResult<()> {
        if *self.should_fail.lock().unwrap() {
            let error_msg = self.error_message.lock().unwrap().clone();
            return Err(StorageProviderError::io_error(error_msg));
        }
        Ok(())
    }

    /// Helper to increment call count
    fn increment_call_count(&self) {
        *self.call_count.lock().unwrap() += 1;
    }
}

impl Default for MockStorageProvider {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl StorageProvider for MockStorageProvider {
    async fn read(&self, path: &Path) -> StorageProviderResult<Vec<u8>> {
        self.increment_call_count();
        self.check_fail()?;

        let path_str = Self::normalize_path(path);
        let files = self.files.lock().unwrap();

        files
            .get(&path_str)
            .map(|f| f.content.clone())
            .ok_or_else(|| StorageProviderError::file_not_found(&path_str))
    }

    async fn write(&self, path: &Path, content: &[u8]) -> StorageProviderResult<()> {
        self.increment_call_count();
        self.check_fail()?;

        let path_str = Self::normalize_path(path);
        let file = InMemoryFile {
            metadata: FileMetadata {
                size: content.len() as u64,
                is_dir: false,
                modified: 0,
                permissions: 0o644,
            },
            content: content.to_vec(),
        };

        self.files.lock().unwrap().insert(path_str, file);
        Ok(())
    }

    async fn exists(&self, path: &Path) -> StorageProviderResult<bool> {
        self.increment_call_count();
        self.check_fail()?;

        let path_str = Self::normalize_path(path);
        Ok(self.files.lock().unwrap().contains_key(&path_str))
    }

    async fn delete(&self, path: &Path) -> StorageProviderResult<()> {
        self.increment_call_count();
        self.check_fail()?;

        let path_str = Self::normalize_path(path);
        let files = self.files.lock().unwrap();

        if !files.contains_key(&path_str) {
            return Err(StorageProviderError::file_not_found(&path_str));
        }

        drop(files);
        self.files.lock().unwrap().remove(&path_str);
        Ok(())
    }

    async fn list_dir(&self, path: &Path) -> StorageProviderResult<Vec<String>> {
        self.increment_call_count();
        self.check_fail()?;

        let path_str = Self::normalize_path(path);
        let files = self.files.lock().unwrap();

        // Check if directory exists
        if !files.contains_key(&path_str) {
            return Err(StorageProviderError::directory_not_found(&path_str));
        }

        // Find all files that start with this directory path
        let prefix = if path_str.ends_with('/') {
            path_str.clone()
        } else {
            format!("{}/", path_str)
        };

        let entries: Vec<String> = files
            .keys()
            .filter(|k| k.starts_with(&prefix))
            .cloned()
            .collect();

        Ok(entries)
    }

    async fn create_dir(&self, path: &Path) -> StorageProviderResult<()> {
        self.increment_call_count();
        self.check_fail()?;

        let path_str = Self::normalize_path(path);
        let file = InMemoryFile {
            metadata: FileMetadata {
                size: 0,
                is_dir: true,
                modified: 0,
                permissions: 0o755,
            },
            content: vec![],
        };

        self.files.lock().unwrap().insert(path_str, file);
        Ok(())
    }

    async fn delete_dir(&self, path: &Path) -> StorageProviderResult<()> {
        self.increment_call_count();
        self.check_fail()?;

        let path_str = Self::normalize_path(path);
        let files = self.files.lock().unwrap();

        if !files.contains_key(&path_str) {
            return Err(StorageProviderError::directory_not_found(&path_str));
        }

        drop(files);
        self.files.lock().unwrap().remove(&path_str);
        Ok(())
    }

    async fn copy(&self, from: &Path, to: &Path) -> StorageProviderResult<()> {
        self.increment_call_count();
        self.check_fail()?;

        let from_str = Self::normalize_path(from);
        let to_str = Self::normalize_path(to);

        let files = self.files.lock().unwrap();
        let file = files
            .get(&from_str)
            .ok_or_else(|| StorageProviderError::file_not_found(&from_str))?
            .clone();

        drop(files);
        self.files.lock().unwrap().insert(to_str, file);
        Ok(())
    }

    async fn metadata(&self, path: &Path) -> StorageProviderResult<FileMetadata> {
        self.increment_call_count();
        self.check_fail()?;

        let path_str = Self::normalize_path(path);
        let files = self.files.lock().unwrap();

        files
            .get(&path_str)
            .map(|f| f.metadata.clone())
            .ok_or_else(|| StorageProviderError::invalid_path(&path_str))
    }

    async fn atomic_write(&self, path: &Path, content: &[u8]) -> StorageProviderResult<()> {
        self.increment_call_count();
        self.check_fail()?;

        // For mock, atomic_write is same as write
        self.write(path, content).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_write_and_read() {
        let mock = MockStorageProvider::new();
        let path = Path::new("test.txt");
        let content = b"Hello, World!";

        mock.write(path, content).await.unwrap();
        let read_content = mock.read(path).await.unwrap();

        assert_eq!(read_content, content);
    }

    #[tokio::test]
    async fn test_mock_exists() {
        let mock = MockStorageProvider::new();
        let path = Path::new("test.txt");

        assert!(!mock.exists(path).await.unwrap());

        mock.write(path, b"content").await.unwrap();
        assert!(mock.exists(path).await.unwrap());
    }

    #[tokio::test]
    async fn test_mock_delete() {
        let mock = MockStorageProvider::new();
        let path = Path::new("test.txt");

        mock.write(path, b"content").await.unwrap();
        assert!(mock.exists(path).await.unwrap());

        mock.delete(path).await.unwrap();
        assert!(!mock.exists(path).await.unwrap());
    }

    #[tokio::test]
    async fn test_mock_delete_nonexistent() {
        let mock = MockStorageProvider::new();
        let path = Path::new("nonexistent.txt");

        let result = mock.delete(path).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_create_dir() {
        let mock = MockStorageProvider::new();
        let path = Path::new("test_dir");

        mock.create_dir(path).await.unwrap();
        assert!(mock.exists(path).await.unwrap());
    }

    #[tokio::test]
    async fn test_mock_copy() {
        let mock = MockStorageProvider::new();
        let from = Path::new("source.txt");
        let to = Path::new("dest.txt");

        mock.write(from, b"content").await.unwrap();
        mock.copy(from, to).await.unwrap();

        let content = mock.read(to).await.unwrap();
        assert_eq!(content, b"content");
    }

    #[tokio::test]
    async fn test_mock_tracks_calls() {
        let mock = MockStorageProvider::new();
        assert_eq!(mock.get_call_count(), 0);

        let path = Path::new("test.txt");
        let _ = mock.write(path, b"content").await;
        assert_eq!(mock.get_call_count(), 1);

        let _ = mock.read(path).await;
        assert_eq!(mock.get_call_count(), 2);
    }

    #[tokio::test]
    async fn test_mock_can_fail() {
        let mock = MockStorageProvider::new();
        mock.set_should_fail(true);
        mock.set_error_message("Test error");

        let path = Path::new("test.txt");
        let result = mock.write(path, b"content").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mock_metadata() {
        let mock = MockStorageProvider::new();
        let path = Path::new("test.txt");

        mock.write(path, b"content").await.unwrap();
        let metadata = mock.metadata(path).await.unwrap();

        assert_eq!(metadata.size, 7);
        assert!(!metadata.is_dir);
    }
}
