#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_validation_result_creation() {
        let result = ComplianceValidationResult::new();

        assert!(result.is_compliant);
        assert!(result.violations.is_empty());
        assert!(result.warnings.is_empty());
        assert!(result.recommendations.is_empty());
    }

    #[test]
    fn test_compliance_validation_result_add_violation() {
        let mut result = ComplianceValidationResult::new();

        let violation = SimpleComplianceViolation {
            id: "TEST".to_string(),
            description: "Test violation".to_string(),
            severity: "Error".to_string(),
            remediation: None,
        };

        result.add_violation(violation);

        assert!(!result.is_compliant);
        assert_eq!(result.violations.len(), 1);
    }

    #[test]
    fn test_compliance_validation_result_add_warning() {
        let mut result = ComplianceValidationResult::new();

        result.add_warning("Test warning".to_string());

        assert!(result.is_compliant);
        assert_eq!(result.warnings.len(), 1);
    }

    #[test]
    fn test_compliance_validation_result_add_recommendation() {
        let mut result = ComplianceValidationResult::new();

        result.add_recommendation("Test recommendation".to_string());

        assert_eq!(result.recommendations.len(), 1);
    }

    #[test]
    fn test_compliance_feature_name() {
        assert_eq!(ComplianceFeature::DocumentCollection.name(), "Document Collection");
        assert_eq!(ComplianceFeature::BoilerplateGeneration.name(), "Boilerplate Generation");
        assert_eq!(ComplianceFeature::GovernanceEnforcement.name(), "Governance Enforcement");
    }

    #[test]
    fn test_document_collection_compliance_rules_default() {
        let rules = DocumentCollectionComplianceRules::default();

        assert_eq!(rules.max_document_size, 100 * 1024 * 1024);
        assert!(!rules.allowed_types.is_empty());
        assert!(rules.require_description);
        assert!(rules.require_metadata);
    }

    #[test]
    fn test_boilerplate_generation_compliance_rules_default() {
        let rules = BoilerplateGenerationComplianceRules::default();

        assert!(rules.require_security_features);
        assert!(rules.require_compliance_features);
        assert!(rules.require_monitoring_features);
        assert!(rules.require_documentation);
    }

    #[test]
    fn test_unified_compliance_validator_creation() {
        let validator = UnifiedComplianceValidator::new();

        assert!(!validator.document_rules.allowed_types.is_empty());
        assert!(validator.boilerplate_rules.require_security_features);
    }

    #[test]
    fn test_validate_document_collection_compliant() {
        let validator = UnifiedComplianceValidator::new();

        let result = validator
            .validate_document_collection(
                "proj-1",
                5,
                &vec!["requirement".to_string(), "specification".to_string()],
                50 * 1024 * 1024,
            )
            .unwrap();

        assert!(result.is_compliant);
    }

    #[test]
    fn test_validate_document_collection_invalid_type() {
        let validator = UnifiedComplianceValidator::new();

        let result = validator
            .validate_document_collection(
                "proj-1",
                1,
                &vec!["invalid_type".to_string()],
                1024,
            )
            .unwrap();

        assert!(!result.is_compliant);
        assert!(!result.violations.is_empty());
    }

    #[test]
    fn test_validate_boilerplate_generation_compliant() {
        let validator = UnifiedComplianceValidator::new();

        let result = validator
            .validate_boilerplate_generation(
                "proj-1",
                "spring-boot",
                &vec![
                    "security".to_string(),
                    "compliance".to_string(),
                    "monitoring".to_string(),
                ],
                true,
                true,
            )
            .unwrap();

        assert!(result.is_compliant);
    }

    #[test]
    fn test_validate_boilerplate_generation_missing_security() {
        let validator = UnifiedComplianceValidator::new();

        let result = validator
            .validate_boilerplate_generation(
                "proj-1",
                "spring-boot",
                &vec!["compliance".to_string()],
                true,
                true,
            )
            .unwrap();

        assert!(!result.is_compliant);
        assert!(!result.violations.is_empty());
    }

    #[test]
    fn test_validate_unified_compliant() {
        let validator = UnifiedComplianceValidator::new();

        let result = validator
            .validate_unified(
                "proj-1",
                5,
                &vec!["requirement".to_string()],
                50 * 1024 * 1024,
                "spring-boot",
                &vec![
                    "security".to_string(),
                    "compliance".to_string(),
                    "monitoring".to_string(),
                ],
                true,
                true,
            )
            .unwrap();

        assert!(result.is_compliant);
    }

    #[test]
    fn test_compliance_validation_result_summary() {
        let mut result = ComplianceValidationResult::new();
        result.add_warning("Test warning".to_string());
        result.add_recommendation("Test recommendation".to_string());

        let summary = result.get_summary();

        assert!(summary.contains("0 violations"));
        assert!(summary.contains("1 warnings"));
        assert!(summary.contains("1 recommendations"));
    }

    #[test]
    fn test_compliance_validation_result_detailed_report() {
        let mut result = ComplianceValidationResult::new();
        result.add_warning("Test warning".to_string());

        let report = result.get_detailed_report();

        assert!(report.contains("COMPLIANT"));
        assert!(report.contains("Warnings"));
    }
}

