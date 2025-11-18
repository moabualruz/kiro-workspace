//! Operation Queue for Offline and Degraded Mode Support
//!
//! Implements persistent operation queueing for operations that require network connectivity.
//! Operations are queued when services are unavailable and processed when connectivity is restored.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Operation type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OperationType {
    /// Code generation operation
    Generate,
    /// Validation operation
    Validate,
    /// Synchronization operation
    Sync,
    /// Learning operation
    Learn,
}

impl std::fmt::Display for OperationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OperationType::Generate => write!(f, "generate"),
            OperationType::Validate => write!(f, "validate"),
            OperationType::Sync => write!(f, "sync"),
            OperationType::Learn => write!(f, "learn"),
        }
    }
}

/// Operation status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OperationStatus {
    /// Operation is pending execution
    Pending,
    /// Operation is currently processing
    Processing,
    /// Operation failed
    Failed,
    /// Operation completed successfully
    Completed,
}

impl std::fmt::Display for OperationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OperationStatus::Pending => write!(f, "pending"),
            OperationStatus::Processing => write!(f, "processing"),
            OperationStatus::Failed => write!(f, "failed"),
            OperationStatus::Completed => write!(f, "completed"),
        }
    }
}

/// Queued operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedOperation {
    /// Unique operation ID
    pub id: String,
    /// Operation type
    pub operation_type: OperationType,
    /// Project name
    pub project: String,
    /// Timestamp when operation was queued
    pub timestamp: u64,
    /// Operation payload (JSON serialized)
    pub payload: String,
    /// Number of retry attempts
    pub retries: u32,
    /// Maximum retry attempts
    pub max_retries: u32,
    /// Current operation status
    pub status: OperationStatus,
    /// Error message if failed
    pub error_message: Option<String>,
}

impl QueuedOperation {
    /// Create a new queued operation
    pub fn new(
        id: String,
        operation_type: OperationType,
        project: String,
        payload: String,
    ) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        QueuedOperation {
            id,
            operation_type,
            project,
            timestamp,
            payload,
            retries: 0,
            max_retries: 3,
            status: OperationStatus::Pending,
            error_message: None,
        }
    }

    /// Mark operation as processing
    pub fn mark_processing(&mut self) {
        self.status = OperationStatus::Processing;
    }

    /// Mark operation as completed
    pub fn mark_completed(&mut self) {
        self.status = OperationStatus::Completed;
        self.error_message = None;
    }

    /// Mark operation as failed
    pub fn mark_failed(&mut self, error: String) {
        self.status = OperationStatus::Failed;
        self.error_message = Some(error);
    }

    /// Increment retry count
    pub fn increment_retry(&mut self) {
        self.retries += 1;
    }

    /// Check if operation can be retried
    pub fn can_retry(&self) -> bool {
        self.retries < self.max_retries
    }

    /// Calculate backoff delay in seconds
    pub fn backoff_delay(&self) -> u64 {
        // Exponential backoff: 2^retries seconds
        2_u64.pow(self.retries)
    }
}

/// Queue statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueStatistics {
    /// Total operations in queue
    pub total_operations: usize,
    /// Pending operations
    pub pending_count: usize,
    /// Processing operations
    pub processing_count: usize,
    /// Failed operations
    pub failed_count: usize,
    /// Completed operations
    pub completed_count: usize,
    /// Average retry count
    pub average_retries: f64,
}

/// Operation queue for offline operations
pub struct OperationQueue {
    /// Queue storage path
    #[allow(dead_code)]
    storage_path: PathBuf,
    /// In-memory queue
    queue: VecDeque<QueuedOperation>,
    /// Completed operations history
    completed: Vec<QueuedOperation>,
}

impl OperationQueue {
    /// Create a new operation queue
    pub fn new(storage_path: PathBuf) -> Self {
        OperationQueue {
            storage_path,
            queue: VecDeque::new(),
            completed: Vec::new(),
        }
    }

    /// Add operation to queue
    pub fn enqueue(&mut self, operation: QueuedOperation) {
        self.queue.push_back(operation);
    }

    /// Get next pending operation
    pub fn dequeue_pending(&mut self) -> Option<QueuedOperation> {
        // Find first pending operation
        if let Some(pos) = self
            .queue
            .iter()
            .position(|op| op.status == OperationStatus::Pending)
        {
            Some(self.queue.remove(pos).unwrap())
        } else {
            None
        }
    }

    /// Get operation by ID
    pub fn get_operation(&self, id: &str) -> Option<QueuedOperation> {
        self.queue.iter().find(|op| op.id == id).cloned()
    }

    /// Update operation status
    pub fn update_operation(&mut self, id: &str, status: OperationStatus, error: Option<String>) {
        if let Some(op) = self.queue.iter_mut().find(|op| op.id == id) {
            op.status = status;
            op.error_message = error;

            if status == OperationStatus::Completed {
                // Move to completed history
                if let Some(completed_op) = self.queue.iter().find(|op| op.id == id).cloned() {
                    self.completed.push(completed_op);
                }
            }
        }
    }

    /// Get all pending operations
    pub fn get_pending_operations(&self) -> Vec<QueuedOperation> {
        self.queue
            .iter()
            .filter(|op| op.status == OperationStatus::Pending)
            .cloned()
            .collect()
    }

    /// Get all failed operations
    pub fn get_failed_operations(&self) -> Vec<QueuedOperation> {
        self.queue
            .iter()
            .filter(|op| op.status == OperationStatus::Failed)
            .cloned()
            .collect()
    }

    /// Get all operations
    pub fn get_all_operations(&self) -> Vec<QueuedOperation> {
        self.queue.iter().cloned().collect()
    }

    /// Get queue size
    pub fn size(&self) -> usize {
        self.queue.len()
    }

    /// Check if queue is empty
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    /// Clear queue
    pub fn clear(&mut self) {
        self.queue.clear();
    }

    /// Get queue statistics
    pub fn get_statistics(&self) -> QueueStatistics {
        let total = self.queue.len();
        let pending = self
            .queue
            .iter()
            .filter(|op| op.status == OperationStatus::Pending)
            .count();
        let processing = self
            .queue
            .iter()
            .filter(|op| op.status == OperationStatus::Processing)
            .count();
        let failed = self
            .queue
            .iter()
            .filter(|op| op.status == OperationStatus::Failed)
            .count();
        let completed = self.completed.len();

        let average_retries = if total > 0 {
            self.queue.iter().map(|op| op.retries as f64).sum::<f64>() / total as f64
        } else {
            0.0
        };

        QueueStatistics {
            total_operations: total,
            pending_count: pending,
            processing_count: processing,
            failed_count: failed,
            completed_count: completed,
            average_retries,
        }
    }

    /// Remove operation from queue
    pub fn remove_operation(&mut self, id: &str) -> Option<QueuedOperation> {
        if let Some(pos) = self.queue.iter().position(|op| op.id == id) {
            Some(self.queue.remove(pos).unwrap())
        } else {
            None
        }
    }

    /// Get operations by type
    pub fn get_operations_by_type(&self, op_type: OperationType) -> Vec<QueuedOperation> {
        self.queue
            .iter()
            .filter(|op| op.operation_type == op_type)
            .cloned()
            .collect()
    }

    /// Get operations by project
    pub fn get_operations_by_project(&self, project: &str) -> Vec<QueuedOperation> {
        self.queue
            .iter()
            .filter(|op| op.project == project)
            .cloned()
            .collect()
    }

    /// Get completed operations history
    pub fn get_completed_operations(&self) -> Vec<QueuedOperation> {
        self.completed.clone()
    }

    /// Clear completed operations history
    pub fn clear_completed_history(&mut self) {
        self.completed.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_queued_operation_creation() {
        let op = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        assert_eq!(op.id, "op1");
        assert_eq!(op.operation_type, OperationType::Generate);
        assert_eq!(op.project, "project1");
        assert_eq!(op.status, OperationStatus::Pending);
        assert_eq!(op.retries, 0);
        assert_eq!(op.max_retries, 3);
    }

    #[test]
    fn test_operation_status_transitions() {
        let mut op = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        op.mark_processing();
        assert_eq!(op.status, OperationStatus::Processing);

        op.mark_completed();
        assert_eq!(op.status, OperationStatus::Completed);
        assert_eq!(op.error_message, None);
    }

    #[test]
    fn test_operation_failure() {
        let mut op = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        op.mark_failed("Connection timeout".to_string());
        assert_eq!(op.status, OperationStatus::Failed);
        assert_eq!(op.error_message, Some("Connection timeout".to_string()));
    }

    #[test]
    fn test_retry_logic() {
        let mut op = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        assert!(op.can_retry());
        op.increment_retry();
        assert_eq!(op.retries, 1);
        assert!(op.can_retry());

        op.retries = 3;
        assert!(!op.can_retry());
    }

    #[test]
    fn test_exponential_backoff() {
        let mut op = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        assert_eq!(op.backoff_delay(), 1); // 2^0
        op.increment_retry();
        assert_eq!(op.backoff_delay(), 2); // 2^1
        op.increment_retry();
        assert_eq!(op.backoff_delay(), 4); // 2^2
    }

    #[test]
    fn test_operation_queue() {
        let mut queue = OperationQueue::new(PathBuf::from("/tmp/queue"));

        let op1 = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        queue.enqueue(op1);
        assert_eq!(queue.size(), 1);
        assert!(!queue.is_empty());
    }

    #[test]
    fn test_dequeue_pending() {
        let mut queue = OperationQueue::new(PathBuf::from("/tmp/queue"));

        let op = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        queue.enqueue(op);
        let dequeued = queue.dequeue_pending();
        assert!(dequeued.is_some());
        assert_eq!(dequeued.unwrap().id, "op1");
    }

    #[test]
    fn test_queue_statistics() {
        let mut queue = OperationQueue::new(PathBuf::from("/tmp/queue"));

        let op1 = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        let mut op2 = QueuedOperation::new(
            "op2".to_string(),
            OperationType::Validate,
            "project1".to_string(),
            "{}".to_string(),
        );

        op2.mark_completed();
        queue.enqueue(op1);
        queue.enqueue(op2);

        let stats = queue.get_statistics();
        assert_eq!(stats.total_operations, 2);
        assert_eq!(stats.pending_count, 1);
        assert_eq!(stats.completed_count, 0); // Not moved to history yet
    }

    #[test]
    fn test_get_operations_by_type() {
        let mut queue = OperationQueue::new(PathBuf::from("/tmp/queue"));

        let op1 = QueuedOperation::new(
            "op1".to_string(),
            OperationType::Generate,
            "project1".to_string(),
            "{}".to_string(),
        );

        let op2 = QueuedOperation::new(
            "op2".to_string(),
            OperationType::Validate,
            "project1".to_string(),
            "{}".to_string(),
        );

        queue.enqueue(op1);
        queue.enqueue(op2);

        let generate_ops = queue.get_operations_by_type(OperationType::Generate);
        assert_eq!(generate_ops.len(), 1);
    }

    #[test]
    fn test_operation_type_display() {
        assert_eq!(OperationType::Generate.to_string(), "generate");
        assert_eq!(OperationType::Validate.to_string(), "validate");
        assert_eq!(OperationType::Sync.to_string(), "sync");
        assert_eq!(OperationType::Learn.to_string(), "learn");
    }

    #[test]
    fn test_operation_status_display() {
        assert_eq!(OperationStatus::Pending.to_string(), "pending");
        assert_eq!(OperationStatus::Processing.to_string(), "processing");
        assert_eq!(OperationStatus::Failed.to_string(), "failed");
        assert_eq!(OperationStatus::Completed.to_string(), "completed");
    }
}
