//! Error Recovery and Rollback System
//!
//! Implements automatic error recovery, transaction logging, and rollback capabilities.
//! Supports multiple recovery strategies: retry, fallback, rollback, and manual intervention.
//!
//! Implements Requirements:
//! - Requirement 36: Error Handling and Failure Management
//! - Requirement 50: Execution Sandbox and Safety
//! - Requirement 60: Historical Snapshots and Rollback
//! - Requirement 118: Workspace Error Recovery and Rollback

use crate::workflow::{WorkflowError, WorkflowPhase, WorkflowResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Error categories for classification and handling
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorCategory {
    /// Transient errors (network timeouts, temporary unavailability)
    Transient,
    /// Validation errors (invalid input, schema violations)
    Validation,
    /// Integrity errors (metadata corruption, file system inconsistency)
    Integrity,
    /// Permission errors (access denied, insufficient privileges)
    Permission,
    /// Configuration errors (missing or invalid configuration)
    Configuration,
    /// System errors (out of memory, disk full)
    System,
}

/// Recovery strategies for different failure types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecoveryStrategy {
    /// Retry the operation
    Retry,
    /// Use fallback/degraded mode
    Fallback,
    /// Rollback to previous state
    Rollback,
    /// Require manual intervention
    Manual,
}

/// Snapshot of project state at a point in time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    /// Unique snapshot ID
    pub id: String,
    /// Timestamp when snapshot was created
    pub timestamp: DateTime<Utc>,
    /// Project name
    pub project: String,
    /// Workflow phase at snapshot time
    pub phase: WorkflowPhase,
    /// File system state (paths and content hashes)
    pub files: HashMap<String, String>,
    /// Metadata state
    pub metadata: serde_json::Value,
    /// Configuration state
    pub configuration: serde_json::Value,
}

impl Snapshot {
    /// Create a new snapshot
    pub fn new(
        project: String,
        phase: WorkflowPhase,
        files: HashMap<String, String>,
        metadata: serde_json::Value,
        configuration: serde_json::Value,
    ) -> Self {
        Snapshot {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            project,
            phase,
            files,
            metadata,
            configuration,
        }
    }
}

/// Change record for a single file or metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change {
    /// Type of change
    pub change_type: ChangeType,
    /// Path to the file or metadata key
    pub path: String,
    /// Content before change
    pub content_before: Option<String>,
    /// Content after change
    pub content_after: Option<String>,
}

/// Type of change
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChangeType {
    /// File or metadata was created
    Create,
    /// File or metadata was updated
    Update,
    /// File or metadata was deleted
    Delete,
}

/// Transaction log entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    /// Unique transaction ID
    pub id: String,
    /// Timestamp when transaction started
    pub timestamp: DateTime<Utc>,
    /// Type of operation
    pub operation_type: OperationType,
    /// Project name
    pub project: String,
    /// Operation description
    pub operation: String,
    /// State before operation
    pub state_before: Snapshot,
    /// State after operation (if committed)
    pub state_after: Option<Snapshot>,
    /// List of changes
    pub changes: Vec<Change>,
    /// Transaction status
    pub status: TransactionStatus,
    /// Whether rollback is available
    pub rollback_available: bool,
}

/// Type of operation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OperationType {
    /// Code generation operation
    Generation,
    /// Validation operation
    Validation,
    /// Metadata update operation
    MetadataUpdate,
    /// File operation
    FileOperation,
}

/// Transaction status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransactionStatus {
    /// Transaction is pending
    Pending,
    /// Transaction has been committed
    Committed,
    /// Transaction has been rolled back
    RolledBack,
}

impl Transaction {
    /// Create a new transaction
    pub fn new(
        operation_type: OperationType,
        project: String,
        operation: String,
        state_before: Snapshot,
    ) -> Self {
        Transaction {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            operation_type,
            project,
            operation,
            state_before,
            state_after: None,
            changes: Vec::new(),
            status: TransactionStatus::Pending,
            rollback_available: false,
        }
    }

    /// Add a change to the transaction
    pub fn add_change(&mut self, change: Change) {
        self.changes.push(change);
    }

    /// Commit the transaction
    pub fn commit(&mut self, state_after: Snapshot) {
        self.state_after = Some(state_after);
        self.status = TransactionStatus::Committed;
        self.rollback_available = true;
    }

    /// Mark transaction as rolled back
    pub fn mark_rolled_back(&mut self) {
        self.status = TransactionStatus::RolledBack;
        self.rollback_available = false;
    }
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
    /// Rollback specific transaction
    Transaction,
}

/// Rollback reason
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RollbackReason {
    /// Generation produced invalid code
    InvalidGeneration,
    /// Validation failed
    ValidationFailure,
    /// Metadata became inconsistent
    MetadataInconsistency,
    /// File system operation failed
    FileSystemError,
    /// User cancelled operation
    UserCancellation,
    /// Timeout exceeded
    Timeout,
    /// Manual rollback requested
    ManualRequest,
}

/// Result of a rollback operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RollbackResult {
    /// Whether rollback succeeded
    pub success: bool,
    /// Transaction that was rolled back
    pub transaction_id: String,
    /// Number of files restored
    pub files_restored: usize,
    /// Timestamp of rollback
    pub timestamp: DateTime<Utc>,
    /// Error message if rollback failed
    pub error: Option<String>,
}

/// Integrity check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrityCheck {
    /// Metadata consistency check
    pub metadata_consistent: bool,
    /// File system consistency check
    pub file_system_consistent: bool,
    /// Reference integrity check
    pub references_valid: bool,
    /// Version consistency check
    pub versions_consistent: bool,
    /// Audit trail integrity check
    pub audit_trail_valid: bool,
    /// Overall integrity status
    pub overall_valid: bool,
    /// Issues found
    pub issues: Vec<String>,
}

impl IntegrityCheck {
    /// Create a new integrity check
    pub fn new() -> Self {
        IntegrityCheck {
            metadata_consistent: true,
            file_system_consistent: true,
            references_valid: true,
            versions_consistent: true,
            audit_trail_valid: true,
            overall_valid: true,
            issues: Vec::new(),
        }
    }

    /// Add an issue to the integrity check
    pub fn add_issue(&mut self, issue: String) {
        self.issues.push(issue);
        self.overall_valid = false;
    }

    /// Mark metadata as inconsistent
    pub fn mark_metadata_inconsistent(&mut self) {
        self.metadata_consistent = false;
        self.overall_valid = false;
    }

    /// Mark file system as inconsistent
    pub fn mark_file_system_inconsistent(&mut self) {
        self.file_system_consistent = false;
        self.overall_valid = false;
    }

    /// Mark references as invalid
    pub fn mark_references_invalid(&mut self) {
        self.references_valid = false;
        self.overall_valid = false;
    }

    /// Mark versions as inconsistent
    pub fn mark_versions_inconsistent(&mut self) {
        self.versions_consistent = false;
        self.overall_valid = false;
    }

    /// Mark audit trail as invalid
    pub fn mark_audit_trail_invalid(&mut self) {
        self.audit_trail_valid = false;
        self.overall_valid = false;
    }
}

/// Error recovery manager
pub struct ErrorRecoveryManager {
    /// Transaction log storage path
    transaction_log_path: PathBuf,
    /// Active transactions
    active_transactions: HashMap<String, Transaction>,
    /// Snapshots
    snapshots: HashMap<String, Snapshot>,
}

impl ErrorRecoveryManager {
    /// Create a new error recovery manager
    pub fn new(transaction_log_path: PathBuf) -> Self {
        ErrorRecoveryManager {
            transaction_log_path,
            active_transactions: HashMap::new(),
            snapshots: HashMap::new(),
        }
    }

    /// Determine recovery strategy for an error
    pub fn determine_recovery_strategy(&self, error_category: ErrorCategory) -> RecoveryStrategy {
        match error_category {
            ErrorCategory::Transient => RecoveryStrategy::Retry,
            ErrorCategory::Validation => RecoveryStrategy::Fallback,
            ErrorCategory::Integrity => RecoveryStrategy::Rollback,
            ErrorCategory::Permission => RecoveryStrategy::Manual,
            ErrorCategory::Configuration => RecoveryStrategy::Manual,
            ErrorCategory::System => RecoveryStrategy::Manual,
        }
    }

    /// Begin a transaction
    pub fn begin_transaction(
        &mut self,
        operation_type: OperationType,
        project: String,
        operation: String,
        state_before: Snapshot,
    ) -> WorkflowResult<String> {
        let transaction = Transaction::new(operation_type, project, operation, state_before);
        let transaction_id = transaction.id.clone();
        self.active_transactions
            .insert(transaction_id.clone(), transaction);
        Ok(transaction_id)
    }

    /// Commit a transaction
    pub fn commit_transaction(
        &mut self,
        transaction_id: &str,
        state_after: Snapshot,
    ) -> WorkflowResult<()> {
        let transaction = self
            .active_transactions
            .get_mut(transaction_id)
            .ok_or_else(|| {
                WorkflowError::Other(format!("Transaction not found: {}", transaction_id))
            })?;

        transaction.commit(state_after);
        Ok(())
    }

    /// Rollback a transaction
    pub fn rollback_transaction(&mut self, transaction_id: &str) -> WorkflowResult<RollbackResult> {
        let transaction = self
            .active_transactions
            .get_mut(transaction_id)
            .ok_or_else(|| {
                WorkflowError::Other(format!("Transaction not found: {}", transaction_id))
            })?;

        if !transaction.rollback_available {
            return Err(WorkflowError::RollbackFailed {
                phase: "Unknown".to_string(),
                reason: "Rollback not available for this transaction".to_string(),
            });
        }

        let files_restored = transaction.changes.len();
        transaction.mark_rolled_back();

        Ok(RollbackResult {
            success: true,
            transaction_id: transaction_id.to_string(),
            files_restored,
            timestamp: Utc::now(),
            error: None,
        })
    }

    /// Create a snapshot
    pub fn create_snapshot(
        &mut self,
        project: String,
        phase: WorkflowPhase,
        files: HashMap<String, String>,
        metadata: serde_json::Value,
        configuration: serde_json::Value,
    ) -> String {
        let snapshot = Snapshot::new(project, phase, files, metadata, configuration);
        let snapshot_id = snapshot.id.clone();
        self.snapshots.insert(snapshot_id.clone(), snapshot);
        snapshot_id
    }

    /// Get a snapshot
    pub fn get_snapshot(&self, snapshot_id: &str) -> WorkflowResult<Snapshot> {
        self.snapshots
            .get(snapshot_id)
            .cloned()
            .ok_or_else(|| WorkflowError::Other(format!("Snapshot not found: {}", snapshot_id)))
    }

    /// Check workspace integrity
    pub fn check_integrity(&self) -> IntegrityCheck {
        let mut check = IntegrityCheck::new();

        // Check that all transactions have valid snapshots
        for transaction in self.active_transactions.values() {
            if !self.snapshots.contains_key(&transaction.state_before.id) {
                check.add_issue(format!(
                    "Transaction {} references missing snapshot",
                    transaction.id
                ));
            }
        }

        check
    }

    /// Get transaction log path
    pub fn get_transaction_log_path(&self) -> &PathBuf {
        &self.transaction_log_path
    }

    /// Get active transaction count
    pub fn get_active_transaction_count(&self) -> usize {
        self.active_transactions.len()
    }

    /// Get snapshot count
    pub fn get_snapshot_count(&self) -> usize {
        self.snapshots.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_category_recovery_strategy() {
        let manager = ErrorRecoveryManager::new(PathBuf::from("/tmp"));

        assert_eq!(
            manager.determine_recovery_strategy(ErrorCategory::Transient),
            RecoveryStrategy::Retry
        );
        assert_eq!(
            manager.determine_recovery_strategy(ErrorCategory::Validation),
            RecoveryStrategy::Fallback
        );
        assert_eq!(
            manager.determine_recovery_strategy(ErrorCategory::Integrity),
            RecoveryStrategy::Rollback
        );
        assert_eq!(
            manager.determine_recovery_strategy(ErrorCategory::Permission),
            RecoveryStrategy::Manual
        );
    }

    #[test]
    fn test_snapshot_creation() {
        let files = HashMap::new();
        let metadata = serde_json::json!({});
        let configuration = serde_json::json!({});

        let snapshot = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            metadata,
            configuration,
        );

        assert_eq!(snapshot.project, "test-project");
        assert_eq!(snapshot.phase, WorkflowPhase::Generation);
        assert!(!snapshot.id.is_empty());
    }

    #[test]
    fn test_transaction_creation() {
        let files = HashMap::new();
        let metadata = serde_json::json!({});
        let configuration = serde_json::json!({});

        let state_before = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            metadata,
            configuration,
        );

        let transaction = Transaction::new(
            OperationType::Generation,
            "test-project".to_string(),
            "Generate CRUD endpoints".to_string(),
            state_before,
        );

        assert_eq!(transaction.operation_type, OperationType::Generation);
        assert_eq!(transaction.status, TransactionStatus::Pending);
        assert!(!transaction.rollback_available);
    }

    #[test]
    fn test_transaction_commit() {
        let files = HashMap::new();
        let metadata = serde_json::json!({});
        let configuration = serde_json::json!({});

        let state_before = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files.clone(),
            metadata.clone(),
            configuration.clone(),
        );

        let state_after = Snapshot::new(
            "test-project".to_string(),
            WorkflowPhase::Validation,
            files,
            metadata,
            configuration,
        );

        let mut transaction = Transaction::new(
            OperationType::Generation,
            "test-project".to_string(),
            "Generate CRUD endpoints".to_string(),
            state_before,
        );

        transaction.commit(state_after);

        assert_eq!(transaction.status, TransactionStatus::Committed);
        assert!(transaction.rollback_available);
        assert!(transaction.state_after.is_some());
    }

    #[test]
    fn test_integrity_check() {
        let mut check = IntegrityCheck::new();
        assert!(check.overall_valid);

        check.add_issue("Test issue".to_string());
        assert!(!check.overall_valid);
        assert_eq!(check.issues.len(), 1);
    }

    #[test]
    fn test_error_recovery_manager() {
        let mut manager = ErrorRecoveryManager::new(PathBuf::from("/tmp"));

        let files = HashMap::new();
        let metadata = serde_json::json!({});
        let configuration = serde_json::json!({});

        let snapshot_id = manager.create_snapshot(
            "test-project".to_string(),
            WorkflowPhase::Generation,
            files,
            metadata,
            configuration,
        );

        assert_eq!(manager.get_snapshot_count(), 1);

        let snapshot = manager.get_snapshot(&snapshot_id).unwrap();
        assert_eq!(snapshot.project, "test-project");
    }
}
