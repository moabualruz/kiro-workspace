#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::filesystem::LocalFileSystem;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_create_full_backup() {
        let temp_dir = TempDir::new().unwrap();
        let source_dir = temp_dir.path().join("source");
        let backup_dir = temp_dir.path().join("backups");

        let fs = std::sync::Arc::new(LocalFileSystem);
        fs.create_dir(&source_dir).await.unwrap();
        fs.write(&source_dir.join("file.txt"), b"test")
            .await
            .unwrap();

        let manager = BackupManager::new(fs, backup_dir, RetentionPolicy::default());
        let backup_id = manager.create_full_backup(&source_dir).await.unwrap();

        let backups = manager.list_backups().await.unwrap();
        assert_eq!(backups.len(), 1);
        assert_eq!(backups[0].id, backup_id);
        assert_eq!(backups[0].backup_type, BackupType::Full);
    }

    #[tokio::test]
    async fn test_restore_backup() {
        let temp_dir = TempDir::new().unwrap();
        let source_dir = temp_dir.path().join("source");
        let backup_dir = temp_dir.path().join("backups");
        let restore_dir = temp_dir.path().join("restore");

        let fs = std::sync::Arc::new(LocalFileSystem);
        fs.create_dir(&source_dir).await.unwrap();
        fs.write(&source_dir.join("file.txt"), b"test content")
            .await
            .unwrap();

        let manager = BackupManager::new(fs.clone(), backup_dir, RetentionPolicy::default());
        let backup_id = manager.create_full_backup(&source_dir).await.unwrap();

        manager
            .restore_backup(&backup_id, &restore_dir)
            .await
            .unwrap();

        let restored_content = fs.read(&restore_dir.join("file.txt")).await.unwrap();
        assert_eq!(restored_content, b"test content");
    }

    #[tokio::test]
    async fn test_verify_backup() {
        let temp_dir = TempDir::new().unwrap();
        let source_dir = temp_dir.path().join("source");
        let backup_dir = temp_dir.path().join("backups");

        let fs = std::sync::Arc::new(LocalFileSystem);
        fs.create_dir(&source_dir).await.unwrap();
        fs.write(&source_dir.join("file.txt"), b"test")
            .await
            .unwrap();

        let manager = BackupManager::new(fs, backup_dir, RetentionPolicy::default());
        let backup_id = manager.create_full_backup(&source_dir).await.unwrap();

        let is_valid = manager.verify_backup(&backup_id).await.unwrap();
        assert!(is_valid);
    }
}

