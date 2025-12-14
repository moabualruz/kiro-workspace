#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_list_boilerplates() {
        let service = BoilerplateManagementService::new();
        let list = service.list_boilerplates();
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn test_register_and_get_boilerplate() {
        let mut service = BoilerplateManagementService::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        assert!(service.register_boilerplate(metadata).is_ok());
        assert!(service.get_boilerplate(&id).is_ok());
    }

    #[test]
    fn test_generate_project() {
        let mut service = BoilerplateManagementService::new();
        let metadata = create_test_boilerplate();
        let id = metadata.id.clone();

        service.register_boilerplate(metadata).unwrap();

        let config = BoilerplateGenerationConfig {
            boilerplate_id: id,
            project_name: "my-project".to_string(),
            enabled_features: vec![],
            custom_config: HashMap::new(),
        };

        let project = service.generate_project(config).unwrap();
        assert_eq!(project.root_path, "./my-project");
        assert_eq!(project.structure.root, "my-project");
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
            included_features: vec!["security".to_string()],
            enterprise_features: vec![],
            documentation_url: "https://example.com/docs".to_string(),
            path: "/path/to/boilerplate".to_string(),
        }
    }
}

