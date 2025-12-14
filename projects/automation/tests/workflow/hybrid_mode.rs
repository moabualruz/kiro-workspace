#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_level_progression() {
        let mut level = MigrationLevel::Unmanaged;
        assert_eq!(level.level(), 0);
        assert_eq!(level.next(), Some(MigrationLevel::Metadata));

        level = MigrationLevel::Full;
        assert_eq!(level.level(), 4);
        assert_eq!(level.next(), None);
        assert_eq!(level.previous(), Some(MigrationLevel::Automation));
    }

    #[test]
    fn test_feature_opt_in() {
        let mut opt_in = FeatureOptIn::new(MigrationLevel::Generation);
        assert!(opt_in.is_feature_enabled("code_generation"));
        assert!(!opt_in.is_feature_enabled("workspace_learning"));

        opt_in.disable_feature("code_generation");
        assert!(!opt_in.is_feature_enabled("code_generation"));

        opt_in.enable_feature("code_generation");
        assert!(opt_in.is_feature_enabled("code_generation"));
    }

    #[test]
    fn test_hybrid_mode_manager() {
        let mut manager = HybridModeManager::new();
        manager.register_project("project-a", MigrationLevel::Unmanaged);
        manager.register_project("project-b", MigrationLevel::Generation);

        assert_eq!(
            manager.get_level("project-a").unwrap(),
            MigrationLevel::Unmanaged
        );
        assert_eq!(
            manager.get_project_type("project-a").unwrap(),
            ProjectType::Unmanaged
        );
        assert_eq!(
            manager.get_project_type("project-b").unwrap(),
            ProjectType::Managed
        );

        manager
            .update_level("project-a", MigrationLevel::Metadata)
            .unwrap();
        assert_eq!(
            manager.get_level("project-a").unwrap(),
            MigrationLevel::Metadata
        );
    }

    #[test]
    fn test_adoption_stats() {
        let mut manager = HybridModeManager::new();
        manager.register_project("project-a", MigrationLevel::Unmanaged);
        manager.register_project("project-b", MigrationLevel::Generation);
        manager.register_project("project-c", MigrationLevel::Full);

        let stats = manager.get_adoption_stats();
        assert_eq!(stats.total_projects, 3);
        assert_eq!(stats.unmanaged_count, 1);
        assert_eq!(stats.generation_count, 1);
        assert_eq!(stats.full_count, 1);
        assert!(stats.adoption_percentage() > 0.0);
    }
}

