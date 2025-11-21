//! Document Archival System

use crate::document_management::{DocumentMetadata, DocumentResult, DocumentError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Archive storage types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveStorageType {
    /// Cold storage (infrequent access)
    ColdStorage,
    /// Glacier-like long-term storage
    LongTermStorage,
    /// Compressed archive
    CompressedArchive,
}

impl ArchiveStorageType {
    /// Convert to string representation
    pub fn as_str(&self) -> &'static str {
        match self {
            ArchiveStorageType::ColdStorage => "cold_storage",
            ArchiveStorageType::LongTermStorage => "long_term_storage",
            ArchiveStorageType::CompressedArchive => "compressed_archive",
        }
    }
}

impl std::fmt::Display for ArchiveStorageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Archived document information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchivedDocument {
    /// Unique archive ID
    pub archive_id: String,
    /// Original document metadata
    pub original_metadata: DocumentMetadata,
    /// Archive storage type
    pub storage_type: String,
    /// Archive location/reference
    pub archive_location: String,
    /// Archival timestamp (ISO 8601)
    pub archived_at: String,
    /// User who archived the document
    pub archived_by: String,
    /// Archival reason
    pub reason: Option<String>,
    /// Retention period in days
    pub retention_days: u32,
    /// Expiration timestamp (ISO 8601)
    pub expires_at: String,
    /// Whether document is retrievable
    pub is_retrievable: bool,
}

impl ArchivedDocument {
    /// Create new archived document
    pub fn new(
        original_metadata: DocumentMetadata,
        storage_type: ArchiveStorageType,
        archive_location: impl Into<String>,
        archived_by: impl Into<String>,
        retention_days: u32,
    ) -> Self {
        let now = chrono::Utc::now();
        let expires_at = now
            .checked_add_signed(chrono::Duration::days(retention_days as i64))
            .unwrap_or(now)
            .to_rfc3339();

        ArchivedDocument {
            archive_id: Uuid::new_v4().to_string(),
            original_metadata,
            storage_type: storage_type.as_str().to_string(),
            archive_location: archive_location.into(),
            archived_at: now.to_rfc3339(),
            archived_by: archived_by.into(),
            reason: None,
            retention_days,
            expires_at,
            is_retrievable: true,
        }
    }

    /// Set archival reason
    pub fn with_reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// Check if archive has expired
    pub fn is_expired(&self) -> bool {
        let now = chrono::Utc::now().to_rfc3339();
        now > self.expires_at
    }

    /// Validate archived document
    pub fn validate(&self) -> DocumentResult<()> {
        if self.archive_id.is_empty() {
            return Err(DocumentError::validation_error("Archive ID cannot be empty"));
        }
        if self.archive_location.is_empty() {
            return Err(DocumentError::validation_error("Archive location cannot be empty"));
        }
        if self.retention_days == 0 {
            return Err(DocumentError::validation_error("Retention days must be > 0"));
        }
        self.original_metadata.validate()?;
        Ok(())
    }
}

/// Archival policy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchivalPolicy {
    /// Policy ID
    pub policy_id: String,
    /// Project ID
    pub project_id: String,
    /// Inactivity threshold in days (archive if not accessed)
    pub inactivity_threshold_days: u32,
    /// Retention period in days
    pub retention_days: u32,
    /// Storage type for archival
    pub storage_type: String,
    /// Whether policy is active
    pub is_active: bool,
    /// Policy creation timestamp (ISO 8601)
    pub created_at: String,
}

impl ArchivalPolicy {
    /// Create new archival policy
    pub fn new(
        project_id: impl Into<String>,
        inactivity_threshold_days: u32,
        retention_days: u32,
        storage_type: ArchiveStorageType,
    ) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        ArchivalPolicy {
            policy_id: Uuid::new_v4().to_string(),
            project_id: project_id.into(),
            inactivity_threshold_days,
            retention_days,
            storage_type: storage_type.as_str().to_string(),
            is_active: true,
            created_at: now,
        }
    }

    /// Validate policy
    pub fn validate(&self) -> DocumentResult<()> {
        if self.inactivity_threshold_days == 0 {
            return Err(DocumentError::validation_error(
                "Inactivity threshold must be > 0",
            ));
        }
        if self.retention_days == 0 {
            return Err(DocumentError::validation_error("Retention days must be > 0"));
        }
        Ok(())
    }
}

/// Archival schedule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchivalSchedule {
    /// Schedule ID
    pub schedule_id: String,
    /// Project ID
    pub project_id: String,
    /// Cron expression for scheduling
    pub cron_expression: String,
    /// Last run timestamp (ISO 8601)
    pub last_run: Option<String>,
    /// Next run timestamp (ISO 8601)
    pub next_run: String,
    /// Whether schedule is active
    pub is_active: bool,
}

impl ArchivalSchedule {
    /// Create new archival schedule
    pub fn new(
        project_id: impl Into<String>,
        cron_expression: impl Into<String>,
    ) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        ArchivalSchedule {
            schedule_id: Uuid::new_v4().to_string(),
            project_id: project_id.into(),
            cron_expression: cron_expression.into(),
            last_run: None,
            next_run: now,
            is_active: true,
        }
    }

    /// Mark schedule as run
    pub fn mark_run(&mut self) {
        self.last_run = Some(chrono::Utc::now().to_rfc3339());
    }

    /// Validate schedule
    pub fn validate(&self) -> DocumentResult<()> {
        if self.cron_expression.is_empty() {
            return Err(DocumentError::validation_error(
                "Cron expression cannot be empty",
            ));
        }
        Ok(())
    }
}

/// Document archival manager trait
#[async_trait::async_trait]
pub trait DocumentArchivalManager: Send + Sync {
    /// Archive document
    async fn archive_document(
        &self,
        document_id: &str,
        storage_type: ArchiveStorageType,
        archived_by: &str,
        reason: Option<&str>,
    ) -> DocumentResult<ArchivedDocument>;

    /// Retrieve archived document
    async fn retrieve_archived_document(
        &self,
        archive_id: &str,
    ) -> DocumentResult<ArchivedDocument>;

    /// List archived documents for project
    async fn list_archived_documents(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<ArchivedDocument>>;

    /// Delete expired archives
    async fn delete_expired_archives(&self) -> DocumentResult<u32>;

    /// Create archival policy
    async fn create_archival_policy(
        &self,
        policy: ArchivalPolicy,
    ) -> DocumentResult<ArchivalPolicy>;

    /// Get archival policy
    async fn get_archival_policy(&self, project_id: &str) -> DocumentResult<ArchivalPolicy>;

    /// Create archival schedule
    async fn create_archival_schedule(
        &self,
        schedule: ArchivalSchedule,
    ) -> DocumentResult<ArchivalSchedule>;

    /// Get archival schedule
    async fn get_archival_schedule(&self, project_id: &str) -> DocumentResult<ArchivalSchedule>;

    /// Check if document should be archived
    async fn should_archive_document(
        &self,
        document_id: &str,
        project_id: &str,
        last_accessed: &str,
    ) -> DocumentResult<bool>;
}

/// Default document archival manager implementation
pub struct DefaultDocumentArchivalManager {
    archive_store: std::sync::Arc<tokio::sync::Mutex<HashMap<String, ArchivedDocument>>>,
    policy_store: std::sync::Arc<tokio::sync::Mutex<HashMap<String, ArchivalPolicy>>>,
    schedule_store: std::sync::Arc<tokio::sync::Mutex<HashMap<String, ArchivalSchedule>>>,
}

impl DefaultDocumentArchivalManager {
    /// Create new archival manager
    pub fn new() -> Self {
        DefaultDocumentArchivalManager {
            archive_store: std::sync::Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            policy_store: std::sync::Arc::new(tokio::sync::Mutex::new(HashMap::new())),
            schedule_store: std::sync::Arc::new(tokio::sync::Mutex::new(HashMap::new())),
        }
    }
}

impl Default for DefaultDocumentArchivalManager {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl DocumentArchivalManager for DefaultDocumentArchivalManager {
    async fn archive_document(
        &self,
        document_id: &str,
        storage_type: ArchiveStorageType,
        archived_by: &str,
        reason: Option<&str>,
    ) -> DocumentResult<ArchivedDocument> {
        // Create dummy metadata for testing
        let metadata = DocumentMetadata::new(
            "proj-1",
            document_id,
            "requirement",
            "text/plain",
            1024,
            archived_by,
            format!("/storage/{}", document_id),
            "checksum",
        );

        let mut archived = ArchivedDocument::new(
            metadata,
            storage_type,
            format!("/archive/{}", document_id),
            archived_by,
            90, // Default 90-day retention
        );

        if let Some(r) = reason {
            archived = archived.with_reason(r);
        }

        archived.validate()?;

        let mut store = self.archive_store.lock().await;
        store.insert(archived.archive_id.clone(), archived.clone());

        Ok(archived)
    }

    async fn retrieve_archived_document(
        &self,
        archive_id: &str,
    ) -> DocumentResult<ArchivedDocument> {
        let store = self.archive_store.lock().await;
        store
            .get(archive_id)
            .cloned()
            .ok_or_else(|| DocumentError::not_found(format!("Archive {} not found", archive_id)))
    }

    async fn list_archived_documents(
        &self,
        project_id: &str,
    ) -> DocumentResult<Vec<ArchivedDocument>> {
        let store = self.archive_store.lock().await;
        let archives: Vec<ArchivedDocument> = store
            .values()
            .filter(|a| a.original_metadata.project_id == project_id)
            .cloned()
            .collect();
        Ok(archives)
    }

    async fn delete_expired_archives(&self) -> DocumentResult<u32> {
        let mut store = self.archive_store.lock().await;
        let initial_count = store.len();

        store.retain(|_, archive| !archive.is_expired());

        let deleted_count = (initial_count - store.len()) as u32;
        Ok(deleted_count)
    }

    async fn create_archival_policy(
        &self,
        policy: ArchivalPolicy,
    ) -> DocumentResult<ArchivalPolicy> {
        policy.validate()?;

        let mut store = self.policy_store.lock().await;
        store.insert(policy.project_id.clone(), policy.clone());

        Ok(policy)
    }

    async fn get_archival_policy(&self, project_id: &str) -> DocumentResult<ArchivalPolicy> {
        let store = self.policy_store.lock().await;
        store
            .get(project_id)
            .cloned()
            .ok_or_else(|| DocumentError::not_found(format!("Policy for {} not found", project_id)))
    }

    async fn create_archival_schedule(
        &self,
        schedule: ArchivalSchedule,
    ) -> DocumentResult<ArchivalSchedule> {
        schedule.validate()?;

        let mut store = self.schedule_store.lock().await;
        store.insert(schedule.project_id.clone(), schedule.clone());

        Ok(schedule)
    }

    async fn get_archival_schedule(&self, project_id: &str) -> DocumentResult<ArchivalSchedule> {
        let store = self.schedule_store.lock().await;
        store
            .get(project_id)
            .cloned()
            .ok_or_else(|| DocumentError::not_found(format!("Schedule for {} not found", project_id)))
    }

    async fn should_archive_document(
        &self,
        _document_id: &str,
        project_id: &str,
        last_accessed: &str,
    ) -> DocumentResult<bool> {
        // Get policy
        let policy = self.get_archival_policy(project_id).await?;

        if !policy.is_active {
            return Ok(false);
        }

        // Parse last accessed time
        let last_accessed_time = chrono::DateTime::parse_from_rfc3339(last_accessed)
            .map_err(|_| DocumentError::validation_error("Invalid timestamp format"))?;

        let now = chrono::Utc::now();
        let days_since_access = (now.signed_duration_since(last_accessed_time.with_timezone(&chrono::Utc))).num_days();

        Ok(days_since_access > policy.inactivity_threshold_days as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_archived_document_creation() {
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

        let archived = ArchivedDocument::new(
            metadata,
            ArchiveStorageType::ColdStorage,
            "/archive/doc-1",
            "user-1",
            90,
        );

        assert_eq!(archived.retention_days, 90);
        assert!(archived.is_retrievable);
        assert!(!archived.is_expired());
    }

    #[test]
    fn test_archival_policy_creation() {
        let policy = ArchivalPolicy::new(
            "proj-1",
            30,
            90,
            ArchiveStorageType::ColdStorage,
        );

        assert_eq!(policy.inactivity_threshold_days, 30);
        assert_eq!(policy.retention_days, 90);
        assert!(policy.is_active);
    }

    #[test]
    fn test_archival_schedule_creation() {
        let schedule = ArchivalSchedule::new("proj-1", "0 0 * * *");
        assert_eq!(schedule.cron_expression, "0 0 * * *");
        assert!(schedule.is_active);
    }

    #[tokio::test]
    async fn test_archival_manager() {
        let manager = DefaultDocumentArchivalManager::new();

        let archived = manager
            .archive_document("doc-1", ArchiveStorageType::ColdStorage, "user-1", Some("Inactive"))
            .await
            .unwrap();

        assert_eq!(archived.retention_days, 90);

        let retrieved = manager
            .retrieve_archived_document(&archived.archive_id)
            .await
            .unwrap();

        assert_eq!(retrieved.archive_id, archived.archive_id);
    }

    #[tokio::test]
    async fn test_archival_policy_management() {
        let manager = DefaultDocumentArchivalManager::new();

        let policy = ArchivalPolicy::new(
            "proj-1",
            30,
            90,
            ArchiveStorageType::ColdStorage,
        );

        manager.create_archival_policy(policy).await.unwrap();

        let retrieved = manager.get_archival_policy("proj-1").await.unwrap();
        assert_eq!(retrieved.inactivity_threshold_days, 30);
    }

    #[tokio::test]
    async fn test_archival_schedule_management() {
        let manager = DefaultDocumentArchivalManager::new();

        let schedule = ArchivalSchedule::new("proj-1", "0 0 * * *");
        manager.create_archival_schedule(schedule).await.unwrap();

        let retrieved = manager.get_archival_schedule("proj-1").await.unwrap();
        assert_eq!(retrieved.cron_expression, "0 0 * * *");
    }
}
