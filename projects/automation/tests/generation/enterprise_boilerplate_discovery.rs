#[cfg(test)]
mod tests {
    use super::*;
    use crate::generation::TechnologyStack;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_boilerplate_metadata() -> BoilerplateMetadata {
        let stack = TechnologyStack::new("Java", "Spring Boot", "JVM", "Maven");
        BoilerplateMetadata::new(
            "spring-boot-enterprise",
            "Enterprise Spring Boot",
            "Production-ready Spring Boot boilerplate",
            "1.0.0",
            stack,
            "/path/to/boilerplate",
        )
    }

    #[test]
    fn test_discovery_engine_creation() {
        let discovery = EnterpriseBoilerplateDiscovery::new();
        let stats = discovery.get_cache_stats().unwrap();
        assert_eq!(stats.total_boilerplates, 0);
        assert!(!stats.is_valid);
    }

    #[test]
    fn test_discover_from_empty_directory() {
        let temp_dir = TempDir::new().unwrap();
        let discovery = EnterpriseBoilerplateDiscovery::new();

        let boilerplates = discovery
            .discover_from_directory(temp_dir.path())
            .unwrap();
        assert_eq!(boilerplates.len(), 0);
    }

    #[test]
    fn test_discover_boilerplate_from_yaml() {
        let temp_dir = TempDir::new().unwrap();
        let bp_dir = temp_dir.path().join("spring-boot-enterprise");
        fs::create_dir(&bp_dir).unwrap();

        // Create metadata.yaml
        let metadata = create_test_boilerplate_metadata();
        let yaml_content = serde_yaml::to_string(&metadata).unwrap();
        fs::write(bp_dir.join("metadata.yaml"), yaml_content).unwrap();

        let discovery = EnterpriseBoilerplateDiscovery::new();
        let boilerplates = discovery
            .discover_from_directory(temp_dir.path())
            .unwrap();

        assert_eq!(boilerplates.len(), 1);
        assert_eq!(boilerplates[0].id, "spring-boot-enterprise");
    }

    #[test]
    fn test_filter_by_technology_stack() {
        let temp_dir = TempDir::new().unwrap();
        let bp_dir = temp_dir.path().join("spring-boot-enterprise");
        fs::create_dir(&bp_dir).unwrap();

        let metadata = create_test_boilerplate_metadata();
        let yaml_content = serde_yaml::to_string(&metadata).unwrap();
        fs::write(bp_dir.join("metadata.yaml"), yaml_content).unwrap();

        let discovery = EnterpriseBoilerplateDiscovery::new();
        discovery.discover_from_directory(temp_dir.path()).unwrap();

        // Filter by matching technology stack
        let results = discovery
            .filter_by_technology_stack("Java", "Spring Boot")
            .unwrap();
        assert_eq!(results.len(), 1);

        // Filter by non-matching technology stack
        let results = discovery
            .filter_by_technology_stack("Python", "FastAPI")
            .unwrap();
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_filter_by_feature_category() {
        let temp_dir = TempDir::new().unwrap();
        let bp_dir = temp_dir.path().join("spring-boot-enterprise");
        fs::create_dir(&bp_dir).unwrap();

        let mut metadata = create_test_boilerplate_metadata();
        let security_feature = crate::generation::EnterpriseFeature::new(
            "auth",
            "Authentication",
            "OAuth2 authentication",
            FeatureCategory::Security,
        );
        metadata = metadata.with_feature(security_feature);

        let yaml_content = serde_yaml::to_string(&metadata).unwrap();
        fs::write(bp_dir.join("metadata.yaml"), yaml_content).unwrap();

        let discovery = EnterpriseBoilerplateDiscovery::new();
        discovery.discover_from_directory(temp_dir.path()).unwrap();

        // Filter by matching feature category
        let results = discovery
            .filter_by_feature_category(FeatureCategory::Security)
            .unwrap();
        assert_eq!(results.len(), 1);

        // Filter by non-matching feature category
        let results = discovery
            .filter_by_feature_category(FeatureCategory::Compliance)
            .unwrap();
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_filter_by_tag() {
        let temp_dir = TempDir::new().unwrap();
        let bp_dir = temp_dir.path().join("spring-boot-enterprise");
        fs::create_dir(&bp_dir).unwrap();

        let metadata = create_test_boilerplate_metadata()
            .with_tag("enterprise")
            .with_tag("java");

        let yaml_content = serde_yaml::to_string(&metadata).unwrap();
        fs::write(bp_dir.join("metadata.yaml"), yaml_content).unwrap();

        let discovery = EnterpriseBoilerplateDiscovery::new();
        discovery.discover_from_directory(temp_dir.path()).unwrap();

        // Filter by matching tag
        let results = discovery.filter_by_tag("enterprise").unwrap();
        assert_eq!(results.len(), 1);

        // Filter by non-matching tag
        let results = discovery.filter_by_tag("python").unwrap();
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_get_by_id() {
        let temp_dir = TempDir::new().unwrap();
        let bp_dir = temp_dir.path().join("spring-boot-enterprise");
        fs::create_dir(&bp_dir).unwrap();

        let metadata = create_test_boilerplate_metadata();
        let yaml_content = serde_yaml::to_string(&metadata).unwrap();
        fs::write(bp_dir.join("metadata.yaml"), yaml_content).unwrap();

        let discovery = EnterpriseBoilerplateDiscovery::new();
        discovery.discover_from_directory(temp_dir.path()).unwrap();

        // Get by matching ID
        let result = discovery.get_by_id("spring-boot-enterprise").unwrap();
        assert!(result.is_some());
        assert_eq!(result.unwrap().id, "spring-boot-enterprise");

        // Get by non-matching ID
        let result = discovery.get_by_id("non-existent").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_cache_statistics() {
        let temp_dir = TempDir::new().unwrap();
        let bp_dir = temp_dir.path().join("spring-boot-enterprise");
        fs::create_dir(&bp_dir).unwrap();

        let metadata = create_test_boilerplate_metadata()
            .with_tag("enterprise")
            .with_tag("java");

        let yaml_content = serde_yaml::to_string(&metadata).unwrap();
        fs::write(bp_dir.join("metadata.yaml"), yaml_content).unwrap();

        let discovery = EnterpriseBoilerplateDiscovery::new();
        discovery.discover_from_directory(temp_dir.path()).unwrap();

        let stats = discovery.get_cache_stats().unwrap();
        assert_eq!(stats.total_boilerplates, 1);
        assert!(stats.is_valid);
    }

    #[test]
    fn test_clear_cache() {
        let temp_dir = TempDir::new().unwrap();
        let bp_dir = temp_dir.path().join("spring-boot-enterprise");
        fs::create_dir(&bp_dir).unwrap();

        let metadata = create_test_boilerplate_metadata();
        let yaml_content = serde_yaml::to_string(&metadata).unwrap();
        fs::write(bp_dir.join("metadata.yaml"), yaml_content).unwrap();

        let discovery = EnterpriseBoilerplateDiscovery::new();
        discovery.discover_from_directory(temp_dir.path()).unwrap();

        let stats = discovery.get_cache_stats().unwrap();
        assert_eq!(stats.total_boilerplates, 1);

        discovery.clear_cache().unwrap();

        let stats = discovery.get_cache_stats().unwrap();
        assert_eq!(stats.total_boilerplates, 0);
        assert!(!stats.is_valid);
    }
}

