//! Resource updater for boilerplates, templates, and standards
//!
//! This module provides functionality to update boilerplates, templates, and standards
//! in workspace storage when improvements are applied.

use crate::learning::improvement_proposals::{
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
    pub fn success(path: String, resource_type: ResourceType, backup_path: Option<PathBuf>) -> Self {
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
                    let _ = self.storage.restore_from_backup(path, backup, resource_type);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::improvement_proposals::DefaultStorageIntegration;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_update_boilerplate() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "fn main() {}").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        let result = updater
            .update_boilerplate("test-project/main.rs", "fn main() { println!(\"Hello\"); }", false)
            .unwrap();

        assert!(result.success);
        assert_eq!(result.path, "test-project/main.rs");
        assert_eq!(result.resource_type, ResourceType::Boilerplate);

        // Verify the update
        let updated_content =
            fs::read_to_string(boilerplate_dir.join("main.rs")).unwrap();
        assert_eq!(updated_content, "fn main() { println!(\"Hello\"); }");
    }

    #[test]
    fn test_update_with_backup() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "original").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        let result = updater
            .update_boilerplate("test-project/main.rs", "updated", true)
            .unwrap();

        assert!(result.success);
        assert!(result.backup_path.is_some());

        // Verify backup exists
        let backup_path = result.backup_path.unwrap();
        assert!(backup_path.exists());
        let backup_content = fs::read_to_string(&backup_path).unwrap();
        assert_eq!(backup_content, "original");
    }

    #[test]
    fn test_update_template() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test template
        let template_dir = workspace_root.join("templates/entity");
        fs::create_dir_all(&template_dir).unwrap();
        fs::write(template_dir.join("entity.rs"), "pub struct Entity {}").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        let result = updater
            .update_template("entity/entity.rs", "pub struct Entity { id: u64 }", false)
            .unwrap();

        assert!(result.success);
        assert_eq!(result.resource_type, ResourceType::Template);
    }

    #[test]
    fn test_update_standard() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test standard
        let steering_dir = workspace_root.join(".kiro/steering");
        fs::create_dir_all(&steering_dir).unwrap();
        fs::write(steering_dir.join("rust-code-quality.md"), "# Rust Code Quality").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        let result = updater
            .update_standard("rust-code-quality.md", "# Updated Rust Code Quality", false)
            .unwrap();

        assert!(result.success);
        assert_eq!(result.resource_type, ResourceType::Standard);
    }

    #[test]
    fn test_update_multiple_resources() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplates
        let boilerplate_dir = workspace_root.join("boilerplates");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("project1.rs"), "// Project 1").unwrap();
        fs::write(boilerplate_dir.join("project2.rs"), "// Project 2").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        let updates = vec![
            ("project1.rs".to_string(), "// Updated Project 1".to_string(), ResourceType::Boilerplate),
            ("project2.rs".to_string(), "// Updated Project 2".to_string(), ResourceType::Boilerplate),
        ];

        let results = updater.update_resources(updates, false).unwrap();

        assert_eq!(results.len(), 2);
        assert!(results[0].success);
        assert!(results[1].success);
    }

    #[test]
    fn test_rollback_resource() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "original").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root.clone()));
        let updater = DefaultResourceUpdater::new(storage);

        // Update with backup
        let update_result = updater
            .update_boilerplate("test-project/main.rs", "updated", true)
            .unwrap();

        assert!(update_result.success);
        let backup_path = update_result.backup_path.unwrap();

        // Rollback
        let rollback_result = updater
            .rollback_resource("test-project/main.rs", &backup_path, ResourceType::Boilerplate)
            .unwrap();

        assert!(rollback_result.success);

        // Verify rollback
        let restored_content =
            fs::read_to_string(boilerplate_dir.join("main.rs")).unwrap();
        assert_eq!(restored_content, "original");
    }

    #[test]
    fn test_update_nonexistent_resource() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let updater = DefaultResourceUpdater::new(storage);

        let result = updater
            .update_boilerplate("nonexistent/main.rs", "content", false)
            .unwrap();

        assert!(!result.success);
        assert!(result.error.is_some());
    }
}
