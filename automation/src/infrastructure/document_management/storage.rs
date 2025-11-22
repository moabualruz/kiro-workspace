//! Document Storage Interface and Implementations

use crate::infrastructure::document_management::{DocumentError, DocumentResult};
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

