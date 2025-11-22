#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{RuleExample, StandardCategory, StandardRuleDefinition, Severity, StandardReference};

    fn create_test_standard() -> StandardDefinition {
        StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "test-rule".to_string(),
                name: "Test Rule".to_string(),
                description: "A test rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        }
    }

    #[test]
    fn test_define_standard() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        let id = manager.define_standard(standard.clone()).unwrap();
        assert_eq!(id, "test-standard");

        let retrieved = manager.get_standard(&id).unwrap();
        assert_eq!(retrieved.id, standard.id);
        assert_eq!(retrieved.name, standard.name);
    }

    #[test]
    fn test_list_standards() {
        let manager = DefaultStandardsConfigManager::new();
        let standard1 = create_test_standard();
        let mut standard2 = create_test_standard();
        standard2.id = "test-standard-2".to_string();

        manager.define_standard(standard1).unwrap();
        manager.define_standard(standard2).unwrap();

        let standards = manager.list_standards().unwrap();
        assert_eq!(standards.len(), 2);
    }

    #[test]
    fn test_update_standard() {
        let manager = DefaultStandardsConfigManager::new();
        let mut standard = create_test_standard();
        manager.define_standard(standard.clone()).unwrap();

        standard.name = "Updated Name".to_string();
        manager.update_standard("test-standard", standard.clone()).unwrap();

        let retrieved = manager.get_standard("test-standard").unwrap();
        assert_eq!(retrieved.name, "Updated Name");
    }

    #[test]
    fn test_version_standard() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        manager.define_standard(standard).unwrap();

        let changes = vec![VersionChange::RuleAdded("new-rule".to_string())];
        let version = manager.version_standard("test-standard", changes).unwrap();
        assert_eq!(version, "1.0.0");

        let history = manager.get_version_history("test-standard").unwrap();
        // History should have at least 1 entry (the version we just created)
        assert!(history.len() >= 1);
    }

    #[test]
    fn test_create_profile() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        manager.define_standard(standard).unwrap();

        let profile = StandardProfile {
            id: "test-profile".to_string(),
            name: "Test Profile".to_string(),
            description: "A test profile".to_string(),
            technology_stack: vec!["TypeScript".to_string()],
            standards: vec![StandardReference {
                standard_id: "test-standard".to_string(),
                version: "1.0.0".to_string(),
                severity_override: None,
            }],
            created_at: None,
            updated_at: None,
        };

        let id = manager.create_profile(profile).unwrap();
        assert_eq!(id, "test-profile");

        let retrieved = manager.get_profile(&id).unwrap();
        assert_eq!(retrieved.id, "test-profile");
    }

    #[test]
    fn test_pin_standard_version() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        manager.define_standard(standard).unwrap();

        manager
            .pin_standard_version("my-project", "test-standard", "1.0.0")
            .unwrap();

        let pinned = manager
            .get_pinned_version("my-project", "test-standard")
            .unwrap();
        assert_eq!(pinned, Some("1.0.0".to_string()));
    }

    #[test]
    fn test_export_to_yaml() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        manager.define_standard(standard).unwrap();

        let yaml = manager.export_to_yaml(&["test-standard".to_string()]).unwrap();
        assert!(yaml.contains("test-standard"));
        assert!(yaml.contains("Test Standard"));
    }

    #[test]
    fn test_export_to_json() {
        let manager = DefaultStandardsConfigManager::new();
        let standard = create_test_standard();
        manager.define_standard(standard).unwrap();

        let json = manager.export_to_json(&["test-standard".to_string()]).unwrap();
        assert!(json.contains("test-standard"));
        assert!(json.contains("Test Standard"));
    }
}

