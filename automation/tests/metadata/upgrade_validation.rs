#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_validator() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(1, 1, 0),
            versioning_manager,
        );

        assert_eq!(validator.current_version, SemanticVersion::new(1, 0, 0));
        assert_eq!(validator.target_version, SemanticVersion::new(1, 1, 0));
    }

    #[test]
    fn test_validate_upgrade() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(1, 1, 0),
            versioning_manager,
        );

        let result = validator.validate_upgrade().unwrap();
        assert!(result.is_valid);
    }

    #[test]
    fn test_downgrade_not_supported() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 1, 0),
            SemanticVersion::new(1, 0, 0),
            versioning_manager,
        );

        let result = validator.validate_upgrade().unwrap();
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_major_version_change_warning() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(2, 0, 0),
            versioning_manager,
        );

        let result = validator.validate_upgrade().unwrap();
        assert!(!result.warnings.is_empty());
    }

    #[test]
    fn test_upgrade_path() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(1, 1, 0),
            versioning_manager,
        );

        let path = validator.get_upgrade_path();
        assert_eq!(path.len(), 2);
        assert_eq!(path[0], SemanticVersion::new(1, 0, 0));
        assert_eq!(path[1], SemanticVersion::new(1, 1, 0));
    }

    #[test]
    fn test_requires_data_migration() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(2, 0, 0),
            versioning_manager,
        );

        assert!(validator.requires_data_migration());
    }

    #[test]
    fn test_requires_template_updates() {
        let versioning_manager = WorkspaceVersioningManager::new();
        let validator = UpgradeValidator::new(
            SemanticVersion::new(1, 0, 0),
            SemanticVersion::new(1, 1, 0),
            versioning_manager,
        );

        assert!(validator.requires_template_updates());
    }
}

