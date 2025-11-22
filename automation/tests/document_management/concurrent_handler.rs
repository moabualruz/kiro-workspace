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

