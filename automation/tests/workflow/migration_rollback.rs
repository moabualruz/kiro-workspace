#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rollback_snapshot_creation() {
        let snapshot = RollbackSnapshot::new(
            "project-a".to_string(),
            MigrationLevel::Metadata,
            "Before migration".to_string(),
            "snapshot data".to_string(),
        );

        assert_eq!(snapshot.project_name, "project-a");
        assert_eq!(snapshot.migration_level, MigrationLevel::Metadata);
        assert!(!snapshot.is_expired());
        assert!(snapshot.verify_integrity());
    }

    #[test]
    fn test_rollback_snapshot_expiration() {
        let mut snapshot = RollbackSnapshot::new(
            "project-a".to_string(),
            MigrationLevel::Metadata,
            "Before migration".to_string(),
            "snapshot data".to_string(),
        );

        // Manually set expiration to past
        snapshot.expires_at = Utc::now() - Duration::days(1);
        assert!(snapshot.is_expired());
    }

    #[test]
    fn test_rollback_execution_record() {
        let mut record = RollbackExecutionRecord::new(
            "project-a".to_string(),
            "snap-123".to_string(),
            MigrationLevel::Metadata,
            MigrationLevel::Unmanaged,
        );

        assert_eq!(record.status, RollbackStatus::InProgress);

        record.set_files_restored(10);
        record.set_metadata_restored(true);
        record.mark_completed();

        assert_eq!(record.status, RollbackStatus::Completed);
        assert_eq!(record.files_restored, 10);
        assert!(record.metadata_restored);
    }

    #[test]
    fn test_project_rollback_system() {
        let mut system = ProjectRollbackSystem::new();

        let snapshot = system
            .create_snapshot(
                "project-a".to_string(),
                MigrationLevel::Metadata,
                "Before migration".to_string(),
                "snapshot data".to_string(),
            )
            .unwrap();

        let available = system.get_available_snapshots("project-a");
        assert_eq!(available.len(), 1);

        let retrieved = system.get_snapshot("project-a", &snapshot.id).unwrap();
        assert_eq!(retrieved.id, snapshot.id);
    }

    #[test]
    fn test_project_rollback_system_execute() {
        let mut system = ProjectRollbackSystem::new();

        let snapshot = system
            .create_snapshot(
                "project-a".to_string(),
                MigrationLevel::Metadata,
                "Before migration".to_string(),
                "snapshot data".to_string(),
            )
            .unwrap();

        let record = system
            .execute_rollback(
                "project-a".to_string(),
                snapshot.id,
                MigrationLevel::Metadata,
                MigrationLevel::Unmanaged,
            )
            .unwrap();

        assert_eq!(record.status, RollbackStatus::InProgress);

        system.complete_rollback(&record.id, 10, true).unwrap();

        let completed = system.get_execution_record(&record.id).unwrap();
        assert_eq!(completed.status, RollbackStatus::Completed);
    }

    #[test]
    fn test_rollback_statistics() {
        let mut system = ProjectRollbackSystem::new();

        system
            .create_snapshot(
                "project-a".to_string(),
                MigrationLevel::Metadata,
                "Before migration".to_string(),
                "snapshot data".to_string(),
            )
            .unwrap();

        system
            .create_snapshot(
                "project-b".to_string(),
                MigrationLevel::Generation,
                "Before migration".to_string(),
                "snapshot data".to_string(),
            )
            .unwrap();

        let stats = system.get_rollback_statistics();
        assert_eq!(stats.total_snapshots, 2);
    }
}

