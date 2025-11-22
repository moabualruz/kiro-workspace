#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_experimental_flag() {
        let flag = FeatureFlag::new_experimental(
            "test_feature".to_string(),
            "A test feature".to_string(),
            "developer".to_string(),
            Utc::now() + chrono::Duration::days(30),
        );

        assert_eq!(flag.name, "test_feature");
        assert_eq!(flag.status, FeatureStatus::Experimental);
        assert!(!flag.enabled_by_default);
    }

    #[test]
    fn test_feature_enabled_for_project() {
        let mut flag = FeatureFlag::new_experimental(
            "test_feature".to_string(),
            "A test feature".to_string(),
            "developer".to_string(),
            Utc::now() + chrono::Duration::days(30),
        );

        flag.enabled_for_projects.insert("project1".to_string());

        assert!(flag.is_enabled_for("project1", "developer"));
        assert!(!flag.is_enabled_for("project2", "developer"));
    }

    #[test]
    fn test_feature_flag_manager() {
        let mut manager = FeatureFlagManager::new();
        let flag = FeatureFlag::new_experimental(
            "test_feature".to_string(),
            "A test feature".to_string(),
            "developer".to_string(),
            Utc::now() + chrono::Duration::days(30),
        );

        let flag_id = flag.id.clone();
        manager.create_flag(flag).unwrap();

        let retrieved = manager.get_flag("test_feature");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().id, flag_id);
    }

    #[test]
    fn test_unused_flag_detection() {
        let mut flag = FeatureFlag::new_experimental(
            "test_feature".to_string(),
            "A test feature".to_string(),
            "developer".to_string(),
            Utc::now() + chrono::Duration::days(30),
        );

        // Set created_at to 40 days ago
        flag.created_at = Utc::now() - chrono::Duration::days(40);

        assert!(flag.is_unused_for_days(30));
    }

    #[test]
    fn test_removal_deadline() {
        let flag = FeatureFlag::new_experimental(
            "test_feature".to_string(),
            "A test feature".to_string(),
            "developer".to_string(),
            Utc::now() - chrono::Duration::days(1), // Deadline in the past
        );

        assert!(flag.is_past_removal_deadline());
    }
}

