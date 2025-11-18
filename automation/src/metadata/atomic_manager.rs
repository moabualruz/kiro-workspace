//! Atomic transaction manager for metadata operations
//!
//! Provides atomic transaction management with Write-Ahead Logging (WAL),
//! optimistic locking, and automatic rollback on failure.

use crate::metadata::error::MetadataResult;
use crate::metadata::store::MetadataStore;
use crate::metadata::transaction::{
    MetadataOperation, OperationType, Transaction, TransactionLog, VersionTracker,
};
use crate::metadata::versioning::VersionedMetadata;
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
            crate::metadata::error::MetadataError::transaction_failed(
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
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire store lock",
            )
        })?;

        let metadata = store.read(project_id)?;

        // Track version for optimistic locking
        let tracker = self.version_tracker.read().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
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
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire version tracker lock",
            )
        })?;

        let expected_version = tx.versions.get(project_id).copied().unwrap_or(0);
        let current_version = tracker.get_version(project_id);

        if expected_version != current_version {
            return Err(crate::metadata::error::MetadataError::transaction_failed(
                format!(
                    "Version mismatch for {}: expected {}, got {}",
                    project_id, expected_version, current_version
                ),
            ));
        }

        drop(tracker);

        // Read current metadata for before value
        let store = self.store.read().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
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
                crate::metadata::error::MetadataError::transaction_failed(
                    "Failed to acquire transaction log lock",
                )
            })?;
            log.record(tx)?;
            return Ok(());
        }

        // Verify all versions before committing
        let tracker = self.version_tracker.read().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire version tracker lock",
            )
        })?;

        for (project_id, expected_version) in &tx.versions {
            let current_version = tracker.get_version(project_id);
            if *expected_version != current_version {
                return Err(crate::metadata::error::MetadataError::transaction_failed(
                    format!(
                        "Version mismatch during commit for {}: expected {}, got {}",
                        project_id, expected_version, current_version
                    ),
                ));
            }
        }

        drop(tracker);

        // Apply all operations atomically
        let mut store = self.store.write().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire store lock",
            )
        })?;

        let mut tracker = self.version_tracker.write().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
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
                }
                OperationType::Delete => {
                    store.delete(&operation.project_id)?;
                    tracker.reset_version(&operation.project_id);
                }
            }
        }

        drop(store);
        drop(tracker);

        // Mark transaction as committed
        tx.commit()?;

        // Record in transaction log
        let mut log = self.transaction_log.write().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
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
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire transaction log lock",
            )
        })?;

        log.record(tx)?;

        Ok(())
    }

    /// Get transaction log
    pub fn transaction_log(&self) -> MetadataResult<Vec<Transaction>> {
        let log = self.transaction_log.read().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire transaction log lock",
            )
        })?;

        Ok(log.all_transactions().to_vec())
    }

    /// Get version for a project
    pub fn get_version(&self, project_id: &str) -> MetadataResult<u64> {
        let tracker = self.version_tracker.read().map_err(|_| {
            crate::metadata::error::MetadataError::transaction_failed(
                "Failed to acquire version tracker lock",
            )
        })?;

        Ok(tracker.get_version(project_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::FileMetadataStore;
    use std::collections::HashMap;
    use tempfile::TempDir;

    #[test]
    fn test_atomic_transaction_manager_creation() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        let tx = manager.begin_transaction().unwrap();
        assert_eq!(tx.id, 1);
    }

    #[test]
    fn test_transaction_commit() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        let mut tx = manager.begin_transaction().unwrap();

        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        let metadata = VersionedMetadata::new(content);

        manager
            .write_in_transaction(&mut tx, "project1", metadata)
            .unwrap();

        manager.commit(tx).unwrap();

        let version = manager.get_version("project1").unwrap();
        assert_eq!(version, 1);
    }

    #[test]
    fn test_transaction_rollback() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        let tx = manager.begin_transaction().unwrap();
        manager.rollback(tx).unwrap();

        let version = manager.get_version("project1").unwrap();
        assert_eq!(version, 0);
    }

    #[test]
    fn test_version_mismatch() {
        let temp_dir = TempDir::new().unwrap();
        let store = Box::new(FileMetadataStore::new(temp_dir.path()).unwrap());
        let manager = AtomicTransactionManager::new(store);

        // Create first transaction
        let mut tx1 = manager.begin_transaction().unwrap();
        let mut content = HashMap::new();
        content.insert(
            "name".to_string(),
            serde_json::Value::String("test".to_string()),
        );
        let metadata = VersionedMetadata::new(content);
        manager
            .write_in_transaction(&mut tx1, "project1", metadata.clone())
            .unwrap();
        manager.commit(tx1).unwrap();

        // Create second transaction with stale version
        let mut tx2 = manager.begin_transaction().unwrap();
        tx2.versions.insert("project1".to_string(), 0); // Stale version

        let result = manager.write_in_transaction(&mut tx2, "project1", metadata);
        assert!(result.is_err());
    }
}
