#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_upgrade_manager() {
        let manager = UpgradeManager::default();
        assert_eq!(manager.execution_records.len(), 0);
    }

    #[test]
    fn test_start_upgrade() {
        let mut manager = UpgradeManager::default();
        let record = manager
            .start_upgrade(
                SemanticVersion::new(1, 0, 0),
                SemanticVersion::new(1, 1, 0),
                Some("admin".to_string()),
            )
            .unwrap();

        assert_eq!(record.state, UpgradeState::Pending);
        assert_eq!(manager.execution_records.len(), 1);
    }

    #[test]
    fn test_validate_upgrade() {
        let mut manager = UpgradeManager::default();
        let record = manager
            .start_upgrade(
                SemanticVersion::new(1, 0, 0),
                SemanticVersion::new(1, 1, 0),
                None,
            )
            .unwrap();

        let validation_result = manager.validate_upgrade(&record.id).unwrap();
        assert!(validation_result.is_valid);
    }

    #[test]
    #[ignore]
    fn test_create_backup() {
        let mut manager = UpgradeManager::default();
        let record = manager
            .start_upgrade(
                SemanticVersion::new(1, 0, 0),
                SemanticVersion::new(1, 1, 0),
                None,
            )
            .unwrap();

        let backup = manager.create_backup(&record.id).unwrap();
        assert!(backup.is_verified);
    }

    #[test]
    fn test_upgrade_statistics() {
        let mut manager = UpgradeManager::default();
        manager
            .start_upgrade(
                SemanticVersion::new(1, 0, 0),
                SemanticVersion::new(1, 1, 0),
                None,
            )
            .unwrap();

        let stats = manager.get_upgrade_statistics();
        assert_eq!(stats.total_upgrades, 1);
    }
}

