#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::context::{ContextItem, ContextMetadata};
    use chrono::Utc;
    use std::path::PathBuf;

    fn create_test_context() -> WorkflowContext {
        WorkflowContext::new("project-1".to_string(), "analysis".to_string())
    }

    fn create_test_item(content: &str, context_type: ContextType) -> ContextItem {
        ContextItem {
            metadata: ContextMetadata {
                context_type,
                file_path: PathBuf::from("test.md"),
                created_at: Utc::now(),
                last_modified: Utc::now(),
                source: "test".to_string(),
                version: "1.0.0".to_string(),
            },
            content: content.to_string(),
            parsed: None,
        }
    }

    #[test]
    fn test_applier_creation() {
        let applier = DefaultContextApplier::new();
        let _ = applier;
    }

    #[test]
    fn test_extract_key_values() {
        let applier = DefaultContextApplier::new();
        let content = "key1: value1\nkey2: value2\n# comment\n\nkey3: value3";
        let pairs = applier.extract_key_values(content);
        assert_eq!(pairs.len(), 3);
        assert_eq!(pairs[0], ("key1".to_string(), "value1".to_string()));
    }

    #[test]
    fn test_build_context_object() {
        let applier = DefaultContextApplier::new();
        let mut context = create_test_context();
        let item = create_test_item("Business requirements", ContextType::Business);
        context.add_item(ContextType::Business, item);

        let obj = applier.build_context_object(&context);
        assert!(obj.get("business").is_some());
    }

    #[test]
    fn test_apply_to_workflow() {
        let applier = DefaultContextApplier::new();
        let mut context = create_test_context();
        let item = create_test_item("Business requirements", ContextType::Business);
        context.add_item(ContextType::Business, item);

        let mut workflow_state = json!({});
        applier
            .apply_to_workflow(&context, &mut workflow_state)
            .unwrap();

        assert!(workflow_state.get("context").is_some());
    }

    #[test]
    fn test_apply_to_generation() {
        let applier = DefaultContextApplier::new();
        let mut context = create_test_context();
        let item = create_test_item(
            "performance: high\nsecurity: strict",
            ContextType::Technical,
        );
        context.add_item(ContextType::Technical, item);

        let mut generation_config = json!({});
        applier
            .apply_to_generation(&context, &mut generation_config)
            .unwrap();

        assert!(generation_config.get("context_constraints").is_some());
    }

    #[test]
    fn test_apply_constraints() {
        let applier = DefaultContextApplier::new();
        let mut context = create_test_context();
        let item = create_test_item("performance: high", ContextType::Technical);
        context.add_item(ContextType::Technical, item);

        let mut constraints = Vec::new();
        applier
            .apply_constraints(&context, &mut constraints)
            .unwrap();

        assert!(!constraints.is_empty());
        assert!(constraints[0].contains("Technical constraint"));
    }
}

