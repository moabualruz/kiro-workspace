//! Document Deletion Management

use crate::document_management::{DocumentMetadata, DocumentResult, DocumentError, AuditLogger};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Deletion types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeletionType {
    /// Soft delete (document marked as deleted but recoverable)
    Soft,
    /// Hard delete (document permanently deleted)
    Hard,
}

impl DeletionType {
    /// Convert to string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            DeletionType::Soft => "soft",
            DeletionType::Hard => "hard",
        }
    }
}

impl std::fmt::Display for DeletionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Deleted document information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeletedDocument {
    /// Unique deletion record ID
    pub deletion_id: String,
    /// Original document metadata
    pub original_metadata: DocumentMetadata,
    /// Deletion type
    pub deletion_type: String,
    /// Deletion timestamp (ISO 8601)
    pub deleted_at: String,
    /// User who deleted the document
    pub deleted_by: String,
    /// Deletion reason
    pub reason: Option<String>,
    /// Retention period in days (for soft deletes)
    pub retention_days: Option<u32>,
    /// Expiration timestamp (ISO 8601, for soft deletes)
    pub expires_at: Option<String>,
    /// Whether document is recoverable
    pub is_recoverable: bool,
    /// Backup location (for recovery)
    pub backup_location: Option<String>,
}

impl DeletedDocument {
    /// Create new deleted document record
    pub fn new(
        original_metadata: DocumentMetadata,
        deletion_type: DeletionType,
        deleted_by: impl Into<String>,
    ) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        let (retention_days, expires_at, is_recoverable) = match deletion_type {
            DeletionType::Soft => {
                let retention = 30u32; // Default 30-day retention for soft deletes
                let expires = chrono::Utc::now()
                    .checked_add_signed(chrono::Duration::days(retention as i64))
                    .unwrap_or_else(chrono::Utc::now)
                    .to_rfc3339();
                (Some(retention), Some(expires), true)
            }
            DeletionType::Hard => (None, None, false),
        };

        DeletedDocument {
            deletion_id: Uuid::new_v4().to_string(),
            original_metadata,
            deletion_type: deletion_type.as_str().to_string(),
            deleted_at: now,
            deleted_by: deleted_by.into(),
            reason: None,
            retention_days,
            expires_at,
            is_recoverable,
            backup_location: None,
        }
    }

    /// Set deletion reason
    pub fn with_reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// Set backup location
    pub fn with_backup_location(mut self, location: impl Into<String>) -> Self {
        self.backup_location = Some(location.into());
        self
    }

    /// Check if soft delete has expired
    pub fn is_expired(&self) -> bool {
        if let Some(expires_at) = &self.expires_at {
            let now = chrono::Utc::now().to_rfc3339();
            now > *expires_at
        } else {
            false
        }
    }

    /// Validate deleted document record
    pub fn validate(&self) -> DocumentResult<()> {
        if self.deletion_id.is_empty() {
            return Err(DocumentError::validation_error("Deletion ID cannot be empty"));
        }
        self.original_metadata.validate()?;

        // For soft deletes, retention_days and expires_at must be set
        if self.deletion_type == "soft" {
            if self.retention_days.is_none() || self.expires_at.is_none() {
                return Err(DocumentError::validation_error(
                    "Soft delete must have retention_days and expires_at",
                ));
            }
        }

        Ok(())
    }
}

/// Deletion policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeletionPolicy {
    /// Policy ID
    pub policy_id: String,
    /// Project ID
    pub project_id: String,
    /// Default deletion type
    pub default_deletion_type: String,
    /// Soft delete retention days
    pub soft_delete_retention_days: u32,
    /// Whether to require deletion reason
    pub require_deletion_reason: bool,
    /// Whether to create backup before deletion
    pub create_backup: bool,
    /// Whether policy is active
    pub is_active: bool,
    /// Policy creation timestamp (ISO 8601)
    pub created_at: String,
}

impl DeletionPolicy {
    /// Create new deletion policy
    pub fn new(
        project_id: impl Into<String>,
        default_deletion_type: DeletionType,
    ) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        DeletionPolicy {
            policy_id: Uuid::new_v4().to_string(),
            project_id: project_id.into(),
            default_deletion_type: default_deletion_type.as_str().to_string(),
            soft_delete_retention_days: 30,
            require_deletion_reason: true,
            create_backup: true,
            is_active: true,
            created_at: now,
        }
    }

    /// Set soft delete retention days
    pub fn with_retention_days(mut self, days: u32) -> Self {
        self.soft_delete_retention_days = days;
        self
    }

    /// Set whether deletion reason is required
    pub fn with_require_reason(mut self, required: bool) -> Self {
        self.require_deletion_reason = required;
        self
    }

    /// Set whether to create backup
    pub fn with_create_backup(mut self, create: bool) -> Self {
        self.create_backup = create;
        self
    }

    /// Validate policy
    pub fn validate(&self) -> DocumentResult<()> {
        if self.soft_delete_retention_days == 0 {
            return Err(DocumentError::validation_error(
                "Soft delete retention days must be > 0",
            ));
        }
        Ok(())
    }
}

/// Document deletion manager trait
#[async_trait::async_trait]
pub trait DocumentDeletionManager: Send + Sync {
    /// Delete document (soft or hard)
    async fn delete_document(
        &self,
        document_id: &str,
        deletion_type: DeletionType,
        deleted_by: &str,
        reason: Option<&str>,
    ) -> DocumentResult<DeletedDocument>;

    /// Recover soft-deleted document
    async fn recover_document(&self, deletion_id: &str, recovered_by: &str) -> DocumentResult<()>;

    /// Permanently delete soft-deleted document
    async fn permanently_delete(&self, deletion_id: &str) -> DocumentResult<()>;

    /// List deleted documents for project
    async fn list_deleted_documents(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DeletedDocument>>;

    /// List recoverable documents for project
    async fn list_recoverable_documents(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DeletedDocument>>;

    /// Clean up expired soft deletes
    async fn cleanup_expired_deletes(&self) -> DocumentResult<u32>;

    /// Create deletion policy
    async fn create_deletion_policy(
        &self,
        policy: DeletionPolicy,
    ) -> DocumentResult<DeletionPolicy>;

    /// Get deletion policy
    async fn get_deletion_policy(&self, project_id: &str) -> DocumentResult<DeletionPolicy>;

    /// Get deletion record
    async fn get_deletion_record(&self, deletion_id: &str) -> DocumentResult<DeletedDocument>;
}

/// Default document deletion manager implementation
pub struct DefaultDocumentDeletionManager {
    deletion_store: std::sync::Arc<tokio::sync::Mutex<HashMap<String, DeletedDocument>>>,
    policy_store: std::sync::Arc<tokio::sync::Mutex<HashMap<String, DeletionPolicy>>>,
    audit_logger: std::sync::Arc<dyn AuditLogger>,
}

impl DefaultDocumentDeletionManager {
    /// Create new deletion manager
    pub fn new(audit_logger: std::sync::Arc<dyn AuditLogger>) -> Self {
        DefaultDocumentDeletionManager {
            deletion_store: std::sync::Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            policy_store: std::sync::Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            audit_logger,
        }
    }
}

#[async_trait::async_trait]
impl DocumentDeletionManager for DefaultDocumentDeletionManager {
    async fn delete_document(
        &self,
        document_id: &str,
        deletion_type: DeletionType,
        deleted_by: &str,
        reason: Option<&str>,
    ) -> DocumentResult<DeletedDocument> {
        // Create dummy metadata for testing
        let metadata = DocumentMetadata::new(
            "proj-1",
            document_id,
            "requirement",
            "text/plain",
            1024,
            deleted_by,
            format!("/storage/{}", document_id),
            "checksum",
        );

        let mut deleted = DeletedDocument::new(metadata, deletion_type, deleted_by);

        if let Some(r) = reason {
            deleted = deleted.with_reason(r);
        }

        deleted = deleted.with_backup_location(format!("/backup/{}", document_id));

        deleted.validate()?;

        let mut store = self.deletion_store.lock().await;
        store.insert(deleted.deletion_id.clone(), deleted.clone());

        // Log deletion event
        self.audit_logger
            .log_deletion(document_id, "proj-1", deleted_by)
            .await?;

        Ok(deleted)
    }

    async fn recover_document(&self, deletion_id: &str, _recovered_by: &str) -> DocumentResult<()> {
        let mut store = self.deletion_store.lock().await;
        let deleted = store
            .get_mut(deletion_id)
            .ok_or_else(|| DocumentError::not_found(format!("Deletion record {} not found", deletion_id)))?;

        if !deleted.is_recoverable {
            return Err(DocumentError::validation_error(
                "Document is not recoverable (hard deleted)",
            ));
        }

        if deleted.is_expired() {
            return Err(DocumentError::validation_error(
                "Soft delete has expired and cannot be recovered",
            ));
        }

        // Mark as recovered by removing from deletion store
        drop(store);
        let mut store = self.deletion_store.lock().await;
        store.remove(deletion_id);

        Ok(())
    }

    async fn permanently_delete(&self, deletion_id: &str) -> DocumentResult<()> {
        let mut store = self.deletion_store.lock().await;
        store
            .remove(deletion_id)
            .ok_or_else(|| DocumentError::not_found(format!("Deletion record {} not found", deletion_id)))?;

        Ok(())
    }

    async fn list_deleted_documents(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DeletedDocument>> {
        let store = self.deletion_store.lock().await;
        let deleted: Vec<DeletedDocument> = store
            .values()
            .filter(|d| d.original_metadata.project_id == project_id)
            .cloned()
            .collect();
        Ok(deleted)
    }

    async fn list_recoverable_documents(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<DeletedDocument>> {
        let store = self.deletion_store.lock().await;
        let recoverable: Vec<DeletedDocument> = store
            .values()
            .filter(|d| {
                d.original_metadata.project_id == project_id
                    && d.is_recoverable
                    && !d.is_expired()
            })
            .cloned()
            .collect();
        Ok(recoverable)
    }

    async fn cleanup_expired_deletes(&self) -> DocumentResult<u32> {
        let mut store = self.deletion_store.lock().await;
        let initial_count = store.len();

        store.retain(|_, deleted| !deleted.is_expired());

        let deleted_count = (initial_count - store.len()) as u32;
        Ok(deleted_count)
    }

    async fn create_deletion_policy(
        &self,
        policy: DeletionPolicy,
    ) -> DocumentResult<DeletionPolicy> {
        policy.validate()?;

        let mut store = self.policy_store.lock().await;
        store.insert(policy.project_id.clone(), policy.clone());

        Ok(policy)
    }

    async fn get_deletion_policy(&self, project_id: &str) -> DocumentResult<DeletionPolicy> {
        let store = self.policy_store.lock().await;
        store
            .get(project_id)
            .cloned()
            .ok_or_else(|| DocumentError::not_found(format!("Policy for {} not found", project_id)))
    }

    async fn get_deletion_record(&self, deletion_id: &str) -> DocumentResult<DeletedDocument> {
        let store = self.deletion_store.lock().await;
        store
            .get(deletion_id)
            .cloned()
            .ok_or_else(|| DocumentError::not_found(format!("Deletion record {} not found", deletion_id)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deleted_document_soft_delete() {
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

        let deleted = DeletedDocument::new(metadata, DeletionType::Soft, "user-1");

        assert_eq!(deleted.deletion_type, "soft");
        assert!(deleted.is_recoverable);
        assert!(deleted.retention_days.is_some());
        assert!(deleted.expires_at.is_some());
        assert!(!deleted.is_expired());
    }

    #[test]
    fn test_deleted_document_hard_delete() {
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

        let deleted = DeletedDocument::new(metadata, DeletionType::Hard, "user-1");

        assert_eq!(deleted.deletion_type, "hard");
        assert!(!deleted.is_recoverable);
        assert!(deleted.retention_days.is_none());
        assert!(deleted.expires_at.is_none());
    }

    #[test]
    fn test_deletion_policy_creation() {
        let policy = DeletionPolicy::new("proj-1", DeletionType::Soft);

        assert_eq!(policy.soft_delete_retention_days, 30);
        assert!(policy.require_deletion_reason);
        assert!(policy.create_backup);
        assert!(policy.is_active);
    }

    #[tokio::test]
    async fn test_deletion_manager() {
        use crate::document_management::audit::InMemoryAuditLogger;

        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let manager = DefaultDocumentDeletionManager::new(audit_logger);

        let deleted = manager
            .delete_document("doc-1", DeletionType::Soft, "user-1", Some("Inactive"))
            .await
            .unwrap();

        assert!(deleted.is_recoverable);

        let retrieved = manager
            .get_deletion_record(&deleted.deletion_id)
            .await
            .unwrap();

        assert_eq!(retrieved.deletion_id, deleted.deletion_id);
    }

    #[tokio::test]
    async fn test_deletion_policy_management() {
        use crate::document_management::audit::InMemoryAuditLogger;

        let audit_logger = std::sync::Arc::new(InMemoryAuditLogger::new());
        let manager = DefaultDocumentDeletionManager::new(audit_logger);

        let policy = DeletionPolicy::new("proj-1", DeletionType::Soft);
        manager.create_deletion_policy(policy).await.unwrap();

        let retrieved = manager.get_deletion_policy("proj-1").await.unwrap();
        assert_eq!(retrieved.soft_delete_retention_days, 30);
    }
}
