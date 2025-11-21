//! Document Versioning System

use crate::document_management::{DocumentMetadata, DocumentResult, DocumentError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Document version information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentVersion {
    /// Version number (1-based)
    pub version_number: u32,
    /// Document metadata for this version
    pub metadata: DocumentMetadata,
    /// Previous version ID (if any)
    pub previous_version_id: Option<String>,
    /// Version creation timestamp (ISO 8601)
    pub created_at: String,
    /// User who created this version
    pub created_by: String,
    /// Change description
    pub change_description: Option<String>,
}

impl DocumentVersion {
    /// Create new document version
    pub fn new(
        version_number: u32,
        metadata: DocumentMetadata,
        created_by: impl Into<String>,
    ) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        DocumentVersion {
            version_number,
            metadata,
            previous_version_id: None,
            created_at: now,
            created_by: created_by.into(),
            change_description: None,
        }
    }

    /// Set previous version ID
    pub fn with_previous_version(mut self, previous_id: impl Into<String>) -> Self {
        self.previous_version_id = Some(previous_id.into());
        self
    }

    /// Set change description
    pub fn with_change_description(mut self, description: impl Into<String>) -> Self {
        self.change_description = Some(description.into());
        self
    }

    /// Validate version
    pub fn validate(&self) -> DocumentResult<()> {
        if self.version_number == 0 {
            return Err(DocumentError::validation_error("Version number must be >= 1"));
        }
        self.metadata.validate()?;
        Ok(())
    }
}

/// Document version history
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentVersionHistory {
    /// Document ID
    pub document_id: String,
    /// All versions (ordered by version number)
    pub versions: Vec<DocumentVersion>,
    /// Current version number
    pub current_version: u32,
}

impl DocumentVersionHistory {
    /// Create new version history
    pub fn new(document_id: impl Into<String>) -> Self {
        DocumentVersionHistory {
            document_id: document_id.into(),
            versions: Vec::new(),
            current_version: 0,
        }
    }

    /// Add new version
    pub fn add_version(&mut self, mut version: DocumentVersion) -> DocumentResult<()> {
        version.validate()?;

        // Set previous version if not first
        if !self.versions.is_empty() {
            let last_version = &self.versions[self.versions.len() - 1];
            version.previous_version_id = Some(last_version.metadata.id.clone());
        }

        self.versions.push(version);
        self.current_version = self.versions.len() as u32;
        Ok(())
    }

    /// Get current version
    pub fn get_current_version(&self) -> Option<&DocumentVersion> {
        if self.current_version == 0 {
            None
        } else {
            self.versions.get((self.current_version - 1) as usize)
        }
    }

    /// Get version by number
    pub fn get_version(&self, version_number: u32) -> Option<&DocumentVersion> {
        if version_number == 0 || version_number > self.current_version {
            None
        } else {
            self.versions.get((version_number - 1) as usize)
        }
    }

    /// Get all versions
    pub fn get_all_versions(&self) -> &[DocumentVersion] {
        &self.versions
    }

    /// Compare two versions
    pub fn compare_versions(
        &self,
        version1: u32,
        version2: u32,
    ) -> DocumentResult<VersionComparison> {
        let v1 = self
            .get_version(version1)
            .ok_or_else(|| DocumentError::not_found(format!("Version {}", version1)))?;

        let v2 = self
            .get_version(version2)
            .ok_or_else(|| DocumentError::not_found(format!("Version {}", version2)))?;

        Ok(VersionComparison {
            version1_number: version1,
            version2_number: version2,
            version1_size: v1.metadata.size,
            version2_size: v2.metadata.size,
            version1_checksum: v1.metadata.checksum.clone(),
            version2_checksum: v2.metadata.checksum.clone(),
            size_difference: (v2.metadata.size as i64) - (v1.metadata.size as i64),
            checksums_match: v1.metadata.checksum == v2.metadata.checksum,
        })
    }

    /// Validate history consistency
    pub fn validate(&self) -> DocumentResult<()> {
        if self.versions.is_empty() && self.current_version != 0 {
            return Err(DocumentError::validation_error(
                "Current version mismatch: no versions but current_version > 0",
            ));
        }

        if !self.versions.is_empty() && self.current_version != self.versions.len() as u32 {
            return Err(DocumentError::validation_error(
                "Current version mismatch: version count doesn't match current_version",
            ));
        }

        // Verify version numbers are sequential
        for (idx, version) in self.versions.iter().enumerate() {
            if version.version_number != (idx + 1) as u32 {
                return Err(DocumentError::validation_error(
                    "Version numbers are not sequential",
                ));
            }
        }

        Ok(())
    }
}

/// Version comparison result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionComparison {
    /// First version number
    pub version1_number: u32,
    /// Second version number
    pub version2_number: u32,
    /// Size of first version
    pub version1_size: u64,
    /// Size of second version
    pub version2_size: u64,
    /// Checksum of first version
    pub version1_checksum: String,
    /// Checksum of second version
    pub version2_checksum: String,
    /// Size difference (v2 - v1)
    pub size_difference: i64,
    /// Whether checksums match
    pub checksums_match: bool,
}

/// Document versioning manager trait
#[async_trait::async_trait]
pub trait DocumentVersioningManager: Send + Sync {
    /// Create new version of document
    async fn create_version(
        &self,
        document_id: &str,
        metadata: DocumentMetadata,
        created_by: &str,
        change_description: Option<&str>,
    ) -> DocumentResult<DocumentVersion>;

    /// Get version history
    async fn get_version_history(&self, document_id: &str) -> DocumentResult<DocumentVersionHistory>;

    /// Get specific version
    async fn get_version(
        &self,
        document_id: &str,
        version_number: u32,
    ) -> DocumentResult<DocumentVersion>;

    /// Get current version
    async fn get_current_version(&self, document_id: &str) -> DocumentResult<DocumentVersion>;

    /// Compare versions
    async fn compare_versions(
        &self,
        document_id: &str,
        version1: u32,
        version2: u32,
    ) -> DocumentResult<VersionComparison>;

    /// Rollback to previous version
    async fn rollback_to_version(
        &self,
        document_id: &str,
        version_number: u32,
        rolled_back_by: &str,
    ) -> DocumentResult<DocumentVersion>;

    /// Get version count
    async fn get_version_count(&self, document_id: &str) -> DocumentResult<u32>;
}

/// Default document versioning manager implementation
pub struct DefaultDocumentVersioningManager {
    version_store: std::sync::Arc<tokio::sync::Mutex<HashMap<String, DocumentVersionHistory>>>,
}

impl DefaultDocumentVersioningManager {
    /// Create new versioning manager
    pub fn new() -> Self {
        DefaultDocumentVersioningManager {
            version_store: std::sync::Arc::new(tokio::sync::Mutex::new(HashMap::new())),
        }
    }
}

impl Default for DefaultDocumentVersioningManager {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl DocumentVersioningManager for DefaultDocumentVersioningManager {
    async fn create_version(
        &self,
        document_id: &str,
        metadata: DocumentMetadata,
        created_by: &str,
        change_description: Option<&str>,
    ) -> DocumentResult<DocumentVersion> {
        let mut store = self.version_store.lock().await;

        // Get or create history
        let history = store
            .entry(document_id.to_string())
            .or_insert_with(|| DocumentVersionHistory::new(document_id));

        // Create new version
        let version_number = history.current_version + 1;
        let mut version = DocumentVersion::new(version_number, metadata, created_by);

        if let Some(desc) = change_description {
            version = version.with_change_description(desc);
        }

        // Add to history
        history.add_version(version.clone())?;

        Ok(version)
    }

    async fn get_version_history(&self, document_id: &str) -> DocumentResult<DocumentVersionHistory> {
        let store = self.version_store.lock().await;
        store
            .get(document_id)
            .cloned()
            .ok_or_else(|| DocumentError::not_found(format!("No version history for {}", document_id)))
    }

    async fn get_version(
        &self,
        document_id: &str,
        version_number: u32,
    ) -> DocumentResult<DocumentVersion> {
        let store = self.version_store.lock().await;
        let history = store
            .get(document_id)
            .ok_or_else(|| DocumentError::not_found(format!("No version history for {}", document_id)))?;

        history
            .get_version(version_number)
            .cloned()
            .ok_or_else(|| DocumentError::not_found(format!("Version {} not found", version_number)))
    }

    async fn get_current_version(&self, document_id: &str) -> DocumentResult<DocumentVersion> {
        let store = self.version_store.lock().await;
        let history = store
            .get(document_id)
            .ok_or_else(|| DocumentError::not_found(format!("No version history for {}", document_id)))?;

        history
            .get_current_version()
            .cloned()
            .ok_or_else(|| DocumentError::not_found("No current version"))
    }

    async fn compare_versions(
        &self,
        document_id: &str,
        version1: u32,
        version2: u32,
    ) -> DocumentResult<VersionComparison> {
        let store = self.version_store.lock().await;
        let history = store
            .get(document_id)
            .ok_or_else(|| DocumentError::not_found(format!("No version history for {}", document_id)))?;

        history.compare_versions(version1, version2)
    }

    async fn rollback_to_version(
        &self,
        document_id: &str,
        version_number: u32,
        rolled_back_by: &str,
    ) -> DocumentResult<DocumentVersion> {
        let mut store = self.version_store.lock().await;
        let history = store
            .get_mut(document_id)
            .ok_or_else(|| DocumentError::not_found(format!("No version history for {}", document_id)))?;

        // Get the version to rollback to
        let version_to_restore = history
            .get_version(version_number)
            .ok_or_else(|| DocumentError::not_found(format!("Version {} not found", version_number)))?
            .clone();

        // Create new version as rollback
        let mut rollback_version = DocumentVersion::new(
            history.current_version + 1,
            version_to_restore.metadata.clone(),
            rolled_back_by,
        );

        rollback_version = rollback_version.with_change_description(format!(
            "Rollback to version {}",
            version_number
        ));

        history.add_version(rollback_version.clone())?;

        Ok(rollback_version)
    }

    async fn get_version_count(&self, document_id: &str) -> DocumentResult<u32> {
        let store = self.version_store.lock().await;
        let history = store
            .get(document_id)
            .ok_or_else(|| DocumentError::not_found(format!("No version history for {}", document_id)))?;

        Ok(history.current_version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_version_creation() {
        let metadata = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        let version = DocumentVersion::new(1, metadata, "user-1");
        assert_eq!(version.version_number, 1);
        assert_eq!(version.created_by, "user-1");
    }

    #[test]
    fn test_version_history_add() {
        let mut history = DocumentVersionHistory::new("doc-1");
        assert_eq!(history.current_version, 0);

        let metadata = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        let version = DocumentVersion::new(1, metadata, "user-1");
        history.add_version(version).unwrap();

        assert_eq!(history.current_version, 1);
        assert!(history.get_current_version().is_some());
    }

    #[test]
    fn test_version_history_validation() {
        let mut history = DocumentVersionHistory::new("doc-1");

        let metadata = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        let version = DocumentVersion::new(1, metadata, "user-1");
        history.add_version(version).unwrap();

        assert!(history.validate().is_ok());
    }

    #[test]
    fn test_version_comparison() {
        let mut history = DocumentVersionHistory::new("doc-1");

        let metadata1 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "checksum1",
        );

        let metadata2 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            2048,
            "user-1",
            "/storage/doc-1",
            "checksum2",
        );

        history.add_version(DocumentVersion::new(1, metadata1, "user-1")).unwrap();
        history.add_version(DocumentVersion::new(2, metadata2, "user-1")).unwrap();

        let comparison = history.compare_versions(1, 2).unwrap();
        assert_eq!(comparison.version1_number, 1);
        assert_eq!(comparison.version2_number, 2);
        assert_eq!(comparison.size_difference, 1024);
        assert!(!comparison.checksums_match);
    }

    #[tokio::test]
    async fn test_versioning_manager() {
        let manager = DefaultDocumentVersioningManager::new();

        let metadata = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "abc123",
        );

        let version = manager
            .create_version("doc-1", metadata, "user-1", Some("Initial version"))
            .await
            .unwrap();

        assert_eq!(version.version_number, 1);

        let count = manager.get_version_count("doc-1").await.unwrap();
        assert_eq!(count, 1);

        let retrieved = manager.get_current_version("doc-1").await.unwrap();
        assert_eq!(retrieved.version_number, 1);
    }

    #[tokio::test]
    async fn test_versioning_manager_rollback() {
        let manager = DefaultDocumentVersioningManager::new();

        // Create version 1
        let metadata1 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            1024,
            "user-1",
            "/storage/doc-1",
            "checksum1",
        );

        manager
            .create_version("doc-1", metadata1, "user-1", Some("Version 1"))
            .await
            .unwrap();

        // Create version 2
        let metadata2 = DocumentMetadata::new(
            "proj-1",
            "requirements.md",
            "requirement",
            "text/markdown",
            2048,
            "user-1",
            "/storage/doc-1",
            "checksum2",
        );

        manager
            .create_version("doc-1", metadata2, "user-1", Some("Version 2"))
            .await
            .unwrap();

        // Rollback to version 1
        let rollback = manager
            .rollback_to_version("doc-1", 1, "user-1")
            .await
            .unwrap();

        assert_eq!(rollback.version_number, 3);
        assert!(rollback.change_description.as_ref().unwrap().contains("Rollback"));

        let count = manager.get_version_count("doc-1").await.unwrap();
        assert_eq!(count, 3);
    }
}
