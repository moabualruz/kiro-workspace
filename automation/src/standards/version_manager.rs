use crate::standards::{
    ProjectStandardBinding, StandardDefinition, StandardVersion, VersionChange, Severity,
    StandardCategory, StandardRuleDefinition,
};
use anyhow::{anyhow, Result};
use chrono::Utc;
use std::collections::HashMap;

/// Manages versions of standards and tracks changes
pub struct VersionManager {
    /// Map of standard_id -> Vec<StandardVersion>
    versions: HashMap<String, Vec<StandardVersion>>,
    /// Map of project_id -> ProjectStandardBinding
    pinned_versions: HashMap<String, ProjectStandardBinding>,
}

impl VersionManager {
    /// Create a new version manager
    pub fn new() -> Self {
        Self {
            versions: HashMap::new(),
            pinned_versions: HashMap::new(),
        }
    }

    /// Create a new version of a standard
    pub fn create_version(
        &mut self,
        standard: &StandardDefinition,
        created_by: &str,
        changes: Vec<VersionChange>,
    ) -> Result<StandardVersion> {
        // Generate changelog from changes
        let changelog = Self::generate_changelog(&changes);

        let version = StandardVersion {
            version: standard.version.clone(),
            created_at: Utc::now(),
            created_by: created_by.to_string(),
            changes,
            changelog,
        };

        // Store the version
        self.versions
            .entry(standard.id.clone())
            .or_insert_with(Vec::new)
            .push(version.clone());

        Ok(version)
    }

    /// Get all versions of a standard
    pub fn get_versions(&self, standard_id: &str) -> Result<Vec<StandardVersion>> {
        self.versions
            .get(standard_id)
            .cloned()
            .ok_or_else(|| anyhow!("No versions found for standard: {}", standard_id))
    }

    /// Get a specific version of a standard
    pub fn get_version(&self, standard_id: &str, version: &str) -> Result<StandardVersion> {
        self.versions
            .get(standard_id)
            .and_then(|versions| versions.iter().find(|v| v.version == version).cloned())
            .ok_or_else(|| {
                anyhow!(
                    "Version {} not found for standard: {}",
                    version,
                    standard_id
                )
            })
    }

    /// Get the latest version of a standard
    pub fn get_latest_version(&self, standard_id: &str) -> Result<StandardVersion> {
        self.versions
            .get(standard_id)
            .and_then(|versions| versions.last().cloned())
            .ok_or_else(|| anyhow!("No versions found for standard: {}", standard_id))
    }

    /// Pin a project to a specific standard version
    pub fn pin_version(
        &mut self,
        project_id: &str,
        standard_id: &str,
        version: &str,
        pinned_by: &str,
    ) -> Result<ProjectStandardBinding> {
        // Verify the version exists
        self.get_version(standard_id, version)?;

        let binding = ProjectStandardBinding {
            project_id: project_id.to_string(),
            standard_id: standard_id.to_string(),
            pinned_version: version.to_string(),
            pinned_at: Utc::now(),
            pinned_by: pinned_by.to_string(),
        };

        self.pinned_versions
            .insert(format!("{}:{}", project_id, standard_id), binding.clone());

        Ok(binding)
    }

    /// Get the pinned version for a project and standard
    pub fn get_pinned_version(
        &self,
        project_id: &str,
        standard_id: &str,
    ) -> Result<ProjectStandardBinding> {
        self.pinned_versions
            .get(&format!("{}:{}", project_id, standard_id))
            .cloned()
            .ok_or_else(|| {
                anyhow!(
                    "No pinned version found for project {} and standard {}",
                    project_id,
                    standard_id
                )
            })
    }

    /// Check if a project has a pinned version for a standard
    pub fn has_pinned_version(&self, project_id: &str, standard_id: &str) -> bool {
        self.pinned_versions
            .contains_key(&format!("{}:{}", project_id, standard_id))
    }

    /// Unpin a project from a standard version
    pub fn unpin_version(&mut self, project_id: &str, standard_id: &str) -> Result<()> {
        self.pinned_versions
            .remove(&format!("{}:{}", project_id, standard_id))
            .ok_or_else(|| {
                anyhow!(
                    "No pinned version found for project {} and standard {}",
                    project_id,
                    standard_id
                )
            })?;

        Ok(())
    }

    /// Generate changelog from version changes
    fn generate_changelog(changes: &[VersionChange]) -> String {
        let mut changelog = String::new();

        for change in changes {
            match change {
                VersionChange::RuleAdded(rule_id) => {
                    changelog.push_str(&format!("- Added rule: {}\n", rule_id));
                }
                VersionChange::RuleRemoved(rule_id) => {
                    changelog.push_str(&format!("- Removed rule: {}\n", rule_id));
                }
                VersionChange::RuleModified { rule_id, change } => {
                    changelog.push_str(&format!("- Modified rule {}: {}\n", rule_id, change));
                }
                VersionChange::SeverityChanged {
                    rule_id,
                    old_severity,
                    new_severity,
                } => {
                    changelog.push_str(&format!(
                        "- Changed severity for rule {}: {} -> {}\n",
                        rule_id, old_severity, new_severity
                    ));
                }
            }
        }

        changelog
    }

    /// Get changelog between two versions
    pub fn get_changelog_between(
        &self,
        standard_id: &str,
        from_version: &str,
        to_version: &str,
    ) -> Result<String> {
        // Verify both versions exist
        self.get_version(standard_id, from_version)?;
        let to = self.get_version(standard_id, to_version)?;

        let mut changelog = String::new();
        changelog.push_str(&format!(
            "Changes from {} to {}:\n",
            from_version, to_version
        ));
        changelog.push_str(&to.changelog);

        Ok(changelog)
    }

    /// Mark a version as deprecated and provide migration guidance
    pub fn deprecate_version(
        &self,
        standard_id: &str,
        version: &str,
        migration_guidance: &str,
    ) -> Result<String> {
        // Verify the version exists
        self._get_version(standard_id, version)?;

        let guidance = format!(
            "Version {} of standard {} is deprecated.\n\nMigration guidance:\n{}",
            version, standard_id, migration_guidance
        );

        Ok(guidance)
    }

    /// Internal helper to get version without consuming self
    fn _get_version(&self, standard_id: &str, version: &str) -> Result<StandardVersion> {
        self.versions
            .get(standard_id)
            .and_then(|versions| versions.iter().find(|v| v.version == version).cloned())
            .ok_or_else(|| {
                anyhow!(
                    "Version {} not found for standard: {}",
                    version,
                    standard_id
                )
            })
    }

    /// Get all pinned versions for a project
    pub fn get_project_pinned_versions(
        &self,
        project_id: &str,
    ) -> Vec<ProjectStandardBinding> {
        self.pinned_versions
            .values()
            .filter(|binding| binding.project_id == project_id)
            .cloned()
            .collect()
    }

    /// Get all pinned versions for a standard
    pub fn get_standard_pinned_versions(
        &self,
        standard_id: &str,
    ) -> Vec<ProjectStandardBinding> {
        self.pinned_versions
            .values()
            .filter(|binding| binding.standard_id == standard_id)
            .cloned()
            .collect()
    }

    /// Clear all version history (for testing)
    #[cfg(test)]
    pub fn clear(&mut self) {
        self.versions.clear();
        self.pinned_versions.clear();
    }
}

impl Default for VersionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::{RuleExample, StandardCategory, StandardRuleDefinition};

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
