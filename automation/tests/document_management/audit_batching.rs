#[cfg(test)]
mod tests {
    use super::*;
    use crate::document_management::audit::InMemoryAuditLogger;

    #[tokio::test]
    async fn test_batching() {
        let inner = Arc::new(InMemoryAuditLogger::new());
        let config = BatchingConfig {
            batch_size: 5,
            ..Default::default()
        };
        let logger = BatchedAuditLogger::new(inner, config);

        for i in 0..3 {
            logger
                .log_upload(&format!("doc-{}", i), "proj-1", "user-1")
                .await
                .unwrap();
        }

        let batch_size = logger.get_batch_size().await;
        assert_eq!(batch_size, 3);
    }

    #[tokio::test]
    async fn test_flush() {
        let inner = Arc::new(InMemoryAuditLogger::new());
        let config = BatchingConfig::default();
        let logger = BatchedAuditLogger::new(inner, config);

        logger
            .log_upload("doc-1", "proj-1", "user-1")
            .await
            .unwrap();

        logger.flush().await.unwrap();
        let batch_size = logger.get_batch_size().await;
        assert_eq!(batch_size, 0);
    }
}

