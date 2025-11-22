#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialization_config_validation() {
        let config = InitializationConfig::new("test-workspace", WorkspaceType::Personal, "/tmp");
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_commercial_workspace_requires_organization() {
        let config = InitializationConfig::new("test-workspace", WorkspaceType::Commercial, "/tmp");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_open_source_workspace_requires_community() {
        let config = InitializationConfig::new("test-workspace", WorkspaceType::OpenSource, "/tmp");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_workspace_identity_creation() {
        let config = InitializationConfig::new("test-workspace", WorkspaceType::Personal, "/tmp");
        let initializer = WorkspaceInitializer::new(config).unwrap();
        let identity = initializer.create_identity();
        assert_eq!(identity.workspace_type, WorkspaceType::Personal);
        assert_eq!(identity.name, "test-workspace");
    }
}

