use crate::core::error::CoreError;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Feature flag type categorization
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlagType {
    /// Hide incomplete features during development
    Release,
    /// Enable A/B testing and canary releases
    Experiment,
    /// Act as circuit breaker for infrastructure issues
    Ops,
    /// Control feature access by user/role
    Permissioning,
}

impl std::fmt::Display for FlagType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FlagType::Release => write!(f, "release"),
            FlagType::Experiment => write!(f, "experiment"),
            FlagType::Ops => write!(f, "ops"),
            FlagType::Permissioning => write!(f, "permissioning"),
        }
    }
}

/// Feature flag status in its lifecycle
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FeatureStatus {
    /// Feature is experimental and not ready for general use
    Experimental,
    /// Feature is in beta testing
    Beta,
    /// Feature is stable and ready for production
    Stable,
    /// Feature is deprecated and scheduled for removal
    Deprecated,
}

impl std::fmt::Display for FeatureStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FeatureStatus::Experimental => write!(f, "experimental"),
            FeatureStatus::Beta => write!(f, "beta"),
            FeatureStatus::Stable => write!(f, "stable"),
            FeatureStatus::Deprecated => write!(f, "deprecated"),
        }
    }
}

/// Graduation status for a feature
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GraduationStatus {
    /// Feature is not ready for graduation
    NotReady,
    /// Feature is in progress toward graduation
    InProgress,
    /// All graduation criteria are met
    Met,
    /// Feature is blocked from graduation
    Blocked(String),
}

/// Graduation progress tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraduationProgress {
    pub status: GraduationStatus,
    pub criteria_met: Vec<String>,
    pub criteria_pending: Vec<String>,
    pub notes: String,
    pub last_updated: DateTime<Utc>,
}

/// Feature flag metadata and configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlag {
    /// Unique identifier for the flag
    pub id: String,
    /// Human-readable name
    pub name: String,
    /// Description of what the feature does
    pub description: String,
    /// Type of flag (release, experiment, ops, permissioning)
    pub flag_type: FlagType,
    /// Current status in lifecycle
    pub status: FeatureStatus,
    /// When the flag was created
    pub created_at: DateTime<Utc>,
    /// Who created the flag
    pub created_by: String,
    /// Deadline for removal (for experimental flags)
    pub removal_deadline: Option<DateTime<Utc>>,
    /// Whether feature is enabled by default (opt-in vs opt-out)
    pub enabled_by_default: bool,
    /// Projects where feature is enabled
    pub enabled_for_projects: HashSet<String>,
    /// Roles that can access the feature
    pub enabled_for_roles: HashSet<String>,
    /// Graduation criteria
    pub graduation_criteria: Vec<String>,
    /// Current graduation status
    pub graduation_status: GraduationStatus,
    /// Notes on graduation progress
    pub graduation_notes: String,
    /// Number of times feature has been checked
    pub usage_count: u64,
    /// Last time feature was used
    pub last_used: Option<DateTime<Utc>>,
    /// Projects currently using this feature
    pub projects_using: HashSet<String>,
    /// Other flags this flag depends on
    pub depends_on: HashSet<String>,
    /// Flags blocked by this flag
    pub blocks: HashSet<String>,
}

impl FeatureFlag {
    /// Create a new experimental feature flag
    pub fn new_experimental(
        name: String,
        description: String,
        created_by: String,
        removal_deadline: DateTime<Utc>,
    ) -> Self {
        let id = format!("flag_{}", uuid::Uuid::new_v4());

        Self {
            id,
            name,
            description,
            flag_type: FlagType::Release,
            status: FeatureStatus::Experimental,
            created_at: Utc::now(),
            created_by,
            removal_deadline: Some(removal_deadline),
            enabled_by_default: false,
            enabled_for_projects: HashSet::new(),
            enabled_for_roles: HashSet::new(),
            graduation_criteria: vec![
                "Feature is stable".to_string(),
                "No critical bugs".to_string(),
                "Performance acceptable".to_string(),
            ],
            graduation_status: GraduationStatus::NotReady,
            graduation_notes: String::new(),
            usage_count: 0,
            last_used: None,
            projects_using: HashSet::new(),
            depends_on: HashSet::new(),
            blocks: HashSet::new(),
        }
    }

    /// Check if feature is enabled for a specific project and role
    pub fn is_enabled_for(&self, project_id: &str, role: &str) -> bool {
        // If feature is deprecated, it's not enabled
        if self.status == FeatureStatus::Deprecated {
            return false;
        }

        // Check role-based access
        if !self.enabled_for_roles.is_empty() && !self.enabled_for_roles.contains(role) {
            return false;
        }

        // Check project-specific access
        if self.enabled_for_projects.is_empty() {
            // If no specific projects, use default
            self.enabled_by_default
        } else {
            // If specific projects, check if this project is in the list
            self.enabled_for_projects.contains(project_id)
        }
    }

    /// Check if feature is unused (no usage in specified days)
    pub fn is_unused_for_days(&self, days: u64) -> bool {
        if let Some(last_used) = self.last_used {
            let duration = Utc::now().signed_duration_since(last_used);
            duration.num_days() as u64 >= days
        } else {
            // Never used
            let duration = Utc::now().signed_duration_since(self.created_at);
            duration.num_days() as u64 >= days
        }
    }

    /// Check if removal deadline has passed
    pub fn is_past_removal_deadline(&self) -> bool {
        if let Some(deadline) = self.removal_deadline {
            Utc::now() > deadline
        } else {
            false
        }
    }

    /// Update usage metrics
    pub fn record_usage(&mut self) {
        self.usage_count += 1;
        self.last_used = Some(Utc::now());
    }

    /// Record project using this feature
    pub fn record_project_usage(&mut self, project_id: String) {
        self.projects_using.insert(project_id);
    }
}

/// Feature flag manager
pub struct FeatureFlagManager {
    flags: HashMap<String, FeatureFlag>,
}

impl FeatureFlagManager {
    /// Create a new feature flag manager
    pub fn new() -> Self {
        Self {
            flags: HashMap::new(),
        }
    }

    /// Create a new feature flag
    pub fn create_flag(&mut self, flag: FeatureFlag) -> Result<(), CoreError> {
        if self.flags.contains_key(&flag.id) {
            return Err(CoreError::Internal(format!(
                "Feature flag '{}' already exists",
                flag.id
            )));
        }

        self.flags.insert(flag.id.clone(), flag);
        Ok(())
    }

    /// Get a feature flag by name
    pub fn get_flag(&self, name: &str) -> Option<&FeatureFlag> {
        self.flags.values().find(|f| f.name == name)
    }

    /// Get a feature flag by ID
    pub fn get_flag_by_id(&self, id: &str) -> Option<&FeatureFlag> {
        self.flags.get(id)
    }

    /// Get mutable reference to a feature flag
    pub fn get_flag_mut(&mut self, name: &str) -> Option<&mut FeatureFlag> {
        self.flags.values_mut().find(|f| f.name == name)
    }

    /// Check if a feature is enabled for a project and role
    pub fn is_feature_enabled(
        &mut self,
        flag_name: &str,
        project_id: &str,
        role: &str,
    ) -> Result<bool, CoreError> {
        // Record usage first
        if let Some(flag_mut) = self.get_flag_mut(flag_name) {
            flag_mut.record_usage();
            flag_mut.record_project_usage(project_id.to_string());
        }

        // Then check if enabled
        let flag = self.get_flag(flag_name).ok_or_else(|| {
            CoreError::Internal(format!("Feature flag '{}' not found", flag_name))
        })?;

        Ok(flag.is_enabled_for(project_id, role))
    }

    /// List all experimental features
    pub fn list_experimental_features(&self) -> Vec<&FeatureFlag> {
        self.flags
            .values()
            .filter(|f| f.status == FeatureStatus::Experimental)
            .collect()
    }

    /// List all features
    pub fn list_all_features(&self) -> Vec<&FeatureFlag> {
        self.flags.values().collect()
    }

    /// Update feature status
    pub fn update_feature_status(
        &mut self,
        flag_name: &str,
        new_status: FeatureStatus,
    ) -> Result<(), CoreError> {
        let flag = self.get_flag_mut(flag_name).ok_or_else(|| {
            CoreError::Internal(format!("Feature flag '{}' not found", flag_name))
        })?;

        flag.status = new_status;
        Ok(())
    }

    /// Enable feature for specific projects
    pub fn set_feature_for_projects(
        &mut self,
        flag_name: &str,
        project_ids: Vec<String>,
        enabled: bool,
    ) -> Result<(), CoreError> {
        let flag = self.get_flag_mut(flag_name).ok_or_else(|| {
            CoreError::Internal(format!("Feature flag '{}' not found", flag_name))
        })?;

        if enabled {
            for project_id in project_ids {
                flag.enabled_for_projects.insert(project_id);
            }
        } else {
            for project_id in project_ids {
                flag.enabled_for_projects.remove(&project_id);
            }
        }

        Ok(())
    }

    /// Enable feature for specific roles
    pub fn set_feature_for_roles(
        &mut self,
        flag_name: &str,
        roles: Vec<String>,
        enabled: bool,
    ) -> Result<(), CoreError> {
        let flag = self.get_flag_mut(flag_name).ok_or_else(|| {
            CoreError::Internal(format!("Feature flag '{}' not found", flag_name))
        })?;

        if enabled {
            for role in roles {
                flag.enabled_for_roles.insert(role);
            }
        } else {
            for role in roles {
                flag.enabled_for_roles.remove(&role);
            }
        }

        Ok(())
    }

    /// Evaluate graduation criteria
    pub fn evaluate_graduation_criteria(
        &self,
        flag_name: &str,
    ) -> Result<GraduationProgress, CoreError> {
        let flag = self.get_flag(flag_name).ok_or_else(|| {
            CoreError::Internal(format!("Feature flag '{}' not found", flag_name))
        })?;

        // For now, all criteria are pending (would be evaluated based on metrics in real implementation)
        let criteria_met = vec![];
        let criteria_pending = flag.graduation_criteria.clone();

        let status = if criteria_pending.is_empty() {
            GraduationStatus::Met
        } else {
            GraduationStatus::InProgress
        };

        Ok(GraduationProgress {
            status,
            criteria_met,
            criteria_pending,
            notes: flag.graduation_notes.clone(),
            last_updated: Utc::now(),
        })
    }

    /// Graduate a feature from experimental to stable
    pub fn graduate_feature(
        &mut self,
        flag_name: &str,
        remove_flag: bool,
    ) -> Result<(), CoreError> {
        if remove_flag {
            // Remove the flag entirely - find it first
            let flag_id = self
                .get_flag(flag_name)
                .ok_or_else(|| {
                    CoreError::Internal(format!("Feature flag '{}' not found", flag_name))
                })?
                .id
                .clone();
            self.flags.remove(&flag_id);
        } else {
            // Graduate to stable
            let flag = self.get_flag_mut(flag_name).ok_or_else(|| {
                CoreError::Internal(format!("Feature flag '{}' not found", flag_name))
            })?;
            flag.status = FeatureStatus::Stable;
            flag.enabled_by_default = true;
        }

        Ok(())
    }

    /// Retire a feature flag
    pub fn retire_feature_flag(&mut self, flag_name: &str) -> Result<(), CoreError> {
        let flag = self.get_flag_mut(flag_name).ok_or_else(|| {
            CoreError::Internal(format!("Feature flag '{}' not found", flag_name))
        })?;

        flag.status = FeatureStatus::Deprecated;
        Ok(())
    }

    /// Get unused flags (no usage in 30+ days)
    pub fn get_unused_flags(&self, days: u64) -> Vec<&FeatureFlag> {
        self.flags
            .values()
            .filter(|f| f.is_unused_for_days(days))
            .collect()
    }

    /// Get flags past removal deadline
    pub fn get_past_deadline_flags(&self) -> Vec<&FeatureFlag> {
        self.flags
            .values()
            .filter(|f| f.is_past_removal_deadline())
            .collect()
    }

    /// Validate flag dependencies
    pub fn validate_dependencies(&self, flag_name: &str) -> Result<(), CoreError> {
        let flag = self.get_flag(flag_name).ok_or_else(|| {
            CoreError::Internal(format!("Feature flag '{}' not found", flag_name))
        })?;

        // Check that all dependencies exist
        for dep_id in &flag.depends_on {
            if !self.flags.contains_key(dep_id) {
                return Err(CoreError::Internal(format!(
                    "Dependency '{}' not found",
                    dep_id
                )));
            }
        }

        // Check for circular dependencies
        self.check_circular_dependencies(flag_name)?;

        Ok(())
    }

    /// Check for circular dependencies
    fn check_circular_dependencies(&self, flag_name: &str) -> Result<(), CoreError> {
        let flag = self.get_flag(flag_name).ok_or_else(|| {
            CoreError::Internal(format!("Feature flag '{}' not found", flag_name))
        })?;

        let mut visited = HashSet::new();
        let mut rec_stack = HashSet::new();

        self.has_cycle(&flag.id, &mut visited, &mut rec_stack)?;

        Ok(())
    }

    /// DFS to detect cycles in dependency graph
    fn has_cycle(
        &self,
        flag_id: &str,
        visited: &mut HashSet<String>,
        rec_stack: &mut HashSet<String>,
    ) -> Result<(), CoreError> {
        visited.insert(flag_id.to_string());
        rec_stack.insert(flag_id.to_string());

        if let Some(flag) = self.flags.get(flag_id) {
            for dep_id in &flag.depends_on {
                if !visited.contains(dep_id) {
                    self.has_cycle(dep_id, visited, rec_stack)?;
                } else if rec_stack.contains(dep_id) {
                    return Err(CoreError::Internal(
                        "Circular dependency detected in feature flags".to_string(),
                    ));
                }
            }
        }

        rec_stack.remove(flag_id);
        Ok(())
    }
}

impl Default for FeatureFlagManager {
    fn default() -> Self {
        Self::new()
    }
}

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
        let mut flag = FeatureFlag::new_experimental(
            "test_feature".to_string(),
            "A test feature".to_string(),
            "developer".to_string(),
            Utc::now() - chrono::Duration::days(1), // Deadline in the past
        );

        assert!(flag.is_past_removal_deadline());
    }
}
