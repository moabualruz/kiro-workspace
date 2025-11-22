#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_workflow_id_generation() {
        let id1 = WorkflowId::generate();
        let id2 = WorkflowId::generate();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_workflow_context_creation() {
        let ctx = WorkflowContext::new(
            "test-project".to_string(),
            "Add User entity".to_string(),
            "developer@example.com".to_string(),
        );

        assert_eq!(ctx.project_name, "test-project");
        assert_eq!(ctx.developer_input, "Add User entity");
        assert_eq!(ctx.current_phase, WorkflowPhase::Request);
        assert_eq!(ctx.phase_history.len(), 0);
    }

    #[test]
    fn test_workflow_context_documents() {
        let mut ctx = WorkflowContext::new(
            "test-project".to_string(),
            "Add User entity".to_string(),
            "developer@example.com".to_string(),
        );

        ctx.add_document(
            "requirements.md".to_string(),
            "User requirements".to_string(),
        );
        assert_eq!(ctx.business_documents.len(), 1);
        assert_eq!(
            ctx.business_documents.get("requirements.md"),
            Some(&"User requirements".to_string())
        );
    }

    #[test]
    fn test_workflow_context_metadata() {
        let mut ctx = WorkflowContext::new(
            "test-project".to_string(),
            "Add User entity".to_string(),
            "developer@example.com".to_string(),
        );

        ctx.set_metadata("key1".to_string(), serde_json::json!("value1"));
        assert_eq!(ctx.get_metadata("key1"), Some(&serde_json::json!("value1")));
    }
}

