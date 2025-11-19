//! Resource loader for boilerplates, templates, and standards
//!
//! This module provides functionality to load boilerplates, templates, and standards
//! from workspace storage for use in improvement proposals.

use crate::learning::improvement_proposals::{
    ImprovementProposalError, ImprovementProposalResult, ResourceType, StorageIntegration,
};
use std::collections::HashMap;

/// Loaded resource with metadata
#[derive(Debug, Clone)]
pub struct LoadedResource {
    /// Path to the resource
    pub path: String,
    /// Type of resource
    pub resource_type: ResourceType,
    /// Content of the resource
    pub content: String,
    /// Size in bytes
    pub size: u64,
}

/// Resource loader for loading boilerplates, templates, and standards
pub trait ResourceLoader: Send + Sync {
    /// Load a boilerplate resource
    fn load_boilerplate(&self, path: &str) -> ImprovementProposalResult<LoadedResource>;

    /// Load a template resource
    fn load_template(&self, path: &str) -> ImprovementProposalResult<LoadedResource>;

    /// Load a standard resource
    fn load_standard(&self, path: &str) -> ImprovementProposalResult<LoadedResource>;

    /// Load multiple resources of the same type
    fn load_resources(
        &self,
        paths: Vec<&str>,
        resource_type: ResourceType,
    ) -> ImprovementProposalResult<Vec<LoadedResource>>;

    /// Load all resources of a specific type
    fn load_all_resources(
        &self,
        resource_type: ResourceType,
    ) -> ImprovementProposalResult<Vec<LoadedResource>>;
}

/// Default implementation of resource loader
pub struct DefaultResourceLoader {
    storage: Box<dyn StorageIntegration>,
    /// Cache for loaded resources
    cache: std::sync::Arc<std::sync::Mutex<HashMap<String, LoadedResource>>>,
}

impl DefaultResourceLoader {
    /// Create a new resource loader
    pub fn new(storage: Box<dyn StorageIntegration>) -> Self {
        Self {
            storage,
            cache: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new()),),
        }
    }

    /// Clear the resource cache
    pub fn clear_cache(&self) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.clear();
        }
    }

    /// Get cache size
    pub fn cache_size(&self) -> usize {
        self.cache
            .lock()
            .map(|cache| cache.len())
            .unwrap_or(0)
    }

    /// Load a resource with caching
    fn load_with_cache(
        &self,
        path: &str,
        resource_type: ResourceType,
    ) -> ImprovementProposalResult<LoadedResource> {
        let cache_key = format!("{}:{}", resource_type, path);

        // Check cache first
        if let Ok(cache) = self.cache.lock() {
            if let Some(resource) = cache.get(&cache_key) {
                return Ok(resource.clone());
            }
        }

        // Load from storage
        let content = self.storage.load_resource(path, resource_type).map_err(|e| {
            ImprovementProposalError::ApplicationError(format!(
                "Failed to load {} resource '{}': {}",
                resource_type, path, e
            ))
        })?;

        let resource = LoadedResource {
            path: path.to_string(),
            resource_type,
            size: content.len() as u64,
            content,
        };

        // Cache the resource
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(cache_key, resource.clone());
        }

        Ok(resource)
    }
}

impl ResourceLoader for DefaultResourceLoader {
    fn load_boilerplate(&self, path: &str) -> ImprovementProposalResult<LoadedResource> {
        self.load_with_cache(path, ResourceType::Boilerplate)
    }

    fn load_template(&self, path: &str) -> ImprovementProposalResult<LoadedResource> {
        self.load_with_cache(path, ResourceType::Template)
    }

    fn load_standard(&self, path: &str) -> ImprovementProposalResult<LoadedResource> {
        self.load_with_cache(path, ResourceType::Standard)
    }

    fn load_resources(
        &self,
        paths: Vec<&str>,
        resource_type: ResourceType,
    ) -> ImprovementProposalResult<Vec<LoadedResource>> {
        paths
            .into_iter()
            .map(|path| self.load_with_cache(path, resource_type))
            .collect()
    }

    fn load_all_resources(
        &self,
        _resource_type: ResourceType,
    ) -> ImprovementProposalResult<Vec<LoadedResource>> {
        // This is a placeholder implementation
        // In a real implementation, this would scan the filesystem
        // and load all resources of the specified type
        Ok(Vec::new())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::improvement_proposals::DefaultStorageIntegration;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_load_boilerplate() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "fn main() {}").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        let resource = loader.load_boilerplate("test-project/main.rs").unwrap();
        assert_eq!(resource.path, "test-project/main.rs");
        assert_eq!(resource.resource_type, ResourceType::Boilerplate);
        assert_eq!(resource.content, "fn main() {}");
        assert_eq!(resource.size as usize, resource.content.len());
    }

    #[test]
    fn test_load_template() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test template
        let template_dir = workspace_root.join("templates/entity");
        fs::create_dir_all(&template_dir).unwrap();
        fs::write(template_dir.join("entity.rs"), "pub struct Entity {}").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        let resource = loader.load_template("entity/entity.rs").unwrap();
        assert_eq!(resource.path, "entity/entity.rs");
        assert_eq!(resource.resource_type, ResourceType::Template);
        assert_eq!(resource.content, "pub struct Entity {}");
    }

    #[test]
    fn test_load_standard() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test standard
        let steering_dir = workspace_root.join(".kiro/steering");
        fs::create_dir_all(&steering_dir).unwrap();
        fs::write(steering_dir.join("rust-code-quality.md"), "# Rust Code Quality").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        let resource = loader.load_standard("rust-code-quality.md").unwrap();
        assert_eq!(resource.path, "rust-code-quality.md");
        assert_eq!(resource.resource_type, ResourceType::Standard);
        assert_eq!(resource.content, "# Rust Code Quality");
    }

    #[test]
    fn test_load_multiple_resources() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplates
        let boilerplate_dir = workspace_root.join("boilerplates");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("project1.rs"), "// Project 1").unwrap();
        fs::write(boilerplate_dir.join("project2.rs"), "// Project 2").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        let resources = loader
            .load_resources(
                vec!["project1.rs", "project2.rs"],
                ResourceType::Boilerplate,
            )
            .unwrap();

        assert_eq!(resources.len(), 2);
        assert_eq!(resources[0].path, "project1.rs");
        assert_eq!(resources[1].path, "project2.rs");
    }

    #[test]
    fn test_caching() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        // Create test boilerplate
        let boilerplate_dir = workspace_root.join("boilerplates/test-project");
        fs::create_dir_all(&boilerplate_dir).unwrap();
        fs::write(boilerplate_dir.join("main.rs"), "fn main() {}").unwrap();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        // Load resource twice
        let _resource1 = loader.load_boilerplate("test-project/main.rs").unwrap();
        let _resource2 = loader.load_boilerplate("test-project/main.rs").unwrap();

        // Cache should have one entry
        assert_eq!(loader.cache_size(), 1);
    }

    #[test]
    fn test_load_nonexistent_resource() {
        let temp_dir = TempDir::new().unwrap();
        let workspace_root = temp_dir.path().to_path_buf();

        let storage = Box::new(DefaultStorageIntegration::new(workspace_root));
        let loader = DefaultResourceLoader::new(storage);

        let result = loader.load_boilerplate("nonexistent/main.rs");
        assert!(result.is_err());
    }
}
