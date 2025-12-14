#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_dashboard_builder() {
        let dashboard = MigrationDashboardBuilder::new()
            .with_adoption_stats(AdoptionStats {
                total_projects: 10,
                unmanaged_count: 3,
                metadata_count: 2,
                generation_count: 3,
                automation_count: 1,
                full_count: 1,
            })
            .build();

        assert_eq!(dashboard.adoption_stats.total_projects, 10);
    }

    #[test]
    fn test_migration_dashboard_manager() {
        let mut manager = MigrationDashboardManager::new();

        let dashboard = MigrationDashboardBuilder::new()
            .with_adoption_stats(AdoptionStats {
                total_projects: 5,
                unmanaged_count: 2,
                metadata_count: 1,
                generation_count: 1,
                automation_count: 1,
                full_count: 0,
            })
            .build();

        manager.update_dashboard(dashboard);

        let text = manager.get_dashboard_text();
        assert!(text.contains("Migration Dashboard"));
        assert!(text.contains("Total Projects: 5"));
    }

    #[test]
    fn test_project_migration_status() {
        let status = ProjectMigrationStatus {
            project_name: "project-a".to_string(),
            current_level: MigrationLevel::Metadata,
            migration_status: MigrationStatus::InProgress,
            progress_percentage: 50.0,
            steps_completed: 2,
            total_steps: 4,
            current_step: Some("enable-generation".to_string()),
            error_message: None,
            rollback_available: true,
            rollback_expiration: Some("2025-12-18".to_string()),
        };

        assert_eq!(status.project_name, "project-a");
        assert_eq!(status.progress_percentage, 50.0);
    }
}

