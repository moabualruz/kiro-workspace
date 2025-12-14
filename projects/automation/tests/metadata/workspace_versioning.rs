#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_manager() {
        let manager = WorkspaceVersioningManager::new();
        assert_eq!(
            manager.workspace_version.version,
            SemanticVersion::new(1, 0, 0)
        );
    }

    #[test]
    fn test_register_template_version() {
        let mut manager = WorkspaceVersioningManager::new();
        manager
            .register_template_version("nestjs", SemanticVersion::new(1, 0, 0), None, None)
            .unwrap();

        assert_eq!(
            manager.get_template_version("nestjs"),
            Some(SemanticVersion::new(1, 0, 0))
        );
    }

    #[test]
    fn test_register_boilerplate_version() {
        let mut manager = WorkspaceVersioningManager::new();
        manager
            .register_boilerplate_version("nestjs-api", SemanticVersion::new(1, 0, 0), None, None)
            .unwrap();

        assert_eq!(
            manager.get_boilerplate_version("nestjs-api"),
            Some(SemanticVersion::new(1, 0, 0))
        );
    }

    #[test]
    fn test_version_history() {
        let mut manager = WorkspaceVersioningManager::new();
        manager
            .register_template_version(
                "nestjs",
                SemanticVersion::new(1, 0, 0),
                Some("Initial version".to_string()),
                Some("admin".to_string()),
            )
            .unwrap();

        let history = manager.get_component_history("template:nestjs");
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].new_version, SemanticVersion::new(1, 0, 0));
    }

    #[test]
    fn test_validate_compatibility() {
        let mut manager = WorkspaceVersioningManager::new();
        manager
            .register_template_version("nestjs", SemanticVersion::new(1, 0, 0), None, None)
            .unwrap();

        assert!(manager.validate_compatibility().is_ok());
    }

    #[test]
    fn test_statistics() {
        let mut manager = WorkspaceVersioningManager::new();
        manager
            .register_template_version("nestjs", SemanticVersion::new(1, 0, 0), None, None)
            .unwrap();
        manager
            .register_boilerplate_version("nestjs-api", SemanticVersion::new(1, 0, 0), None, None)
            .unwrap();

        let stats = manager.get_statistics();
        assert_eq!(stats.total_templates, 1);
        assert_eq!(stats.total_boilerplates, 1);
    }
}

