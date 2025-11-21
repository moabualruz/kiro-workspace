//! Enterprise feature dependency resolution system
//!
//! Provides dependency graph management, topological sorting, circular dependency
//! detection, and feature compatibility validation.

use crate::generation::error::{GenerationError, GenerationResult};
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
        self.dependencies.entry(feature_id.clone()).or_insert_with(Vec::new);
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
        let deps = self.dependencies.entry(feature_id.clone()).or_insert_with(Vec::new);
        if !deps.contains(&dependency_id) {
            deps.push(dependency_id.clone());
        }

        // Add dependent
        let dependents = self.dependents.entry(dependency_id).or_insert_with(Vec::new);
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
        self.dependents
            .get(feature_id)
            .cloned()
            .unwrap_or_default()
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
                return Err(GenerationError::validation_failed(
                    format!("Circular dependency detected involving feature: {}", feature),
                ));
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
                return Err(GenerationError::validation_failed(
                    format!("Feature not found: {}", feature_id),
                ));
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
                return Err(GenerationError::validation_failed(
                    format!("Feature not found: {}", feature_id),
                ));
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
        let deps1 = graph.get_dependencies(feature1);
        let deps2 = graph.get_dependencies(feature2);

        // Check for conflicts (simplified: no direct conflicts in this implementation)
        // In a more complex system, you might have explicit incompatibility rules
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dependency_graph_creation() {
        let graph = FeatureDependencyGraph::new();
        assert!(graph.get_all_features().is_empty());
    }

    #[test]
    fn test_add_feature() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_feature("security");
        assert!(graph.has_feature("security"));
    }

    #[test]
    fn test_add_dependency() {
        let mut graph = FeatureDependencyGraph::new();
        assert!(graph.add_dependency("compliance", "security").is_ok());
        assert!(graph.has_feature("compliance"));
        assert!(graph.has_feature("security"));
    }

    #[test]
    fn test_get_dependencies() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_dependency("compliance", "security").unwrap();
        let deps = graph.get_dependencies("compliance");
        assert_eq!(deps, vec!["security".to_string()]);
    }

    #[test]
    fn test_get_dependents() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_dependency("compliance", "security").unwrap();
        let dependents = graph.get_dependents("security");
        assert_eq!(dependents, vec!["compliance".to_string()]);
    }

    #[test]
    fn test_topological_sort_simple() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_feature("security");
        graph.add_dependency("compliance", "security").unwrap();
        
        let sorted = graph.topological_sort().unwrap();
        assert_eq!(sorted.len(), 2);
        // Security should come before compliance
        let security_pos = sorted.iter().position(|x| x == "security").unwrap();
        let compliance_pos = sorted.iter().position(|x| x == "compliance").unwrap();
        assert!(security_pos < compliance_pos);
    }

    #[test]
    fn test_topological_sort_complex() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_feature("security");
        graph.add_feature("compliance");
        graph.add_feature("monitoring");
        graph.add_feature("multi_tenancy");
        
        graph.add_dependency("compliance", "security").unwrap();
        graph.add_dependency("multi_tenancy", "security").unwrap();
        graph.add_dependency("multi_tenancy", "compliance").unwrap();
        
        let sorted = graph.topological_sort().unwrap();
        assert_eq!(sorted.len(), 4);
        
        // Verify ordering constraints
        let security_pos = sorted.iter().position(|x| x == "security").unwrap();
        let compliance_pos = sorted.iter().position(|x| x == "compliance").unwrap();
        let multi_tenancy_pos = sorted.iter().position(|x| x == "multi_tenancy").unwrap();
        
        assert!(security_pos < compliance_pos);
        assert!(security_pos < multi_tenancy_pos);
        assert!(compliance_pos < multi_tenancy_pos);
    }

    #[test]
    fn test_circular_dependency_detection() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_dependency("feature_a", "feature_b").unwrap();
        graph.add_dependency("feature_b", "feature_c").unwrap();
        graph.add_dependency("feature_c", "feature_a").unwrap();
        
        assert!(graph.detect_circular_dependencies().is_err());
    }

    #[test]
    fn test_no_circular_dependency() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_dependency("compliance", "security").unwrap();
        graph.add_dependency("monitoring", "security").unwrap();
        
        assert!(graph.detect_circular_dependencies().is_ok());
    }

    #[test]
    fn test_resolve_dependencies() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_dependency("compliance", "security").unwrap();
        graph.add_dependency("multi_tenancy", "security").unwrap();
        graph.add_dependency("multi_tenancy", "compliance").unwrap();
        
        let resolved = graph.resolve_dependencies(&["multi_tenancy".to_string()]).unwrap();
        assert_eq!(resolved.len(), 3);
        assert!(resolved.contains(&"security".to_string()));
        assert!(resolved.contains(&"compliance".to_string()));
        assert!(resolved.contains(&"multi_tenancy".to_string()));
    }

    #[test]
    fn test_resolve_dependencies_nonexistent_feature() {
        let graph = FeatureDependencyGraph::new();
        let result = graph.resolve_dependencies(&["nonexistent".to_string()]);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_compatibility() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_dependency("compliance", "security").unwrap();
        
        let result = graph.validate_compatibility(&["compliance".to_string()]);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_compatibility_nonexistent_feature() {
        let graph = FeatureDependencyGraph::new();
        let result = graph.validate_compatibility(&["nonexistent".to_string()]);
        assert!(result.is_err());
    }

    #[test]
    fn test_feature_compatibility_validator() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_dependency("compliance", "security").unwrap();
        
        let result = FeatureCompatibilityValidator::validate(&graph, &["compliance".to_string()]);
        assert!(result.is_ok());
    }

    #[test]
    fn test_are_compatible() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_feature("security");
        graph.add_feature("compliance");
        
        let result = FeatureCompatibilityValidator::are_compatible(&graph, "security", "compliance");
        assert!(result.is_ok());
        assert!(result.unwrap());
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;

    /// Property: Topological sort is consistent
    /// *For any* dependency graph, topological sort SHALL produce the same
    /// ordering across multiple invocations.
    #[test]
    fn property_topological_sort_consistency() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_dependency("compliance", "security").unwrap();
        graph.add_dependency("monitoring", "security").unwrap();
        graph.add_dependency("multi_tenancy", "compliance").unwrap();
        
        let sort1 = graph.topological_sort().unwrap();
        let sort2 = graph.topological_sort().unwrap();
        let sort3 = graph.topological_sort().unwrap();
        
        assert_eq!(sort1, sort2);
        assert_eq!(sort2, sort3);
    }

    /// Property: Dependency resolution is idempotent
    /// *For any* set of features, resolving dependencies multiple times
    /// SHALL produce the same result.
    #[test]
    fn property_dependency_resolution_idempotent() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_dependency("compliance", "security").unwrap();
        graph.add_dependency("multi_tenancy", "compliance").unwrap();
        
        let resolved1 = graph.resolve_dependencies(&["multi_tenancy".to_string()]).unwrap();
        let resolved2 = graph.resolve_dependencies(&["multi_tenancy".to_string()]).unwrap();
        let resolved3 = graph.resolve_dependencies(&["multi_tenancy".to_string()]).unwrap();
        
        assert_eq!(resolved1, resolved2);
        assert_eq!(resolved2, resolved3);
    }

    /// Property: Circular dependency detection is consistent
    /// *For any* dependency graph, circular dependency detection SHALL
    /// produce the same result across multiple invocations.
    #[test]
    fn property_circular_detection_consistency() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_dependency("feature_a", "feature_b").unwrap();
        graph.add_dependency("feature_b", "feature_c").unwrap();
        graph.add_dependency("feature_c", "feature_a").unwrap();
        
        let result1 = graph.detect_circular_dependencies();
        let result2 = graph.detect_circular_dependencies();
        let result3 = graph.detect_circular_dependencies();
        
        assert_eq!(result1.is_err(), result2.is_err());
        assert_eq!(result2.is_err(), result3.is_err());
    }

    /// Property: Resolved dependencies respect ordering constraints
    /// *For any* resolved dependency set, the topological ordering
    /// SHALL respect all dependency constraints.
    #[test]
    fn property_resolved_dependencies_respect_constraints() {
        let mut graph = FeatureDependencyGraph::new();
        graph.add_dependency("compliance", "security").unwrap();
        graph.add_dependency("monitoring", "security").unwrap();
        graph.add_dependency("multi_tenancy", "compliance").unwrap();
        
        let resolved = graph.resolve_dependencies(&["multi_tenancy".to_string()]).unwrap();
        
        // Verify all dependencies are included
        assert!(resolved.contains(&"security".to_string()));
        assert!(resolved.contains(&"compliance".to_string()));
        assert!(resolved.contains(&"multi_tenancy".to_string()));
        
        // Verify ordering constraints
        let security_pos = resolved.iter().position(|x| x == "security").unwrap();
        let compliance_pos = resolved.iter().position(|x| x == "compliance").unwrap();
        let multi_tenancy_pos = resolved.iter().position(|x| x == "multi_tenancy").unwrap();
        
        assert!(security_pos < compliance_pos);
        assert!(compliance_pos < multi_tenancy_pos);
    }
}
