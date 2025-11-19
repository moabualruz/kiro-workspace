//! Storage integration for boilerplates, templates, and standards
//!
//! This module provides the interface and implementation for loading and updating
//! boilerplates, templates, and standards in the workspace storage.

use crate::learning::improvement_proposals::{
    ImprovementProposalError, ResourceType,
};
use std::path::{Path, PathBuf};

/// Result type for storage operations
pub type StorageResult<T> = Result<T, StorageError>;

/// Storage-related errors
#[derive(Debug, Clone)]
pub enum StorageError {
    /// Resource not found
    ResourceNotFound(String),
    /// Failed to read resource
    ReadFailed(String),
    /// Failed to write resource
    WriteFailed(String),
    /// Invalid resource path
    InvalidPath(String),
    /// Resource already exists
    ResourceExists(String),
    /// Permission denied
    PermissionDenied(String),
}

impl std::fmt::Display for StorageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StorageError::ResourceNotFound(msg) => write!(f, "Resource not found: {}", msg),
            StorageError::ReadFailed(msg) => write!(f, "Failed to read resource: {}", msg),
            StorageError::WriteFailed(msg) => write!(f, "Failed to write resource: {}", msg),
            StorageError::InvalidPath(msg) => write!(f, "Invalid resource path: {}", msg),
            StorageError::ResourceExists(msg) => write!(f, "Resource already exists: {}", msg),
            StorageError::PermissionDenied(msg) => write!(f, "Permission denied: {}", msg),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<StorageError> for ImprovementProposalError {
    fn from(err: StorageError) -> Self {
        ImprovementProposalError::ApplicationError(err.to_string())
    }
}

/// Metadata about a stored resource
#[derive(Debug, Clone)]
pub struct ResourceMetadata {
    /// Path to the resource
    pub path: PathBuf,
    /// Type of resource
    pub resource_type: ResourceType,
    /// Size in bytes
    pub size: u64,
    /// Last modified timestamp
    pub last_modified: std::time::SystemTime,
    /// Whether the resource is read-only
    pub read_only: bool,
}

/// Trait for storage operations on boilerplates, templates, and standards
pub trait StorageIntegration: Send + Sync {
    /// Load a resource from storage
    ///
    /// # Arguments
    /// * `resource_path` - Path to the resource (relative to workspace root)
    /// * `resource_type` - Type of resource being loaded
    ///
    /// # Returns
    /// The content of the resource as a string
    fn load_resource(
        &self,
        resource_path: &str,
        resource_type: ResourceType,
    ) -> StorageResult<String>;

    /// Update a resource in storage
    ///
    /// # Arguments
    /// * `resource_path` - Path to the resource (relative to workspace root)
    /// * `resource_type` - Type of resource being updated
    /// * `content` - New content for the resource
    ///
    /// # Returns
    /// Success or error
    fn update_resource(
        &self,
        resource_path: &str,
        resource_type: ResourceType,
        content: &str,
    ) -> StorageResult<()>;

    /// Get metadata about a resource
    ///
    /// # Arguments
    /// * `resource_path` - Path to the resource (relative to workspace root)
    /// * `resource_type` - Type of resource
    ///
    /// # Returns
    /// Metadata about the resource
    fn get_resource_metadata(
        &self,
        resource_path: &str,
        resource_type: ResourceType,
    ) -> StorageResult<ResourceMetadata>;

    /// Check if a resource exists
    ///
    /// # Arguments
    /// * `resource_path` - Path to the resource (relative to workspace root)
    /// * `resource_type` - Type of resource
    ///
    /// # Returns
    /// True if the resource exists, false otherwise
    fn resource_exists(
        &self,
        resource_path: &str,
        resource_type: ResourceType,
    ) -> StorageResult<bool>;

    /// Create a backup of a resource before modification
    ///
    /// # Arguments
    /// * `resource_path` - Path to the resource (relative to workspace root)
    /// * `resource_type` - Type of resource
    ///
    /// # Returns
    /// Path to the backup file
    fn create_backup(
        &self,
        resource_path: &str,
        resource_type: ResourceType,
    ) -> StorageResult<PathBuf>;

    /// Restore a resource from a backup
    ///
    /// # Arguments
    /// * `resource_path` - Path to the resource (relative to workspace root)
    /// * `backup_path` - Path to the backup file
    /// * `resource_type` - Type of resource
    ///
    /// # Returns
    /// Success or error
    fn restore_from_backup(
        &self,
        resource_path: &str,
        backup_path: &Path,
        resource_type: ResourceType,
    ) -> StorageResult<()>;
}

/// Default implementation of storage integration using the filesystem
pub struct DefaultStorageIntegration {
    /// Root directory for workspace storage
    workspace_root: PathBuf,
}

impl DefaultStorageIntegration {
    /// Create a new storage integration instance
    pub fn new(workspace_root: PathBuf) -> Self {
        Self { workspace_root }
    }

    /// Get the base directory for a resource type
    fn get_base_dir(&self, resource_type: ResourceType) -> PathBuf {
        match resource_type {
            ResourceType::Boilerplate => self.workspace_root.join("boilerplates"),
            ResourceType::Template => self.workspace_root.join("templates"),
            ResourceType::Standard => self.workspace_root.join(".kiro/steering"),
        }
    }

    /// Validate and normalize a resource path
    fn validate_path(&self, resource_path: &str) -> StorageResult<PathBuf> {
        // Prevent path traversal attacks
        if resource_path.contains("..") || resource_path.starts_with('/') {
            return Err(StorageError::InvalidPath(
                "Path traversal not allowed".to_string(),
            ));
        }

        let path = PathBuf::from(resource_path);

        // Ensure path doesn't have suspicious components
        for component in path.components() {
            if let std::path::Component::Normal(os_str) = component {
                if let Some(s) = os_str.to_str() {
                    if s.starts_with('.') && s != "." {
                        return Err(StorageError::InvalidPath(
                            "Hidden files not allowed".to_string(),
                        ));
                    }
                }
            }
        }

        Ok(path)
    }

    /// Get the full path to a resource
    fn get_full_path(
        &self,
        resource_path: &str,
        resource_type: ResourceType,
    ) -> StorageResult<PathBuf> {
        let validated_path = self.validate_path(resource_path)?;
        let base_dir = self.get_base_dir(resource_type);
        let full_path = base_dir.join(&validated_path);

        // Ensure the full path is still within the workspace
        if !full_path.starts_with(&self.workspace_root) {
            return Err(StorageError::InvalidPath(
                "Path is outside workspace".to_string(),
            ));
        }

        Ok(full_path)
    }
}

impl StorageIntegration for DefaultStorageIntegration {
    fn load_resource(
        &self,
        resource_path: &str,
        resource_type: ResourceType,
    ) -> StorageResult<String> {
        let full_path = self.get_full_path(resource_path, resource_type)?;

        if !full_path.exists() {
            return Err(StorageError::ResourceNotFound(
                full_path.to_string_lossy().to_string(),
            ));
        }

        std::fs::read_to_string(&full_path).map_err(|e| {
            StorageError::ReadFailed(format!(
                "Failed to read {}: {}",
                full_path.to_string_lossy(),
                e
            ))
        })
    }

    fn update_resource(
        &self,
        resource_path: &str,
        resource_type: ResourceType,
        content: &str,
    ) -> StorageResult<()> {
        let full_path = self.get_full_path(resource_path, resource_type)?;

        if !full_path.exists() {
            return Err(StorageError::ResourceNotFound(
                full_path.to_string_lossy().to_string(),
            ));
        }

        // Create parent directories if needed
        if let Some(parent) = full_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                StorageError::WriteFailed(format!(
                    "Failed to create parent directories: {}",
                    e
                ))
            })?;
        }

        std::fs::write(&full_path, content).map_err(|e| {
            StorageError::WriteFailed(format!(
                "Failed to write {}: {}",
                full_path.to_string_lossy(),
                e
            ))
        })
    }

    fn get_resource_metadata(
        &self,
        resource_path: &str,
        resource_type: ResourceType,
    ) -> StorageResult<ResourceMetadata> {
        let full_path = self.get_full_path(resource_path, resource_type)?;

        if !full_path.exists() {
            return Err(StorageError::ResourceNotFound(
                full_path.to_string_lossy().to_string(),
            ));
        }

        let metadata = std::fs::metadata(&full_path).map_err(|e| {
            StorageError::ReadFailed(format!(
                "Failed to read metadata for {}: {}",
                full_path.to_string_lossy(),
                e
            ))
        })?;

        Ok(ResourceMetadata {
            path: full_path,
            resource_type,
            size: metadata.len(),
            last_modified: metadata.modified().unwrap_or(std::time::SystemTime::now()),
            read_only: metadata.permissions().readonly(),
        })
    }

    fn resource_exists(
        &self,
        resource_path: &str,
        resource_type: ResourceType,
    ) -> StorageResult<bool> {
        let full_path = self.get_full_path(resource_path, resource_type)?;
        Ok(full_path.exists())
    }

    fn create_backup(
        &self,
        resource_path: &str,
        resource_type: ResourceType,
    ) -> StorageResult<PathBuf> {
        let full_path = self.get_full_path(resource_path, resource_type)?;

        if !full_path.exists() {
            return Err(StorageError::ResourceNotFound(
                full_path.to_string_lossy().to_string(),
            ));
        }

        // Create backup with timestamp
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let backup_name = format!(
            "{}.backup.{}",
            full_path.file_name().unwrap_or_default().to_string_lossy(),
            timestamp
        );

        let backup_dir = full_path.parent().unwrap_or_else(|| Path::new("."));
        let backup_path = backup_dir.join(&backup_name);

        std::fs::copy(&full_path, &backup_path).map_err(|e| {
            StorageError::WriteFailed(format!(
                "Failed to create backup at {}: {}",
                backup_path.to_string_lossy(),
                e
            ))
        })?;

        Ok(backup_path)
    }

    fn restore_from_backup(
        &self,
        resource_path: &str,
        backup_path: &Path,
        resource_type: ResourceType,
    ) -> StorageResult<()> {
        let full_path = self.get_full_path(resource_path, resource_type)?;

        if !backup_path.exists() {
            return Err(StorageError::ResourceNotFound(
                backup_path.to_string_lossy().to_string(),
            ));
        }

        std::fs::copy(backup_path, &full_path).map_err(|e| {
            StorageError::WriteFailed(format!(
                "Failed to restore from backup: {}",
                e
            ))
        })?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_validate_path_rejects_traversal() {
        let storage = DefaultStorageIntegration::new(PathBuf::from("/workspace"));
        assert!(storage.validate_path("../etc/passwd").is_err());
        assert!(storage.validate_path("/etc/passwd").is_err());
    }

    #[test]
    fn test_validate_path_accepts_valid_paths() {
        let storage = DefaultStorageIntegration::new(PathBuf::from("/workspace"));
        assert!(storage.validate_path("boilerplates/rust-axum").is_ok());
        assert!(storage.validate_path("templates/entity.rs").is_ok());
    }

    #[test]
    fn test_load_and_update_resource() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate directory
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();

        let test_file = boilerplate_dir.join("main.rs");
        fs::write(&test_file, "fn main() {}").unwrap();

        let storage = DefaultStorageIntegration::new(workspace_root);

        // Test load
        let content = storage
            .load_resource("test-project/main.rs", ResourceType::Boilerplate)
            .unwrap();
        assert_eq!(content, "fn main() {}");

        // Test update
        storage
            .update_resource(
                "test-project/main.rs",
                ResourceType::Boilerplate,
                "fn main() { println!(\"Hello\"); }",
            )
            .unwrap();

        let updated_content = storage
            .load_resource("test-project/main.rs", ResourceType::Boilerplate)
            .unwrap();
        assert_eq!(updated_content, "fn main() { println!(\"Hello\"); }");
    }

    #[test]
    fn test_resource_exists() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "fn main() {}").unwrap();

        let storage = DefaultStorageIntegration::new(workspace_root);

        assert!(storage
            .resource_exists("test-project/main.rs", ResourceType::Boilerplate)
            .unwrap());
        assert!(!storage
            .resource_exists("test-project/nonexistent.rs", ResourceType::Boilerplate)
            .unwrap());
    }

    #[test]
    fn test_create_and_restore_backup() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "original content").unwrap();

        let storage = DefaultStorageIntegration::new(workspace_root);

        // Create backup
        let backup_path = storage
            .create_backup("test-project/main.rs", ResourceType::Boilerplate)
            .unwrap();
        assert!(backup_path.exists());

        // Modify original
        storage
            .update_resource(
                "test-project/main.rs",
                ResourceType::Boilerplate,
                "modified content",
            )
            .unwrap();

        // Restore from backup
        storage
            .restore_from_backup(
                "test-project/main.rs",
                &backup_path,
                ResourceType::Boilerplate,
            )
            .unwrap();

        let restored_content = storage
            .load_resource("test-project/main.rs", ResourceType::Boilerplate)
            .unwrap();
        assert_eq!(restored_content, "original content");
    }
}
