//! Project lifecycle manager
//!
//! Manages project lifecycle state transitions and enforces state-based
//! action restrictions. Integrates with project metadata store.
//!
//! Implements Requirements 53 (Project Lifecycle Management) and
//! 97 (Project Lifecycle Enforcement).

use crate::metadata::error::{MetadataError, MetadataResult};
use crate::metadata::project_lifecycle::{ProjectLifecycle, ProjectState, LifecycleValidator};
use std::collections::HashMap;
use parking_lot::RwLock;
use std::sync::Arc;

/// Project lifecycle manager
pub struct ProjectLifecycleManager {
    /// Lifecycle state for each project
    lifecycles: Arc<RwLock<HashMap<String, ProjectLifecycle>>>,
}

impl ProjectLifecycleManager {
    /// Create a new project lifecycle manager
    pub fn new() -> Self {
        ProjectLifecycleManager {
            lifecycles: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Initialize lifecycle for a new project
    pub fn initialize_project(&self, project_id: impl Into<String>) -> MetadataResult<()> {
        let project_id = project_id.into();
        let mut lifecycles = self.lifecycles.write();

        if lifecycles.contains_key(&project_id) {
            return Err(MetadataError::invalid(format!(
                "Project {} already has a lifecycle",
                project_id
            )));
        }

        lifecycles.insert(project_id.clone(), ProjectLifecycle::new(project_id));
        Ok(())
    }

    /// Get the current state of a project
    pub fn get_state(&self, project_id: &str) -> MetadataResult<ProjectState> {
        let lifecycles = self.lifecycles.read();
        lifecycles
            .get(project_id)
            .map(|l| l.current_state())
            .ok_or_else(|| MetadataError::not_found(format!("Project {} not found", project_id)))
    }

    /// Transition project from Creation to Active
    pub fn activate_project(
        &self,
        project_id: &str,
        metadata_complete: bool,
        triggered_by: impl Into<String>,
    ) -> MetadataResult<()> {
        // Validate preconditions
        LifecycleValidator::validate_creation_to_active(metadata_complete)?;

        // Perform transition
        self.transition_project(
            project_id,
            ProjectState::Active,
            "Metadata complete, project activated",
            triggered_by,
        )
    }

    /// Transition project from Active to Evolution
    pub fn enter_evolution(
        &self,
        project_id: &str,
        workspace_in_evolution: bool,
        triggered_by: impl Into<String>,
    ) -> MetadataResult<()> {
        // Validate preconditions
        LifecycleValidator::validate_active_to_evolution(workspace_in_evolution)?;

        // Perform transition
        self.transition_project(
            project_id,
            ProjectState::Evolution,
            "Workspace entered evolution mode",
            triggered_by,
        )
    }

    /// Transition project from Evolution to Active
    pub fn exit_evolution(
        &self,
        project_id: &str,
        evolution_complete: bool,
        triggered_by: impl Into<String>,
    ) -> MetadataResult<()> {
        // Validate preconditions
        LifecycleValidator::validate_evolution_to_active(evolution_complete)?;

        // Perform transition
        self.transition_project(
            project_id,
            ProjectState::Active,
            "Evolution cycle complete",
            triggered_by,
        )
    }

    /// Transition project from Active to Archived
    pub fn archive_project(
        &self,
        project_id: &str,
        force: bool,
        triggered_by: impl Into<String>,
    ) -> MetadataResult<()> {
        // Validate preconditions
        LifecycleValidator::validate_active_to_archived(force)?;

        // Perform transition
        self.transition_project(
            project_id,
            ProjectState::Archived,
            "Project archived",
            triggered_by,
        )
    }

    /// Generic state transition with validation
    pub fn transition_project(
        &self,
        project_id: &str,
        new_state: ProjectState,
        reason: impl Into<String>,
        triggered_by: impl Into<String>,
    ) -> MetadataResult<()> {
        let mut lifecycles = self.lifecycles.write();

        let lifecycle = lifecycles
            .get_mut(project_id)
            .ok_or_else(|| MetadataError::not_found(format!("Project {} not found", project_id)))?;

        lifecycle.transition_to(new_state, reason, triggered_by)?;
        Ok(())
    }

    /// Check if project allows code generation
    pub fn allows_generation(&self, project_id: &str) -> MetadataResult<bool> {
        let state = self.get_state(project_id)?;
        Ok(state.allows_generation())
    }

    /// Check if project allows entity addition
    pub fn allows_entity_addition(&self, project_id: &str) -> MetadataResult<bool> {
        let state = self.get_state(project_id)?;
        Ok(state.allows_entity_addition())
    }

    /// Check if project allows metadata modification
    pub fn allows_metadata_modification(&self, project_id: &str) -> MetadataResult<bool> {
        let state = self.get_state(project_id)?;
        Ok(state.allows_metadata_modification())
    }

    /// Check if project allows consistency enforcement
    pub fn allows_consistency_enforcement(&self, project_id: &str) -> MetadataResult<bool> {
        let state = self.get_state(project_id)?;
        Ok(state.allows_consistency_enforcement())
    }

    /// Get valid next states for a project
    pub fn get_valid_next_states(&self, project_id: &str) -> MetadataResult<Vec<ProjectState>> {
        let lifecycles = self.lifecycles.read();
        lifecycles
            .get(project_id)
            .map(|l| l.valid_next_states())
            .ok_or_else(|| MetadataError::not_found(format!("Project {} not found", project_id)))
    }

    /// Get state history for a project
    pub fn get_state_history(&self, project_id: &str) -> MetadataResult<Vec<String>> {
        let lifecycles = self.lifecycles.read();
        let lifecycle = lifecycles
            .get(project_id)
            .ok_or_else(|| MetadataError::not_found(format!("Project {} not found", project_id)))?;

        let history = lifecycle
            .history()
            .iter()
            .map(|t| {
                format!(
                    "{} -> {} ({}): {}",
                    t.from_state, t.to_state, t.timestamp, t.reason
                )
            })
            .collect();

        Ok(history)
    }

    /// Get lifecycle for a project
    pub fn get_lifecycle(&self, project_id: &str) -> MetadataResult<ProjectLifecycle> {
        let lifecycles = self.lifecycles.read();
        lifecycles
            .get(project_id)
            .cloned()
            .ok_or_else(|| MetadataError::not_found(format!("Project {} not found", project_id)))
    }

    /// Validate that an operation is allowed in current state
    pub fn validate_operation(
        &self,
        project_id: &str,
        operation: &str,
    ) -> MetadataResult<()> {
        let state = self.get_state(project_id)?;

        match operation {
            "generate" => {
                if !state.allows_generation() {
                    return Err(MetadataError::invalid(format!(
                        "Code generation not allowed in {} state",
                        state
                    )));
                }
            }
            "add_entity" => {
                if !state.allows_entity_addition() {
                    return Err(MetadataError::invalid(format!(
                        "Entity addition not allowed in {} state",
                        state
                    )));
                }
            }
            "modify_metadata" => {
                if !state.allows_metadata_modification() {
                    return Err(MetadataError::invalid(format!(
                        "Metadata modification not allowed in {} state",
                        state
                    )));
                }
            }
            "enforce_consistency" => {
                if !state.allows_consistency_enforcement() {
                    return Err(MetadataError::invalid(format!(
                        "Consistency enforcement not allowed in {} state",
                        state
                    )));
                }
            }
            _ => {
                return Err(MetadataError::invalid(format!(
                    "Unknown operation: {}",
                    operation
                )));
            }
        }

        Ok(())
    }
}

impl Default for ProjectLifecycleManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialize_project() {
        let manager = ProjectLifecycleManager::new();
        assert!(manager.initialize_project("test-project").is_ok());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Creation
        );
    }

    #[test]
    fn test_initialize_duplicate_project() {
        let manager = ProjectLifecycleManager::new();
        assert!(manager.initialize_project("test-project").is_ok());
        assert!(manager.initialize_project("test-project").is_err());
    }

    #[test]
    fn test_activate_project() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        assert!(manager
            .activate_project("test-project", true, "user")
            .is_ok());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Active
        );
    }

    #[test]
    fn test_activate_project_incomplete_metadata() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        assert!(manager
            .activate_project("test-project", false, "user")
            .is_err());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Creation
        );
    }

    #[test]
    fn test_enter_evolution() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();
        manager
            .activate_project("test-project", true, "user")
            .unwrap();

        assert!(manager
            .enter_evolution("test-project", true, "system")
            .is_ok());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Evolution
        );
    }

    #[test]
    fn test_exit_evolution() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();
        manager
            .activate_project("test-project", true, "user")
            .unwrap();
        manager
            .enter_evolution("test-project", true, "system")
            .unwrap();

        assert!(manager
            .exit_evolution("test-project", true, "system")
            .is_ok());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Active
        );
    }

    #[test]
    fn test_archive_project() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();
        manager
            .activate_project("test-project", true, "user")
            .unwrap();

        assert!(manager
            .archive_project("test-project", true, "admin")
            .is_ok());
        assert_eq!(
            manager.get_state("test-project").unwrap(),
            ProjectState::Archived
        );
    }

    #[test]
    fn test_allows_generation() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        assert!(!manager.allows_generation("test-project").unwrap());

        manager
            .activate_project("test-project", true, "user")
            .unwrap();
        assert!(manager.allows_generation("test-project").unwrap());

        manager
            .enter_evolution("test-project", true, "system")
            .unwrap();
        assert!(!manager.allows_generation("test-project").unwrap());
    }

    #[test]
    fn test_allows_entity_addition() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        assert!(manager.allows_entity_addition("test-project").unwrap());

        manager
            .activate_project("test-project", true, "user")
            .unwrap();
        assert!(manager.allows_entity_addition("test-project").unwrap());

        manager
            .enter_evolution("test-project", true, "system")
            .unwrap();
        assert!(!manager.allows_entity_addition("test-project").unwrap());
    }

    #[test]
    fn test_validate_operation() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        // In Creation state
        assert!(manager
            .validate_operation("test-project", "generate")
            .is_err());
        assert!(manager
            .validate_operation("test-project", "add_entity")
            .is_ok());

        // Activate project
        manager
            .activate_project("test-project", true, "user")
            .unwrap();

        // In Active state
        assert!(manager
            .validate_operation("test-project", "generate")
            .is_ok());
        assert!(manager
            .validate_operation("test-project", "add_entity")
            .is_ok());

        // Enter evolution
        manager
            .enter_evolution("test-project", true, "system")
            .unwrap();

        // In Evolution state
        assert!(manager
            .validate_operation("test-project", "generate")
            .is_err());
        assert!(manager
            .validate_operation("test-project", "add_entity")
            .is_err());
    }

    #[test]
    fn test_get_valid_next_states() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();

        let next_states = manager.get_valid_next_states("test-project").unwrap();
        assert_eq!(next_states, vec![ProjectState::Active]);

        manager
            .activate_project("test-project", true, "user")
            .unwrap();

        let next_states = manager.get_valid_next_states("test-project").unwrap();
        assert!(next_states.contains(&ProjectState::Evolution));
        assert!(next_states.contains(&ProjectState::Archived));
    }

    #[test]
    fn test_get_state_history() {
        let manager = ProjectLifecycleManager::new();
        manager.initialize_project("test-project").unwrap();
        manager
            .activate_project("test-project", true, "user")
            .unwrap();
        manager
            .enter_evolution("test-project", true, "system")
            .unwrap();

        let history = manager.get_state_history("test-project").unwrap();
        assert_eq!(history.len(), 2);
    }
}
