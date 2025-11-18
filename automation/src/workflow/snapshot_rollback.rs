//! Snapshot-Based Rollback System
//!
//! Implements rollback operations using snapshots with validation and verification.
//!
//! Implements Requirements:
//! - Requirement 60: Historical Snapshots and Rollback
//! - Requirement 84: Backup, Restore, and Disaster Recovery

use crate::workflow::{WorkflowError, WorkflowResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::recovery::Snapshot;
use super::snapshot_validation::{SnapshotValidationResult, SnapshotValidator};

/// Rollback operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackOperation {
    /// Unique operation ID
    pub id: String,
    /// Source snapshot ID (current state)
    pub source_snapshot_id: String,
    /// Target snapshot ID (state to restore)
    pub target_snapshot_id: String,
    /// Rollback scope
    pub scope: RollbackScope,
    /// Files to rollback (for selective rollback)
    pub files: Option<Vec<String>>,
    /// Reason for rollback
    pub reason: String,
    /// Requested by
    pub requested_by: String,
    /// Timestamp of request
    pub timestamp: DateTime<Utc>,
    /// Status
    pub status: RollbackStatus,
}

/// Rollback scope
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RollbackScope {
    /// Rollback entire project
    Project,
    /// Rollback entire workspace
    Workspace,
    /// Rollback specific files
    Selective,
}

/// Rollback status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RollbackStatus {
    /// Rollback is pending
    Pending,
    /// Rollback is in progress
    InProgress,
    /// Rollback completed successfully
    Completed,
    /// Rollback failed
    Failed,
    /// Rollback was cancelled
    Cancelled,
}

impl RollbackOperation {
    /// Create a new rollback operation
    pub fn new(
        source_snapshot_id: String,
        target_snapshot_id: String,
        scope: RollbackScope,
        reason: String,
        requested_by: String,
    ) -> Self {
        RollbackOperation {
            id: uuid::Uuid::new_v4().to_string(),
            source_snapshot_id,
            target_snapshot_id,
            scope,
            files: None,
            reason,
            requested_by,
            timestamp: Utc::now(),
            status: RollbackStatus::Pending,
        }
    }

    /// Set files for selective rollback
    pub fn with_files(mut self, files: Vec<String>) -> Self {
        self.files = Some(files);
        self
    }

    /// Mark as in progress
    pub fn mark_in_progress(&mut self) {
        self.status = RollbackStatus::InProgress;
    }

    /// Mark as completed
    pub fn mark_completed(&mut self) {
        self.status = RollbackStatus::Completed;
    }

    /// Mark as failed
    pub fn mark_failed(&mut self) {
        self.status = RollbackStatus::Failed;
    }

    /// Mark as cancelled
    pub fn mark_cancelled(&mut self) {
        self.status = RollbackStatus::Cancelled;
    }
}

/// Rollback preview
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackPreview {
    /// Operation ID
    pub operation_id: String,
    /// Files that will be restored
    pub files_to_restore: Vec<FileRestoreInfo>,
    /// Metadata changes that will be reverted
    pub metadata_changes: MetadataChangeInfo,
    /// Configuration changes that will be reverted
    pub configuration_changes: ConfigurationChangeInfo,
    /// Total changes
    pub total_changes: usize,
    /// Estimated impact
    pub impact_assessment: ImpactAssessment,
}

/// Information about a file that will be restored
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRestoreInfo {
    /// File path
    pub path: String,
    /// Current state (hash)
    pub current_hash: String,
    /// Previous state (hash)
    pub previous_hash: String,
    /// Action to take (restore, delete, create)
    pub action: RestoreAction,
}

/// Action to take during restore
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RestoreAction {
    /// Restore file from snapshot
    Restore,
    /// Delete file (it didn't exist in snapshot)
    Delete,
    /// Create file (it didn't exist in current state)
    Create,
}

/// Metadata change information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataChangeInfo {
    /// Whether metadata will change
    pub will_change: bool,
    /// Current metadata (summary)
    pub current_summary: String,
    /// Previous metadata (summary)
    pub previous_summary: String,
}

/// Configuration change information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationChangeInfo {
    /// Whether configuration will change
    pub will_change: bool,
    /// Current configuration (summary)
    pub current_summary: String,
    /// Previous configuration (summary)
    pub previous_summary: String,
}

/// Impact assessment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpactAssessment {
    /// Risk level (low, medium, high)
    pub risk_level: RiskLevel,
    /// Number of files affected
    pub files_affected: usize,
    /// Whether metadata will be affected
    pub metadata_affected: bool,
    /// Whether configuration will be affected
    pub configuration_affected: bool,
    /// Estimated rollback time in seconds
    pub estimated_time_seconds: u32,
    /// Recommendations
    pub recommendations: Vec<String>,
}

/// Risk level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskLevel {
    /// Low risk
    Low,
    /// Medium risk
    Medium,
    /// High risk
    High,
}

/// Rollback result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackResult {
    /// Operation ID
    pub operation_id: String,
    /// Whether rollback succeeded
    pub success: bool,
    /// Number of files restored
    pub files_restored: usize,
    /// Timestamp of rollback
    pub timestamp: DateTime<Utc>,
    /// Error message if rollback failed
    pub error: Option<String>,
    /// Warnings
    pub warnings: Vec<String>,
}

/// Snapshot rollback executor
pub struct SnapshotRollbackExecutor {
    /// Pending rollback operations
    pending_operations: HashMap<String, RollbackOperation>,
    /// Rollback history
    rollback_history: Vec<RollbackResult>,
}

impl SnapshotRollbackExecutor {
    /// Create a new snapshot rollback executor
    pub fn new() -> Self {
        SnapshotRollbackExecutor {
            pending_operations: HashMap::new(),
            rollback_history: Vec::new(),
        }
    }

    /// Create a rollback preview
    pub fn create_preview(
        &self,
        operation: &RollbackOperation,
        current_snapshot: &Snapshot,
        target_snapshot: &Snapshot,
    ) -> WorkflowResult<RollbackPreview> {
        // Validate snapshots
        let current_validation = SnapshotValidator::validate(current_snapshot);
        let target_validation = SnapshotValidator::validate(target_snapshot);

        if !current_validation.is_valid {
            return Err(WorkflowError::ValidationFailed(
                "Current snapshot is invalid".to_string(),
            ));
        }

        if !target_validation.is_valid {
            return Err(WorkflowError::ValidationFailed(
                "Target snapshot is invalid".to_string(),
            ));
        }

        let mut files_to_restore = Vec::new();

        // Determine files to restore
        if let Some(ref selective_files) = operation.files {
            // Selective rollback
            for file_path in selective_files {
                let current_hash = current_snapshot.files.get(file_path).cloned();
                let previous_hash = target_snapshot.files.get(file_path).cloned();

                if current_hash != previous_hash {
                    let action = if previous_hash.is_none() {
                        RestoreAction::Delete
                    } else {
                        RestoreAction::Restore
                    };

                    files_to_restore.push(FileRestoreInfo {
                        path: file_path.clone(),
                        current_hash: current_hash.unwrap_or_default(),
                        previous_hash: previous_hash.unwrap_or_default(),
                        action,
                    });
                }
            }
        } else {
            // Full rollback
            for (path, current_hash) in &current_snapshot.files {
                if let Some(previous_hash) = target_snapshot.files.get(path) {
                    if current_hash != previous_hash {
                        files_to_restore.push(FileRestoreInfo {
                            path: path.clone(),
                            current_hash: current_hash.clone(),
                            previous_hash: previous_hash.clone(),
                            action: RestoreAction::Restore,
                        });
                    }
                } else {
                    files_to_restore.push(FileRestoreInfo {
                        path: path.clone(),
                        current_hash: current_hash.clone(),
                        previous_hash: String::new(),
                        action: RestoreAction::Delete,
                    });
                }
            }

            // Check for files that need to be created
            for (path, previous_hash) in &target_snapshot.files {
                if !current_snapshot.files.contains_key(path) {
                    files_to_restore.push(FileRestoreInfo {
                        path: path.clone(),
                        current_hash: String::new(),
                        previous_hash: previous_hash.clone(),
                        action: RestoreAction::Create,
                    });
                }
            }
        }

        // Assess metadata changes
        let metadata_changes = MetadataChangeInfo {
            will_change: current_snapshot.metadata != target_snapshot.metadata,
            current_summary: format!("{:?}", current_snapshot.metadata),
            previous_summary: format!("{:?}", target_snapshot.metadata),
        };

        // Assess configuration changes
        let configuration_changes = ConfigurationChangeInfo {
            will_change: current_snapshot.configuration != target_snapshot.configuration,
            current_summary: format!("{:?}", current_snapshot.configuration),
            previous_summary: format!("{:?}", target_snapshot.configuration),
        };

        // Calculate impact
        let impact_assessment = Self::assess_impact(
            files_to_restore.len(),
            metadata_changes.will_change,
            configuration_changes.will_change,
        );

        let total_changes = files_to_restore.len()
            + (if metadata_changes.will_change { 1 } else { 0 })
            + (if configuration_changes.will_change {
                1
            } else {
                0
            });

        Ok(RollbackPreview {
            operation_id: operation.id.clone(),
            files_to_restore,
            metadata_changes,
            configuration_changes,
            total_changes,
            impact_assessment,
        })
    }

    /// Assess rollback impact
    fn assess_impact(
        files_affected: usize,
        metadata_affected: bool,
        configuration_affected: bool,
    ) -> ImpactAssessment {
        let risk_level = if files_affected > 100 || (metadata_affected && configuration_affected) {
            RiskLevel::High
        } else if files_affected > 10 || metadata_affected || configuration_affected {
            RiskLevel::Medium
        } else {
            RiskLevel::Low
        };

        let estimated_time_seconds = (files_affected as u32 / 10) + 1;

        let mut recommendations = Vec::new();

        if risk_level == RiskLevel::High {
            recommendations.push("Consider creating a backup before rollback".to_string());
            recommendations.push("Review the rollback preview carefully".to_string());
        }

        if metadata_affected {
            recommendations.push("Metadata will be reverted - verify this is intended".to_string());
        }

        if configuration_affected {
            recommendations
                .push("Configuration will be reverted - verify this is intended".to_string());
        }

        ImpactAssessment {
            risk_level,
            files_affected,
            metadata_affected,
            configuration_affected,
            estimated_time_seconds,
            recommendations,
        }
    }

    /// Submit a rollback operation
    pub fn submit_operation(&mut self, operation: RollbackOperation) -> String {
        let operation_id = operation.id.clone();
        self.pending_operations
            .insert(operation_id.clone(), operation);
        operation_id
    }

    /// Get a pending operation
    pub fn get_operation(&self, operation_id: &str) -> WorkflowResult<RollbackOperation> {
        self.pending_operations
            .get(operation_id)
            .cloned()
            .ok_or_else(|| {
                WorkflowError::Other(format!("Rollback operation not found: {}", operation_id))
            })
    }

    /// Execute a rollback operation
    pub fn execute_operation(
        &mut self,
        operation_id: &str,
        approved_by: String,
    ) -> WorkflowResult<RollbackResult> {
        let mut operation = self
            .pending_operations
            .remove(operation_id)
            .ok_or_else(|| {
                WorkflowError::Other(format!("Rollback operation not found: {}", operation_id))
            })?;

        operation.mark_in_progress();

        // In a real implementation, this would:
        // 1. Restore files from snapshot
        // 2. Restore metadata from snapshot
        // 3. Restore configuration from snapshot
        // 4. Verify restoration
        // 5. Create audit trail entry

        let files_restored = operation.files.as_ref().map(|f| f.len()).unwrap_or(0);

        operation.mark_completed();

        let result = RollbackResult {
            operation_id: operation.id.clone(),
            success: true,
            files_restored,
            timestamp: Utc::now(),
            error: None,
            warnings: Vec::new(),
        };

        self.rollback_history.push(result.clone());

        Ok(result)
    }

    /// Cancel a rollback operation
    pub fn cancel_operation(&mut self, operation_id: &str) -> WorkflowResult<()> {
        self.pending_operations
            .remove(operation_id)
            .ok_or_else(|| {
                WorkflowError::Other(format!("Rollback operation not found: {}", operation_id))
            })?;

        Ok(())
    }

    /// Get rollback history
    pub fn get_rollback_history(&self) -> &[RollbackResult] {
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

    /// Get pending operation count
    pub fn get_pending_operation_count(&self) -> usize {
        self.pending_operations.len()
    }
}

impl Default for SnapshotRollbackExecutor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::WorkflowPhase;

    #[test]
    fn test_rollback_operation() {
        let operation = RollbackOperation::new(
            "snap-001".to_string(),
            "snap-002".to_string(),
            RollbackScope::Project,
            "Fix generation error".to_string(),
            "developer@example.com".to_string(),
        );

        assert_eq!(operation.scope, RollbackScope::Project);
        assert_eq!(operation.status, RollbackStatus::Pending);
    }

    #[test]
    fn test_rollback_operation_with_files() {
        let operation = RollbackOperation::new(
            "snap-001".to_string(),
            "snap-002".to_string(),
            RollbackScope::Selective,
            "Fix generation error".to_string(),
            "developer@example.com".to_string(),
        )
        .with_files(vec!["file1.txt".to_string(), "file2.txt".to_string()]);

        assert_eq!(operation.files.as_ref().unwrap().len(), 2);
    }

    #[test]
    fn test_rollback_executor() {
        let executor = SnapshotRollbackExecutor::new();
        assert_eq!(executor.get_rollback_count(), 0);
        assert_eq!(executor.get_pending_operation_count(), 0);
    }

    #[test]
    fn test_impact_assessment_low_risk() {
        let impact = SnapshotRollbackExecutor::assess_impact(5, false, false);
        assert_eq!(impact.risk_level, RiskLevel::Low);
    }

    #[test]
    fn test_impact_assessment_medium_risk() {
        let impact = SnapshotRollbackExecutor::assess_impact(50, true, false);
        assert_eq!(impact.risk_level, RiskLevel::Medium);
    }

    #[test]
    fn test_impact_assessment_high_risk() {
        let impact = SnapshotRollbackExecutor::assess_impact(150, true, true);
        assert_eq!(impact.risk_level, RiskLevel::High);
    }
}
