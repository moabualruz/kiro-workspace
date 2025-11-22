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

