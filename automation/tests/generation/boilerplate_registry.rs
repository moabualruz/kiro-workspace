#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_entry(name: &str, version: SemanticVersion) -> BoilerplateRegistryEntry {
        BoilerplateRegistryEntry {
            name: name.to_string(),
            version,
            boilerplate_type: "nestjs".to_string(),
            description: Some("Test boilerplate".to_string()),
            tags: vec!["backend".to_string()],
            compatibility: RegistryBoilerplateCompatibility {
                framework: Some("nestjs".to_string()),
                language: Some("typescript".to_string()),
                min_version: Some(SemanticVersion::new(1, 0, 0)),
                max_version: None,
                platforms: vec!["linux".to_string(), "macos".to_string()],
            },
            usage_count: 0,
            last_used: None,
            changelog: vec![],
        }
    }

    #[test]
    fn test_register_boilerplate() {
        let mut registry = BoilerplateRegistry::new();
        let entry = create_test_entry("nestjs-api", SemanticVersion::new(1, 0, 0));

        registry.register(entry).unwrap();
        assert_eq!(registry.size(), 1);
    }

    #[test]
    fn test_get_boilerplate() {
        let mut registry = BoilerplateRegistry::new();
        let entry = create_test_entry("nestjs-api", SemanticVersion::new(1, 0, 0));

        registry.register(entry).unwrap();
        let retrieved = registry.get("nestjs-api", &SemanticVersion::new(1, 0, 0));
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().name, "nestjs-api");
    }

    #[test]
    fn test_get_latest() {
        let mut registry = BoilerplateRegistry::new();
        registry
            .register(create_test_entry(
                "nestjs-api",
                SemanticVersion::new(1, 0, 0),
            ))
            .unwrap();
        registry
            .register(create_test_entry(
                "nestjs-api",
                SemanticVersion::new(2, 0, 0),
            ))
            .unwrap();
        registry
            .register(create_test_entry(
                "nestjs-api",
                SemanticVersion::new(1, 5, 0),
            ))
            .unwrap();

        let latest = registry.get_latest("nestjs-api");
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().version, SemanticVersion::new(2, 0, 0));
    }

    #[test]
    fn test_find_by_type() {
        let mut registry = BoilerplateRegistry::new();
        registry
            .register(create_test_entry(
                "nestjs-api",
                SemanticVersion::new(1, 0, 0),
            ))
            .unwrap();
        registry
            .register(create_test_entry(
                "nestjs-web",
                SemanticVersion::new(1, 0, 0),
            ))
            .unwrap();

        let nestjs_boilerplates = registry.find_by_type("nestjs");
        assert_eq!(nestjs_boilerplates.len(), 2);
    }

    #[test]
    fn test_record_usage() {
        let mut registry = BoilerplateRegistry::new();
        let entry = create_test_entry("nestjs-api", SemanticVersion::new(1, 0, 0));

        registry.register(entry).unwrap();
        registry
            .record_usage("nestjs-api", &SemanticVersion::new(1, 0, 0))
            .unwrap();

        let retrieved = registry
            .get("nestjs-api", &SemanticVersion::new(1, 0, 0))
            .unwrap();
        assert_eq!(retrieved.usage_count, 1);
    }
}

