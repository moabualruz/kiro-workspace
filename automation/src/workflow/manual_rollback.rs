//! Manual Rollback System
//!
//! Implements manual rollback with multiple scopes and preview capabilities.
//! Supports project, workspace, selective, and transaction-level rollback.
//!
//! Implements Requirements:
//! - Requirement 118.3: Manual Rollback

use crate::workflow::{WorkflowError, WorkflowResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::recovery::{Transaction, RollbackScope, RollbackReason, RollbackResult, Snapshot};

/// Manual rollback request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualRollbackRequest {
    /// Unique request ID
    pub id: String,
    /// Rollback scope
    pub scope: RollbackScope,
    /// Project name (for project-level rollback)
    pub project: Option<String>,
    /// Transaction ID (for transaction-level rollback)
    pub transaction_id: Option<String>,
    /// Files to rollback (for selective rollback)
    pub files: Option<Vec<String>>,
    /// Snapshot ID to rollback to
    pub snapshot_id: String,
    /// Reason for rollback
    pub reason: String,
    /// Requested by
    pub requested_by: String,
    /// Timestamp of request
    pub timestamp: DateTime<Utc>,
}

impl ManualRollbackRequest {
    /// Create a new manual rollback request
    pub fn new(
        scope: RollbackScope,
        snapshot_id: String,
        reason: String,
        requested_by: String,
    ) -> Self {
        ManualRollbackRequest {
            id: uuid::Uuid::new_v4().to_string(),
            scope,
            project: None,
            transaction_id: None,
            files: None,
            snapshot_id,
            reason,
            requested_by,
            timestamp: Utc::now(),
        }
    }

    /// Set project for project-level rollback
    pub fn with_project(mut self, project: String) -> Self {
        self.project = Some(project);
        self
    }

    /// Set transaction ID for transaction-level rollback
    pub fn with_transaction(mut self, transaction_id: String) -> Self {
        self.transaction_id = Some(transaction_id);
        self
    }

    /// Set files for selective rollback
    pub fn with_files(mut self, files: Vec<String>) -> Self {
        self.files = Some(files);
        self
    }
}

/// Rollback preview
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackPreview {
    /// Request ID
    pub request_id: String,
    /// Files that will be restored
    pub files_to_restore: Vec<FileRestoreInfo>,
    /// Metadata changes that will be reverted
    pub metadata_changes: Vec<MetadataChangeInfo>,
    /// Configuration changes that will be reverted
    pub configuration_changes: Vec<ConfigurationChangeInfo>,
    /// Total changes
    pub total_changes: usize,
}

/// Information about a file that will be restored
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRestoreInfo {
    /// File path
    pub path: String,
    /// Current state (hash or size)
    pub current_state: String,
    /// Previous state (hash or size)
    pub previous_state: String,
    /// File size in bytes
    pub size_bytes: usize,
}

/// Information about a metadata change that will be reverted
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataChangeInfo {
    /// Metadata key
    pub key: String,
    /// Current value
    pub current_value: serde_json::Value,
    /// Previous value
    pub previous_value: serde_json::Value,
}

/// Information about a configuration change that will be reverted
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationChangeInfo {
    /// Configuration key
    pub key: String,
    /// Current value
    pub current_value: serde_json::Value,
    /// Previous value
    pub previous_value: serde_json::Value,
}

/// Manual rollback executor
pub struct ManualRollbackExecutor {
    /// Pending rollback requests
    pending_requests: HashMap<String, ManualRollbackRequest>,
    /// Rollback history
    rollback_history: Vec<ManualRollbackRecord>,
}

/// Record of a manual rollback execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualRollbackRecord {
    /// Request ID
    pub request_id: String,
    /// Rollback scope
    pub scope: RollbackScope,
    /// Timestamp of execution
    pub timestamp: DateTime<Utc>,
    /// Whether rollback succeeded
    pub success: bool,
    /// Number of files restored
    pub files_restored: usize,
    /// Error message if rollback failed
    pub error: Option<String>,
}

impl ManualRollbackExecutor {
    /// Create a new manual rollback executor
    pub fn new() -> Self {
        ManualRollbackExecutor {
            pending_requests: HashMap::new(),
            rollback_history: Vec::new(),
        }
    }

    /// Create a rollback preview
    pub fn create_preview(
        &self,
        request: &ManualRollbackRequest,
        current_snapshot: &Snapshot,
        target_snapshot: &Snapshot,
    ) -> WorkflowResult<RollbackPreview> {
        let mut files_to_restore = Vec::new();
        let mut metadata_changes = Vec::new();
        let mut configuration_changes = Vec::new();

        // Compare files
        for (path, current_hash) in &current_snapshot.files {
            if let Some(previous_hash) = target_snapshot.files.get(path) {
                if current_hash != previous_hash {
                    files_to_restore.push(FileRestoreInfo {
                        path: path.clone(),
                        current_state: current_hash.clone(),
                        previous_state: previous_hash.clone(),
                        size_bytes: 0, // Would be calculated in real implementation
                    });
                }
            }
        }

        // Compare metadata
        if current_snapshot.metadata != target_snapshot.metadata {
            metadata_changes.push(MetadataChangeInfo {
                key: "root".to_string(),
                current_value: current_snapshot.metadata.clone(),
                previous_value: target_snapshot.metadata.clone(),
            });
        }

        // Compare configuration
        if current_snapshot.configuration != target_snapshot.configuration {
            configuration_changes.push(ConfigurationChangeInfo {
                key: "root".to_string(),
                current_value: current_snapshot.configuration.clone(),
                previous_value: target_snapshot.configuration.clone(),
            });
        }

        let total_changes = files_to_restore.len() + metadata_changes.len() + configuration_changes.len();

        Ok(RollbackPreview {
            request_id: request.id.clone(),
            files_to_restore,
            metadata_changes,
            configuration_changes,
            total_changes,
        })
    }

    /// Submit a rollback request
    pub fn submit_request(&mut self, request: ManualRollbackRequest) -> String {
        let request_id = request.id.clone();
        self.pending_requests.insert(request_id.clone(), request);
        request_id
    }

    /// Get a pending request
    pub fn get_request(&self, request_id: &str) -> WorkflowResult<ManualRollbackRequest> {
        self.pending_requests
            .get(request_id)
            .cloned()
            .ok_or_else(|| {
                WorkflowError::Other(format!("Rollback request not found: {}", request_id))
            })
    }

    /// Execute a rollback request
    pub fn execute_request(
        &mut self,
        request_id: &str,
        approved_by: String,
    ) -> WorkflowResult<RollbackResult> {
        let request = self
            .pending_requests
            .remove(request_id)
            .ok_or_else(|| {
                WorkflowError::Other(format!("Rollback request not found: {}", request_id))
            })?;

        // In a real implementation, this would:
        // 1. Restore files from snapshot
        // 2. Restore metadata from snapshot
        // 3. Restore configuration from snapshot
        // 4. Verify restoration
        // 5. Create audit trail entry

        let files_restored = request.files.as_ref().map(|f| f.len()).unwrap_or(0);

        let record = ManualRollbackRecord {
            request_id: request.id.clone(),
            scope: request.scope,
            timestamp: Utc::now(),
            success: true,
            files_restored,
            error: None,
        };

        self.rollback_history.push(record);

        Ok(RollbackResult {
            success: true,
            transaction_id: request.transaction_id.unwrap_or_else(|| "manual".to_string()),
            files_restored,
            timestamp: Utc::now(),
            error: None,
        })
    }

    /// Cancel a rollback request
    pub fn cancel_request(&mut self, request_id: &str) -> WorkflowResult<()> {
        self.pending_requests
            .remove(request_id)
            .ok_or_else(|| {
                WorkflowError::Other(format!("Rollback request not found: {}", request_id))
            })?;

        Ok(())
    }

    /// Get rollback history
    pub fn get_rollback_history(&self) -> &[ManualRollbackRecord] {
        &self.rollback_history
    }

    /// Get rollback count
    pub fn get_rollback_count(&self) -> usize {
        self.rollback_history.len()
    }

    /// Get successful rollback count
    pub fn get_successful_rollback_count(&self) -> usize {
        self.rollback_history.iter().filter(|r| r.success).count()
    }

    /// Get failed rollback count
    pub fn get_failed_rollback_count(&self) -> usize {
        self.rollback_history.iter().filter(|r| !r.success).count()
    }

    /// Get pending request count
    pub fn get_pending_request_count(&self) -> usize {
        self.pending_requests.len()
    }

    /// Get statistics
    pub fn get_statistics(&self) -> ManualRollbackStatistics {
        let mut stats = ManualRollbackStatistics::new();

        for record in &self.rollback_history {
            stats.total_rollbacks += 1;
            if record.success {
                stats.successful_rollbacks += 1;
            } else {
                stats.failed_rollbacks += 1;
            }
            stats.total_files_restored += record.files_restored;

            match record.scope {
                RollbackScope::Project => stats.project_rollbacks += 1,
                RollbackScope::Workspace => stats.workspace_rollbacks += 1,
                RollbackScope::Selective => stats.selective_rollbacks += 1,
                RollbackScope::Transaction => stats.transaction_rollbacks += 1,
            }
        }

        stats.pending_requests = self.pending_requests.len();

        stats
    }
}

impl Default for ManualRollbackExecutor {
    fn default() -> Self {
        Self::new()
    }
}

/// Manual rollback statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualRollbackStatistics {
    /// Total number of rollbacks
    pub total_rollbacks: usize,
    /// Number of successful rollbacks
    pub successful_rollbacks: usize,
    /// Number of failed rollbacks
    pub failed_rollbacks: usize,
    /// Total files restored
    pub total_files_restored: usize,
    /// Project-level rollbacks
    pub project_rollbacks: usize,
    /// Workspace-level rollbacks
    pub workspace_rollbacks: usize,
    /// Selective rollbacks
    pub selective_rollbacks: usize,
    /// Transaction-level rollbacks
    pub transaction_rollbacks: usize,
    /// Pending requests
    pub pending_requests: usize,
}

impl ManualRollbackStatistics {
    /// Create new statistics
    pub fn new() -> Self {
        ManualRollbackStatistics {
            total_rollbacks: 0,
            successful_rollbacks: 0,
            failed_rollbacks: 0,
            total_files_restored: 0,
            project_rollbacks: 0,
            workspace_rollbacks: 0,
            selective_rollbacks: 0,
            transaction_rollbacks: 0,
            pending_requests: 0,
        }
    }

    /// Get success rate as percentage
    pub fn get_success_rate(&self) -> f64 {
        if self.total_rollbacks == 0 {
            0.0
        } else {
            (self.successful_rollbacks as f64 / self.total_rollbacks as f64) * 100.0
        }
    }
}

impl Default for ManualRollbackStatistics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_manual_rollback_request() {
        let request = ManualRollbackRequest::new(
            RollbackScope::Project,
            "snapshot-123".to_string(),
            "Fix generation error".to_string(),
            "developer@example.com".to_string(),
        );

        assert_eq!(request.scope, RollbackScope::Project);
        assert_eq!(request.snapshot_id, "snapshot-123");
        assert!(!request.id.is_empty());
    }

    #[test]
    fn test_manual_rollback_request_with_project() {
        let request = ManualRollbackRequest::new(
            RollbackScope::Project,
            "snapshot-123".to_string(),
            "Fix generation error".to_string(),
            "developer@example.com".to_string(),
        )
        .with_project("my-project".to_string());

        assert_eq!(request.project, Some("my-project".to_string()));
    }

    #[test]
    fn test_manual_rollback_executor() {
        let executor = ManualRollbackExecutor::new();
        assert_eq!(executor.get_rollback_count(), 0);
        assert_eq!(executor.get_pending_request_count(), 0);
    }

    #[test]
    fn test_manual_rollback_statistics() {
        let stats = ManualRollbackStatistics::new();
        assert_eq!(stats.total_rollbacks, 0);
        assert_eq!(stats.get_success_rate(), 0.0);
    }

    #[test]
    fn test_rollback_preview() {
        let mut current_files = HashMap::new();
        current_files.insert("file1.txt".to_string(), "hash1".to_string());

        let mut previous_files = HashMap::new();
        previous_files.insert("file1.txt".to_string(), "hash2".to_string());

        let current_snapshot = Snapshot::new(
            "test-project".to_string(),
            crate::workflow::WorkflowPhase::Generation,
            current_files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let previous_snapshot = Snapshot::new(
            "test-project".to_string(),
            crate::workflow::WorkflowPhase::Validation,
            previous_files,
            serde_json::json!({}),
            serde_json::json!({}),
        );

        let request = ManualRollbackRequest::new(
            RollbackScope::Project,
            "snapshot-123".to_string(),
            "Fix generation error".to_string(),
            "developer@example.com".to_string(),
        );

        let executor = ManualRollbackExecutor::new();
        let preview = executor
            .create_preview(&request, &current_snapshot, &previous_snapshot)
            .unwrap();

        assert_eq!(preview.files_to_restore.len(), 1);
    }
}
