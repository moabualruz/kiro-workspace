//! Atomic transaction manager for metadata operations
//!
//! Provides atomic transaction support with Write-Ahead Logging (WAL) for durability
//! and optimistic locking for consistency.

use crate::infrastructure::metadata::error::MetadataResult;
use crate::infrastructure::metadata::versioning::VersionedMetadata;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Transaction ID for tracking
pub type TransactionId = u64;

/// Transaction state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransactionState {
    /// Transaction is active
    Active,
    /// Transaction is committed
    Committed,
    /// Transaction is rolled back
    RolledBack,
    /// Transaction failed
    Failed,
}

/// A single metadata operation within a transaction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataOperation {
    /// Project ID being modified
    pub project_id: String,
    /// Operation type
    pub operation_type: OperationType,
    /// Before value (for rollback)
    pub before: Option<VersionedMetadata>,
    /// After value (for commit)
    pub after: Option<VersionedMetadata>,
    /// Timestamp of operation
    pub timestamp: DateTime<Utc>,
}

/// Type of metadata operation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OperationType {
    /// Create new metadata
    Create,
    /// Update existing metadata
    Update,
    /// Delete metadata
    Delete,
}

/// Atomic transaction for metadata operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    /// Unique transaction ID
    pub id: TransactionId,
    /// Current state of transaction
    pub state: TransactionState,
    /// Operations in this transaction
    pub operations: Vec<MetadataOperation>,
    /// Transaction start time
    pub started_at: DateTime<Utc>,
    /// Transaction end time (if completed)
    pub ended_at: Option<DateTime<Utc>>,
    /// Actor performing the transaction
    pub actor: Option<String>,
    /// Reason for the transaction
    pub reason: Option<String>,
    /// Version tracking for optimistic locking
    pub versions: HashMap<String, u64>,
}

impl Transaction {
    /// Create a new transaction
    pub fn new(id: TransactionId) -> Self {
        Transaction {
            id,
            state: TransactionState::Active,
            operations: Vec::new(),
            started_at: Utc::now(),
            ended_at: None,
            actor: None,
            reason: None,
            versions: HashMap::new(),
        }
    }

    /// Add an operation to the transaction
    pub fn add_operation(&mut self, operation: MetadataOperation) -> MetadataResult<()> {
        if self.state != TransactionState::Active {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                    "Cannot add operation to non-active transaction",
                ),
            );
        }
        self.operations.push(operation);
        Ok(())
    }

    /// Mark transaction as committed
    pub fn commit(&mut self) -> MetadataResult<()> {
        if self.state != TransactionState::Active {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                    "Cannot commit non-active transaction",
                ),
            );
        }
        self.state = TransactionState::Committed;
        self.ended_at = Some(Utc::now());
        Ok(())
    }

    /// Mark transaction as rolled back
    pub fn rollback(&mut self) -> MetadataResult<()> {
        if self.state != TransactionState::Active {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                    "Cannot rollback non-active transaction",
                ),
            );
        }
        self.state = TransactionState::RolledBack;
        self.ended_at = Some(Utc::now());
        Ok(())
    }

    /// Mark transaction as failed
    pub fn fail(&mut self, reason: impl Into<String>) -> MetadataResult<()> {
        self.state = TransactionState::Failed;
        self.ended_at = Some(Utc::now());
        self.reason = Some(reason.into());
        Ok(())
    }

    /// Check if transaction is complete
    pub fn is_complete(&self) -> bool {
        matches!(
            self.state,
            TransactionState::Committed | TransactionState::RolledBack | TransactionState::Failed
        )
    }

    /// Get transaction duration
    pub fn duration(&self) -> Option<chrono::Duration> {
        self.ended_at.map(|end| end - self.started_at)
    }
}

/// Transaction log for Write-Ahead Logging (WAL)
#[derive(Debug)]
pub struct TransactionLog {
    /// All transactions in order
    transactions: Vec<Transaction>,
    /// Next transaction ID
    next_id: Arc<AtomicU64>,
}

impl TransactionLog {
    /// Create a new transaction log
    pub fn new() -> Self {
        TransactionLog {
            transactions: Vec::new(),
            next_id: Arc::new(AtomicU64::new(1)),
        }
    }

    /// Create a new transaction
    pub fn begin_transaction(&mut self) -> Transaction {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        Transaction::new(id)
    }

    /// Record a transaction in the log
    pub fn record(&mut self, transaction: Transaction) -> MetadataResult<()> {
        if !transaction.is_complete() {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                    "Cannot record incomplete transaction",
                ),
            );
        }
        self.transactions.push(transaction);
        Ok(())
    }

    /// Get all transactions
    pub fn all_transactions(&self) -> &[Transaction] {
        &self.transactions
    }

    /// Get transactions for a specific project
    pub fn transactions_for_project(&self, project_id: &str) -> Vec<&Transaction> {
        self.transactions
            .iter()
            .filter(|tx| tx.operations.iter().any(|op| op.project_id == project_id))
            .collect()
    }

    /// Get transactions in a time range
    pub fn transactions_in_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Vec<&Transaction> {
        self.transactions
            .iter()
            .filter(|tx| tx.started_at >= start && tx.started_at <= end)
            .collect()
    }

    /// Get failed transactions
    pub fn failed_transactions(&self) -> Vec<&Transaction> {
        self.transactions
            .iter()
            .filter(|tx| tx.state == TransactionState::Failed)
            .collect()
    }

    /// Clear transaction log (for testing)
    pub fn clear(&mut self) {
        self.transactions.clear();
    }
}

impl Default for TransactionLog {
    fn default() -> Self {
        Self::new()
    }
}

/// Version tracker for optimistic locking
#[derive(Debug)]
pub struct VersionTracker {
    /// Current version for each project
    versions: HashMap<String, u64>,
}

impl VersionTracker {
    /// Create a new version tracker
    pub fn new() -> Self {
        VersionTracker {
            versions: HashMap::new(),
        }
    }

    /// Get current version for a project
    pub fn get_version(&self, project_id: &str) -> u64 {
        self.versions.get(project_id).copied().unwrap_or(0)
    }

    /// Increment version for a project
    pub fn increment_version(&mut self, project_id: &str) -> u64 {
        let new_version = self.get_version(project_id) + 1;
        self.versions.insert(project_id.to_string(), new_version);
        new_version
    }

    /// Check if version matches (for optimistic locking)
    pub fn check_version(&self, project_id: &str, expected_version: u64) -> bool {
        self.get_version(project_id) == expected_version
    }

    /// Reset version for a project
    pub fn reset_version(&mut self, project_id: &str) {
        self.versions.remove(project_id);
    }
    pub fn clear(&mut self) {
        self.versions.clear();
    }
}

impl Default for VersionTracker {
    fn default() -> Self {
        Self::new()
    }
}
