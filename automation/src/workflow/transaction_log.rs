//! Transaction Log Persistence and Management
//!
//! Implements persistent transaction logging with indexing and querying capabilities.
//! Transactions are stored in daily directories for easy organization and archival.
//!
//! Implements Requirements:
//! - Requirement 118.2: Transaction Log System

use crate::workflow::{WorkflowError, WorkflowResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::ops::AddAssign;
use std::path::PathBuf;

use super::recovery::{Transaction, TransactionStatus, OperationType};

/// Transaction log index entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionLogEntry {
    /// Transaction ID
    pub transaction_id: String,
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    /// Project name
    pub project: String,
    /// Operation type
    pub operation_type: OperationType,
    /// File path where transaction is stored
    pub file_path: String,
    /// Transaction status
    pub status: TransactionStatus,
}

/// Transaction log index
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionLogIndex {
    /// Index entries
    pub entries: Vec<TransactionLogEntry>,
    /// Last updated timestamp
    pub last_updated: DateTime<Utc>,
}

impl TransactionLogIndex {
    /// Create a new transaction log index
    pub fn new() -> Self {
        TransactionLogIndex {
            entries: Vec::new(),
            last_updated: Utc::now(),
        }
    }

    /// Add an entry to the index
    pub fn add_entry(&mut self, entry: TransactionLogEntry) {
        self.entries.push(entry);
        self.last_updated = Utc::now();
    }

    /// Find entries by project
    pub fn find_by_project(&self, project: &str) -> Vec<&TransactionLogEntry> {
        self.entries
            .iter()
            .filter(|e| e.project == project)
            .collect()
    }

    /// Find entries by status
    pub fn find_by_status(&self, status: TransactionStatus) -> Vec<&TransactionLogEntry> {
        self.entries
            .iter()
            .filter(|e| e.status == status)
            .collect()
    }

    /// Find entries by operation type
    pub fn find_by_operation_type(&self, op_type: OperationType) -> Vec<&TransactionLogEntry> {
        self.entries
            .iter()
            .filter(|e| e.operation_type == op_type)
            .collect()
    }

    /// Find entries within date range
    pub fn find_by_date_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Vec<&TransactionLogEntry> {
        self.entries
            .iter()
            .filter(|e| e.timestamp >= start && e.timestamp <= end)
            .collect()
    }

    /// Get total number of entries
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if index is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Default for TransactionLogIndex {
    fn default() -> Self {
        Self::new()
    }
}

/// Transaction log manager
pub struct TransactionLogManager {
    /// Base path for transaction logs
    base_path: PathBuf,
    /// In-memory index
    index: TransactionLogIndex,
}

impl TransactionLogManager {
    /// Create a new transaction log manager
    pub fn new(base_path: PathBuf) -> WorkflowResult<Self> {
        // Create base directory if it doesn't exist
        fs::create_dir_all(&base_path).map_err(|e| {
            WorkflowError::PersistenceError(format!(
                "Failed to create transaction log directory: {}",
                e
            ))
        })?;

        let mut manager = TransactionLogManager {
            base_path,
            index: TransactionLogIndex::new(),
        };

        // Load existing index
        manager.load_index()?;

        Ok(manager)
    }

    /// Get the path for a specific date
    fn get_date_path(&self, date: DateTime<Utc>) -> PathBuf {
        let date_str = date.format("%Y-%m-%d").to_string();
        self.base_path.join(date_str)
    }

    /// Get the file path for a transaction
    fn get_transaction_file_path(&self, transaction: &Transaction) -> PathBuf {
        let date_path = self.get_date_path(transaction.timestamp);
        let file_name = format!("{}.json", transaction.id);
        date_path.join(file_name)
    }

    /// Save a transaction to the log
    pub fn save_transaction(&mut self, transaction: &Transaction) -> WorkflowResult<()> {
        let file_path = self.get_transaction_file_path(transaction);

        // Create date directory if it doesn't exist
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                WorkflowError::PersistenceError(format!(
                    "Failed to create transaction log directory: {}",
                    e
                ))
            })?;
        }

        // Serialize transaction to JSON
        let json = serde_json::to_string_pretty(transaction).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to serialize transaction: {}", e))
        })?;

        // Write to file
        fs::write(&file_path, json).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to write transaction log: {}", e))
        })?;

        // Add to index
        let entry = TransactionLogEntry {
            transaction_id: transaction.id.clone(),
            timestamp: transaction.timestamp,
            project: transaction.project.clone(),
            operation_type: transaction.operation_type,
            file_path: file_path.to_string_lossy().to_string(),
            status: transaction.status,
        };
        self.index.add_entry(entry);

        // Save updated index
        self.save_index()?;

        Ok(())
    }

    /// Load a transaction from the log
    pub fn load_transaction(&self, transaction_id: &str) -> WorkflowResult<Transaction> {
        // Find entry in index
        let entry = self
            .index
            .entries
            .iter()
            .find(|e| e.transaction_id == transaction_id)
            .ok_or_else(|| {
                WorkflowError::PersistenceError(format!(
                    "Transaction not found in log: {}",
                    transaction_id
                ))
            })?;

        // Read file
        let json = fs::read_to_string(&entry.file_path).map_err(|e| {
            WorkflowError::PersistenceError(format!(
                "Failed to read transaction log file: {}",
                e
            ))
        })?;

        // Deserialize transaction
        serde_json::from_str(&json).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to deserialize transaction: {}", e))
        })
    }

    /// Get all transactions for a project
    pub fn get_project_transactions(&self, project: &str) -> Vec<TransactionLogEntry> {
        self.index
            .find_by_project(project)
            .into_iter()
            .cloned()
            .collect()
    }

    /// Get all transactions with a specific status
    pub fn get_transactions_by_status(&self, status: TransactionStatus) -> Vec<TransactionLogEntry> {
        self.index
            .find_by_status(status)
            .into_iter()
            .cloned()
            .collect()
    }

    /// Get all transactions of a specific type
    pub fn get_transactions_by_type(&self, op_type: OperationType) -> Vec<TransactionLogEntry> {
        self.index
            .find_by_operation_type(op_type)
            .into_iter()
            .cloned()
            .collect()
    }

    /// Get transactions within a date range
    pub fn get_transactions_by_date_range(
        &self,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    ) -> Vec<TransactionLogEntry> {
        self.index
            .find_by_date_range(start, end)
            .into_iter()
            .cloned()
            .collect()
    }

    /// Get the most recent transaction for a project
    pub fn get_latest_transaction(&self, project: &str) -> Option<TransactionLogEntry> {
        self.index
            .find_by_project(project)
            .into_iter()
            .max_by_key(|e| e.timestamp)
            .cloned()
    }

    /// Get transaction count
    pub fn get_transaction_count(&self) -> usize {
        self.index.len()
    }

    /// Get transaction count for a project
    pub fn get_project_transaction_count(&self, project: &str) -> usize {
        self.index.find_by_project(project).len()
    }

    /// Save index to disk
    fn save_index(&self) -> WorkflowResult<()> {
        let index_path = self.base_path.join("index.json");
        let json = serde_json::to_string_pretty(&self.index).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to serialize index: {}", e))
        })?;

        fs::write(index_path, json).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to write index: {}", e))
        })
    }

    /// Load index from disk
    fn load_index(&mut self) -> WorkflowResult<()> {
        let index_path = self.base_path.join("index.json");

        if !index_path.exists() {
            // Index doesn't exist yet, that's fine
            return Ok(());
        }

        let json = fs::read_to_string(index_path).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to read index: {}", e))
        })?;

        self.index = serde_json::from_str(&json).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to deserialize index: {}", e))
        })?;

        Ok(())
    }

    /// Archive transactions older than a certain date
    pub fn archive_transactions(&self, before_date: DateTime<Utc>) -> WorkflowResult<usize> {
        let mut archived_count = 0;

        // Find all date directories before the specified date
        for entry in fs::read_dir(&self.base_path).map_err(|e| {
            WorkflowError::PersistenceError(format!("Failed to read transaction log directory: {}", e))
        })? {
            let entry = entry.map_err(|e| {
                WorkflowError::PersistenceError(format!("Failed to read directory entry: {}", e))
            })?;

            let path = entry.path();
            if path.is_dir() {
                if let Some(dir_name) = path.file_name() {
                    if let Some(dir_str) = dir_name.to_str() {
                        // Try to parse as date
                        if let Ok(date) = chrono::NaiveDate::parse_from_str(dir_str, "%Y-%m-%d") {
                            let date_utc = DateTime::<Utc>::from_naive_utc_and_offset(
                                date.and_hms_opt(0, 0, 0).unwrap(),
                                Utc,
                            );

                            if date_utc < before_date {
                                // Archive this directory
                                let archive_name = format!("{}.tar.gz", dir_str);
                                let archive_path = self.base_path.join(archive_name);

                                // For now, just count it
                                // In a real implementation, we would create a tar.gz file
                                archived_count += 1;
                            }
                        }
                    }
                }
            }
        }

        Ok(archived_count)
    }

    /// Get statistics about the transaction log
    pub fn get_statistics(&self) -> TransactionLogStatistics {
        let mut stats = TransactionLogStatistics::new();

        for entry in &self.index.entries {
            stats.total_transactions += 1;

            match entry.status {
                TransactionStatus::Pending => stats.pending_transactions += 1,
                TransactionStatus::Committed => stats.committed_transactions += 1,
                TransactionStatus::RolledBack => stats.rolled_back_transactions += 1,
            }

            match entry.operation_type {
                OperationType::Generation => stats.generation_operations += 1,
                OperationType::Validation => stats.validation_operations += 1,
                OperationType::MetadataUpdate => stats.metadata_update_operations += 1,
                OperationType::FileOperation => stats.file_operations += 1,
            }

            // Track projects
            stats
                .projects
                .entry(entry.project.clone())
                .or_insert(0)
                .add_assign(1);
        }

        stats
    }
}

/// Transaction log statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionLogStatistics {
    /// Total number of transactions
    pub total_transactions: usize,
    /// Number of pending transactions
    pub pending_transactions: usize,
    /// Number of committed transactions
    pub committed_transactions: usize,
    /// Number of rolled back transactions
    pub rolled_back_transactions: usize,
    /// Number of generation operations
    pub generation_operations: usize,
    /// Number of validation operations
    pub validation_operations: usize,
    /// Number of metadata update operations
    pub metadata_update_operations: usize,
    /// Number of file operations
    pub file_operations: usize,
    /// Transaction count per project
    pub projects: HashMap<String, usize>,
}

impl TransactionLogStatistics {
    /// Create new statistics
    pub fn new() -> Self {
        TransactionLogStatistics {
            total_transactions: 0,
            pending_transactions: 0,
            committed_transactions: 0,
            rolled_back_transactions: 0,
            generation_operations: 0,
            validation_operations: 0,
            metadata_update_operations: 0,
            file_operations: 0,
            projects: HashMap::new(),
        }
    }
}

impl Default for TransactionLogStatistics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_transaction_log_index() {
        let mut index = TransactionLogIndex::new();

        let entry = TransactionLogEntry {
            transaction_id: "tx-001".to_string(),
            timestamp: Utc::now(),
            project: "test-project".to_string(),
            operation_type: OperationType::Generation,
            file_path: "/tmp/tx-001.json".to_string(),
            status: TransactionStatus::Committed,
        };

        index.add_entry(entry);
        assert_eq!(index.len(), 1);
    }

    #[test]
    fn test_transaction_log_manager() -> WorkflowResult<()> {
        let temp_dir = TempDir::new().unwrap();
        let manager = TransactionLogManager::new(temp_dir.path().to_path_buf())?;

        assert_eq!(manager.get_transaction_count(), 0);
        Ok(())
    }

    #[test]
    fn test_transaction_log_statistics() {
        let stats = TransactionLogStatistics::new();
        assert_eq!(stats.total_transactions, 0);
        assert_eq!(stats.committed_transactions, 0);
    }
}
