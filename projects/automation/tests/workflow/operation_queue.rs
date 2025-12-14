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

