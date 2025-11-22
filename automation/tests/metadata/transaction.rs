#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transaction_creation() {
        let tx = Transaction::new(1);
        assert_eq!(tx.id, 1);
        assert_eq!(tx.state, TransactionState::Active);
        assert!(tx.operations.is_empty());
    }

    #[test]
    fn test_transaction_commit() {
        let mut tx = Transaction::new(1);
        assert!(tx.commit().is_ok());
        assert_eq!(tx.state, TransactionState::Committed);
        assert!(tx.ended_at.is_some());
    }

    #[test]
    fn test_transaction_rollback() {
        let mut tx = Transaction::new(1);
        assert!(tx.rollback().is_ok());
        assert_eq!(tx.state, TransactionState::RolledBack);
    }

    #[test]
    fn test_version_tracker() {
        let mut tracker = VersionTracker::new();
        assert_eq!(tracker.get_version("project1"), 0);

        let v1 = tracker.increment_version("project1");
        assert_eq!(v1, 1);
        assert_eq!(tracker.get_version("project1"), 1);

        assert!(tracker.check_version("project1", 1));
        assert!(!tracker.check_version("project1", 0));
    }

    #[test]
    fn test_transaction_log() {
        let mut log = TransactionLog::new();
        let mut tx = log.begin_transaction();
        assert_eq!(tx.id, 1);

        let tx2 = log.begin_transaction();
        assert_eq!(tx2.id, 2);

        tx.commit().unwrap();
        log.record(tx).unwrap();

        assert_eq!(log.all_transactions().len(), 1);
    }
}

