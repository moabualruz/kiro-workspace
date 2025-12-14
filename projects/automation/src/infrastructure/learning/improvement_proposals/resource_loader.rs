//! Resource loader for boilerplates, templates, and standards
//!
//! This module provides functionality to load boilerplates, templates, and standards
//! from workspace storage for use in improvement proposals.

use crate::infrastructure::learning::improvement_proposals::{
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
            cache: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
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
        self.cache.lock().map(|cache| cache.len()).unwrap_or(0)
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
        let content = self
            .storage
            .load_resource(path, resource_type)
            .map_err(|e| {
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
