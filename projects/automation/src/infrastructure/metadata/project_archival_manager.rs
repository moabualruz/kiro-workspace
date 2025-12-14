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

use crate::infrastructure::metadata::error::{MetadataError, MetadataResult};
use crate::infrastructure::metadata::project_archival::{
    ArchivalMetadata, ArchivalReason, ArchivalValidator,
};
use crate::infrastructure::metadata::project_lifecycle::ProjectState;
use crate::infrastructure::metadata::project_lifecycle_manager::ProjectLifecycleManager;
use parking_lot::RwLock;
use std::collections::HashMap;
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
        self.lifecycle_manager
            .archive_project(project_id, true, "Project archived")?;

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
        metadata.get(project_id).cloned().ok_or_else(|| {
            MetadataError::not_found(format!("Project {} is not archived", project_id))
        })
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
        let archival = metadata.get_mut(project_id).ok_or_else(|| {
            MetadataError::not_found(format!("Project {} is not archived", project_id))
        })?;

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
        let archival = metadata.get_mut(project_id).ok_or_else(|| {
            MetadataError::not_found(format!("Project {} is not archived", project_id))
        })?;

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
        let archival = metadata.get_mut(project_id).ok_or_else(|| {
            MetadataError::not_found(format!("Project {} is not archived", project_id))
        })?;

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
            .map(|(id, meta)| (id.to_string(), meta.clone()))
            .collect()
    }

    /// Check if any archived projects are past sunset
    pub fn get_projects_past_sunset(&self) -> Vec<String> {
        let metadata = self.archival_metadata.read();
        metadata
            .iter()
            .filter(|(_, meta)| meta.is_past_sunset())
            .map(|(id, _)| id)
            .cloned()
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
            .ok_or_else(|| {
                MetadataError::not_found(format!("Project {} is not archived", project_id))
            })
    }
}

impl Default for ProjectArchivalManager {
    fn default() -> Self {
        Self::new(Arc::new(ProjectLifecycleManager::new()))
    }
}
