#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::CodeLocation;

    struct MockValidator;

    impl StandardsValidator for MockValidator {
        fn validate_code(
            &self,
            _code: &str,
            _language: &str,
        ) -> StandardsEnforcementResult<ValidationResult> {
            Ok(ValidationResult::new())
        }

        fn validate_against_standard(
            &self,
            _code: &str,
            _standard: &StandardDefinition,
        ) -> StandardsEnforcementResult<Vec<StandardViolation>> {
            Ok(Vec::new())
        }

        fn validate_rule(
            &self,
            _code: &str,
            _standard_id: &str,
            _standard_name: &str,
            _rule: &StandardRuleDefinition,
        ) -> StandardsEnforcementResult<Vec<StandardViolation>> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn test_detect_language_typescript() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let path = PathBuf::from("src/services/user.service.ts");
        let language = pipeline.detect_language(&path).unwrap();
        assert_eq!(language, "typescript");
    }

    #[test]
    fn test_detect_language_python() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let path = PathBuf::from("src/models/user.py");
        let language = pipeline.detect_language(&path).unwrap();
        assert_eq!(language, "python");
    }

    #[test]
    fn test_detect_language_rust() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let path = PathBuf::from("src/lib.rs");
        let language = pipeline.detect_language(&path).unwrap();
        assert_eq!(language, "rust");
    }

    #[test]
    fn test_detect_language_unsupported() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let path = PathBuf::from("src/file.unknown");
        let result = pipeline.detect_language(&path);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_files_no_violations() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let files = vec![GeneratedFile {
            path: PathBuf::from("src/test.ts"),
            content: "const x = 1;".to_string(),
            source_template: "test".to_string(),
            source_boilerplate: None,
            generated_at: "2024-01-01T00:00:00Z".to_string(),
            was_modified: false,
        }];

        let result = pipeline.validate_files(&files).unwrap();
        assert!(result.passed);
        assert_eq!(result.total_files, 1);
        assert_eq!(result.total_violations, 0);
    }

    #[test]
    fn test_generate_violation_report() {
        let pipeline = StandardsValidationPipeline::with_defaults(Arc::new(MockValidator));
        let result = PipelineValidationResult {
            passed: true,
            total_files: 1,
            files_with_violations: 0,
            total_violations: 0,
            violations: Vec::new(),
            file_results: HashMap::new(),
            summary: crate::standards::generation_blocker::ViolationSummary {
                total: 0,
                critical: 0,
                errors: 0,
                warnings: 0,
                info: 0,
                should_block: false,
            },
            blocking_reason: None,
        };

        let report = pipeline.generate_violation_report(&result);
        assert!(report.contains("Standards Validation Report"));
        assert!(report.contains("PASSED"));
    }
}

