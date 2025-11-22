//! Enterprise boilerplate discovery and filtering
//!
//! Provides functionality for discovering boilerplates from the filesystem,
//! filtering by technology stack and features, and caching for performance.

use crate::infrastructure::generation::{
    BoilerplateMetadata, FeatureCategory, GenerationError, GenerationResult,
};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Enterprise boilerplate discovery engine
pub struct EnterpriseBoilerplateDiscovery {
    /// Cache of discovered boilerplates
    cache: Arc<Mutex<BoilerplateCache>>,
}

/// Boilerplate cache for performance
#[derive(Debug, Clone)]
struct BoilerplateCache {
    /// Cached boilerplates by ID
    boilerplates: HashMap<String, BoilerplateMetadata>,

    /// Index by technology stack (language:framework)
    by_tech_stack: HashMap<String, Vec<String>>,

    /// Index by feature category
    by_feature_category: HashMap<FeatureCategory, Vec<String>>,

    /// Index by tag
    by_tag: HashMap<String, Vec<String>>,

    /// Cache validity flag
    is_valid: bool,
}

impl BoilerplateCache {
    /// Create new cache
    fn new() -> Self {
        BoilerplateCache {
            boilerplates: HashMap::new(),
            by_tech_stack: HashMap::new(),
            by_feature_category: HashMap::new(),
            by_tag: HashMap::new(),
            is_valid: false,
        }
    }

    /// Add boilerplate to cache
    fn add(&mut self, metadata: BoilerplateMetadata) {
        let id = metadata.id.clone();
        let tech_stack_key = format!(
            "{}:{}",
            metadata.technology_stack.language, metadata.technology_stack.framework
        );

        // Add to main cache
        self.boilerplates.insert(id.clone(), metadata.clone());

        // Add to tech stack index
        self.by_tech_stack
            .entry(tech_stack_key)
            .or_insert_with(Vec::new)
            .push(id.clone());

        // Add to feature category index
        for feature in &metadata.enterprise_features {
            self.by_feature_category
                .entry(feature.category)
                .or_insert_with(Vec::new)
                .push(id.clone());
        }

        // Add to tag index
        for tag in &metadata.tags {
            self.by_tag
                .entry(tag.clone())
                .or_insert_with(Vec::new)
                .push(id.clone());
        }
    }

    /// Clear cache
    fn clear(&mut self) {
        self.boilerplates.clear();
        self.by_tech_stack.clear();
        self.by_feature_category.clear();
        self.by_tag.clear();
        self.is_valid = false;
    }
}

impl EnterpriseBoilerplateDiscovery {
    /// Create new discovery engine
    pub fn new() -> Self {
        EnterpriseBoilerplateDiscovery {
            cache: Arc::new(Mutex::new(BoilerplateCache::new())),
        }
    }

    /// Discover boilerplates from directory
    pub fn discover_from_directory(
        &self,
        boilerplates_dir: &Path,
    ) -> GenerationResult<Vec<BoilerplateMetadata>> {
        // Clear cache
        {
            let mut cache = self
                .cache
                .lock()
                .map_err(|_e| GenerationError::boilerplate("Failed to acquire cache lock"))?;
            cache.clear();
        }

        // Discover boilerplates
        let mut boilerplates = Vec::new();

        if !boilerplates_dir.exists() {
            return Ok(boilerplates);
        }

        for entry in fs::read_dir(boilerplates_dir).map_err(|e| {
            GenerationError::boilerplate(format!("Failed to read boilerplates directory: {}", e))
        })? {
            let entry = entry.map_err(|e| {
                GenerationError::boilerplate(format!("Failed to read directory entry: {}", e))
            })?;

            let path = entry.path();

            if path.is_dir() {
                match Self::load_boilerplate_metadata(&path) {
                    Ok(metadata) => {
                        // Add to cache
                        {
                            let mut cache = self.cache.lock().map_err(|_e| {
                                GenerationError::boilerplate("Failed to acquire cache lock")
                            })?;
                            cache.add(metadata.clone());
                        }
                        boilerplates.push(metadata);
                    }
                    Err(e) => {
                        eprintln!("Failed to load boilerplate from {}: {}", path.display(), e);
                    }
                }
            }
        }

        // Mark cache as valid
        {
            let mut cache = self
                .cache
                .lock()
                .map_err(|_e| GenerationError::boilerplate("Failed to acquire cache lock"))?;
            cache.is_valid = true;
        }

        Ok(boilerplates)
    }

    /// Load boilerplate metadata from directory
    fn load_boilerplate_metadata(boilerplate_dir: &Path) -> GenerationResult<BoilerplateMetadata> {
        // Try loading metadata.yaml first
        let yaml_path = boilerplate_dir.join("metadata.yaml");
        if yaml_path.exists() {
            let content = fs::read_to_string(&yaml_path).map_err(|e| {
                GenerationError::boilerplate(format!("Failed to read metadata.yaml: {}", e))
            })?;

            let metadata: BoilerplateMetadata = serde_yaml::from_str(&content).map_err(|e| {
                GenerationError::boilerplate(format!("Failed to parse metadata.yaml: {}", e))
            })?;

            metadata
                .validate()
                .map_err(|e| GenerationError::boilerplate(e))?;
            return Ok(metadata);
        }

        // Try loading metadata.json
        let json_path = boilerplate_dir.join("metadata.json");
        if json_path.exists() {
            let content = fs::read_to_string(&json_path).map_err(|e| {
                GenerationError::boilerplate(format!("Failed to read metadata.json: {}", e))
            })?;

            let metadata: BoilerplateMetadata = serde_json::from_str(&content).map_err(|e| {
                GenerationError::boilerplate(format!("Failed to parse metadata.json: {}", e))
            })?;

            metadata
                .validate()
                .map_err(|e| GenerationError::boilerplate(e))?;
            return Ok(metadata);
        }

        Err(GenerationError::boilerplate(
            "No metadata.yaml or metadata.json found".to_string(),
        ))
    }

    /// Filter boilerplates by technology stack
    pub fn filter_by_technology_stack(
        &self,
        language: &str,
        framework: &str,
    ) -> GenerationResult<Vec<BoilerplateMetadata>> {
        let cache = self
            .cache
            .lock()
            .map_err(|_e| GenerationError::boilerplate("Failed to acquire cache lock"))?;

        let tech_stack_key = format!("{}:{}", language, framework);

        let boilerplates = cache
            .by_tech_stack
            .get(&tech_stack_key)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| cache.boilerplates.get(id).cloned())
                    .collect()
            })
            .unwrap_or_default();

        Ok(boilerplates)
    }

    /// Filter boilerplates by feature category
    pub fn filter_by_feature_category(
        &self,
        category: FeatureCategory,
    ) -> GenerationResult<Vec<BoilerplateMetadata>> {
        let cache = self
            .cache
            .lock()
            .map_err(|_e| GenerationError::boilerplate("Failed to acquire cache lock"))?;

        let boilerplates = cache
            .by_feature_category
            .get(&category)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| cache.boilerplates.get(id).cloned())
                    .collect()
            })
            .unwrap_or_default();

        Ok(boilerplates)
    }

    /// Filter boilerplates by tag
    pub fn filter_by_tag(&self, tag: &str) -> GenerationResult<Vec<BoilerplateMetadata>> {
        let cache = self
            .cache
            .lock()
            .map_err(|_e| GenerationError::boilerplate("Failed to acquire cache lock"))?;

        let boilerplates = cache
            .by_tag
            .get(tag)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| cache.boilerplates.get(id).cloned())
                    .collect()
            })
            .unwrap_or_default();

        Ok(boilerplates)
    }

    /// Filter boilerplates by multiple criteria
    pub fn filter(
        &self,
        language: Option<&str>,
        framework: Option<&str>,
        feature_category: Option<FeatureCategory>,
        tag: Option<&str>,
    ) -> GenerationResult<Vec<BoilerplateMetadata>> {
        let cache = self
            .cache
            .lock()
            .map_err(|_e| GenerationError::boilerplate("Failed to acquire cache lock"))?;

        let mut results: Vec<BoilerplateMetadata> = cache.boilerplates.values().cloned().collect();

        // Filter by language and framework
        if let (Some(lang), Some(fw)) = (language, framework) {
            results.retain(|bp| {
                bp.technology_stack.language == lang && bp.technology_stack.framework == fw
            });
        }

        // Filter by feature category
        if let Some(category) = feature_category {
            results.retain(|bp| {
                bp.enterprise_features
                    .iter()
                    .any(|f| f.category == category)
            });
        }

        // Filter by tag
        if let Some(t) = tag {
            results.retain(|bp| bp.tags.contains(&t.to_string()));
        }

        Ok(results)
    }

    /// Get all discovered boilerplates
    pub fn get_all(&self) -> GenerationResult<Vec<BoilerplateMetadata>> {
        let cache = self
            .cache
            .lock()
            .map_err(|_e| GenerationError::boilerplate("Failed to acquire cache lock"))?;

        Ok(cache.boilerplates.values().cloned().collect())
    }

    /// Get boilerplate by ID
    pub fn get_by_id(&self, id: &str) -> GenerationResult<Option<BoilerplateMetadata>> {
        let cache = self
            .cache
            .lock()
            .map_err(|_e| GenerationError::boilerplate("Failed to acquire cache lock"))?;

        Ok(cache.boilerplates.get(id).cloned())
    }

    /// Clear cache
    pub fn clear_cache(&self) -> GenerationResult<()> {
        let mut cache = self
            .cache
            .lock()
            .map_err(|_e| GenerationError::boilerplate("Failed to acquire cache lock"))?;
        cache.clear();
        Ok(())
    }

    /// Get cache statistics
    pub fn get_cache_stats(&self) -> GenerationResult<CacheStatistics> {
        let cache = self
            .cache
            .lock()
            .map_err(|_e| GenerationError::boilerplate("Failed to acquire cache lock"))?;

        Ok(CacheStatistics {
            total_boilerplates: cache.boilerplates.len(),
            tech_stacks_indexed: cache.by_tech_stack.len(),
            feature_categories_indexed: cache.by_feature_category.len(),
            tags_indexed: cache.by_tag.len(),
            is_valid: cache.is_valid,
        })
    }
}

impl Default for EnterpriseBoilerplateDiscovery {
    fn default() -> Self {
        Self::new()
    }
}

/// Cache statistics
#[derive(Debug, Clone)]
pub struct CacheStatistics {
    /// Total number of boilerplates in cache
    pub total_boilerplates: usize,

    /// Number of technology stacks indexed
    pub tech_stacks_indexed: usize,

    /// Number of feature categories indexed
    pub feature_categories_indexed: usize,

    /// Number of tags indexed
    pub tags_indexed: usize,

    /// Whether cache is valid
    pub is_valid: bool,
}
