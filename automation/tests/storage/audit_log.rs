#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::filesystem::LocalFileSystem;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_log_operation() {
        let temp_dir = TempDir::new().unwrap();
        let fs = std::sync::Arc::new(LocalFileSystem);
        let log = AuditLog::new(fs, temp_dir.path().to_path_buf());

        log.init().await.unwrap();

        let entry = AuditEntry::new("user1", "create", "project1")
            .success()
            .with_details("Created new project");

        log.log_operation(entry).await.unwrap();

        let entries = log.query_logs(AuditLogFilter::default()).await.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].actor, "user1");
    }

    #[tokio::test]
    async fn test_query_logs() {
        let temp_dir = TempDir::new().unwrap();
        let fs = std::sync::Arc::new(LocalFileSystem);
        let log = AuditLog::new(fs, temp_dir.path().to_path_buf());

        log.init().await.unwrap();

        let entry1 = AuditEntry::new("user1", "create", "project1").success();
        let entry2 = AuditEntry::new("user2", "delete", "project2").success();

        log.log_operation(entry1).await.unwrap();
        log.log_operation(entry2).await.unwrap();

        let filter = AuditLogFilter {
            actor: Some("user1".to_string()),
            ..Default::default()
        };

        let entries = log.query_logs(filter).await.unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].actor, "user1");
    }

    #[tokio::test]
    async fn test_verify_integrity() {
        let temp_dir = TempDir::new().unwrap();
        let fs = std::sync::Arc::new(LocalFileSystem);
        let log = AuditLog::new(fs, temp_dir.path().to_path_buf());

        log.init().await.unwrap();

        let entry = AuditEntry::new("user1", "create", "project1").success();
        log.log_operation(entry).await.unwrap();

        let is_valid = log.verify_integrity().await.unwrap();
        assert!(is_valid);
    }
}

