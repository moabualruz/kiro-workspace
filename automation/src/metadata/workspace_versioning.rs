//! Workspace versioning manager
//!
//! Manages workspace version, template versions, boilerplate versions, and compatibility.

use crate::core::versioning::{
    SemanticVersion, CompatibilityMatrix, CompatibilityEntry, CompatibilityStatus,
    WorkspaceVersion,
};
use crate::metadata::error::{MetadataError, MetadataResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

/// Workspace versioning manager
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceVersioningManager {
    /// Workspace version information
    pub workspace_version: WorkspaceVersion,

    /// Compatibility matrix for all components
    pub compatibility_matrix: CompatibilityMatrix,

    /// Template versions: name -> version
    pub template_versions: HashMap<String, SemanticVersion>,

    /// Boilerplate versions: name -> version
    pub boilerplate_versions: HashMap<String, SemanticVersion>,

    /// Project versions: project_id -> version
    pub project_versions: HashMap<String, SemanticVersion>,

    /// Version history for audit trail
    pub version_history: Vec<VersionHistoryEntry>,

    /// Last updated timestamp
    pub last_updated: DateTime<Utc>,
}

/// Version history entry for audit trail
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionHistoryEntry {
    /// Timestamp of the change
    pub timestamp: DateTime<Utc>,

    /// Component that changed (e.g., "workspace", "template:nestjs", "boilerplate:react")
    pub component: String,

    /// Old version
    pub old_version: Option<SemanticVersion>,

    /// New version
    pub new_version: SemanticVersion,

    /// Reason for the change
    pub reason: Option<String>,

    /// User who made the change
    pub changed_by: Option<String>,
}

impl WorkspaceVersioningManager {
    /// Create a new workspace versioning manager
    pub fn new() -> Self {
        WorkspaceVersioningManager {
            workspace_version: WorkspaceVersion::default(),
            compatibility_matrix: CompatibilityMatrix::new(),
            template_versions: HashMap::new(),
            boilerplate_versions: HashMap::new(),
            project_versions: HashMap::new(),
            version_history: Vec::new(),
            last_updated: Utc::now(),
        }
    }

    /// Update workspace version
    pub fn update_workspace_version(
        &mut self,
        new_version: SemanticVersion,
        reason: Option<String>,
        changed_by: Option<String>,
    ) -> MetadataResult<()> {
        let old_version = self.workspace_version.version;

        self.workspace_version.version = new_version;
        self.last_updated = Utc::now();

        self.version_history.push(VersionHistoryEntry {
            timestamp: self.last_updated,
            component: "workspace".to_string(),
            old_version: Some(old_version),
            new_version,
            reason,
            changed_by,
        });

        Ok(())
    }

    /// Register a template version
    pub fn register_template_version(
        &mut self,
        template_name: &str,
        version: SemanticVersion,
        reason: Option<String>,
        changed_by: Option<String>,
    ) -> MetadataResult<()> {
        let old_version = self.template_versions.get(template_name).copied();

        // Check compatibility with workspace
        if !self.workspace_version.is_template_compatible(&version) {
            return Err(MetadataError::invalid(format!(
                "Template version {} is not compatible with workspace version {}",
                version, self.workspace_version.version
            )));
        }

        self.template_versions.insert(template_name.to_string(), version);
        self.last_updated = Utc::now();

        self.version_history.push(VersionHistoryEntry {
            timestamp: self.last_updated,
            component: format!("template:{}", template_name),
            old_version,
            new_version: version,
            reason,
            changed_by,
        });

        Ok(())
    }

    /// Register a boilerplate version
    pub fn register_boilerplate_version(
        &mut self,
        boilerplate_name: &str,
        version: SemanticVersion,
        reason: Option<String>,
        changed_by: Option<String>,
    ) -> MetadataResult<()> {
        let old_version = self.boilerplate_versions.get(boilerplate_name).copied();

        // Check compatibility with workspace
        if !self.workspace_version.is_boilerplate_compatible(&version) {
            return Err(MetadataError::invalid(format!(
                "Boilerplate version {} is not compatible with workspace version {}",
                version, self.workspace_version.version
            )));
        }

        self.boilerplate_versions.insert(boilerplate_name.to_string(), version);
        self.last_updated = Utc::now();

        self.version_history.push(VersionHistoryEntry {
            timestamp: self.last_updated,
            component: format!("boilerplate:{}", boilerplate_name),
            old_version,
            new_version: version,
            reason,
            changed_by,
        });

        Ok(())
    }

    /// Register a project version
    pub fn register_project_version(
        &mut self,
        project_id: &str,
        version: SemanticVersion,
        reason: Option<String>,
        changed_by: Option<String>,
    ) -> MetadataResult<()> {
        let old_version = self.project_versions.get(project_id).copied();

        // Check compatibility with workspace
        if !self.workspace_version.is_project_compatible(&version) {
            return Err(MetadataError::invalid(format!(
                "Project version {} is not compatible with workspace version {}",
                version, self.workspace_version.version
            )));
        }

        self.project_versions.insert(project_id.to_string(), version);
        self.last_updated = Utc::now();

        self.version_history.push(VersionHistoryEntry {
            timestamp: self.last_updated,
            component: format!("project:{}", project_id),
            old_version,
            new_version: version,
            reason,
            changed_by,
        });

        Ok(())
    }

    /// Get template version
    pub fn get_template_version(&self, template_name: &str) -> Option<SemanticVersion> {
        self.template_versions.get(template_name).copied()
    }

    /// Get boilerplate version
    pub fn get_boilerplate_version(&self, boilerplate_name: &str) -> Option<SemanticVersion> {
        self.boilerplate_versions.get(boilerplate_name).copied()
    }

    /// Get project version
    pub fn get_project_version(&self, project_id: &str) -> Option<SemanticVersion> {
        self.project_versions.get(project_id).copied()
    }

    /// Check if template is compatible with boilerplate
    pub fn check_template_boilerplate_compatibility(
        &self,
        template_name: &str,
        boilerplate_name: &str,
    ) -> MetadataResult<bool> {
        let template_version = self
            .get_template_version(template_name)
            .ok_or_else(|| MetadataError::not_found(format!("Template not found: {}", template_name)))?;

        let boilerplate_version = self
            .get_boilerplate_version(boilerplate_name)
            .ok_or_else(|| MetadataError::not_found(format!("Boilerplate not found: {}", boilerplate_name)))?;

        let status = self.compatibility_matrix.check_compatibility(
            &format!("template:{}", template_name),
            &template_version,
            &format!("boilerplate:{}", boilerplate_name),
            &boilerplate_version,
        );

        Ok(status.map(|s| s == CompatibilityStatus::Compatible).unwrap_or(true))
    }

    /// Add compatibility entry
    pub fn add_compatibility_entry(&mut self, entry: CompatibilityEntry) {
        self.compatibility_matrix.add_entry(entry);
    }

    /// Get version history for a component
    pub fn get_component_history(&self, component: &str) -> Vec<&VersionHistoryEntry> {
        self.version_history
            .iter()
            .filter(|entry| entry.component == component)
            .collect()
    }

    /// Get all version history
    pub fn get_all_history(&self) -> &[VersionHistoryEntry] {
        &self.version_history
    }

    /// Validate all versions are compatible with workspace
    pub fn validate_compatibility(&self) -> MetadataResult<()> {
        // Check all templates
        for (name, version) in &self.template_versions {
            if !self.workspace_version.is_template_compatible(version) {
                return Err(MetadataError::invalid(format!(
                    "Template {} version {} is not compatible with workspace version {}",
                    name, version, self.workspace_version.version
                )));
            }
        }

        // Check all boilerplates
        for (name, version) in &self.boilerplate_versions {
            if !self.workspace_version.is_boilerplate_compatible(version) {
                return Err(MetadataError::invalid(format!(
                    "Boilerplate {} version {} is not compatible with workspace version {}",
                    name, version, self.workspace_version.version
                )));
            }
        }

        // Check all projects
        for (id, version) in &self.project_versions {
            if !self.workspace_version.is_project_compatible(version) {
                return Err(MetadataError::invalid(format!(
                    "Project {} version {} is not compatible with workspace version {}",
                    id, version, self.workspace_version.version
                )));
            }
        }

        Ok(())
    }

    /// Get version statistics
    pub fn get_statistics(&self) -> VersionStatistics {
        VersionStatistics {
            workspace_version: self.workspace_version.version,
            total_templates: self.template_versions.len(),
            total_boilerplates: self.boilerplate_versions.len(),
            total_projects: self.project_versions.len(),
            total_compatibility_entries: self.compatibility_matrix.size(),
            total_history_entries: self.version_history.len(),
            last_updated: self.last_updated,
        }
    }
}

impl Default for WorkspaceVersioningManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Version statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionStatistics {
    /// Current workspace version
    pub workspace_version: SemanticVersion,
    /// Total number of templates
    pub total_templates: usize,
    /// Total number of boilerplates
    pub total_boilerplates: usize,
    /// Total number of projects
    pub total_projects: usize,
    /// Total compatibility matrix entries
    pub total_compatibility_entries: usize,
    /// Total history entries
    pub total_history_entries: usize,
    /// Last updated timestamp
    pub last_updated: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_manager() {
        let manager = WorkspaceVersioningManager::new();
        assert_eq!(manager.workspace_version.version, SemanticVersion::new(1, 0, 0));
    }

    #[test]
    fn test_register_template_version() {
        let mut manager = WorkspaceVersioningManager::new();
        manager
            .register_template_version(
                "nestjs",
                SemanticVersion::new(1, 0, 0),
                None,
                None,
            )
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
            .register_boilerplate_version(
                "nestjs-api",
                SemanticVersion::new(1, 0, 0),
                None,
                None,
            )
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
            .register_template_version(
                "nestjs",
                SemanticVersion::new(1, 0, 0),
                None,
                None,
            )
            .unwrap();

        assert!(manager.validate_compatibility().is_ok());
    }

    #[test]
    fn test_statistics() {
        let mut manager = WorkspaceVersioningManager::new();
        manager
            .register_template_version(
                "nestjs",
                SemanticVersion::new(1, 0, 0),
                None,
                None,
            )
            .unwrap();
        manager
            .register_boilerplate_version(
                "nestjs-api",
                SemanticVersion::new(1, 0, 0),
                None,
                None,
            )
            .unwrap();

        let stats = manager.get_statistics();
        assert_eq!(stats.total_templates, 1);
        assert_eq!(stats.total_boilerplates, 1);
    }
}
