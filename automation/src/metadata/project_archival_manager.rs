//! Project archival manager
//!
//! Manages project archival operations including:
//! - Archiving projects
//! - Unarchiving projects
//! - Archival metadata management
//! - Archival audit trail
//! - Preservation verification
//!
//! Integrates with ProjectLifecycleManager to enforce state transitions.

use crate::metadata::error::{MetadataError, MetadataResult};
use crate::metadata::project_archival::{ArchivalMetadata, ArchivalReason, ArchivalValidator};
use crate::metadata::project_lifecycle_manager::ProjectLifecycleManager;
use crate::metadata::project_lifecycle::ProjectState;
use std::collections::HashMap;
use parking_lot::RwLock;
use std::sync::Arc;

/// Project archival manager
pub struct ProjectArchivalManager {
    /// Archival metadata for each project
    archival_metadata: Arc<RwLock<HashMap<String, ArchivalMetadata>>>,

    /// Reference to lifecycle manager for state transitions
    lifecycle_manager: Arc<ProjectLifecycleManager>,
}

impl ProjectArchivalManager {
    /// Create a new project archival manager
    pub fn new(lifecycle_manager: Arc<ProjectLifecycleManager>) -> Self {
        ProjectArchivalManager {
            archival_metadata: Arc::new(RwLock::new(HashMap::new())),
            lifecycle_manager,
        }
    }

    /// Archive a project
    pub fn archive_project(
        &self,
        project_id: &str,
        reason: ArchivalReason,
        archived_by: impl Into<String>,
    ) -> MetadataResult<()> {
        // Validate archival reason
        ArchivalValidator::validate_archival_reason(&reason)?;

        // Check project state
        let state = self.lifecycle_manager.get_state(project_id)?;
        if state != ProjectState::Active {
            return Err(MetadataError::invalid(format!(
                "Cannot archive project: project is in {} state, must be Active",
                state
            )));
        }

        // Create archival metadata
        let archival_metadata = ArchivalMetadata::new(reason, archived_by);

        // Store archival metadata
        let mut metadata = self.archival_metadata.write();
        metadata.insert(project_id.to_string(), archival_metadata);

        // Transition project to Archived state
        self.lifecycle_manager.archive_project(
            project_id,
            true,
            "Project archived",
        )?;

        Ok(())
    }

    /// Unarchive a project
    pub fn unarchive_project(
        &self,
        project_id: &str,
        unarchived_by: impl Into<String>,
    ) -> MetadataResult<()> {
        let unarchived_by_str = unarchived_by.into();
        
        // Check if project is archived
        let state = self.lifecycle_manager.get_state(project_id)?;
        if state != ProjectState::Archived {
            return Err(MetadataError::invalid(format!(
                "Cannot unarchive project: project is in {} state, must be Archived",
                state
            )));
        }

        // Check if archival metadata exists
        let mut metadata = self.archival_metadata.write();
        if !metadata.contains_key(project_id) {
            return Err(MetadataError::not_found(format!(
                "No archival metadata found for project {}",
                project_id
            )));
        }

        // Remove archival metadata
        metadata.remove(project_id);

        // Transition project back to Active state
        self.lifecycle_manager.transition_project(
            project_id,
            ProjectState::Active,
            format!("Project unarchived by {}", unarchived_by_str),
            unarchived_by_str,
        )?;

        Ok(())
    }

    /// Get archival metadata for a project
    pub fn get_archival_metadata(&self, project_id: &str) -> MetadataResult<ArchivalMetadata> {
        let metadata = self.archival_metadata.read();
        metadata
            .get(project_id)
            .cloned()
            .ok_or_else(|| MetadataError::not_found(format!(
                "Project {} is not archived",
                project_id
            )))
    }

    /// Check if a project is archived
    pub fn is_archived(&self, project_id: &str) -> MetadataResult<bool> {
        let state = self.lifecycle_manager.get_state(project_id)?;
        Ok(state == ProjectState::Archived)
    }

    /// Update archival metadata
    pub fn update_archival_metadata(
        &self,
        project_id: &str,
        updater: impl Fn(&mut ArchivalMetadata),
    ) -> MetadataResult<()> {
        let mut metadata = self.archival_metadata.write();
        let archival = metadata
            .get_mut(project_id)
            .ok_or_else(|| MetadataError::not_found(format!(
                "Project {} is not archived",
                project_id
            )))?;

        updater(archival);
        Ok(())
    }

    /// Add related project to archival metadata
    pub fn add_related_project(
        &self,
        project_id: &str,
        related_project_id: impl Into<String>,
    ) -> MetadataResult<()> {
        let related_id_str = related_project_id.into();
        let mut metadata = self.archival_metadata.write();
        let archival = metadata
            .get_mut(project_id)
            .ok_or_else(|| MetadataError::not_found(format!(
                "Project {} is not archived",
                project_id
            )))?;
        
        archival.related_projects.push(related_id_str);
        Ok(())
    }

    /// Set archival notes
    pub fn set_archival_notes(
        &self,
        project_id: &str,
        notes: impl Into<String>,
    ) -> MetadataResult<()> {
        let notes_str = notes.into();
        let mut metadata = self.archival_metadata.write();
        let archival = metadata
            .get_mut(project_id)
            .ok_or_else(|| MetadataError::not_found(format!(
                "Project {} is not archived",
                project_id
            )))?;
        
        archival.notes = Some(notes_str);
        Ok(())
    }

    /// Get all archived projects
    pub fn get_archived_projects(&self) -> Vec<String> {
        let metadata = self.archival_metadata.read();
        metadata.keys().cloned().collect()
    }

    /// Get archival metadata for all archived projects
    pub fn get_all_archival_metadata(&self) -> Vec<(String, ArchivalMetadata)> {
        let metadata = self.archival_metadata.read();
        metadata
            .iter()
            .map(|(id, meta)| (id.clone(), meta.clone()))
            .collect()
    }

    /// Check if any archived projects are past sunset
    pub fn get_projects_past_sunset(&self) -> Vec<String> {
        let metadata = self.archival_metadata.read();
        metadata
            .iter()
            .filter(|(_, meta)| meta.is_past_sunset())
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Get projects approaching sunset
    pub fn get_projects_approaching_sunset(&self, days_threshold: i64) -> Vec<(String, i64)> {
        let metadata = self.archival_metadata.read();
        metadata
            .iter()
            .filter_map(|(id, meta)| {
                if let Some(days) = meta.days_until_sunset() {
                    if days > 0 && days <= days_threshold {
                        return Some((id.clone(), days));
                    }
                }
                None
            })
            .collect()
    }

    /// Verify preservation for a project
    pub fn verify_preservation(&self, project_id: &str) -> MetadataResult<bool> {
        self.update_archival_metadata(project_id, |metadata| {
            metadata.update_preservation_check();
        })?;

        let metadata = self.archival_metadata.read();
        Ok(metadata
            .get(project_id)
            .map(|m| m.is_data_preserved())
            .unwrap_or(false))
    }

    /// Get preservation status for a project
    pub fn get_preservation_status(&self, project_id: &str) -> MetadataResult<bool> {
        let metadata = self.archival_metadata.read();
        metadata
            .get(project_id)
            .map(|m| m.is_data_preserved())
            .ok_or_else(|| MetadataError::not_found(format!(
                "Project {} is not archived",
                project_id
            )))
    }
}

impl Default for ProjectArchivalManager {
    fn default() -> Self {
        Self::new(Arc::new(ProjectLifecycleManager::new()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (ProjectArchivalManager, String) {
        let lifecycle_manager = Arc::new(ProjectLifecycleManager::new());
        let manager = ProjectArchivalManager::new(lifecycle_manager.clone());
        let project_id = "test-project".to_string();

        // Initialize and activate project
        lifecycle_manager.initialize_project(&project_id).unwrap();
        lifecycle_manager
            .activate_project(&project_id, true, "user")
            .unwrap();

        (manager, project_id)
    }

    #[test]
    fn test_archive_project() {
        let (manager, project_id) = setup();

        let result = manager.archive_project(
            &project_id,
            ArchivalReason::NoLongerNeeded,
            "admin",
        );

        assert!(result.is_ok());
        assert!(manager.is_archived(&project_id).unwrap());
    }

    #[test]
    fn test_archive_project_invalid_state() {
        let lifecycle_manager = Arc::new(ProjectLifecycleManager::new());
        let manager = ProjectArchivalManager::new(lifecycle_manager.clone());
        let project_id = "test-project";

        // Initialize but don't activate
        lifecycle_manager.initialize_project(project_id).unwrap();

        let result = manager.archive_project(
            project_id,
            ArchivalReason::NoLongerNeeded,
            "admin",
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_get_archival_metadata() {
        let (manager, project_id) = setup();

        manager
            .archive_project(
                &project_id,
                ArchivalReason::NoLongerNeeded,
                "admin",
            )
            .unwrap();

        let metadata = manager.get_archival_metadata(&project_id).unwrap();
        assert_eq!(metadata.reason, ArchivalReason::NoLongerNeeded);
        assert_eq!(metadata.archived_by, "admin");
    }

    #[test]
    fn test_unarchive_project() {
        let (manager, project_id) = setup();

        manager
            .archive_project(
                &project_id,
                ArchivalReason::NoLongerNeeded,
                "admin",
            )
            .unwrap();

        assert!(manager.is_archived(&project_id).unwrap());

        let result = manager.unarchive_project(&project_id, "admin");
        assert!(result.is_ok());
        assert!(!manager.is_archived(&project_id).unwrap());
    }

    #[test]
    fn test_add_related_project() {
        let (manager, project_id) = setup();

        manager
            .archive_project(
                &project_id,
                ArchivalReason::NoLongerNeeded,
                "admin",
            )
            .unwrap();

        manager
            .add_related_project(&project_id, "related-project")
            .unwrap();

        let metadata = manager.get_archival_metadata(&project_id).unwrap();
        assert!(metadata.related_projects.contains(&"related-project".to_string()));
    }

    #[test]
    fn test_set_archival_notes() {
        let (manager, project_id) = setup();

        manager
            .archive_project(
                &project_id,
                ArchivalReason::NoLongerNeeded,
                "admin",
            )
            .unwrap();

        manager
            .set_archival_notes(&project_id, "This project is no longer maintained")
            .unwrap();

        let metadata = manager.get_archival_metadata(&project_id).unwrap();
        assert_eq!(
            metadata.notes,
            Some("This project is no longer maintained".to_string())
        );
    }

    #[test]
    fn test_get_archived_projects() {
        let lifecycle_manager = Arc::new(ProjectLifecycleManager::new());
        let manager = ProjectArchivalManager::new(lifecycle_manager.clone());

        // Create and archive multiple projects
        for i in 0..3 {
            let project_id = format!("project-{}", i);
            lifecycle_manager.initialize_project(&project_id).unwrap();
            lifecycle_manager
                .activate_project(&project_id, true, "user")
                .unwrap();
            manager
                .archive_project(
                    &project_id,
                    ArchivalReason::NoLongerNeeded,
                    "admin",
                )
                .unwrap();
        }

        let archived = manager.get_archived_projects();
        assert_eq!(archived.len(), 3);
    }

    #[test]
    fn test_preservation_status() {
        let (manager, project_id) = setup();

        manager
            .archive_project(
                &project_id,
                ArchivalReason::NoLongerNeeded,
                "admin",
            )
            .unwrap();

        let preserved = manager.get_preservation_status(&project_id).unwrap();
        assert!(preserved);
    }

    #[test]
    fn test_projects_approaching_sunset() {
        let (manager, project_id) = setup();

        manager
            .archive_project(
                &project_id,
                ArchivalReason::NoLongerNeeded,
                "admin",
            )
            .unwrap();

        // Set sunset date to 10 days from now
        let sunset = chrono::Utc::now() + chrono::Duration::days(10);
        manager
            .update_archival_metadata(&project_id, |metadata| {
                metadata.sunset_date = Some(sunset);
            })
            .unwrap();

        let approaching = manager.get_projects_approaching_sunset(15);
        assert_eq!(approaching.len(), 1);
        assert_eq!(approaching[0].0, project_id);
    }
}

