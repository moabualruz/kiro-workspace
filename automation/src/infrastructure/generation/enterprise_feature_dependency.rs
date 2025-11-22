//! Enterprise feature dependency resolution system
//!
//! Provides dependency graph management, topological sorting, circular dependency
//! detection, and feature compatibility validation.

use crate::infrastructure::generation::error::{GenerationError, GenerationResult};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

/// Feature dependency graph
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureDependencyGraph {
    /// Map of feature ID to its dependencies
    dependencies: HashMap<String, Vec<String>>,

    /// Map of feature ID to features that depend on it
    dependents: HashMap<String, Vec<String>>,

    /// All known features
    features: HashSet<String>,
}

impl FeatureDependencyGraph {
    /// Create a new dependency graph
    pub fn new() -> Self {
        FeatureDependencyGraph {
            dependencies: HashMap::new(),
            dependents: HashMap::new(),
            features: HashSet::new(),
        }
    }

    /// Add a feature to the graph
    pub fn add_feature(&mut self, feature_id: impl Into<String>) {
        let feature_id = feature_id.into();
        self.features.insert(feature_id.clone());
        self.dependencies
            .entry(feature_id.clone())
            .or_insert_with(Vec::new);
        self.dependents.entry(feature_id).or_insert_with(Vec::new);
    }

    /// Add a dependency between features
    pub fn add_dependency(
        &mut self,
        feature_id: impl Into<String>,
        dependency_id: impl Into<String>,
    ) -> GenerationResult<()> {
        let feature_id = feature_id.into();
        let dependency_id = dependency_id.into();

        // Ensure both features exist
        self.add_feature(feature_id.clone());
        self.add_feature(dependency_id.clone());

        // Add dependency
        let deps = self
            .dependencies
            .entry(feature_id.clone())
            .or_insert_with(Vec::new);
        if !deps.contains(&dependency_id) {
            deps.push(dependency_id.clone());
        }

        // Add dependent
        let dependents = self
            .dependents
            .entry(dependency_id)
            .or_insert_with(Vec::new);
        if !dependents.contains(&feature_id) {
            dependents.push(feature_id);
        }

        Ok(())
    }

    /// Get dependencies for a feature
    pub fn get_dependencies(&self, feature_id: &str) -> Vec<String> {
        self.dependencies
            .get(feature_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Get dependents for a feature
    pub fn get_dependents(&self, feature_id: &str) -> Vec<String> {
        self.dependents.get(feature_id).cloned().unwrap_or_default()
    }

    /// Check if feature exists
    pub fn has_feature(&self, feature_id: &str) -> bool {
        self.features.contains(feature_id)
    }

    /// Get all features
    pub fn get_all_features(&self) -> Vec<String> {
        self.features.iter().cloned().collect()
    }

    /// Detect circular dependencies
    pub fn detect_circular_dependencies(&self) -> GenerationResult<()> {
        for feature in &self.features {
            if self.has_circular_dependency(feature)? {
                return Err(GenerationError::validation_failed(format!(
                    "Circular dependency detected involving feature: {}",
                    feature
                )));
            }
        }
        Ok(())
    }

    /// Check if a feature has circular dependencies
    fn has_circular_dependency(&self, feature_id: &str) -> GenerationResult<bool> {
        let mut visited = HashSet::new();
        let mut rec_stack = HashSet::new();
        self.dfs_circular(feature_id, &mut visited, &mut rec_stack)
    }

    /// Depth-first search for circular dependencies
    fn dfs_circular(
        &self,
        feature_id: &str,
        visited: &mut HashSet<String>,
        rec_stack: &mut HashSet<String>,
    ) -> GenerationResult<bool> {
        visited.insert(feature_id.to_string());
        rec_stack.insert(feature_id.to_string());

        if let Some(deps) = self.dependencies.get(feature_id) {
            for dep in deps {
                if !visited.contains(dep) {
                    if self.dfs_circular(dep, visited, rec_stack)? {
                        return Ok(true);
                    }
                } else if rec_stack.contains(dep) {
                    return Ok(true);
                }
            }
        }

        rec_stack.remove(feature_id);
        Ok(false)
    }

    /// Perform topological sort to determine injection order
    pub fn topological_sort(&self) -> GenerationResult<Vec<String>> {
        // First, detect circular dependencies
        self.detect_circular_dependencies()?;

        let mut in_degree: HashMap<String, usize> = HashMap::new();
        let mut queue: VecDeque<String> = VecDeque::new();
        let mut result: Vec<String> = Vec::new();

        // Initialize in-degree for all features
        for feature in &self.features {
            in_degree.insert(feature.clone(), 0);
        }

        // Calculate in-degrees
        // For each feature, increment the in-degree of its dependents
        for feature in &self.features {
            if let Some(dependents) = self.dependents.get(feature) {
                for dependent in dependents {
                    *in_degree.get_mut(dependent).unwrap() += 1;
                }
            }
        }

        // Find all features with in-degree 0
        for (feature, degree) in &in_degree {
            if *degree == 0 {
                queue.push_back(feature.clone());
            }
        }

        // Process queue
        while let Some(feature) = queue.pop_front() {
            result.push(feature.clone());

            // For each dependent of this feature
            if let Some(dependents) = self.dependents.get(&feature) {
                for dependent in dependents {
                    let degree = in_degree.get_mut(dependent).unwrap();
                    *degree -= 1;
                    if *degree == 0 {
                        queue.push_back(dependent.clone());
                    }
                }
            }
        }

        // Check if all features were processed
        if result.len() != self.features.len() {
            return Err(GenerationError::validation_failed(
                "Topological sort failed: not all features could be ordered",
            ));
        }

        Ok(result)
    }

    /// Resolve all dependencies for a set of features
    pub fn resolve_dependencies(&self, feature_ids: &[String]) -> GenerationResult<Vec<String>> {
        let mut resolved = HashSet::new();
        let mut queue: VecDeque<String> = VecDeque::new();

        // Add all requested features to queue
        for feature_id in feature_ids {
            if !self.has_feature(feature_id) {
                return Err(GenerationError::validation_failed(format!(
                    "Feature not found: {}",
                    feature_id
                )));
            }
            queue.push_back(feature_id.clone());
        }

        // Process queue to resolve all dependencies
        while let Some(feature) = queue.pop_front() {
            if resolved.contains(&feature) {
                continue;
            }

            resolved.insert(feature.clone());

            // Add dependencies to queue
            if let Some(deps) = self.dependencies.get(&feature) {
                for dep in deps {
                    if !resolved.contains(dep) {
                        queue.push_back(dep.clone());
                    }
                }
            }
        }

        // Sort resolved features topologically
        let mut result: Vec<String> = resolved.into_iter().collect();
        result.sort_by_key(|f| {
            self.topological_sort()
                .ok()
                .and_then(|sorted| sorted.iter().position(|x| x == f))
                .unwrap_or(usize::MAX)
        });

        Ok(result)
    }

    /// Validate feature compatibility
    pub fn validate_compatibility(&self, feature_ids: &[String]) -> GenerationResult<()> {
        // Check that all features exist
        for feature_id in feature_ids {
            if !self.has_feature(feature_id) {
                return Err(GenerationError::validation_failed(format!(
                    "Feature not found: {}",
                    feature_id
                )));
            }
        }

        // Check for circular dependencies
        self.detect_circular_dependencies()?;

        // Check that all dependencies can be resolved
        self.resolve_dependencies(feature_ids)?;

        Ok(())
    }
}

impl Default for FeatureDependencyGraph {
    fn default() -> Self {
        Self::new()
    }
}

/// Feature compatibility validator
pub struct FeatureCompatibilityValidator;

impl FeatureCompatibilityValidator {
    /// Validate that features are compatible
    pub fn validate(
        graph: &FeatureDependencyGraph,
        feature_ids: &[String],
    ) -> GenerationResult<()> {
        graph.validate_compatibility(feature_ids)
    }

    /// Check if two features are compatible
    pub fn are_compatible(
        graph: &FeatureDependencyGraph,
        feature1: &str,
        feature2: &str,
    ) -> GenerationResult<bool> {
        // Features are compatible if they don't have conflicting dependencies
        let _deps1 = graph.get_dependencies(feature1);
        let _deps2 = graph.get_dependencies(feature2);

        // Check for conflicts (simplified: no direct conflicts in this implementation)
        // In a more complex system, you might have explicit incompatibility rules
        Ok(true)
    }
}
