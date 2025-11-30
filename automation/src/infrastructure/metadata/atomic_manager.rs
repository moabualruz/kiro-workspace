//! Atomic transaction manager for metadata operations
//!
//! Provides atomic transaction management with Write-Ahead Logging (WAL),
//! optimistic locking, and automatic rollback on failure.

use crate::infrastructure::metadata::error::MetadataResult;
use crate::infrastructure::metadata::store::MetadataStore;
use crate::infrastructure::metadata::transaction::{
    MetadataOperation, OperationType, Transaction, TransactionLog, VersionTracker,
};
use crate::infrastructure::metadata::versioning::VersionedMetadata;
use chrono::Utc;
use std::sync::{Arc, RwLock};

/// Atomic transaction manager for metadata operations
pub struct AtomicTransactionManager {
    /// Underlying metadata store
    store: Arc<RwLock<Box<dyn MetadataStore>>>,

    /// Transaction log for Write-Ahead Logging
    transaction_log: Arc<RwLock<TransactionLog>>,

    /// Version tracker for optimistic locking
    version_tracker: Arc<RwLock<VersionTracker>>,
}

impl AtomicTransactionManager {
    /// Create a new atomic transaction manager
    pub fn new(store: Box<dyn MetadataStore>) -> Self {
        AtomicTransactionManager {
            store: Arc::new(RwLock::new(store)),
            transaction_log: Arc::new(RwLock::new(TransactionLog::new())),
            version_tracker: Arc::new(RwLock::new(VersionTracker::new())),
        }
    }

    /// Begin a new transaction
    pub fn begin_transaction(&self) -> MetadataResult<Transaction> {
        let mut log = self.transaction_log.write().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire transaction log lock",
            )
        })?;

        Ok(log.begin_transaction())
    }

    /// Read metadata within a transaction
    pub fn read_in_transaction(
        &self,
        tx: &mut Transaction,
        project_id: &str,
    ) -> MetadataResult<VersionedMetadata> {
        let store = self.store.read().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire store lock",
            )
        })?;

        let metadata = store.read(project_id)?;

        // Track version for optimistic locking
        let tracker = self.version_tracker.read().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire version tracker lock",
            )
        })?;

        let version = tracker.get_version(project_id);
        tx.versions.insert(project_id.to_string(), version);

        Ok(metadata)
    }

    /// Write metadata within a transaction
    pub fn write_in_transaction(
        &self,
        tx: &mut Transaction,
        project_id: &str,
        metadata: VersionedMetadata,
    ) -> MetadataResult<()> {
        // Check optimistic lock
        let tracker = self.version_tracker.read().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire version tracker lock",
            )
        })?;

        let expected_version = tx.versions.get(project_id).copied().unwrap_or(0);
        let current_version = tracker.get_version(project_id);

        if expected_version != current_version {
            return Err(
                crate::infrastructure::metadata::error::MetadataError::transaction_failed(format!(
                    "Version mismatch for {}: expected {}, got {}",
                    project_id, expected_version, current_version
                )),
            );
        }

        drop(tracker);

        // Read current metadata for before value
        let store = self.store.read().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire store lock",
            )
        })?;

        let before = store.read(project_id).ok();
        drop(store);

        // Create operation
        let operation = MetadataOperation {
            project_id: project_id.to_string(),
            operation_type: if before.is_some() {
                OperationType::Update
            } else {
                OperationType::Create
            },
            before,
            after: Some(metadata),
            timestamp: Utc::now(),
        };

        tx.add_operation(operation)?;

        Ok(())
    }

    /// Commit a transaction (atomic operation)
    pub fn commit(&self, mut tx: Transaction) -> MetadataResult<()> {
        if tx.operations.is_empty() {
            tx.commit()?;
            let mut log = self.transaction_log.write().map_err(|_| {
                crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                    "Failed to acquire transaction log lock",
                )
            })?;
            log.record(tx)?;
            return Ok(());
        }

        // Verify all versions before committing
        let tracker = self.version_tracker.read().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire version tracker lock",
            )
        })?;

        for (project_id, expected_version) in &tx.versions {
            let current_version = tracker.get_version(project_id);
            if *expected_version != current_version {
                return Err(
                    crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                        format!(
                            "Version mismatch during commit for {}: expected {}, got {}",
                            project_id, expected_version, current_version
                        ),
                    ),
                );
            }
        }

        drop(tracker);

        // Apply all operations atomically
        let mut store = self.store.write().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire store lock",
            )
        })?;

        let mut tracker = self.version_tracker.write().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire version tracker lock",
            )
        })?;

        for operation in &tx.operations {
            match operation.operation_type {
                OperationType::Create | OperationType::Update => {
                    if let Some(metadata) = &operation.after {
                        store.write(&operation.project_id, metadata.clone())?;
                        tracker.increment_version(&operation.project_id);
                    }
                },
                OperationType::Delete => {
                    store.delete(&operation.project_id)?;
                    tracker.reset_version(&operation.project_id);
                },
            }
        }

        drop(store);
        drop(tracker);

        // Mark transaction as committed
        tx.commit()?;

        // Record in transaction log
        let mut log = self.transaction_log.write().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire transaction log lock",
            )
        })?;

        log.record(tx)?;

        Ok(())
    }

    /// Rollback a transaction
    pub fn rollback(&self, mut tx: Transaction) -> MetadataResult<()> {
        tx.rollback()?;

        let mut log = self.transaction_log.write().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire transaction log lock",
            )
        })?;

        log.record(tx)?;

        Ok(())
    }

    /// Get transaction log
    pub fn transaction_log(&self) -> MetadataResult<Vec<Transaction>> {
        let log = self.transaction_log.read().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire transaction log lock",
            )
        })?;

        Ok(log.all_transactions().to_vec())
    }

    /// Get version for a project
    pub fn get_version(&self, project_id: &str) -> MetadataResult<u64> {
        let tracker = self.version_tracker.read().map_err(|_| {
            crate::infrastructure::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire version tracker lock",
            )
        })?;

        Ok(tracker.get_version(project_id))
    }
}
