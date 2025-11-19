//! Resource Storage Integration for Improvement Application
//!
//! This module integrates improvement application with boilerplate, template, and standard storage,
//! enabling loading, validation, updating, and versioning of resources.

use crate::learning::error::{LearningError, LearningResult};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

/// Type of resource being managed (re-exported from improvement_proposals)
pub use crate::learning::improvement_proposals::ResourceType;

/// Metadata about a resource
#[derive(Debug, Clone)]
pub struct ResourceMetadata {
    /// Resource identifier
    pub id: String,
    /// Resource type
    pub resource_type: ResourceType,
    /// Resource path
    pub path: String,
    /// Current version
    pub version: String,
    /// Last modified timestamp
    pub last_modified: DateTime<Utc>,
    /// Resource description
    pub description: String,
    /// Number of times this resource has been updated
    pub update_count: usize,
}

/// A loaded resource with its content
#[derive(Debug, Clone)]
pub struct LoadedResource {
    /// Resource metadata
    pub metadata: ResourceMetadata,
    /// Resource content
    pub content: String,
    /// Checksum for integrity verification
    pub checksum: String,
}

/// Version history entry for a resource
#[derive(Debug, Clone)]
pub struct ResourceVersion {
    /// Version identifier
    pub version: String,
    /// Content at this version
    pub content: String,
    /// Timestamp of this version
    pub timestamp: DateTime<Utc>,
    /// Description of changes in this version
    pub change_description: String,
}

/// Result of resource update
#[derive(Debug, Clone)]
pub struct ResourceUpdateResult {
    /// Whether update succeeded
    pub success: bool,
    /// Updated resource metadata
    pub metadata: ResourceMetadata,
    /// Previous version (for rollback)
    pub previous_version: String,
    /// New version
    pub new_version: String,
    /// Timestamp of update
    pub timestamp: DateTime<Utc>,
    /// Error message if update failed
    pub error: Option<String>,
}

/// Configuration for resource storage integration
#[derive(Debug, Clone)]
pub struct ResourceStorageConfig {
    /// Enable resource versioning
    pub enable_versioning: bool,
    /// Maximum number of versions to keep per resource
    pub max_versions: usize,
    /// Enable checksum verification
    pub enable_checksum: bool,
    /// Enable automatic backup before updates
    pub enable_backup: bool,
}

impl Default for ResourceStorageConfig {
    fn default() -> Self {
        ResourceStorageConfig {
            enable_versioning: true,
            max_versions: 10,
            enable_checksum: true,
            enable_backup: true,
        }
    }
}

/// Integration with resource storage systems
pub struct ResourceStorageIntegration {
    config: ResourceStorageConfig,
    /// In-memory storage for resources (for testing/demo)
    resources: std::sync::Arc<std::sync::RwLock<HashMap<String, LoadedResource>>>,
    /// Version history storage
    version_history: std::sync::Arc<std::sync::RwLock<HashMap<String, Vec<ResourceVersion>>>>,
}

impl ResourceStorageIntegration {
    /// Create a new resource storage integration
    pub fn new(config: ResourceStorageConfig) -> Self {
        ResourceStorageIntegration {
            config,
            resources: std::sync::Arc::new(std::sync::RwLock::new(HashMap::new())),
            version_history: std::sync::Arc::new(std::sync::RwLock::new(HashMap::new())),
        }
    }

    /// Load a resource from storage
    ///
    /// # Arguments
    ///
    /// * `resource_id` - The ID of the resource to load
    /// * `resource_type` - The type of resource
    ///
    /// # Returns
    ///
    /// A result containing the loaded resource
    pub fn load_resource(
        &self,
        resource_id: &str,
        _resource_type: ResourceType,
    ) -> LearningResult<LoadedResource> {
        let resources = self.resources
            .read()
            .map_err(|e| LearningError::internal(format!("Lock error: {}", e)))?;

        resources
            .get(resource_id)
            .cloned()
            .ok_or_else(|| LearningError::internal(format!("Resource not found: {}", resource_id)))
    }

    /// Validate a resource before application
    ///
    /// # Arguments
    ///
    /// * `resource_type` - The type of resource
    /// * `content` - The resource content to validate
    ///
    /// # Returns
    ///
    /// A result indicating whether the resource is valid
    pub fn validate_resource(
        &self,
        resource_type: ResourceType,
        content: &str,
    ) -> LearningResult<bool> {
        // Basic validation based on resource type
        match resource_type {
            ResourceType::Boilerplate => {
                // Validate boilerplate structure
                Ok(!content.is_empty() && content.len() < 10_000_000) // Max 10MB
            }
            ResourceType::Template => {
                // Validate template syntax
                Ok(!content.is_empty() && content.len() < 1_000_000) // Max 1MB
            }
            ResourceType::Standard => {
                // Validate standard format
                Ok(!content.is_empty() && content.len() < 100_000) // Max 100KB
            }
        }
    }

    /// Update a resource with new content
    ///
    /// # Arguments
    ///
    /// * `resource_id` - The ID of the resource to update
    /// * `new_content` - The new content
    /// * `change_description` - Description of changes
    ///
    /// # Returns
    ///
    /// A result containing the update result
    pub fn update_resource(
        &self,
        resource_id: &str,
        new_content: &str,
        _change_description: &str,
    ) -> LearningResult<ResourceUpdateResult> {
        let mut resources = self.resources
            .write()
            .map_err(|e| LearningError::internal(format!("Lock error: {}", e)))?;

        let resource = resources
            .get_mut(resource_id)
            .ok_or_else(|| LearningError::internal(format!("Resource not found: {}", resource_id)))?;

        // Store previous version if versioning is enabled
        if self.config.enable_versioning {
            let mut history = self.version_history
                .write()
                .map_err(|e| LearningError::internal(format!("Lock error: {}", e)))?;

            let versions = history.entry(resource_id.to_string()).or_insert_with(Vec::new);
            
            versions.push(ResourceVersion {
                version: resource.metadata.version.clone(),
                content: resource.content.clone(),
                timestamp: Utc::now(),
                change_description: "Previous version".to_string(),
            });

            // Keep only max_versions
            if versions.len() > self.config.max_versions {
                versions.remove(0);
            }
        }

        let previous_version = resource.metadata.version.clone();
        let new_version = format!("{}.{}", previous_version, resource.metadata.update_count + 1);

        // Update resource
        resource.content = new_content.to_string();
        resource.metadata.version = new_version.clone();
        resource.metadata.last_modified = Utc::now();
        resource.metadata.update_count += 1;

        // Update checksum if enabled
        if self.config.enable_checksum {
            resource.checksum = calculate_checksum(new_content);
        }

        Ok(ResourceUpdateResult {
            success: true,
            metadata: resource.metadata.clone(),
            previous_version,
            new_version,
            timestamp: Utc::now(),
            error: None,
        })
    }

    /// Get version history for a resource
    ///
    /// # Arguments
    ///
    /// * `resource_id` - The ID of the resource
    ///
    /// # Returns
    ///
    /// A result containing the version history
    pub fn get_version_history(
        &self,
        resource_id: &str,
    ) -> LearningResult<Vec<ResourceVersion>> {
        let history = self.version_history
            .read()
            .map_err(|e| LearningError::internal(format!("Lock error: {}", e)))?;

        Ok(history
            .get(resource_id)
            .cloned()
            .unwrap_or_default())
    }

    /// Rollback a resource to a previous version
    ///
    /// # Arguments
    ///
    /// * `resource_id` - The ID of the resource
    /// * `version` - The version to rollback to
    ///
    /// # Returns
    ///
    /// A result indicating success or failure
    pub fn rollback_resource(
        &self,
        resource_id: &str,
        version: &str,
    ) -> LearningResult<()> {
        let history = self.version_history
            .read()
            .map_err(|e| LearningError::internal(format!("Lock error: {}", e)))?;

        let versions = history
            .get(resource_id)
            .ok_or_else(|| LearningError::internal("No version history found".to_string()))?;

        let target_content = versions
            .iter()
            .find(|v| v.version == version)
            .map(|v| v.content.clone())
            .ok_or_else(|| LearningError::internal(format!("Version not found: {}", version)))?;

        drop(history);

        // Update resource to target version
        self.update_resource(resource_id, &target_content, &format!("Rollback to {}", version))?;

        Ok(())
    }

    /// Store a resource in storage
    ///
    /// # Arguments
    ///
    /// * `resource` - The resource to store
    ///
    /// # Returns
    ///
    /// A result indicating success or failure
    pub fn store_resource(&self, resource: LoadedResource) -> LearningResult<()> {
        let mut resources = self.resources
            .write()
            .map_err(|e| LearningError::internal(format!("Lock error: {}", e)))?;

        resources.insert(resource.metadata.id.clone(), resource);
        Ok(())
    }

    /// Get the current configuration
    pub fn get_config(&self) -> &ResourceStorageConfig {
        &self.config
    }

    /// Update the configuration
    pub fn set_config(&mut self, config: ResourceStorageConfig) {
        self.config = config;
    }

    /// Get resource metadata
    ///
    /// # Arguments
    ///
    /// * `resource_id` - The ID of the resource
    ///
    /// # Returns
    ///
    /// A result containing the resource metadata
    pub fn get_resource_metadata(&self, resource_id: &str) -> LearningResult<ResourceMetadata> {
        let resources = self.resources
            .read()
            .map_err(|e| LearningError::internal(format!("Lock error: {}", e)))?;

        resources
            .get(resource_id)
            .map(|r| r.metadata.clone())
            .ok_or_else(|| LearningError::internal(format!("Resource not found: {}", resource_id)))
    }
}

/// Calculate checksum for resource integrity verification
fn calculate_checksum(content: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    content.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resource_type_display() {
        assert_eq!(ResourceType::Boilerplate.to_string(), "boilerplate");
        assert_eq!(ResourceType::Template.to_string(), "template");
        assert_eq!(ResourceType::Standard.to_string(), "standard");
    }

    #[test]
    fn test_config_default() {
        let config = ResourceStorageConfig::default();
        assert!(config.enable_versioning);
        assert_eq!(config.max_versions, 10);
        assert!(config.enable_checksum);
        assert!(config.enable_backup);
    }

    #[test]
    fn test_resource_metadata_creation() {
        let metadata = ResourceMetadata {
            id: "test-resource".to_string(),
            resource_type: ResourceType::Template,
            path: "/templates/test".to_string(),
            version: "1.0.0".to_string(),
            last_modified: Utc::now(),
            description: "Test template".to_string(),
            update_count: 0,
        };

        assert_eq!(metadata.id, "test-resource");
        assert_eq!(metadata.resource_type, ResourceType::Template);
    }

    #[test]
    fn test_checksum_calculation() {
        let content = "test content";
        let checksum1 = calculate_checksum(content);
        let checksum2 = calculate_checksum(content);
        assert_eq!(checksum1, checksum2);

        let different_content = "different content";
        let checksum3 = calculate_checksum(different_content);
        assert_ne!(checksum1, checksum3);
    }
}
