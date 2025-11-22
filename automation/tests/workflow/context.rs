#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_context_creation() {
        let context = WorkflowContext::new("project-1".to_string(), "analysis".to_string());
        assert_eq!(context.project_id, "project-1");
        assert_eq!(context.phase, "analysis");
        assert!(context.items.is_empty());
    }

    #[test]
    fn test_workflow_context_add_item() {
        let mut context = WorkflowContext::new("project-1".to_string(), "analysis".to_string());
        let metadata = ContextMetadata {
            context_type: ContextType::Business,
            file_path: PathBuf::from("requirements.md"),
            created_at: Utc::now(),
            last_modified: Utc::now(),
            source: "developer".to_string(),
            version: "1.0.0".to_string(),
        };
        let item = ContextItem {
            metadata,
            content: "Business requirements".to_string(),
            parsed: None,
        };
        context.add_item(ContextType::Business, item);
        assert_eq!(context.get_items(&ContextType::Business).unwrap().len(), 1);
    }

    #[test]
    fn test_context_registry_creation() {
        let registry = ContextRegistry::new("project-1".to_string());
        assert_eq!(registry.project_id, "project-1");
        assert!(registry.available_context.is_empty());
    }

    #[test]
    fn test_context_registry_register() {
        let mut registry = ContextRegistry::new("project-1".to_string());
        let metadata = ContextMetadata {
            context_type: ContextType::Business,
            file_path: PathBuf::from("requirements.md"),
            created_at: Utc::now(),
            last_modified: Utc::now(),
            source: "developer".to_string(),
            version: "1.0.0".to_string(),
        };
        registry.register(ContextType::Business, metadata);
        assert_eq!(
            registry.get_metadata(&ContextType::Business).unwrap().len(),
            1
        );
    }
}

