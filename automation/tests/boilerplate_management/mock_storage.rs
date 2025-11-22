#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_document_storage() {
        let storage = MockDocumentStorage::new();
        let content = b"test content".to_vec();

        storage.store("doc-1", content.clone()).await.unwrap();
        assert!(storage.exists("doc-1").await);

        let retrieved = storage.retrieve("doc-1").await.unwrap();
        assert_eq!(retrieved, content);

        storage.delete("doc-1").await.unwrap();
        assert!(!storage.exists("doc-1").await);
    }

    #[tokio::test]
    async fn test_mock_metadata_database() {
        let db = MockMetadataDatabase::new();

        db.store("key-1", "value-1".to_string()).await.unwrap();
        assert!(db.exists("key-1").await);

        let value = db.retrieve("key-1").await.unwrap();
        assert_eq!(value, "value-1");

        db.delete("key-1").await.unwrap();
        assert!(!db.exists("key-1").await);
    }

    #[tokio::test]
    async fn test_mock_audit_log_storage() {
        let storage = MockAuditLogStorage::new();

        storage.log("event-1".to_string()).await.unwrap();
        storage.log("event-2".to_string()).await.unwrap();

        let logs = storage.get_logs().await;
        assert_eq!(logs.len(), 2);

        assert_eq!(storage.count().await, 2);

        storage.clear().await;
        assert_eq!(storage.count().await, 0);
    }
}

