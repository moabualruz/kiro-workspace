    #[cfg(test)]
    pub fn clear(&mut self) {
        self.versions.clear();
        self.pinned_versions.clear();
    }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{RuleExample, StandardCategory, StandardRuleDefinition, Severity, StandardDefinition};

    fn create_test_standard(id: &str, version: &str) -> StandardDefinition {
        StandardDefinition {
            id: id.to_string(),
            name: format!("Test Standard {}", id),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: version.to_string(),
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
    fn test_create_version() {
        let mut manager = VersionManager::new();
        let standard = create_test_standard("test-std", "1.0.0");

        let version = manager
            .create_version(
                &standard,
                "test-user",
                vec![VersionChange::RuleAdded("rule-1".to_string())],
            )
            .expect("Failed to create version");

        assert_eq!(version.version, "1.0.0");
        assert_eq!(version.created_by, "test-user");
        assert_eq!(version.changes.len(), 1);
    }

    #[test]
    fn test_get_versions() {
        let mut manager = VersionManager::new();
        let standard = create_test_standard("test-std", "1.0.0");

        manager
            .create_version(&standard, "user1", vec![])
            .expect("Failed to create version");

        let versions = manager
            .get_versions("test-std")
            .expect("Failed to get versions");

        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].version, "1.0.0");
    }

    #[test]
    fn test_get_latest_version() {
        let mut manager = VersionManager::new();
        let standard1 = create_test_standard("test-std", "1.0.0");
        let standard2 = create_test_standard("test-std", "1.1.0");

        manager
            .create_version(&standard1, "user1", vec![])
            .expect("Failed to create version");
        manager
            .create_version(&standard2, "user1", vec![])
            .expect("Failed to create version");

        let latest = manager
            .get_latest_version("test-std")
            .expect("Failed to get latest version");

        assert_eq!(latest.version, "1.1.0");
    }

    #[test]
    fn test_pin_version() {
        let mut manager = VersionManager::new();
        let standard = create_test_standard("test-std", "1.0.0");

        manager
            .create_version(&standard, "user1", vec![])
            .expect("Failed to create version");

        let binding = manager
            .pin_version("project-1", "test-std", "1.0.0", "user1")
            .expect("Failed to pin version");

        assert_eq!(binding.project_id, "project-1");
        assert_eq!(binding.standard_id, "test-std");
        assert_eq!(binding.pinned_version, "1.0.0");
    }

    #[test]
    fn test_get_pinned_version() {
        let mut manager = VersionManager::new();
        let standard = create_test_standard("test-std", "1.0.0");

        manager
            .create_version(&standard, "user1", vec![])
            .expect("Failed to create version");

        manager
            .pin_version("project-1", "test-std", "1.0.0", "user1")
            .expect("Failed to pin version");

        let binding = manager
            .get_pinned_version("project-1", "test-std")
            .expect("Failed to get pinned version");

        assert_eq!(binding.pinned_version, "1.0.0");
    }

    #[test]
    fn test_has_pinned_version() {
        let mut manager = VersionManager::new();
        let standard = create_test_standard("test-std", "1.0.0");

        manager
            .create_version(&standard, "user1", vec![])
            .expect("Failed to create version");

        manager
            .pin_version("project-1", "test-std", "1.0.0", "user1")
            .expect("Failed to pin version");

        assert!(manager.has_pinned_version("project-1", "test-std"));
        assert!(!manager.has_pinned_version("project-2", "test-std"));
    }

    #[test]
    fn test_unpin_version() {
        let mut manager = VersionManager::new();
        let standard = create_test_standard("test-std", "1.0.0");

        manager
            .create_version(&standard, "user1", vec![])
            .expect("Failed to create version");

        manager
            .pin_version("project-1", "test-std", "1.0.0", "user1")
            .expect("Failed to pin version");

        manager
            .unpin_version("project-1", "test-std")
            .expect("Failed to unpin version");

        assert!(!manager.has_pinned_version("project-1", "test-std"));
    }

    #[test]
    fn test_generate_changelog() {
        let changes = vec![
            VersionChange::RuleAdded("rule-1".to_string()),
            VersionChange::RuleRemoved("rule-2".to_string()),
            VersionChange::RuleModified {
                rule_id: "rule-3".to_string(),
                change: "Updated pattern".to_string(),
            },
            VersionChange::SeverityChanged {
                rule_id: "rule-4".to_string(),
                old_severity: Severity::Warning,
                new_severity: Severity::Error,
            },
        ];

        let changelog = VersionManager::generate_changelog(&changes);

        assert!(changelog.contains("Added rule: rule-1"));
        assert!(changelog.contains("Removed rule: rule-2"));
        assert!(changelog.contains("Modified rule rule-3"));
        assert!(changelog.contains("Changed severity for rule rule-4"));
    }

    #[test]
    fn test_get_changelog_between() {
        let mut manager = VersionManager::new();
        let standard1 = create_test_standard("test-std", "1.0.0");
        let standard2 = create_test_standard("test-std", "1.1.0");

        manager
            .create_version(&standard1, "user1", vec![VersionChange::RuleAdded("rule-1".to_string())])
            .expect("Failed to create version");

        manager
            .create_version(&standard2, "user1", vec![VersionChange::RuleAdded("rule-2".to_string())])
            .expect("Failed to create version");

        let changelog = manager
            .get_changelog_between("test-std", "1.0.0", "1.1.0")
            .expect("Failed to get changelog");

        assert!(changelog.contains("Changes from 1.0.0 to 1.1.0"));
        assert!(changelog.contains("Added rule: rule-2"));
    }

    #[test]
    fn test_deprecate_version() {
        let mut manager = VersionManager::new();
        let standard = create_test_standard("test-std", "1.0.0");

        manager
            .create_version(&standard, "user1", vec![])
            .expect("Failed to create version");

        let guidance = manager
            .deprecate_version("test-std", "1.0.0", "Please upgrade to 1.1.0")
            .expect("Failed to deprecate version");

        assert!(guidance.contains("deprecated"));
        assert!(guidance.contains("Please upgrade to 1.1.0"));
    }

    #[test]
    fn test_get_project_pinned_versions() {
        let mut manager = VersionManager::new();
        let standard1 = create_test_standard("std-1", "1.0.0");
        let standard2 = create_test_standard("std-2", "1.0.0");

        manager
            .create_version(&standard1, "user1", vec![])
            .expect("Failed to create version");
        manager
            .create_version(&standard2, "user1", vec![])
            .expect("Failed to create version");

        manager
            .pin_version("project-1", "std-1", "1.0.0", "user1")
            .expect("Failed to pin version");
        manager
            .pin_version("project-1", "std-2", "1.0.0", "user1")
            .expect("Failed to pin version");

        let pinned = manager.get_project_pinned_versions("project-1");

        assert_eq!(pinned.len(), 2);
    }

    #[test]
    fn test_get_standard_pinned_versions() {
        let mut manager = VersionManager::new();
        let standard = create_test_standard("test-std", "1.0.0");

        manager
            .create_version(&standard, "user1", vec![])
            .expect("Failed to create version");

        manager
            .pin_version("project-1", "test-std", "1.0.0", "user1")
            .expect("Failed to pin version");
        manager
            .pin_version("project-2", "test-std", "1.0.0", "user1")
            .expect("Failed to pin version");

        let pinned = manager.get_standard_pinned_versions("test-std");

        assert_eq!(pinned.len(), 2);
    }
}

