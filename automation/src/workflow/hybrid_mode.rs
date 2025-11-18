use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::core::error::CoreError;

/// Migration level representing adoption of AutoHelper features
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Hash)]
pub enum MigrationLevel {
    /// Level 0: Unmanaged - No AutoHelper features
    Unmanaged = 0,
    /// Level 1: Metadata - Metadata tracking only
    Metadata = 1,
    /// Level 2: Generation - Code generation enabled
    Generation = 2,
    /// Level 3: Automation - Automated workflows
    Automation = 3,
    /// Level 4: Full - Complete AutoHelper integration
    Full = 4,
}

impl MigrationLevel {
    /// Get the numeric value of the migration level
    pub fn level(&self) -> u8 {
        *self as u8
    }

    /// Get description of the migration level
    pub fn description(&self) -> &'static str {
        match self {
            MigrationLevel::Unmanaged => "No AutoHelper features, traditional development",
            MigrationLevel::Metadata => "Metadata tracking only, no code generation",
            MigrationLevel::Generation => "Code generation enabled, manual approval",
            MigrationLevel::Automation => "Automated workflows, approval checkpoints",
            MigrationLevel::Full => "Complete AutoHelper integration, learning enabled",
        }
    }

    /// Get the next migration level
    pub fn next(&self) -> Option<MigrationLevel> {
        match self {
            MigrationLevel::Unmanaged => Some(MigrationLevel::Metadata),
            MigrationLevel::Metadata => Some(MigrationLevel::Generation),
            MigrationLevel::Generation => Some(MigrationLevel::Automation),
            MigrationLevel::Automation => Some(MigrationLevel::Full),
            MigrationLevel::Full => None,
        }
    }

    /// Get the previous migration level
    pub fn previous(&self) -> Option<MigrationLevel> {
        match self {
            MigrationLevel::Unmanaged => None,
            MigrationLevel::Metadata => Some(MigrationLevel::Unmanaged),
            MigrationLevel::Generation => Some(MigrationLevel::Metadata),
            MigrationLevel::Automation => Some(MigrationLevel::Generation),
            MigrationLevel::Full => Some(MigrationLevel::Automation),
        }
    }
}

impl Default for MigrationLevel {
    fn default() -> Self {
        MigrationLevel::Unmanaged
    }
}

impl std::fmt::Display for MigrationLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MigrationLevel::Unmanaged => write!(f, "Unmanaged (0)"),
            MigrationLevel::Metadata => write!(f, "Metadata (1)"),
            MigrationLevel::Generation => write!(f, "Generation (2)"),
            MigrationLevel::Automation => write!(f, "Automation (3)"),
            MigrationLevel::Full => write!(f, "Full (4)"),
        }
    }
}

/// Project type indicating management status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectType {
    /// Managed by AutoHelper
    Managed,
    /// Not managed by AutoHelper
    Unmanaged,
}

impl Default for ProjectType {
    fn default() -> Self {
        ProjectType::Unmanaged
    }
}

impl std::fmt::Display for ProjectType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectType::Managed => write!(f, "Managed"),
            ProjectType::Unmanaged => write!(f, "Unmanaged"),
        }
    }
}

/// Feature opt-in status for a project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureOptIn {
    /// Current migration level
    pub level: MigrationLevel,
    /// Timestamp when level was set
    pub level_set_at: String,
    /// Enabled features at this level
    pub enabled_features: Vec<String>,
    /// Disabled features (opt-out)
    pub disabled_features: Vec<String>,
}

impl FeatureOptIn {
    /// Create new feature opt-in at given level
    pub fn new(level: MigrationLevel) -> Self {
        let enabled_features = Self::features_for_level(level);
        FeatureOptIn {
            level,
            level_set_at: chrono::Utc::now().to_rfc3339(),
            enabled_features,
            disabled_features: Vec::new(),
        }
    }

    /// Get features enabled at a given level
    fn features_for_level(level: MigrationLevel) -> Vec<String> {
        match level {
            MigrationLevel::Unmanaged => vec![],
            MigrationLevel::Metadata => vec![
                "metadata_tracking".to_string(),
                "project_metadata".to_string(),
            ],
            MigrationLevel::Generation => vec![
                "metadata_tracking".to_string(),
                "project_metadata".to_string(),
                "code_generation".to_string(),
                "template_application".to_string(),
            ],
            MigrationLevel::Automation => vec![
                "metadata_tracking".to_string(),
                "project_metadata".to_string(),
                "code_generation".to_string(),
                "template_application".to_string(),
                "automated_workflows".to_string(),
                "approval_checkpoints".to_string(),
            ],
            MigrationLevel::Full => vec![
                "metadata_tracking".to_string(),
                "project_metadata".to_string(),
                "code_generation".to_string(),
                "template_application".to_string(),
                "automated_workflows".to_string(),
                "approval_checkpoints".to_string(),
                "workspace_learning".to_string(),
                "pattern_analysis".to_string(),
            ],
        }
    }

    /// Check if a feature is enabled
    pub fn is_feature_enabled(&self, feature: &str) -> bool {
        !self.disabled_features.contains(&feature.to_string())
            && self.enabled_features.contains(&feature.to_string())
    }

    /// Disable a specific feature
    pub fn disable_feature(&mut self, feature: &str) {
        if !self.disabled_features.contains(&feature.to_string()) {
            self.disabled_features.push(feature.to_string());
        }
    }

    /// Enable a specific feature
    pub fn enable_feature(&mut self, feature: &str) {
        self.disabled_features.retain(|f| f != feature);
    }
}

/// Hybrid mode manager for tracking project adoption
pub struct HybridModeManager {
    /// Project adoption levels
    project_levels: HashMap<String, FeatureOptIn>,
}

impl HybridModeManager {
    /// Create new hybrid mode manager
    pub fn new() -> Self {
        HybridModeManager {
            project_levels: HashMap::new(),
        }
    }

    /// Register a project with initial migration level
    pub fn register_project(&mut self, project_name: &str, level: MigrationLevel) {
        self.project_levels
            .insert(project_name.to_string(), FeatureOptIn::new(level));
    }

    /// Get current migration level for a project
    pub fn get_level(&self, project_name: &str) -> Result<MigrationLevel, CoreError> {
        self.project_levels
            .get(project_name)
            .map(|opt_in| opt_in.level)
            .ok_or_else(|| CoreError::ProjectNotFound(project_name.to_string()))
    }

    /// Get project type based on migration level
    pub fn get_project_type(&self, project_name: &str) -> Result<ProjectType, CoreError> {
        let level = self.get_level(project_name)?;
        Ok(if level == MigrationLevel::Unmanaged {
            ProjectType::Unmanaged
        } else {
            ProjectType::Managed
        })
    }

    /// Update migration level for a project
    pub fn update_level(
        &mut self,
        project_name: &str,
        new_level: MigrationLevel,
    ) -> Result<(), CoreError> {
        if let Some(opt_in) = self.project_levels.get_mut(project_name) {
            opt_in.level = new_level;
            opt_in.level_set_at = chrono::Utc::now().to_rfc3339();
            opt_in.enabled_features = FeatureOptIn::features_for_level(new_level);
            Ok(())
        } else {
            Err(CoreError::ProjectNotFound(project_name.to_string()))
        }
    }

    /// Check if a feature is enabled for a project
    pub fn is_feature_enabled(&self, project_name: &str, feature: &str) -> Result<bool, CoreError> {
        self.project_levels
            .get(project_name)
            .map(|opt_in| opt_in.is_feature_enabled(feature))
            .ok_or_else(|| CoreError::ProjectNotFound(project_name.to_string()))
    }

    /// Disable a feature for a project
    pub fn disable_feature(&mut self, project_name: &str, feature: &str) -> Result<(), CoreError> {
        if let Some(opt_in) = self.project_levels.get_mut(project_name) {
            opt_in.disable_feature(feature);
            Ok(())
        } else {
            Err(CoreError::ProjectNotFound(project_name.to_string()))
        }
    }

    /// Enable a feature for a project
    pub fn enable_feature(&mut self, project_name: &str, feature: &str) -> Result<(), CoreError> {
        if let Some(opt_in) = self.project_levels.get_mut(project_name) {
            opt_in.enable_feature(feature);
            Ok(())
        } else {
            Err(CoreError::ProjectNotFound(project_name.to_string()))
        }
    }

    /// Get all projects at a specific level
    pub fn get_projects_at_level(&self, level: MigrationLevel) -> Vec<String> {
        self.project_levels
            .iter()
            .filter(|(_, opt_in)| opt_in.level == level)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Get adoption statistics
    pub fn get_adoption_stats(&self) -> AdoptionStats {
        let mut stats = AdoptionStats::default();
        for opt_in in self.project_levels.values() {
            match opt_in.level {
                MigrationLevel::Unmanaged => stats.unmanaged_count += 1,
                MigrationLevel::Metadata => stats.metadata_count += 1,
                MigrationLevel::Generation => stats.generation_count += 1,
                MigrationLevel::Automation => stats.automation_count += 1,
                MigrationLevel::Full => stats.full_count += 1,
            }
        }
        stats.total_projects = self.project_levels.len();
        stats
    }

    /// Validate project type
    pub fn validate_project_type(&self, project_name: &str) -> Result<(), CoreError> {
        if !self.project_levels.contains_key(project_name) {
            return Err(CoreError::ProjectNotFound(project_name.to_string()));
        }
        Ok(())
    }
}

impl Default for HybridModeManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Adoption statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdoptionStats {
    pub total_projects: usize,
    pub unmanaged_count: usize,
    pub metadata_count: usize,
    pub generation_count: usize,
    pub automation_count: usize,
    pub full_count: usize,
}

impl AdoptionStats {
    /// Get adoption percentage
    pub fn adoption_percentage(&self) -> f64 {
        if self.total_projects == 0 {
            0.0
        } else {
            let managed = self.total_projects - self.unmanaged_count;
            (managed as f64 / self.total_projects as f64) * 100.0
        }
    }

    /// Get average adoption level
    pub fn average_level(&self) -> f64 {
        if self.total_projects == 0 {
            0.0
        } else {
            let total_level = (self.metadata_count * 1)
                + (self.generation_count * 2)
                + (self.automation_count * 3)
                + (self.full_count * 4);
            total_level as f64 / self.total_projects as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_level_progression() {
        let mut level = MigrationLevel::Unmanaged;
        assert_eq!(level.level(), 0);
        assert_eq!(level.next(), Some(MigrationLevel::Metadata));

        level = MigrationLevel::Full;
        assert_eq!(level.level(), 4);
        assert_eq!(level.next(), None);
        assert_eq!(level.previous(), Some(MigrationLevel::Automation));
    }

    #[test]
    fn test_feature_opt_in() {
        let mut opt_in = FeatureOptIn::new(MigrationLevel::Generation);
        assert!(opt_in.is_feature_enabled("code_generation"));
        assert!(!opt_in.is_feature_enabled("workspace_learning"));

        opt_in.disable_feature("code_generation");
        assert!(!opt_in.is_feature_enabled("code_generation"));

        opt_in.enable_feature("code_generation");
        assert!(opt_in.is_feature_enabled("code_generation"));
    }

    #[test]
    fn test_hybrid_mode_manager() {
        let mut manager = HybridModeManager::new();
        manager.register_project("project-a", MigrationLevel::Unmanaged);
        manager.register_project("project-b", MigrationLevel::Generation);

        assert_eq!(
            manager.get_level("project-a").unwrap(),
            MigrationLevel::Unmanaged
        );
        assert_eq!(
            manager.get_project_type("project-a").unwrap(),
            ProjectType::Unmanaged
        );
        assert_eq!(
            manager.get_project_type("project-b").unwrap(),
            ProjectType::Managed
        );

        manager
            .update_level("project-a", MigrationLevel::Metadata)
            .unwrap();
        assert_eq!(
            manager.get_level("project-a").unwrap(),
            MigrationLevel::Metadata
        );
    }

    #[test]
    fn test_adoption_stats() {
        let mut manager = HybridModeManager::new();
        manager.register_project("project-a", MigrationLevel::Unmanaged);
        manager.register_project("project-b", MigrationLevel::Generation);
        manager.register_project("project-c", MigrationLevel::Full);

        let stats = manager.get_adoption_stats();
        assert_eq!(stats.total_projects, 3);
        assert_eq!(stats.unmanaged_count, 1);
        assert_eq!(stats.generation_count, 1);
        assert_eq!(stats.full_count, 1);
        assert!(stats.adoption_percentage() > 0.0);
    }
}
