#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_project_name_valid() {
        let handler = ProjectCommandHandler::new();
        assert!(handler.validate_project_name("my-project").is_ok());
        assert!(handler.validate_project_name("project123").is_ok());
    }

    #[test]
    fn test_validate_project_name_invalid() {
        let handler = ProjectCommandHandler::new();
        assert!(handler.validate_project_name("MyProject").is_err());
        assert!(handler.validate_project_name("-project").is_err());
        assert!(handler.validate_project_name("project-").is_err());
    }

    #[test]
    fn test_validate_architecture() {
        let handler = ProjectCommandHandler::new();
        assert!(handler.validate_architecture("microservices").is_ok());
        assert!(handler.validate_architecture("monolith").is_ok());
        assert!(handler.validate_architecture("serverless").is_ok());
        assert!(handler.validate_architecture("invalid").is_err());
    }

    #[test]
    fn test_validate_technology() {
        let handler = ProjectCommandHandler::new();
        assert!(handler.validate_technology("rust").is_ok());
        assert!(handler.validate_technology("typescript").is_ok());
        assert!(handler.validate_technology("python").is_ok());
        assert!(handler.validate_technology("go").is_ok());
        assert!(handler.validate_technology("java").is_err());
    }

    #[test]
    fn test_validate_workspace_type() {
        let handler = ProjectCommandHandler::new();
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
}

