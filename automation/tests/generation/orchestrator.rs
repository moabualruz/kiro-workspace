#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generation_config_default() {
        let config = GenerationConfig::default();
        assert!(config.validate_output);
        assert!(config.update_metadata);
        assert!(config.create_audit_trail);
        assert_eq!(config.max_retries, 3);
        assert!(config.rollback_on_validation_failure);
    }

    #[test]
    fn test_generation_config_custom() {
        let config = GenerationConfig {
            project_id: "test-project".to_string(),
            validate_output: false,
            update_metadata: false,
            create_audit_trail: false,
            max_retries: 5,
            rollback_on_validation_failure: false,
        };

        assert_eq!(config.project_id, "test-project");
        assert!(!config.validate_output);
        assert!(!config.update_metadata);
        assert!(!config.create_audit_trail);
        assert_eq!(config.max_retries, 5);
        assert!(!config.rollback_on_validation_failure);
    }

    #[test]
    fn test_generated_file_creation() {
        let file = GeneratedFile {
            path: PathBuf::from("src/main.rs"),
            content: "fn main() {}".to_string(),
            source_template: "rust_main".to_string(),
            source_boilerplate: None,
            generated_at: chrono::Utc::now().to_rfc3339(),
            was_modified: false,
        };

        assert_eq!(file.path.to_string_lossy(), "src/main.rs");
        assert_eq!(file.source_template, "rust_main");
        assert!(file.source_boilerplate.is_none());
        assert!(!file.was_modified);
    }

    #[test]
    fn test_generated_file_with_boilerplate() {
        let file = GeneratedFile {
            path: PathBuf::from("src/lib.rs"),
            content: "pub mod utils;".to_string(),
            source_template: "rust_lib".to_string(),
            source_boilerplate: Some("rust_project".to_string()),
            generated_at: chrono::Utc::now().to_rfc3339(),
            was_modified: true,
        };

        assert_eq!(file.path.to_string_lossy(), "src/lib.rs");
        assert_eq!(file.source_template, "rust_lib");
        assert_eq!(file.source_boilerplate, Some("rust_project".to_string()));
        assert!(file.was_modified);
    }

    #[test]
    fn test_validation_results_success() {
        let results = ValidationResults {
            passed: true,
            errors: Vec::new(),
            warnings: Vec::new(),
            total_files: 5,
            files_with_errors: 0,
            files_with_warnings: 0,
        };

        assert!(results.passed);
        assert_eq!(results.total_files, 5);
        assert_eq!(results.errors.len(), 0);
        assert_eq!(results.warnings.len(), 0);
    }

    #[test]
    fn test_validation_results_with_errors() {
        let error = ValidationError {
            file: "src/main.rs".to_string(),
            message: "Syntax error".to_string(),
            code: "SYNTAX_ERROR".to_string(),
            line: Some(10),
        };

        let results = ValidationResults {
            passed: false,
            errors: vec![error],
            warnings: Vec::new(),
            total_files: 1,
            files_with_errors: 1,
            files_with_warnings: 0,
        };

        assert!(!results.passed);
        assert_eq!(results.errors.len(), 1);
        assert_eq!(results.files_with_errors, 1);
    }

    #[test]
    fn test_validation_results_with_warnings() {
        let warning = ValidationWarning {
            file: "src/lib.rs".to_string(),
            message: "Unused import".to_string(),
            code: "UNUSED_IMPORT".to_string(),
            line: Some(5),
        };

        let results = ValidationResults {
            passed: true,
            errors: Vec::new(),
            warnings: vec![warning],
            total_files: 1,
            files_with_errors: 0,
            files_with_warnings: 1,
        };

        assert!(results.passed);
        assert_eq!(results.warnings.len(), 1);
        assert_eq!(results.files_with_warnings, 1);
    }

    #[test]
    fn test_generation_statistics() {
        let stats = GenerationStatistics {
            total_files: 10,
            total_lines: 500,
            templates_applied: 3,
            boilerplates_applied: 2,
            duration_ms: 1500,
            conflicts_resolved: 1,
        };

        assert_eq!(stats.total_files, 10);
        assert_eq!(stats.total_lines, 500);
        assert_eq!(stats.templates_applied, 3);
        assert_eq!(stats.boilerplates_applied, 2);
        assert_eq!(stats.duration_ms, 1500);
        assert_eq!(stats.conflicts_resolved, 1);
    }

    #[test]
    fn test_generation_output_creation() {
        let file = GeneratedFile {
            path: PathBuf::from("src/main.rs"),
            content: "fn main() {}".to_string(),
            source_template: "rust_main".to_string(),
            source_boilerplate: None,
            generated_at: chrono::Utc::now().to_rfc3339(),
            was_modified: false,
        };

        let mut metadata_updates = HashMap::new();
        metadata_updates.insert(
            "generated_files".to_string(),
            serde_json::json!(vec!["src/main.rs"]),
        );

        let validation_results = ValidationResults {
            passed: true,
            errors: Vec::new(),
            warnings: Vec::new(),
            total_files: 1,
            files_with_errors: 0,
            files_with_warnings: 0,
        };

        let statistics = GenerationStatistics {
            total_files: 1,
            total_lines: 1,
            templates_applied: 1,
            boilerplates_applied: 0,
            duration_ms: 100,
            conflicts_resolved: 0,
        };

        let output = GenerationOutput {
            files: vec![file],
            metadata_updates,
            validation_results,
            statistics,
        };

        assert_eq!(output.files.len(), 1);
        assert!(output.validation_results.passed);
        assert_eq!(output.statistics.total_files, 1);
    }

    #[test]
    fn test_generation_stage_enum() {
        assert_eq!(
            GenerationStage::InputPreparation,
            GenerationStage::InputPreparation
        );
        assert_ne!(
            GenerationStage::InputPreparation,
            GenerationStage::TemplateLoading
        );
    }

    #[test]
    fn test_validation_error_creation() {
        let error = ValidationError {
            file: "src/main.rs".to_string(),
            message: "Syntax error at line 10".to_string(),
            code: "SYNTAX_ERROR".to_string(),
            line: Some(10),
        };

        assert_eq!(error.file, "src/main.rs");
        assert_eq!(error.code, "SYNTAX_ERROR");
        assert_eq!(error.line, Some(10));
    }

    #[test]
    fn test_validation_warning_creation() {
        let warning = ValidationWarning {
            file: "src/lib.rs".to_string(),
            message: "Unused variable".to_string(),
            code: "UNUSED_VAR".to_string(),
            line: Some(5),
        };

        assert_eq!(warning.file, "src/lib.rs");
        assert_eq!(warning.code, "UNUSED_VAR");
        assert_eq!(warning.line, Some(5));
    }
}

