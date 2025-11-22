use crate::infrastructure::standards::{
    ProjectStandardBinding, StandardDefinition, StandardVersion, VersionChange,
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
    }}

impl Default for VersionManager {
    fn default() -> Self {
        Self::new()
    }
}

