#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_boilerplate() {
        let mut registry = BoilerplateRegistry::new();
        let metadata = create_test_boilerplate();

        assert!(registry.register(metadata.clone()).is_ok());
        assert!(registry.exists(&metadata.id));
    }

    #[test]
    fn test_get_boilerplate() {
        let mut registry = BoilerplateRegistry::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        registry.register(metadata.clone()).unwrap();
        let retrieved = registry.get(&id).unwrap();

        assert_eq!(retrieved.id, metadata.id);
        assert_eq!(retrieved.name, metadata.name);
    }

    #[test]
    fn test_list_boilerplates() {
        let mut registry = BoilerplateRegistry::new();
        let metadata1 = create_test_boilerplate();
        let mut metadata2 = create_test_boilerplate();
        metadata2.id = "boilerplate-2".to_string();

        registry.register(metadata1).unwrap();
        registry.register(metadata2).unwrap();

        let list = registry.list();
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn test_remove_boilerplate() {
        let mut registry = BoilerplateRegistry::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        registry.register(metadata).unwrap();
        assert!(registry.exists(&id));

        registry.remove(&id).unwrap();
        assert!(!registry.exists(&id));
    }

    fn create_test_boilerplate() -> BoilerplateMetadata {
        BoilerplateMetadata {
            id: "test-boilerplate".to_string(),
            name: "Test Boilerplate".to_string(),
            description: "A test boilerplate".to_string(),
            version: "1.0.0".to_string(),
            technology_stack: crate::boilerplate_management::TechnologyStack {
                language: "Rust".to_string(),
                framework: "Axum".to_string(),
                runtime: "Tokio".to_string(),
                package_manager: "Cargo".to_string(),
            },
            included_features: vec!["security".to_string(), "logging".to_string()],
            enterprise_features: vec![],
            documentation_url: "https://example.com/docs".to_string(),
            path: "/path/to/boilerplate".to_string(),
        }
    }
}

