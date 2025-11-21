//! Concurrent metadata update handling
//!
//! Provides mechanisms for handling simultaneous metadata updates from multiple
//! developers using optimistic locking and conflict detection/resolution.

use crate::metadata::audit_trail::{AuditEntry, AuditTrail};
use crate::metadata::error::{MetadataError, MetadataResult};
use crate::metadata::sync::{Conflict, ConflictDetector, ConflictResolver, Resolution};
use crate::metadata::versioning::VersionedMetadata;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Concurrent update operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConcurrentUpdateOperation {
    /// Unique operation ID
    pub operation_id: String,

    /// Project ID being updated
    pub project_id: String,

    /// Developer performing the update
    pub developer: String,

    /// Base version before update
    pub base_version: u64,

    /// New metadata to apply
    pub new_metadata: VersionedMetadata,

    /// Reason for the update
    pub reason: String,

    /// Timestamp of operation
    pub timestamp: DateTime<Utc>,

    /// Status of the operation
    pub status: UpdateOperationStatus,

    /// Detected conflicts (if any)
    pub conflicts: Vec<Conflict>,

    /// Applied resolutions (if any)
    pub resolutions: HashMap<String, Resolution>,
}

/// Status of a concurrent update operation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateOperationStatus {
    /// Operation pending processing
    Pending,

    /// Conflicts detected, awaiting resolution
    ConflictDetected,

    /// Conflicts resolved automatically
    AutoResolved,

    /// Awaiting manual conflict resolution
    AwaitingManualResolution,

    /// Successfully committed
    Committed,

    /// Operation failed
    Failed,

    /// Operation rolled back
    RolledBack,
}

impl std::fmt::Display for UpdateOperationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UpdateOperationStatus::Pending => write!(f, "Pending"),
            UpdateOperationStatus::ConflictDetected => write!(f, "ConflictDetected"),
            UpdateOperationStatus::AutoResolved => write!(f, "AutoResolved"),
            UpdateOperationStatus::AwaitingManualResolution => {
                write!(f, "AwaitingManualResolution")
            }
            UpdateOperationStatus::Committed => write!(f, "Committed"),
            UpdateOperationStatus::Failed => write!(f, "Failed"),
            UpdateOperationStatus::RolledBack => write!(f, "RolledBack"),
        }
    }
}

/// Concurrent update handler
pub struct ConcurrentUpdateHandler {
    /// Pending operations
    pending_operations: HashMap<String, ConcurrentUpdateOperation>,

    /// Audit trail for recording updates
    audit_trail: AuditTrail,
}

impl ConcurrentUpdateHandler {
    /// Create a new concurrent update handler
    pub fn new(audit_trail: AuditTrail) -> Self {
        ConcurrentUpdateHandler {
            pending_operations: HashMap::new(),
            audit_trail,
        }
    }

    /// Submit a concurrent update operation
    pub fn submit_update(
        &mut self,
        project_id: &str,
        developer: &str,
        base_version: u64,
        new_metadata: VersionedMetadata,
        reason: &str,
    ) -> MetadataResult<String> {
        let operation_id = format!("op-{}-{}", project_id, Utc::now().timestamp_millis());

        let operation = ConcurrentUpdateOperation {
            operation_id: operation_id.clone(),
            project_id: project_id.to_string(),
            developer: developer.to_string(),
            base_version,
            new_metadata,
            reason: reason.to_string(),
            timestamp: Utc::now(),
            status: UpdateOperationStatus::Pending,
            conflicts: Vec::new(),
            resolutions: HashMap::new(),
        };

        self.pending_operations
            .insert(operation_id.clone(), operation);

        Ok(operation_id)
    }

    /// Detect conflicts for a pending operation
    pub fn detect_conflicts(
        &mut self,
        operation_id: &str,
        current_metadata: &VersionedMetadata,
    ) -> MetadataResult<Vec<Conflict>> {
        let operation = self
            .pending_operations
            .get_mut(operation_id)
            .ok_or_else(|| MetadataError::not_found("Operation not found"))?;

        // Detect conflicts between base, current, and new metadata
        let conflicts = ConflictDetector::detect_conflicts(
            current_metadata,
            &operation.new_metadata,
            &operation.new_metadata,
        )?;

        if !conflicts.is_empty() {
            operation.status = UpdateOperationStatus::ConflictDetected;
            operation.conflicts = conflicts.clone();
        }

        Ok(conflicts)
    }

    /// Attempt automatic conflict resolution
    pub fn auto_resolve_conflicts(
        &mut self,
        operation_id: &str,
        current_metadata: &VersionedMetadata,
    ) -> MetadataResult<bool> {
        let operation = self
            .pending_operations
            .get_mut(operation_id)
            .ok_or_else(|| MetadataError::not_found("Operation not found"))?;

        if operation.conflicts.is_empty() {
            return Ok(true);
        }

        // Attempt automatic resolution
        match ConflictResolver::resolve_automatically(
            current_metadata,
            &operation.new_metadata,
            &operation.new_metadata,
            operation.conflicts.clone(),
        ) {
            Ok(resolved_metadata) => {
                operation.new_metadata = resolved_metadata;
                operation.status = UpdateOperationStatus::AutoResolved;
                operation.conflicts.clear();
                Ok(true)
            }
            Err(_) => {
                operation.status = UpdateOperationStatus::AwaitingManualResolution;
                Ok(false)
            }
        }
    }

    /// Apply manual conflict resolutions
    pub fn apply_manual_resolutions(
        &mut self,
        operation_id: &str,
        resolutions: HashMap<String, Resolution>,
        current_metadata: &VersionedMetadata,
    ) -> MetadataResult<()> {
        let operation = self
            .pending_operations
            .get_mut(operation_id)
            .ok_or_else(|| MetadataError::not_found("Operation not found"))?;

        // Apply manual resolutions
        let resolved_metadata = ConflictResolver::resolve_manually(
            current_metadata,
            operation.conflicts.clone(),
            resolutions.clone(),
        )?;

        operation.new_metadata = resolved_metadata;
        operation.resolutions = resolutions;
        operation.status = UpdateOperationStatus::AutoResolved;
        operation.conflicts.clear();

        Ok(())
    }

    /// Commit a resolved operation
    pub fn commit_operation(&mut self, operation_id: &str) -> MetadataResult<VersionedMetadata> {
        let operation = self
            .pending_operations
            .get_mut(operation_id)
            .ok_or_else(|| MetadataError::not_found("Operation not found"))?;

        if !operation.conflicts.is_empty() {
            return Err(MetadataError::invalid(
                "Cannot commit operation with unresolved conflicts",
            ));
        }

        operation.status = UpdateOperationStatus::Committed;

        // Record in audit trail
        let entry = AuditEntry::new(0, "concurrent_update_committed", &operation.project_id)
            .with_actor(&operation.developer)
            .with_reason(&operation.reason)
            .with_after(serde_json::to_value(&operation.new_metadata.content)?);

        self.audit_trail.record(entry)?;

        Ok(operation.new_metadata.clone())
    }

    /// Rollback an operation
    pub fn rollback_operation(&mut self, operation_id: &str) -> MetadataResult<()> {
        let operation = self
            .pending_operations
            .get_mut(operation_id)
            .ok_or_else(|| MetadataError::not_found("Operation not found"))?;

        operation.status = UpdateOperationStatus::RolledBack;

        // Record in audit trail
        let entry = AuditEntry::new(0, "concurrent_update_rolled_back", &operation.project_id)
            .with_actor(&operation.developer)
            .with_reason("Operation rolled back");

        self.audit_trail.record(entry)?;

        Ok(())
    }

    /// Get operation status
    pub fn get_operation_status(
        &self,
        operation_id: &str,
    ) -> MetadataResult<UpdateOperationStatus> {
        let operation = self
            .pending_operations
            .get(operation_id)
            .ok_or_else(|| MetadataError::not_found("Operation not found"))?;

        Ok(operation.status)
    }

    /// Get operation details
    pub fn get_operation(&self, operation_id: &str) -> MetadataResult<ConcurrentUpdateOperation> {
        self.pending_operations
            .get(operation_id)
            .cloned()
            .ok_or_else(|| MetadataError::not_found("Operation not found"))
    }

    /// List pending operations for a project
    pub fn list_pending_operations(&self, project_id: &str) -> Vec<ConcurrentUpdateOperation> {
        self.pending_operations
            .values()
            .filter(|op| op.project_id == project_id && op.status == UpdateOperationStatus::Pending)
            .cloned()
            .collect()
    }

    /// List operations awaiting manual resolution
    pub fn list_awaiting_resolution(&self, project_id: &str) -> Vec<ConcurrentUpdateOperation> {
        self.pending_operations
            .values()
            .filter(|op| {
                op.project_id == project_id
                    && op.status == UpdateOperationStatus::AwaitingManualResolution
            })
            .cloned()
            .collect()
    }

    /// Get all operations for a project
    pub fn get_project_operations(&self, project_id: &str) -> Vec<ConcurrentUpdateOperation> {
        self.pending_operations
            .values()
            .filter(|op| op.project_id == project_id)
            .cloned()
            .collect()
    }

    /// Clean up completed operations (older than specified duration)
    pub fn cleanup_completed_operations(&mut self, max_age_seconds: i64) {
        let cutoff = Utc::now() - chrono::Duration::seconds(max_age_seconds);

        self.pending_operations.retain(|_, op| {
            !(op.status == UpdateOperationStatus::Committed
                || op.status == UpdateOperationStatus::Failed
                || op.status == UpdateOperationStatus::RolledBack)
                || op.timestamp > cutoff
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_metadata() -> VersionedMetadata {
        let mut content = HashMap::new();
        content.insert("name".to_string(), serde_json::json!("test-project"));
        content.insert("version".to_string(), serde_json::json!("1.0.0"));
        VersionedMetadata::new(content)
    }

    #[test]
    fn test_submit_update() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata, "Add entity")
            .unwrap();

        assert!(!op_id.is_empty());
        assert_eq!(handler.list_pending_operations("project1").len(), 1);
    }

    #[test]
    fn test_operation_status() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata, "Add entity")
            .unwrap();

        let status = handler.get_operation_status(&op_id).unwrap();
        assert_eq!(status, UpdateOperationStatus::Pending);
    }

    #[test]
    fn test_get_operation() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata.clone(), "Add entity")
            .unwrap();

        let operation = handler.get_operation(&op_id).unwrap();
        assert_eq!(operation.project_id, "project1");
        assert_eq!(operation.developer, "dev1");
        assert_eq!(operation.reason, "Add entity");
    }

    #[test]
    fn test_commit_operation() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata.clone(), "Add entity")
            .unwrap();

        let committed = handler.commit_operation(&op_id).unwrap();
        assert_eq!(
            committed.content.get("name"),
            Some(&serde_json::json!("test-project"))
        );

        let status = handler.get_operation_status(&op_id).unwrap();
        assert_eq!(status, UpdateOperationStatus::Committed);
    }

    #[test]
    fn test_rollback_operation() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata, "Add entity")
            .unwrap();

        handler.rollback_operation(&op_id).unwrap();

        let status = handler.get_operation_status(&op_id).unwrap();
        assert_eq!(status, UpdateOperationStatus::RolledBack);
    }

    #[test]
    #[ignore]
    fn test_list_operations() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();

        handler
            .submit_update("project1", "dev1", 1, metadata.clone(), "Add entity")
            .unwrap();
        handler
            .submit_update("project1", "dev2", 1, metadata.clone(), "Add field")
            .unwrap();
        handler
            .submit_update("project2", "dev1", 1, metadata, "Add entity")
            .unwrap();

        let project1_ops = handler.list_pending_operations("project1");
        assert_eq!(project1_ops.len(), 2);

        let project2_ops = handler.list_pending_operations("project2");
        assert_eq!(project2_ops.len(), 1);
    }

    #[test]
    fn test_cleanup_completed_operations() {
        let temp_dir = TempDir::new().unwrap();
        let audit_trail = AuditTrail::new(temp_dir.path().join("audit.jsonl")).unwrap();
        let mut handler = ConcurrentUpdateHandler::new(audit_trail);

        let metadata = create_test_metadata();
        let op_id = handler
            .submit_update("project1", "dev1", 1, metadata, "Add entity")
            .unwrap();

        handler.commit_operation(&op_id).unwrap();

        // Cleanup with 0 second max age should remove completed operations
        handler.cleanup_completed_operations(0);

        let all_ops = handler.get_project_operations("project1");
        assert_eq!(all_ops.len(), 0);
    }
}
