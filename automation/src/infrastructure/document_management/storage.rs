//! Document Storage Interface and Implementations
//!
//! All document storage operations are validated using PathValidator to prevent
//! directory traversal attacks.

use crate::infrastructure::document_management::{DocumentError, DocumentResult};
use crate::infrastructure::security::PathValidator;
use async_trait::async_trait;
use std::path::{Path, PathBuf};
use std::sync::Arc;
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

/// Filesystem-based document storage with path validation
pub struct FilesystemStorage {
    base_path: PathBuf,
    /// Path validator for security
    validator: Option<Arc<PathValidator>>,
}

impl FilesystemStorage {
    /// Create new filesystem storage without path validation
    pub fn new(base_path: impl Into<PathBuf>) -> Self {
        FilesystemStorage {
            base_path: base_path.into(),
            validator: None,
        }
    }

    /// Create new filesystem storage with path validation
    pub fn with_validator(base_path: impl Into<PathBuf>, validator: PathValidator) -> Self {
        FilesystemStorage {
            base_path: base_path.into(),
            validator: Some(Arc::new(validator)),
        }
    }

    /// Get document path
    fn get_document_path(&self, document_id: &str) -> PathBuf {
        self.base_path.join(document_id)
    }

    /// Validate a document path if validator is configured
    fn validate_path(&self, path: &Path) -> DocumentResult<PathBuf> {
        if let Some(validator) = &self.validator {
            let path_str = path
                .to_str()
                .ok_or_else(|| DocumentError::invalid_path(
                    "Path contains invalid UTF-8".to_string(),
                ))?;
            validator
                .validate_path(path_str)
                .map_err(|e| DocumentError::security_error(e.to_string()))
        } else {
            Ok(path.to_path_buf())
        }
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
        let validated_path = self.validate_path(&path)?;
        fs::write(&validated_path, content).await?;
        Ok(())
    }

    async fn retrieve(&self, document_id: &str) -> DocumentResult<Vec<u8>> {
        let path = self.get_document_path(document_id);
        let validated_path = self.validate_path(&path)?;

        if !validated_path.exists() {
            return Err(DocumentError::not_found(document_id));
        }

        let content = fs::read(&validated_path).await?;
        Ok(content)
    }

    async fn delete(&self, document_id: &str) -> DocumentResult<()> {
        let path = self.get_document_path(document_id);
        let validated_path = self.validate_path(&path)?;

        if !validated_path.exists() {
            return Err(DocumentError::not_found(document_id));
        }

        fs::remove_file(&validated_path).await?;
        Ok(())
    }

    async fn exists(&self, document_id: &str) -> DocumentResult<bool> {
        let path = self.get_document_path(document_id);
        let validated_path = self.validate_path(&path)?;
        Ok(validated_path.exists())
    }

    async fn size(&self, document_id: &str) -> DocumentResult<u64> {
        let path = self.get_document_path(document_id);
        let validated_path = self.validate_path(&path)?;

        if !validated_path.exists() {
            return Err(DocumentError::not_found(document_id));
        }

        let metadata = fs::metadata(&validated_path).await?;
        Ok(metadata.len())
    }
}
