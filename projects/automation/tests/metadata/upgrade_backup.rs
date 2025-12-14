#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_backup_manager() {
        let manager = BackupManager::new();
        assert_eq!(manager.backups.len(), 0);
    }

    #[test]
    fn test_create_backup() {
        let mut manager = BackupManager::new();
        let backup = manager
            .create_backup(
                SemanticVersion::new(1, 0, 0),
                Some("Test backup".to_string()),
                Some("admin".to_string()),
            )
            .unwrap();

        assert_eq!(manager.backups.len(), 1);
        assert_eq!(backup.workspace_version, SemanticVersion::new(1, 0, 0));
    }

    #[test]
    fn test_verify_backup() {
        let mut manager = BackupManager::new();
        let backup = manager
            .create_backup(SemanticVersion::new(1, 0, 0), None, None)
            .unwrap();

        manager.verify_backup(&backup.id).unwrap();
        let verified_backup = manager.get_backup(&backup.id).unwrap();
        assert!(verified_backup.is_verified);
    }

    #[test]
    fn test_create_recovery_point() {
        let mut manager = BackupManager::new();
        let backup = manager
            .create_backup(SemanticVersion::new(1, 0, 0), None, None)
            .unwrap();

        manager.verify_backup(&backup.id).unwrap();
        let recovery_point = manager
            .create_recovery_point(&backup.id, Some("Test recovery".to_string()))
            .unwrap();

        assert_eq!(manager.recovery_points.len(), 1);
        assert_eq!(recovery_point.backup_id, backup.id);
    }

    #[test]
    fn test_execute_recovery() {
        let mut manager = BackupManager::new();
        let backup = manager
            .create_backup(SemanticVersion::new(1, 0, 0), None, None)
            .unwrap();

        manager.verify_backup(&backup.id).unwrap();
        let recovery_point = manager.create_recovery_point(&backup.id, None).unwrap();

        let record = manager
            .execute_recovery(&recovery_point.id, Some("admin".to_string()))
            .unwrap();

        assert_eq!(record.status, RecoveryStatus::Completed);
    }

    #[test]
    #[ignore]
    fn test_cleanup_old_backups() {
        let mut manager = BackupManager::new();
        manager.set_default_retention_days(0); // Immediately expired

        manager
            .create_backup(SemanticVersion::new(1, 0, 0), None, None)
            .unwrap();

        let deleted = manager.cleanup_old_backups().unwrap();
        assert_eq!(deleted, 1);
    }
}

