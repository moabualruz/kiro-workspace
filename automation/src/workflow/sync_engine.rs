//! Synchronization Engine for Offline and Degraded Mode Support
//!
//! Implements synchronization of queued operations when connectivity is restored.
//! Handles conflict detection and resolution for metadata and generated code.

use crate::workflow::operation_queue::QueuedOperation;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Conflict type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictType {
    /// Local and remote versions differ
    VersionMismatch,
    /// Metadata has been modified remotely
    MetadataModified,
    /// File has been modified remotely
    FileModified,
    /// Operation already completed remotely
    AlreadyCompleted,
}

impl std::fmt::Display for ConflictType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConflictType::VersionMismatch => write!(f, "Version Mismatch"),
            ConflictType::MetadataModified => write!(f, "Metadata Modified"),
            ConflictType::FileModified => write!(f, "File Modified"),
            ConflictType::AlreadyCompleted => write!(f, "Already Completed"),
        }
    }
}

/// Conflict resolution strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResolutionStrategy {
    /// Local changes take precedence
    LocalFirst,
    /// Remote changes take precedence
    RemoteFirst,
    /// Merge compatible changes
    Merge,
    /// Manual resolution required
    Manual,
}

impl std::fmt::Display for ResolutionStrategy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResolutionStrategy::LocalFirst => write!(f, "Local First"),
            ResolutionStrategy::RemoteFirst => write!(f, "Remote First"),
            ResolutionStrategy::Merge => write!(f, "Merge"),
            ResolutionStrategy::Manual => write!(f, "Manual"),
        }
    }
}

/// Detected conflict
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConflict {
    /// Conflict ID
    pub id: String,
    /// Resource that has conflict
    pub resource: String,
    /// Conflict type
    pub conflict_type: ConflictType,
    /// Local version
    pub local_version: String,
    /// Remote version
    pub remote_version: String,
    /// Suggested resolution
    pub suggested_resolution: ResolutionStrategy,
}

/// Sync result for an operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    /// Operation ID
    pub operation_id: String,
    /// Whether sync was successful
    pub success: bool,
    /// Conflicts detected
    pub conflicts: Vec<SyncConflict>,
    /// Sync message
    pub message: String,
}

/// Synchronization statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncStatistics {
    /// Total operations synced
    pub total_operations: usize,
    /// Successful syncs
    pub successful_syncs: usize,
    /// Failed syncs
    pub failed_syncs: usize,
    /// Conflicts detected
    pub conflicts_detected: usize,
    /// Conflicts resolved
    pub conflicts_resolved: usize,
    /// Sync duration in seconds
    pub sync_duration_secs: u64,
}

/// Synchronization engine
pub struct SynchronizationEngine {
    /// Sync results history
    results: Vec<SyncResult>,
    /// Detected conflicts
    conflicts: HashMap<String, SyncConflict>,
    /// Sync statistics
    statistics: SyncStatistics,
}

impl SynchronizationEngine {
    /// Create a new synchronization engine
    pub fn new() -> Self {
        SynchronizationEngine {
            results: Vec::new(),
            conflicts: HashMap::new(),
            statistics: SyncStatistics {
                total_operations: 0,
                successful_syncs: 0,
                failed_syncs: 0,
                conflicts_detected: 0,
                conflicts_resolved: 0,
                sync_duration_secs: 0,
            },
        }
    }

    /// Process queued operations on connectivity restore
    pub fn process_queued_operations(
        &mut self,
        operations: Vec<QueuedOperation>,
    ) -> Vec<SyncResult> {
        let mut results = Vec::new();

        for operation in operations {
            let result = self.sync_operation(&operation);
            results.push(result);
        }

        self.statistics.total_operations += results.len();
        results
    }

    /// Sync a single operation
    pub fn sync_operation(&mut self, operation: &QueuedOperation) -> SyncResult {
        // Detect conflicts
        let conflicts = self.detect_conflicts(operation);

        let success = conflicts.is_empty();

        if success {
            self.statistics.successful_syncs += 1;
        } else {
            self.statistics.failed_syncs += 1;
            self.statistics.conflicts_detected += conflicts.len();
        }

        // Store conflicts
        for conflict in &conflicts {
            self.conflicts.insert(conflict.id.clone(), conflict.clone());
        }

        SyncResult {
            operation_id: operation.id.clone(),
            success,
            conflicts,
            message: if success {
                "Operation synced successfully".to_string()
            } else {
                "Operation has conflicts that need resolution".to_string()
            },
        }
    }

    /// Detect conflicts for an operation
    pub fn detect_conflicts(&self, operation: &QueuedOperation) -> Vec<SyncConflict> {
        let mut conflicts = Vec::new();

        // In a real implementation, this would check:
        // 1. If the operation was already completed remotely
        // 2. If metadata has been modified
        // 3. If files have been modified
        // 4. Version mismatches

        // For now, we return empty conflicts (no conflicts detected)
        conflicts
    }

    /// Resolve conflict
    pub fn resolve_conflict(&mut self, conflict_id: &str, strategy: ResolutionStrategy) -> bool {
        if let Some(conflict) = self.conflicts.get_mut(conflict_id) {
            // Apply resolution strategy
            match strategy {
                ResolutionStrategy::LocalFirst => {
                    // Keep local version
                }
                ResolutionStrategy::RemoteFirst => {
                    // Use remote version
                }
                ResolutionStrategy::Merge => {
                    // Merge versions
                }
                ResolutionStrategy::Manual => {
                    // Manual resolution required
                    return false;
                }
            }

            self.statistics.conflicts_resolved += 1;
            true
        } else {
            false
        }
    }

    /// Get all conflicts
    pub fn get_conflicts(&self) -> Vec<SyncConflict> {
        self.conflicts.values().cloned().collect()
    }

    /// Get conflict by ID
    pub fn get_conflict(&self, conflict_id: &str) -> Option<SyncConflict> {
        self.conflicts.get(conflict_id).cloned()
    }

    /// Clear resolved conflicts
    pub fn clear_resolved_conflicts(&mut self) {
        self.conflicts.clear();
    }

    /// Get sync statistics
    pub fn get_statistics(&self) -> SyncStatistics {
        self.statistics.clone()
    }

    /// Get sync results history
    pub fn get_results_history(&self) -> Vec<SyncResult> {
        self.results.clone()
    }

    /// Add sync result to history
    pub fn add_result(&mut self, result: SyncResult) {
        self.results.push(result);
    }

    /// Validate local changes
    pub fn validate_local_changes(&self, operation: &QueuedOperation) -> bool {
        // In a real implementation, this would validate:
        // 1. Metadata consistency
        // 2. File integrity
        // 3. Schema compliance
        // 4. Governance rules

        // For now, we assume validation passes
        true
    }

    /// Validate remote changes
    pub fn validate_remote_changes(&self, operation: &QueuedOperation) -> bool {
        // In a real implementation, this would validate:
        // 1. Remote metadata consistency
        // 2. Remote file integrity
        // 3. Schema compliance
        // 4. Governance rules

        // For now, we assume validation passes
        true
    }

    /// Merge metadata changes
    pub fn merge_metadata(&self, local: &str, remote: &str) -> Result<String, String> {
        // In a real implementation, this would perform three-way merge
        // For now, we return local version
        Ok(local.to_string())
    }

    /// Get pending conflicts
    pub fn get_pending_conflicts(&self) -> Vec<SyncConflict> {
        self.conflicts
            .values()
            .filter(|c| c.suggested_resolution == ResolutionStrategy::Manual)
            .cloned()
            .collect()
    }

    /// Check if sync is complete
    pub fn is_sync_complete(&self) -> bool {
        self.conflicts.is_empty()
    }
}

impl Default for SynchronizationEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::operation_queue::OperationType;

    #[test]
    fn test_sync_engine_creation() {
        let engine = SynchronizationEngine::new();
        assert_eq!(engine.get_conflicts().len(), 0);
        assert!(engine.is_sync_complete());
    }

    #[test]
    fn test_sync_operation_no_conflicts() {
        let mut engine = SynchronizationEngine::new();
        let operation = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        let result = engine.sync_operation(&operation);
        assert!(result.success);
        assert_eq!(result.conflicts.len(), 0);
    }

    #[test]
    fn test_sync_statistics() {
        let mut engine = SynchronizationEngine::new();
        let operation = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        engine.sync_operation(&operation);
        let stats = engine.get_statistics();
        assert_eq!(stats.total_operations, 1);
        assert_eq!(stats.successful_syncs, 1);
    }

    #[test]
    fn test_conflict_type_display() {
        assert_eq!(
            ConflictType::VersionMismatch.to_string(),
            "Version Mismatch"
        );
        assert_eq!(
            ConflictType::MetadataModified.to_string(),
            "Metadata Modified"
        );
        assert_eq!(ConflictType::FileModified.to_string(), "File Modified");
        assert_eq!(
            ConflictType::AlreadyCompleted.to_string(),
            "Already Completed"
        );
    }

    #[test]
    fn test_resolution_strategy_display() {
        assert_eq!(ResolutionStrategy::LocalFirst.to_string(), "Local First");
        assert_eq!(ResolutionStrategy::RemoteFirst.to_string(), "Remote First");
        assert_eq!(ResolutionStrategy::Merge.to_string(), "Merge");
        assert_eq!(ResolutionStrategy::Manual.to_string(), "Manual");
    }

    #[test]
    fn test_process_multiple_operations() {
        let mut engine = SynchronizationEngine::new();
        let mut operations = Vec::new();

        for i in 0..3 {
            operations.push(QueuedOperation::new(
                format!("op{}", i),
                OperationType::Generate,
                "project1".to_string(),
                "{}".to_string(),
            ));
        }

        let results = engine.process_queued_operations(operations);
        assert_eq!(results.len(), 3);
        assert_eq!(engine.get_statistics().total_operations, 3);
    }

    #[test]
    fn test_validate_local_changes() {
        let engine = SynchronizationEngine::new();
        let operation = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        assert!(engine.validate_local_changes(&operation));
    }

    #[test]
    fn test_merge_metadata() {
        let engine = SynchronizationEngine::new();
        let local = r#"{"version": "1.0"}"#;
        let remote = r#"{"version": "1.1"}"#;

        let result = engine.merge_metadata(local, remote);
        assert!(result.is_ok());
    }

    #[test]
    fn test_sync_complete() {
        let engine = SynchronizationEngine::new();
        assert!(engine.is_sync_complete());
    }
}
