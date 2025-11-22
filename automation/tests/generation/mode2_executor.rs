#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode2_config_default() {
        let config = Mode2Config::default();
        assert!(!config.enabled);
        assert_eq!(config.model, "llama2");
        assert_eq!(config.endpoint, "http://localhost:11434");
        assert_eq!(config.max_tokens, 4096);
        assert_eq!(config.temperature, 0.3);
        assert_eq!(config.timeout_seconds, 30);
        assert!(!config.allow_multiple_passes);
        assert_eq!(config.max_passes, 1);
        assert!(config.validate_against_mode1);
        assert!(config.rollback_on_failure);
    }

    #[test]
    fn test_mode2_config_custom() {
        let config = Mode2Config {
            enabled: true,
            model: "mistral".to_string(),
            endpoint: "http://localhost:8000".to_string(),
            refinement_goals: vec!["performance".to_string()],
            max_tokens: 2048,
            temperature: 0.5,
            timeout_seconds: 60,
            allow_multiple_passes: true,
            max_passes: 3,
            validate_against_mode1: false,
            rollback_on_failure: false,
        };

        assert!(config.enabled);
        assert_eq!(config.model, "mistral");
        assert_eq!(config.endpoint, "http://localhost:8000");
        assert_eq!(config.max_tokens, 2048);
        assert_eq!(config.temperature, 0.5);
        assert_eq!(config.timeout_seconds, 60);
        assert!(config.allow_multiple_passes);
        assert_eq!(config.max_passes, 3);
        assert!(!config.validate_against_mode1);
        assert!(!config.rollback_on_failure);
    }

    #[test]
    fn test_mode2_context_creation() {
        let mut metadata = HashMap::new();
        metadata.insert(
            "project_type".to_string(),
            serde_json::json!("microservice"),
        );

        let context = Mode2Context {
            project_id: "test-project".to_string(),
            metadata,
            standards: "Use TypeScript strict mode".to_string(),
            workspace_rules: "No implicit any".to_string(),
            files_to_refine: vec!["src/main.ts".to_string()],
            constraints: vec!["Do not modify architecture".to_string()],
        };

        assert_eq!(context.project_id, "test-project");
        assert_eq!(context.standards, "Use TypeScript strict mode");
        assert_eq!(context.workspace_rules, "No implicit any");
        assert_eq!(context.files_to_refine.len(), 1);
        assert_eq!(context.constraints.len(), 1);
    }

    #[test]
    fn test_file_refinement_result_accepted() {
        let result = FileRefinementResult {
            file_path: PathBuf::from("src/main.rs"),
            original_content: "fn main() {}".to_string(),
            refined_content: "fn main() {\n    println!(\"Hello\");\n}".to_string(),
            success: true,
            improvements: vec!["readability".to_string()],
            validation_errors: Vec::new(),
            validation_warnings: Vec::new(),
            accepted: true,
            pass_number: 1,
        };

        assert!(result.success);
        assert!(result.accepted);
        assert_eq!(result.improvements.len(), 1);
        assert_eq!(result.validation_errors.len(), 0);
    }

    #[test]
    fn test_file_refinement_result_rejected() {
        let result = FileRefinementResult {
            file_path: PathBuf::from("src/lib.rs"),
            original_content: "pub fn add(a: i32, b: i32) -> i32 { a + b }".to_string(),
            refined_content: "INVALID CODE".to_string(),
            success: true,
            improvements: Vec::new(),
            validation_errors: vec!["Syntax error".to_string()],
            validation_warnings: Vec::new(),
            accepted: false,
            pass_number: 1,
        };

        assert!(result.success);
        assert!(!result.accepted);
        assert_eq!(result.validation_errors.len(), 1);
    }

    #[test]
    fn test_mode2_result_success() {
        let result = Mode2Result {
            success: true,
            file_results: Vec::new(),
            validation_results: ValidationResults {
                passed: true,
                errors: Vec::new(),
                warnings: Vec::new(),
                total_files: 0,
                files_with_errors: 0,
                files_with_warnings: 0,
            },
            refined_files: 5,
            rejected_files: 0,
            total_passes: 1,
            duration_ms: 5000,
            rolled_back: false,
            rollback_reason: None,
        };

        assert!(result.success);
        assert_eq!(result.refined_files, 5);
        assert_eq!(result.rejected_files, 0);
        assert!(!result.rolled_back);
    }

    #[test]
    fn test_mode2_result_with_rollback() {
        let result = Mode2Result {
            success: false,
            file_results: Vec::new(),
            validation_results: ValidationResults {
                passed: false,
                errors: vec![crate::generation::orchestrator::ValidationError {
                    file: "src/main.rs".to_string(),
                    message: "Syntax error".to_string(),
                    code: "SYNTAX_ERROR".to_string(),
                    line: Some(10),
                }],
                warnings: Vec::new(),
                total_files: 1,
                files_with_errors: 1,
                files_with_warnings: 0,
            },
            refined_files: 0,
            rejected_files: 1,
            total_passes: 1,
            duration_ms: 3000,
            rolled_back: true,
            rollback_reason: Some("Validation failed, rolling back to Mode 1".to_string()),
        };

        assert!(!result.success);
        assert_eq!(result.rejected_files, 1);
        assert!(result.rolled_back);
        assert!(result.rollback_reason.is_some());
    }

    #[test]
    fn test_mode2_executor_creation() {
        let config = Mode2Config::default();
        let executor = Mode2Executor::new(config);
        assert!(!executor.config.enabled);
        assert!(executor.llm_client.is_none());
    }

    #[test]
    fn test_mode2_executor_with_config() {
        let config = Mode2Config {
            enabled: true,
            model: "llama2".to_string(),
            ..Default::default()
        };
        let executor = Mode2Executor::new(config);
        assert!(executor.config.enabled);
        assert_eq!(executor.config.model, "llama2");
    }

    #[test]
    fn test_similarity_calculation() {
        let executor = Mode2Executor::new(Mode2Config::default());

        let original = "fn main() {\n    println!(\"Hello\");\n}";
        let refined = "fn main() {\n    println!(\"Hello\");\n}";
        let similarity = executor.calculate_similarity(original, refined);
        assert_eq!(similarity, 1.0);

        let original = "fn main() {}";
        let refined = "fn main() {\n    println!(\"Hello\");\n}";
        let similarity = executor.calculate_similarity(original, refined);
        assert!(similarity >= 0.0 && similarity <= 1.0);
    }

    #[test]
    fn test_should_refine_file_with_empty_list() {
        let executor = Mode2Executor::new(Mode2Config::default());
        let context = Mode2Context {
            project_id: "test".to_string(),
            metadata: HashMap::new(),
            standards: String::new(),
            workspace_rules: String::new(),
            files_to_refine: Vec::new(),
            constraints: Vec::new(),
        };

        let file_path = PathBuf::from("src/main.rs");
        assert!(executor.should_refine_file(&file_path, &context));
    }

    #[test]
    fn test_should_refine_file_with_list() {
        let executor = Mode2Executor::new(Mode2Config::default());
        let context = Mode2Context {
            project_id: "test".to_string(),
            metadata: HashMap::new(),
            standards: String::new(),
            workspace_rules: String::new(),
            files_to_refine: vec!["src/main.rs".to_string()],
            constraints: Vec::new(),
        };

        let file_path = PathBuf::from("src/main.rs");
        assert!(executor.should_refine_file(&file_path, &context));

        let file_path = PathBuf::from("src/lib.rs");
        assert!(!executor.should_refine_file(&file_path, &context));
    }
}

