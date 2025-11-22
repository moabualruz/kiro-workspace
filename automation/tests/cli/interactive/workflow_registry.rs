#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_registry() {
        let registry = WorkflowRegistry::new();
        assert_eq!(registry.list_all().len(), 0);
    }

    #[test]
    fn test_register_workflow() {
        let mut registry = WorkflowRegistry::new();
        let cmd = InteractiveCommand::new(
            "test-workflow".to_string(),
            "Test workflow".to_string(),
        );

        registry.register(cmd);
        assert!(registry.exists("test-workflow"));
        assert!(registry.get("test-workflow").is_some());
    }

    #[test]
    fn test_list_all_workflows() {
        let mut registry = WorkflowRegistry::new();
        let cmd1 = InteractiveCommand::new(
            "workflow1".to_string(),
            "First workflow".to_string(),
        );
        let cmd2 = InteractiveCommand::new(
            "workflow2".to_string(),
            "Second workflow".to_string(),
        );

        registry.register(cmd1);
        registry.register(cmd2);

        assert_eq!(registry.list_all().len(), 2);
    }

    #[test]
    fn test_initialize_defaults() {
        let mut registry = WorkflowRegistry::new();
        registry.initialize_defaults();

        assert!(registry.exists("project-create"));
        assert!(registry.exists("entity-create"));
        assert!(registry.exists("generate-code"));
        assert!(registry.exists("spec-create"));
    }

    #[test]
    fn test_get_nonexistent_workflow() {
        let registry = WorkflowRegistry::new();
        assert!(registry.get("nonexistent").is_none());
    }
}

