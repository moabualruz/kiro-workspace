#[cfg(test)]
mod tests {
    use super::*;
    use tests::test_utils::create_test_container;

    #[tokio::test]
    async fn test_validate_project_name_valid() {
        // Create test container with mock implementations
        let container = create_test_container().await.expect("Failed to create test container");
        let code_generator = container.get_code_generator();
        let storage = container.get_storage_provider();
        
        // Create handler with injected dependencies
        let handler = ProjectCommandHandler::new(code_generator, storage);
        assert!(handler.validate_project_name("my-project").is_ok());
        assert!(handler.validate_project_name("project123").is_ok());
    }

    #[tokio::test]
    async fn test_validate_project_name_invalid() {
        // Create test container with mock implementations
        let container = create_test_container().await.expect("Failed to create test container");
        let code_generator = container.get_code_generator();
        let storage = container.get_storage_provider();
        
        // Create handler with injected dependencies
        let handler = ProjectCommandHandler::new(code_generator, storage);
        assert!(handler.validate_project_name("MyProject").is_err());
        assert!(handler.validate_project_name("-project").is_err());
        assert!(handler.validate_project_name("project-").is_err());
    }

    #[tokio::test]
    async fn test_validate_architecture() {
        // Create test container with mock implementations
        let container = create_test_container().await.expect("Failed to create test container");
        let code_generator = container.get_code_generator();
        let storage = container.get_storage_provider();
        
        // Create handler with injected dependencies
        let handler = ProjectCommandHandler::new(code_generator, storage);
        assert!(handler.validate_architecture("microservices").is_ok());
        assert!(handler.validate_architecture("monolith").is_ok());
        assert!(handler.validate_architecture("serverless").is_ok());
        assert!(handler.validate_architecture("invalid").is_err());
    }

    #[tokio::test]
    async fn test_validate_technology() {
        // Create test container with mock implementations
        let container = create_test_container().await.expect("Failed to create test container");
        let code_generator = container.get_code_generator();
        let storage = container.get_storage_provider();
        
        // Create handler with injected dependencies
        let handler = ProjectCommandHandler::new(code_generator, storage);
        assert!(handler.validate_technology("rust").is_ok());
        assert!(handler.validate_technology("typescript").is_ok());
        assert!(handler.validate_technology("python").is_ok());
        assert!(handler.validate_technology("go").is_ok());
        assert!(handler.validate_technology("java").is_err());
    }

    #[tokio::test]
    async fn test_validate_workspace_type() {
        // Create test container with mock implementations
        let container = create_test_container().await.expect("Failed to create test container");
        let code_generator = container.get_code_generator();
        let storage = container.get_storage_provider();
        
        // Create handler with injected dependencies
        let handler = ProjectCommandHandler::new(code_generator, storage);
        assert!(handler.validate_workspace_type("personal").is_ok());
        assert!(handler.validate_workspace_type("commercial").is_ok());
        assert!(handler.validate_workspace_type("open-source").is_ok());
        assert!(handler.validate_workspace_type("invalid").is_err());
    }

    #[test]
    fn test_project_state_display() {
        assert_eq!(ProjectState::Creation.to_string(), "Creation");
        assert_eq!(ProjectState::Active.to_string(), "Active");
        assert_eq!(ProjectState::Evolution.to_string(), "Evolution");
        assert_eq!(ProjectState::Archived.to_string(), "Archived");
    }

    #[tokio::test]
    async fn test_project_handler_with_injected_dependencies() {
        // Create test container with mock implementations
        let container = create_test_container().await.expect("Failed to create test container");
        let code_generator = container.get_code_generator();
        let storage = container.get_storage_provider();

        // Create handler with injected dependencies
        let handler = ProjectCommandHandler::new(code_generator, storage);

        // Verify handler was created successfully
        assert!(handler.validate_project_name("test-project").is_ok());
    }
}

