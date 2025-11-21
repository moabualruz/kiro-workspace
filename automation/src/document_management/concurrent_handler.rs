//! Concurrent Operation Handling with Locking and Conflict Resolution

use crate::document_management::{DocumentError, DocumentResult};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Lock type for document operations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockType {
    /// Shared read lock
    Read,
    /// Exclusive write lock
    Write,
}

/// Document lock information
#[derive(Debug, Clone)]
pub struct DocumentLock {
    /// Lock type
    pub lock_type: LockType,
    /// Lock holder (user ID)
    pub holder: String,
    /// Lock acquired time
    pub acquired_at: std::time::Instant,
    /// Lock expiry time
    pub expires_at: std::time::Instant,
}

impl DocumentLock {
    /// Create new document lock
    pub fn new(lock_type: LockType, holder: impl Into<String>) -> Self {
        let now = std::time::Instant::now();
        let expires_at = now + std::time::Duration::from_secs(3600); // 1 hour

        DocumentLock {
            lock_type,
            holder: holder.into(),
            acquired_at: now,
            expires_at,
        }
    }

    /// Check if lock is expired
    pub fn is_expired(&self) -> bool {
        std::time::Instant::now() > self.expires_at
    }
}

/// Transaction state for document operations
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransactionState {
    /// Transaction started
    Started,
    /// Transaction in progress
    InProgress,
    /// Transaction committed
    Committed,
    /// Transaction rolled back
    RolledBack,
    /// Transaction failed
    Failed,
}

/// Transaction for document operations
#[derive(Debug, Clone)]
pub struct DocumentTransaction {
    /// Transaction ID
    pub transaction_id: String,
    /// Document ID
    pub document_id: String,
    /// Transaction state
    pub state: TransactionState,
    /// Original content (for rollback)
    pub original_content: Option<Vec<u8>>,
    /// New content (for commit)
    pub new_content: Option<Vec<u8>>,
    /// Transaction started time
    pub started_at: std::time::Instant,
    /// Transaction completed time
    pub completed_at: Option<std::time::Instant>,
}

impl DocumentTransaction {
    /// Create new transaction
    pub fn new(document_id: impl Into<String>) -> Self {
        DocumentTransaction {
            transaction_id: uuid::Uuid::new_v4().to_string(),
            document_id: document_id.into(),
            state: TransactionState::Started,
            original_content: None,
            new_content: None,
            started_at: std::time::Instant::now(),
            completed_at: None,
        }
    }

    /// Set original content
    pub fn with_original_content(mut self, content: Vec<u8>) -> Self {
        self.original_content = Some(content);
        self
    }

    /// Set new content
    pub fn with_new_content(mut self, content: Vec<u8>) -> Self {
        self.new_content = Some(content);
        self
    }

    /// Mark transaction as in progress
    pub fn mark_in_progress(&mut self) {
        self.state = TransactionState::InProgress;
    }

    /// Mark transaction as committed
    pub fn mark_committed(&mut self) {
        self.state = TransactionState::Committed;
        self.completed_at = Some(std::time::Instant::now());
    }

    /// Mark transaction as rolled back
    pub fn mark_rolled_back(&mut self) {
        self.state = TransactionState::RolledBack;
        self.completed_at = Some(std::time::Instant::now());
    }

    /// Mark transaction as failed
    pub fn mark_failed(&mut self) {
        self.state = TransactionState::Failed;
        self.completed_at = Some(std::time::Instant::now());
    }

    /// Get transaction duration in seconds
    pub fn duration_seconds(&self) -> f64 {
        let end_time = self.completed_at.unwrap_or_else(std::time::Instant::now);
        end_time.duration_since(self.started_at).as_secs_f64()
    }
}

/// Concurrent operation handler with locking and transactions
pub struct ConcurrentOperationHandler {
    /// Document locks (document_id -> lock)
    locks: Arc<RwLock<HashMap<String, DocumentLock>>>,
    /// Active transactions (transaction_id -> transaction)
    transactions: Arc<RwLock<HashMap<String, DocumentTransaction>>>,
    /// Lock timeout in seconds (default: 3600 = 1 hour)
    lock_timeout: u64,
}

impl ConcurrentOperationHandler {
    /// Create new concurrent operation handler
    pub fn new() -> Self {
        ConcurrentOperationHandler {
            locks: Arc::new(RwLock::new(HashMap::new())),
            transactions: Arc::new(RwLock::new(HashMap::new())),
            lock_timeout: 3600,
        }
    }

    /// Set lock timeout
    pub fn with_lock_timeout(mut self, seconds: u64) -> Self {
        self.lock_timeout = seconds;
        self
    }

    /// Acquire lock on document
    pub async fn acquire_lock(
        &self,
        document_id: &str,
        lock_type: LockType,
        holder: &str,
    ) -> DocumentResult<DocumentLock> {
        let mut locks = self.locks.write().await;

        // Check if document is already locked
        if let Some(existing_lock) = locks.get(document_id) {
            if existing_lock.is_expired() {
                // Lock expired, remove it
                locks.remove(document_id);
            } else if existing_lock.lock_type == LockType::Write {
                // Write lock exists, cannot acquire
                return Err(DocumentError::validation_error(
                    format!("Document is locked by {}", existing_lock.holder)
                ));
            } else if lock_type == LockType::Write {
                // Trying to acquire write lock while read lock exists
                return Err(DocumentError::validation_error(
                    format!("Document is locked by {}", existing_lock.holder)
                ));
            }
        }

        let lock = DocumentLock::new(lock_type, holder);
        locks.insert(document_id.to_string(), lock.clone());

        Ok(lock)
    }

    /// Release lock on document
    pub async fn release_lock(&self, document_id: &str, holder: &str) -> DocumentResult<()> {
        let mut locks = self.locks.write().await;

        if let Some(lock) = locks.get(document_id) {
            if lock.holder != holder {
                return Err(DocumentError::unauthorized(
                    format!("Lock held by {}, not {}", lock.holder, holder)
                ));
            }
            locks.remove(document_id);
            Ok(())
        } else {
            Err(DocumentError::validation_error(format!("No lock found for document {}", document_id)))
        }
    }

    /// Check if document is locked
    pub async fn is_locked(&self, document_id: &str) -> bool {
        let locks = self.locks.read().await;
        if let Some(lock) = locks.get(document_id) {
            !lock.is_expired()
        } else {
            false
        }
    }

    /// Get lock information
    pub async fn get_lock(&self, document_id: &str) -> DocumentResult<DocumentLock> {
        let locks = self.locks.read().await;
        locks
            .get(document_id)
            .cloned()
            .ok_or_else(|| DocumentError::validation_error(format!("No lock found for document {}", document_id)))
    }

    /// Start transaction
    pub async fn start_transaction(&self, document_id: &str) -> DocumentResult<DocumentTransaction> {
        let transaction = DocumentTransaction::new(document_id);
        let transaction_id = transaction.transaction_id.clone();

        let mut transactions = self.transactions.write().await;
        transactions.insert(transaction_id, transaction.clone());

        Ok(transaction)
    }

    /// Get transaction
    pub async fn get_transaction(&self, transaction_id: &str) -> DocumentResult<DocumentTransaction> {
        let transactions = self.transactions.read().await;
        transactions
            .get(transaction_id)
            .cloned()
            .ok_or_else(|| DocumentError::validation_error(format!("Transaction not found: {}", transaction_id)))
    }

    /// Commit transaction
    pub async fn commit_transaction(&self, transaction_id: &str) -> DocumentResult<()> {
        let mut transactions = self.transactions.write().await;
        let transaction = transactions
            .get_mut(transaction_id)
            .ok_or_else(|| DocumentError::validation_error(format!("Transaction not found: {}", transaction_id)))?;

        transaction.mark_committed();
        Ok(())
    }

    /// Rollback transaction
    pub async fn rollback_transaction(&self, transaction_id: &str) -> DocumentResult<()> {
        let mut transactions = self.transactions.write().await;
        let transaction = transactions
            .get_mut(transaction_id)
            .ok_or_else(|| DocumentError::validation_error(format!("Transaction not found: {}", transaction_id)))?;

        transaction.mark_rolled_back();
        Ok(())
    }

    /// Clean up expired locks
    pub async fn cleanup_expired_locks(&self) {
        let mut locks = self.locks.write().await;
        locks.retain(|_, lock| !lock.is_expired());
    }

    /// Clean up completed transactions
    pub async fn cleanup_completed_transactions(&self) {
        let mut transactions = self.transactions.write().await;
        transactions.retain(|_, tx| {
            tx.state != TransactionState::Committed && tx.state != TransactionState::RolledBack
        });
    }
}

impl Default for ConcurrentOperationHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_lock() {
        let lock = DocumentLock::new(LockType::Write, "user-1");
        assert_eq!(lock.lock_type, LockType::Write);
        assert_eq!(lock.holder, "user-1");
        assert!(!lock.is_expired());
    }

    #[test]
    fn test_document_transaction() {
        let mut tx = DocumentTransaction::new("doc-1");
        assert_eq!(tx.state, TransactionState::Started);

        tx.mark_in_progress();
        assert_eq!(tx.state, TransactionState::InProgress);

        tx.mark_committed();
        assert_eq!(tx.state, TransactionState::Committed);
    }

    #[tokio::test]
    async fn test_acquire_lock() {
        let handler = ConcurrentOperationHandler::new();

        let lock = handler
            .acquire_lock("doc-1", LockType::Write, "user-1")
            .await
            .unwrap();

        assert_eq!(lock.lock_type, LockType::Write);
        assert!(handler.is_locked("doc-1").await);
    }

    #[tokio::test]
    async fn test_release_lock() {
        let handler = ConcurrentOperationHandler::new();

        handler
            .acquire_lock("doc-1", LockType::Write, "user-1")
            .await
            .unwrap();

        handler.release_lock("doc-1", "user-1").await.unwrap();
        assert!(!handler.is_locked("doc-1").await);
    }

    #[tokio::test]
    async fn test_lock_conflict() {
        let handler = ConcurrentOperationHandler::new();

        handler
            .acquire_lock("doc-1", LockType::Write, "user-1")
            .await
            .unwrap();

        let result = handler
            .acquire_lock("doc-1", LockType::Write, "user-2")
            .await;

        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_transaction() {
        let handler = ConcurrentOperationHandler::new();

        let tx = handler.start_transaction("doc-1").await.unwrap();
        let tx_id = tx.transaction_id.clone();

        handler.commit_transaction(&tx_id).await.unwrap();

        let committed_tx = handler.get_transaction(&tx_id).await.unwrap();
        assert_eq!(committed_tx.state, TransactionState::Committed);
    }
}
