//! Storage layer for compliance reporting
//!
//! This module provides repository interfaces and implementations for persisting
//! compliance data with transaction support and efficient querying.

use crate::governance::compliance_reporting::*;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Error type for storage operations
#[derive(Debug, Clone)]
pub enum StorageError {
    /// Database connection error
    ConnectionError(String),
    /// Query execution error
    QueryError(String),
    /// Transaction error
    TransactionError(String),
    /// Data not found
    NotFound(String),
    /// Serialization error
    SerializationError(String),
    /// Internal error
    Internal(String),
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageError::ConnectionError(msg) => write!(f, "Connection error: {}", msg),
            StorageError::QueryError(msg) => write!(f, "Query error: {}", msg),
            StorageError::TransactionError(msg) => write!(f, "Transaction error: {}", msg),
            StorageError::NotFound(msg) => write!(f, "Not found: {}", msg),
            StorageError::SerializationError(msg) => write!(f, "Serialization error: {}", msg),
            StorageError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for StorageError {}

pub type StorageResult<T> = Result<T, StorageError>;

/// Repository for compliance reports
#[async_trait]
pub trait ComplianceReportRepository: Send + Sync {
    /// Save a compliance report
    async fn save(&self, report: &ComplianceReport) -> StorageResult<()>;

    /// Retrieve a compliance report by ID
    async fn get_by_id(&self, id: &str) -> StorageResult<Option<ComplianceReport>>;

    /// Query compliance reports with filters
    async fn query(&self, filters: &ReportFilters) -> StorageResult<Vec<ComplianceReport>>;

    /// Get the most recent report
    async fn get_latest(&self) -> StorageResult<Option<ComplianceReport>>;

    /// Delete a compliance report
    async fn delete(&self, id: &str) -> StorageResult<()>;

    /// Count reports matching filters
    async fn count(&self, filters: &ReportFilters) -> StorageResult<usize>;
}

/// Repository for compliance snapshots
#[async_trait]
pub trait ComplianceSnapshotRepository: Send + Sync {
    /// Save a compliance snapshot
    async fn save(&self, snapshot: &ComplianceSnapshot) -> StorageResult<()>;

    /// Retrieve a snapshot by ID
    async fn get_by_id(&self, id: &str) -> StorageResult<Option<ComplianceSnapshot>>;

    /// Get snapshots for a project within a date range
    async fn get_by_project_and_date_range(
        &self,
        project_id: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> StorageResult<Vec<ComplianceSnapshot>>;

    /// Get the most recent snapshot for a project
    async fn get_latest_for_project(
        &self,
        project_id: &str,
    ) -> StorageResult<Option<ComplianceSnapshot>>;

    /// Delete snapshots older than a date
    async fn delete_older_than(&self, date: DateTime<Utc>) -> StorageResult<usize>;

    /// Count snapshots for a project
    async fn count_for_project(&self, project_id: &str) -> StorageResult<usize>;
}

/// Repository for audit events
#[async_trait]
pub trait AuditEventRepository: Send + Sync {
    /// Save an audit event
    async fn save(&self, event: &AuditEvent) -> StorageResult<()>;

    /// Retrieve an audit event by ID
    async fn get_by_id(&self, id: &str) -> StorageResult<Option<AuditEvent>>;

    /// Query audit events with filters
    async fn query(&self, filters: &AuditFilters) -> StorageResult<Vec<AuditEvent>>;

    /// Verify the integrity of the audit trail
    async fn verify_integrity(&self) -> StorageResult<bool>;

    /// Delete audit events older than a date
    async fn delete_older_than(&self, date: DateTime<Utc>) -> StorageResult<usize>;

    /// Count audit events matching filters
    async fn count(&self, filters: &AuditFilters) -> StorageResult<usize>;

    /// Get audit events for a specific project
    async fn get_by_project(&self, project_id: &str) -> StorageResult<Vec<AuditEvent>>;
}

/// Repository for enforcement audit events
#[async_trait]
pub trait EnforcementAuditEventRepository: Send + Sync {
    /// Save an enforcement audit event
    async fn save(&self, event: &EnforcementAuditEvent) -> StorageResult<()>;

    /// Query enforcement events with filters
    async fn query(&self, filters: &AuditFilters) -> StorageResult<Vec<EnforcementAuditEvent>>;

    /// Get enforcement events for a project
    async fn get_by_project(&self, project_id: &str) -> StorageResult<Vec<EnforcementAuditEvent>>;

    /// Get enforcement events for a standard
    async fn get_by_standard(&self, standard_id: &str) -> StorageResult<Vec<EnforcementAuditEvent>>;

    /// Count enforcement events
    async fn count(&self, filters: &AuditFilters) -> StorageResult<usize>;
}

/// Repository for report generation events
#[async_trait]
pub trait ReportGenerationEventRepository: Send + Sync {
    /// Save a report generation event
    async fn save(&self, event: &ReportGenerationEvent) -> StorageResult<()>;

    /// Query report generation events with filters
    async fn query(&self, filters: &AuditFilters) -> StorageResult<Vec<ReportGenerationEvent>>;

    /// Get report generation events for a user
    async fn get_by_user(&self, user: &str) -> StorageResult<Vec<ReportGenerationEvent>>;

    /// Count report generation events
    async fn count(&self, filters: &AuditFilters) -> StorageResult<usize>;
}

/// Transaction for atomic operations
#[async_trait]
pub trait ComplianceTransaction: Send + Sync {
    /// Commit the transaction
    async fn commit(&self) -> StorageResult<()>;

    /// Rollback the transaction
    async fn rollback(&self) -> StorageResult<()>;

    /// Check if transaction is active
    fn is_active(&self) -> bool;
}

/// Storage manager for compliance data
#[async_trait]
pub trait ComplianceStorageManager: Send + Sync {
    /// Initialize the storage (create tables, etc.)
    async fn init(&self) -> StorageResult<()>;

    /// Get the compliance report repository
    fn report_repository(&self) -> Box<dyn ComplianceReportRepository>;

    /// Get the compliance snapshot repository
    fn snapshot_repository(&self) -> Box<dyn ComplianceSnapshotRepository>;

    /// Get the audit event repository
    fn audit_event_repository(&self) -> Box<dyn AuditEventRepository>;

    /// Get the enforcement audit event repository
    fn enforcement_audit_event_repository(&self) -> Box<dyn EnforcementAuditEventRepository>;

    /// Get the report generation event repository
    fn report_generation_event_repository(&self) -> Box<dyn ReportGenerationEventRepository>;

    /// Begin a transaction
    async fn begin_transaction(&self) -> StorageResult<Box<dyn ComplianceTransaction>>;

    /// Get storage statistics
    async fn get_statistics(&self) -> StorageResult<StorageStatistics>;

    /// Verify data integrity
    async fn verify_integrity(&self) -> StorageResult<bool>;

    /// Cleanup old data according to retention policies
    async fn cleanup_old_data(&self, retention_days: u32) -> StorageResult<CleanupResult>;
}

/// Storage statistics
#[derive(Debug, Clone)]
pub struct StorageStatistics {
    /// Total compliance reports
    pub total_reports: usize,
    /// Total compliance snapshots
    pub total_snapshots: usize,
    /// Total audit events
    pub total_audit_events: usize,
    /// Total enforcement audit events
    pub total_enforcement_events: usize,
    /// Total report generation events
    pub total_report_generation_events: usize,
    /// Storage size in bytes (if available)
    pub storage_size_bytes: Option<u64>,
}

/// Result of cleanup operation
#[derive(Debug, Clone)]
pub struct CleanupResult {
    /// Number of reports deleted
    pub reports_deleted: usize,
    /// Number of snapshots deleted
    pub snapshots_deleted: usize,
    /// Number of audit events deleted
    pub audit_events_deleted: usize,
    /// Total bytes freed
    pub bytes_freed: u64,
}

/// In-memory implementation of compliance storage (for testing)
#[derive(Clone)]
pub struct InMemoryComplianceStorage {
    reports: std::sync::Arc<parking_lot::RwLock<HashMap<String, ComplianceReport>>>,
    snapshots: std::sync::Arc<parking_lot::RwLock<HashMap<String, ComplianceSnapshot>>>,
    audit_events: std::sync::Arc<parking_lot::RwLock<HashMap<String, AuditEvent>>>,
}

impl InMemoryComplianceStorage {
    /// Create a new in-memory storage
    pub fn new() -> Self {
        InMemoryComplianceStorage {
            reports: std::sync::Arc::new(parking_lot::RwLock::new(HashMap::new())),
            snapshots: std::sync::Arc::new(parking_lot::RwLock::new(HashMap::new())),
            audit_events: std::sync::Arc::new(parking_lot::RwLock::new(HashMap::new())),
        }
    }
}

impl Default for InMemoryComplianceStorage {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ComplianceReportRepository for InMemoryComplianceStorage {
    async fn save(&self, report: &ComplianceReport) -> StorageResult<()> {
        self.reports.write().insert(report.id.clone(), report.clone());
        Ok(())
    }

    async fn get_by_id(&self, id: &str) -> StorageResult<Option<ComplianceReport>> {
        Ok(self.reports.read().get(id).cloned())
    }

    async fn query(&self, _filters: &ReportFilters) -> StorageResult<Vec<ComplianceReport>> {
        Ok(self.reports.read().values().cloned().collect())
    }

    async fn get_latest(&self) -> StorageResult<Option<ComplianceReport>> {
        Ok(self
            .reports
            .read()
            .values()
            .max_by_key(|r| r.generated_at)
            .cloned())
    }

    async fn delete(&self, id: &str) -> StorageResult<()> {
        self.reports.write().remove(id);
        Ok(())
    }

    async fn count(&self, _filters: &ReportFilters) -> StorageResult<usize> {
        Ok(self.reports.read().len())
    }
}

#[async_trait]
impl ComplianceSnapshotRepository for InMemoryComplianceStorage {
    async fn save(&self, snapshot: &ComplianceSnapshot) -> StorageResult<()> {
        self.snapshots
            .write()
            .insert(snapshot.id.clone(), snapshot.clone());
        Ok(())
    }

    async fn get_by_id(&self, id: &str) -> StorageResult<Option<ComplianceSnapshot>> {
        Ok(self.snapshots.read().get(id).cloned())
    }

    async fn get_by_project_and_date_range(
        &self,
        project_id: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> StorageResult<Vec<ComplianceSnapshot>> {
        Ok(self
            .snapshots
            .read()
            .values()
            .filter(|s| {
                s.project_id == project_id && s.timestamp >= start && s.timestamp <= end
            })
            .cloned()
            .collect())
    }

    async fn get_latest_for_project(
        &self,
        project_id: &str,
    ) -> StorageResult<Option<ComplianceSnapshot>> {
        Ok(self
            .snapshots
            .read()
            .values()
            .filter(|s| s.project_id == project_id)
            .max_by_key(|s| s.timestamp)
            .cloned())
    }

    async fn delete_older_than(&self, date: DateTime<Utc>) -> StorageResult<usize> {
        let mut snapshots = self.snapshots.write();
        let initial_count = snapshots.len();
        snapshots.retain(|_, s| s.timestamp >= date);
        Ok(initial_count - snapshots.len())
    }

    async fn count_for_project(&self, project_id: &str) -> StorageResult<usize> {
        Ok(self
            .snapshots
            .read()
            .values()
            .filter(|s| s.project_id == project_id)
            .count())
    }
}

#[async_trait]
impl AuditEventRepository for InMemoryComplianceStorage {
    async fn save(&self, event: &AuditEvent) -> StorageResult<()> {
        self.audit_events
            .write()
            .insert(event.id.clone(), event.clone());
        Ok(())
    }

    async fn get_by_id(&self, id: &str) -> StorageResult<Option<AuditEvent>> {
        Ok(self.audit_events.read().get(id).cloned())
    }

    async fn query(&self, filters: &AuditFilters) -> StorageResult<Vec<AuditEvent>> {
        let events = self.audit_events.read();
        let mut result: Vec<AuditEvent> = events
            .values()
            .filter(|e| {
                // Filter by date range
                if let Some(ref range) = filters.date_range {
                    if !range.contains(e.timestamp) {
                        return false;
                    }
                }

                // Filter by users
                if let Some(ref users) = filters.users {
                    if !users.contains(&e.user) {
                        return false;
                    }
                }

                // Filter by action types
                if let Some(ref actions) = filters.action_types {
                    if !actions.contains(&e.action) {
                        return false;
                    }
                }

                true
            })
            .cloned()
            .collect();

        // Sort by timestamp descending (most recent first)
        result.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        Ok(result)
    }

    async fn verify_integrity(&self) -> StorageResult<bool> {
        // In-memory storage is always consistent
        Ok(true)
    }

    async fn delete_older_than(&self, date: DateTime<Utc>) -> StorageResult<usize> {
        let mut events = self.audit_events.write();
        let initial_count = events.len();
        events.retain(|_, e| e.timestamp >= date);
        Ok(initial_count - events.len())
    }

    async fn count(&self, filters: &AuditFilters) -> StorageResult<usize> {
        let events = self.audit_events.read();
        let count = events
            .values()
            .filter(|e| {
                // Filter by date range
                if let Some(ref range) = filters.date_range {
                    if !range.contains(e.timestamp) {
                        return false;
                    }
                }

                // Filter by users
                if let Some(ref users) = filters.users {
                    if !users.contains(&e.user) {
                        return false;
                    }
                }

                // Filter by action types
                if let Some(ref actions) = filters.action_types {
                    if !actions.contains(&e.action) {
                        return false;
                    }
                }

                true
            })
            .count();

        Ok(count)
    }

    async fn get_by_project(&self, project_id: &str) -> StorageResult<Vec<AuditEvent>> {
        let events = self.audit_events.read();
        let mut result: Vec<AuditEvent> = events
            .values()
            .filter(|e| {
                // Check if project_id is in the details
                if let Some(proj) = e.details.get("project") {
                    if let Some(proj_str) = proj.as_str() {
                        return proj_str == project_id;
                    }
                }
                false
            })
            .cloned()
            .collect();

        result.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_in_memory_storage_save_and_retrieve() {
        let storage = InMemoryComplianceStorage::new();
        let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

        ComplianceReportRepository::save(&storage, &report)
            .await
            .unwrap();
        let retrieved = ComplianceReportRepository::get_by_id(&storage, "report-1")
            .await
            .unwrap();

        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, "report-1");
    }

    #[tokio::test]
    async fn test_in_memory_storage_delete() {
        let storage = InMemoryComplianceStorage::new();
        let report = ComplianceReport::new("report-1".to_string(), "admin".to_string());

        ComplianceReportRepository::save(&storage, &report)
            .await
            .unwrap();
        ComplianceReportRepository::delete(&storage, "report-1")
            .await
            .unwrap();
        let retrieved = ComplianceReportRepository::get_by_id(&storage, "report-1")
            .await
            .unwrap();

        assert!(retrieved.is_none());
    }

    #[tokio::test]
    async fn test_in_memory_storage_count() {
        let storage = InMemoryComplianceStorage::new();
        let report1 = ComplianceReport::new("report-1".to_string(), "admin".to_string());
        let report2 = ComplianceReport::new("report-2".to_string(), "admin".to_string());

        ComplianceReportRepository::save(&storage, &report1)
            .await
            .unwrap();
        ComplianceReportRepository::save(&storage, &report2)
            .await
            .unwrap();

        let count = ComplianceReportRepository::count(&storage, &ReportFilters::default())
            .await
            .unwrap();
        assert_eq!(count, 2);
    }

    #[tokio::test]
    async fn test_snapshot_storage_by_project() {
        let storage = InMemoryComplianceStorage::new();
        let snapshot1 = ComplianceSnapshot::new("project-1".to_string());
        let snapshot2 = ComplianceSnapshot::new("project-2".to_string());

        ComplianceSnapshotRepository::save(&storage, &snapshot1)
            .await
            .unwrap();
        ComplianceSnapshotRepository::save(&storage, &snapshot2)
            .await
            .unwrap();

        let count = ComplianceSnapshotRepository::count_for_project(&storage, "project-1")
            .await
            .unwrap();
        assert_eq!(count, 1);
    }

    #[tokio::test]
    async fn test_audit_event_storage() {
        let storage = InMemoryComplianceStorage::new();
        let details = serde_json::json!({ "project": "test" });
        let event = AuditEvent::new("user1".to_string(), "enforcement".to_string(), details);

        AuditEventRepository::save(&storage, &event)
            .await
            .unwrap();
        let retrieved = AuditEventRepository::get_by_id(&storage, &event.id)
            .await
            .unwrap();

        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().user, "user1");
    }
}
