#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_record_creation() {
        let record = MigrationRecord::new(
            "project-a".to_string(),
            MigrationLevel::Unmanaged,
            MigrationLevel::Metadata,
        );

        assert_eq!(record.project_name, "project-a");
        assert_eq!(record.from_level, MigrationLevel::Unmanaged);
        assert_eq!(record.to_level, MigrationLevel::Metadata);
        assert_eq!(record.status, MigrationStatus::NotStarted);
    }

    #[test]
    fn test_migration_record_progress() {
        let mut record = MigrationRecord::new(
            "project-a".to_string(),
            MigrationLevel::Unmanaged,
            MigrationLevel::Metadata,
        );

        record.mark_step_completed("step1".to_string());
        record.mark_step_completed("step2".to_string());

        assert_eq!(record.progress_percentage(4), 50.0);
    }

    #[test]
    fn test_migration_orchestrator() {
        let mut orchestrator = MigrationOrchestrator::new();

        let steps = orchestrator
            .get_migration_steps(MigrationLevel::Unmanaged, MigrationLevel::Metadata)
            .unwrap();
        assert!(!steps.is_empty());

        let record = orchestrator
            .start_migration(
                "project-a".to_string(),
                MigrationLevel::Unmanaged,
                MigrationLevel::Metadata,
                None,
            )
            .unwrap();

        assert_eq!(record.status, MigrationStatus::InProgress);
    }

    #[test]
    fn test_migration_orchestrator_statistics() {
        let mut orchestrator = MigrationOrchestrator::new();

        orchestrator
            .start_migration(
                "project-a".to_string(),
                MigrationLevel::Unmanaged,
                MigrationLevel::Metadata,
                None,
            )
            .unwrap();

        orchestrator
            .start_migration(
                "project-b".to_string(),
                MigrationLevel::Unmanaged,
                MigrationLevel::Generation,
                None,
            )
            .unwrap();

        orchestrator.complete_migration("project-a").unwrap();

        let stats = orchestrator.get_migration_statistics();
        assert_eq!(stats.total, 2);
        assert_eq!(stats.in_progress, 1);
        assert_eq!(stats.completed, 1);
    }
}

