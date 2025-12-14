#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::ValidationResult;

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
    fn test_integration_creation() {
        let integration = StandardsValidationIntegration::with_defaults(Arc::new(MockValidator));
        assert!(!integration.pipeline.should_block_generation(&PipelineValidationResult {
            passed: true,
            total_files: 0,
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
        }));
    }

    #[test]
    fn test_to_validation_results() {
        let integration = StandardsValidationIntegration::with_defaults(Arc::new(MockValidator));
        let pipeline_result = PipelineValidationResult {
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

        let validation_results = integration.to_validation_results(&pipeline_result);
        assert!(validation_results.passed);
        assert_eq!(validation_results.total_files, 1);
    }

    #[test]
    fn test_generate_report() {
        let integration = StandardsValidationIntegration::with_defaults(Arc::new(MockValidator));
        let pipeline_result = PipelineValidationResult {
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

        let report = integration.generate_report(&pipeline_result);
        assert!(report.contains("Standards Validation Report"));
    }
}

