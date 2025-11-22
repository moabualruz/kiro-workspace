#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_retry_strategy() {
        let strategy = RetryStrategy::new();
        assert_eq!(strategy.max_attempts, 3);

        let backoff1 = strategy.calculate_backoff(0);
        let backoff2 = strategy.calculate_backoff(1);

        assert!(backoff2 > backoff1);
    }

    #[test]
    fn test_storage_failure() {
        let mut failure = StorageFailure::new("doc-1", "Connection timeout");
        assert_eq!(failure.retry_attempts, 0);

        failure.increment_attempts();
        assert_eq!(failure.retry_attempts, 1);

        failure.set_last_error("Still failing");
        assert_eq!(failure.last_error, "Still failing");
    }

    #[tokio::test]
    async fn test_failure_recovery_handler() {
        let handler = FailureRecoveryHandler::new();

        let failure = handler
            .record_failure("doc-1", "Connection error")
            .await
            .unwrap();

        assert!(handler.should_retry(&failure));

        handler
            .record_retry_attempt(&failure.failure_id, "Still failing")
            .await
            .unwrap();

        let updated_failure = handler.get_failure(&failure.failure_id).await.unwrap();
        assert_eq!(updated_failure.retry_attempts, 1);
    }

    #[tokio::test]
    async fn test_fallback_storages() {
        let handler = FailureRecoveryHandler::new()
            .add_fallback_storage(FallbackStorage::Cloud("s3".to_string()));

        let storages = handler.get_fallback_storages();
        assert!(storages.len() >= 2);
    }


}

