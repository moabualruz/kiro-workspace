//! Document Storage Interface and Implementations

use crate::document_management::{DocumentContent, DocumentError, DocumentMetadata, DocumentResult};
use async_trait::async_trait;
use std::path::PathBuf;
use tokio::fs;

/// Document storage trait
#[async_trait]
pub trait DocumentStorage: Send + Sync {
    /// Store document content
    async fn store(&self, document_id: &str, content: &[u8]) -> DocumentResult<()>;

    /// Retrieve document content
    async fn retrieve(&self, document_id: &str) -> DocumentResult<Vec<u8>>;

    /// Delete document
    async fn delete(&self, document_id: &str) -> DocumentResult<()>;

    /// Check if document exists
    async fn exists(&self, document_id: &str) -> DocumentResult<bool>;

    /// Get document size
    async fn size(&self, document_id: &str) -> DocumentResult<u64>;
}

/// Filesystem-based document storage
pub struct FilesystemStorage {
    base_path: PathBuf,
}

impl FilesystemStorage {
    /// Create new filesystem storage
    pub fn new(base_path: impl Into<PathBuf>) -> Self {
        FilesystemStorage {
            base_path: base_path.into(),
        }
    }

    /// Get document path
    fn get_document_path(&self, document_id: &str) -> PathBuf {
        self.base_path.join(document_id)
    }

    /// Ensure base directory exists
    async fn ensure_base_dir(&self) -> DocumentResult<()> {
        fs::create_dir_all(&self.base_path).await?;
        Ok(())
    }
}

#[async_trait]
impl DocumentStorage for FilesystemStorage {
    async fn store(&self, document_id: &str, content: &[u8]) -> DocumentResult<()> {
        self.ensure_base_dir().await?;

        if content.is_empty() {
            return Err(DocumentError::empty_file());
        }

        let path = self.get_document_path(document_id);
        fs::write(&path, content).await?;
        Ok(())
    }

    async fn retrieve(&self, document_id: &str) -> DocumentResult<Vec<u8>> {
        let path = self.get_document_path(document_id);

        if !path.exists() {
            return Err(DocumentError::not_found(document_id));
        }

        let content = fs::read(&path).await?;
        Ok(content)
    }

    async fn delete(&self, document_id: &str) -> DocumentResult<()> {
        let path = self.get_document_path(document_id);

        if !path.exists() {
            return Err(DocumentError::not_found(document_id));
        }

        fs::remove_file(&path).await?;
        Ok(())
    }

    async fn exists(&self, document_id: &str) -> DocumentResult<bool> {
        let path = self.get_document_path(document_id);
        Ok(path.exists())
    }

    async fn size(&self, document_id: &str) -> DocumentResult<u64> {
        let path = self.get_document_path(document_id);

        if !path.exists() {
            return Err(DocumentError::not_found(document_id));
        }

        let metadata = fs::metadata(&path).await?;
        Ok(metadata.len())
    }
}

/// In-memory storage for testing
#[cfg(test)]
pub struct MemoryStorage {
    documents: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<String, Vec<u8>>>>,
}

#[cfg(test)]
impl MemoryStorage {
    /// Create new memory storage
    pub fn new() -> Self {
        MemoryStorage {
            documents: std::sync::Arc::new(std::sync::Mutex::new(
                std::collections::HashMap::new(),
            )),
        }
    }
}

#[cfg(test)]
#[async_trait]
impl DocumentStorage for MemoryStorage {
    async fn store(&self, document_id: &str, content: &[u8]) -> DocumentResult<()> {
        if content.is_empty() {
            return Err(DocumentError::empty_file());
        }

        let mut docs = self.documents.lock().unwrap();
        docs.insert(document_id.to_string(), content.to_vec());
        Ok(())
    }

    async fn retrieve(&self, document_id: &str) -> DocumentResult<Vec<u8>> {
        let docs = self.documents.lock().unwrap();
        docs.get(document_id)
            .cloned()
            .ok_or_else(|| DocumentError::not_found(document_id))
    }

    async fn delete(&self, document_id: &str) -> DocumentResult<()> {
        let mut docs = self.documents.lock().unwrap();
        docs.remove(document_id)
            .ok_or_else(|| DocumentError::not_found(document_id))?;
        Ok(())
    }

    async fn exists(&self, document_id: &str) -> DocumentResult<bool> {
        let docs = self.documents.lock().unwrap();
        Ok(docs.contains_key(document_id))
    }

    async fn size(&self, document_id: &str) -> DocumentResult<u64> {
        let docs = self.documents.lock().unwrap();
        docs.get(document_id)
            .map(|content| content.len() as u64)
            .ok_or_else(|| DocumentError::not_found(document_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_filesystem_storage_store_and_retrieve() {
        let temp_dir = TempDir::new().unwrap();
        let storage = FilesystemStorage::new(temp_dir.path());

        let content = b"test content";
        storage.store("doc-1", content).await.unwrap();

        let retrieved = storage.retrieve("doc-1").await.unwrap();
        assert_eq!(retrieved, content);
    }

    #[tokio::test]
    async fn test_filesystem_storage_delete() {
        let temp_dir = TempDir::new().unwrap();
        let storage = FilesystemStorage::new(temp_dir.path());

        storage.store("doc-1", b"test").await.unwrap();
        assert!(storage.exists("doc-1").await.unwrap());

        storage.delete("doc-1").await.unwrap();
        assert!(!storage.exists("doc-1").await.unwrap());
    }

    #[tokio::test]
    async fn test_filesystem_storage_empty_file() {
        let temp_dir = TempDir::new().unwrap();
        let storage = FilesystemStorage::new(temp_dir.path());

        let result = storage.store("doc-1", b"").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_memory_storage() {
        let storage = MemoryStorage::new();

        let content = b"test content";
        storage.store("doc-1", content).await.unwrap();

        let retrieved = storage.retrieve("doc-1").await.unwrap();
        assert_eq!(retrieved, content);

        storage.delete("doc-1").await.unwrap();
        let result = storage.retrieve("doc-1").await;
        assert!(result.is_err());
    }
}
