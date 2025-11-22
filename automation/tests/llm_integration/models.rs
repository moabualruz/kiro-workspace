#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_llm_context_creation() {
        let context = LLMContext::new(
            "my-project".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        assert_eq!(context.project_name, "my-project");
        assert_eq!(context.file_type, "rust");
        assert_eq!(context.language, "Rust");
        assert!(context.constraints.is_empty());
        assert!(context.workspace_rules.is_empty());
    }

    #[test]
    fn test_llm_context_with_constraints() {
        let context = LLMContext::new(
            "my-project".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        )
        .with_constraint("no_unsafe".to_string())
        .with_constraint("no_unwrap".to_string());

        assert_eq!(context.constraints.len(), 2);
        assert!(context.constraints.contains(&"no_unsafe".to_string()));
        assert!(context.constraints.contains(&"no_unwrap".to_string()));
    }

    #[test]
    fn test_refinement_request_creation() {
        let context = LLMContext::new(
            "my-project".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        let request = RefinementRequest::new(
            "fn main() {}".to_string(),
            context,
            true,
        );
        assert_eq!(request.code, "fn main() {}");
        assert!(request.enabled);
        assert!(request.requirements.is_empty());
    }

    #[test]
    fn test_refinement_request_with_requirements() {
        let context = LLMContext::new(
            "my-project".to_string(),
            "rust".to_string(),
            "Rust".to_string(),
        );
        let request = RefinementRequest::new(
            "fn main() {}".to_string(),
            context,
            true,
        )
        .with_requirement("must_compile".to_string())
        .with_requirement("must_be_idiomatic".to_string());

        assert_eq!(request.requirements.len(), 2);
        assert!(request.requirements.contains(&"must_compile".to_string()));
    }
}

