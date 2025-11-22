//! Resource updater for boilerplates, templates, and standards
//!
//! This module provides functionality to update boilerplates, templates, and standards
//! in workspace storage when improvements are applied.

use crate::infrastructure::learning::improvement_proposals::{
    ImprovementProposalResult, ResourceType, StorageIntegration,
};
use std::path::PathBuf;

/// Result of a resource update operation
#[derive(Debug, Clone)]
pub struct UpdateResult {
    /// Path to the updated resource
    pub path: String,
    /// Type of resource
    pub resource_type: ResourceType,
    /// Whether the update was successful
    pub success: bool,
    /// Path to backup (if created)
    pub backup_path: Option<PathBuf>,
    /// Error message (if any)
    pub error: Option<String>,
}

impl UpdateResult {
    /// Create a successful update result
    pub fn success(
        path: String,
        resource_type: ResourceType,
        backup_path: Option<PathBuf>,
    ) -> Self {
        Self {
            path,
            resource_type,
            success: true,
            backup_path,
            error: None,
        }
    }

    /// Create a failed update result
    pub fn failure(path: String, resource_type: ResourceType, error: String) -> Self {
        Self {
            path,
            resource_type,
            success: false,
            backup_path: None,
            error: Some(error),
        }
    }
}

/// Resource updater for updating boilerplates, templates, and standards
pub trait ResourceUpdater: Send + Sync {
    /// Update a boilerplate resource
    fn update_boilerplate(
        &self,
        path: &str,
        content: &str,
        create_backup: bool,
    ) -> ImprovementProposalResult<UpdateResult>;

    /// Update a template resource
    fn update_template(
        &self,
        path: &str,
        content: &str,
        create_backup: bool,
    ) -> ImprovementProposalResult<UpdateResult>;

    /// Update a standard resource
    fn update_standard(
        &self,
        path: &str,
        content: &str,
        create_backup: bool,
    ) -> ImprovementProposalResult<UpdateResult>;

    /// Update multiple resources
    fn update_resources(
        &self,
        updates: Vec<(String, String, ResourceType)>,
        create_backups: bool,
    ) -> ImprovementProposalResult<Vec<UpdateResult>>;

    /// Rollback a resource to a backup
    fn rollback_resource(
        &self,
        path: &str,
        backup_path: &PathBuf,
        resource_type: ResourceType,
    ) -> ImprovementProposalResult<UpdateResult>;
}

/// Default implementation of resource updater
pub struct DefaultResourceUpdater {
    storage: Box<dyn StorageIntegration>,
}

impl DefaultResourceUpdater {
    /// Create a new resource updater
    pub fn new(storage: Box<dyn StorageIntegration>) -> Self {
        Self { storage }
    }

    /// Update a resource with optional backup
    fn update_with_backup(
        &self,
        path: &str,
        resource_type: ResourceType,
        content: &str,
        create_backup: bool,
    ) -> ImprovementProposalResult<UpdateResult> {
        // Create backup if requested
        let backup_path = if create_backup {
            match self.storage.create_backup(path, resource_type) {
                Ok(backup) => Some(backup),
                Err(e) => {
                    return Ok(UpdateResult::failure(
                        path.to_string(),
                        resource_type,
                        format!("Failed to create backup: {}", e),
                    ))
                }
            }
        } else {
            None
        };

        // Update the resource
        match self.storage.update_resource(path, resource_type, content) {
            Ok(()) => Ok(UpdateResult::success(
                path.to_string(),
                resource_type,
                backup_path,
            )),
            Err(e) => {
                // If update failed and we have a backup, try to restore it
                if let Some(backup) = &backup_path {
                    let _ = self
                        .storage
                        .restore_from_backup(path, backup, resource_type);
                }
                Ok(UpdateResult::failure(
                    path.to_string(),
                    resource_type,
                    format!("Failed to update resource: {}", e),
                ))
            }
        }
    }
}

impl ResourceUpdater for DefaultResourceUpdater {
    fn update_boilerplate(
        &self,
        path: &str,
        content: &str,
        create_backup: bool,
    ) -> ImprovementProposalResult<UpdateResult> {
        self.update_with_backup(path, ResourceType::Boilerplate, content, create_backup)
    }

    fn update_template(
        &self,
        path: &str,
        content: &str,
        create_backup: bool,
    ) -> ImprovementProposalResult<UpdateResult> {
        self.update_with_backup(path, ResourceType::Template, content, create_backup)
    }

    fn update_standard(
        &self,
        path: &str,
        content: &str,
        create_backup: bool,
    ) -> ImprovementProposalResult<UpdateResult> {
        self.update_with_backup(path, ResourceType::Standard, content, create_backup)
    }

    fn update_resources(
        &self,
        updates: Vec<(String, String, ResourceType)>,
        create_backups: bool,
    ) -> ImprovementProposalResult<Vec<UpdateResult>> {
        updates
            .into_iter()
            .map(|(path, content, resource_type)| {
                self.update_with_backup(&path, resource_type, &content, create_backups)
            })
            .collect()
    }

    fn rollback_resource(
        &self,
        path: &str,
        backup_path: &PathBuf,
        resource_type: ResourceType,
    ) -> ImprovementProposalResult<UpdateResult> {
        match self
            .storage
            .restore_from_backup(path, backup_path, resource_type)
        {
            Ok(()) => Ok(UpdateResult::success(
                path.to_string(),
                resource_type,
                Some(backup_path.clone()),
            )),
            Err(e) => Ok(UpdateResult::failure(
                path.to_string(),
                resource_type,
                format!("Failed to rollback resource: {}", e),
            )),
        }
    }
}
