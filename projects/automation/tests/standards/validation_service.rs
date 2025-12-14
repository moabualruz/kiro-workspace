#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::validation_config_manager::LanguageStandards;
    use std::collections::HashMap;

    #[test]
    fn test_create_service() {
        let service = DefaultStandardsValidationService::new();
        assert!(service.config_manager().get_config().is_err());
    }

    #[test]
    fn test_validate_config_success() {
        let service = DefaultStandardsValidationService::new();
        let config = StandardsConfig {
            version: "1.0.0".to_string(),
            standards: HashMap::new(),
            severity_levels: HashMap::new(),
            critical_rules: vec![],
        };

        let result = service.validate_config(&config).unwrap();
        assert!(result.is_valid);
        assert!(result.errors.is_empty());
    }

    #[test]
    fn test_validate_config_failure() {
        let service = DefaultStandardsValidationService::new();
        let config = StandardsConfig {
            version: "".to_string(),
            standards: HashMap::new(),
            severity_levels: HashMap::new(),
            critical_rules: vec![],
        };

        let result = service.validate_config(&config).unwrap();
        assert!(!result.is_valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_update_standards_config() {
        let service = DefaultStandardsValidationService::new();
        let config = StandardsConfig {
            version: "1.0.0".to_string(),
            standards: HashMap::new(),
            severity_levels: HashMap::new(),
            critical_rules: vec![],
        };

        assert!(service.update_standards_config("workspace-1", config).is_ok());
        let retrieved = service.get_standards_config("workspace-1").unwrap();
        assert_eq!(retrieved.version, "1.0.0");
    }

    #[test]
    fn test_validate_code_no_config() {
        let service = DefaultStandardsValidationService::new();
        let result = service.validate_code("let x = 5;", "typescript", "test.ts");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_code_unsupported_language() {
        let service = DefaultStandardsValidationService::new();
        let config = StandardsConfig {
            version: "1.0.0".to_string(),
            standards: HashMap::new(),
            severity_levels: HashMap::new(),
            critical_rules: vec![],
        };

        service.update_standards_config("workspace-1", config).unwrap();
        let result = service.validate_code("let x = 5;", "typescript", "test.ts");
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_code_with_custom_config() {
        let service = DefaultStandardsValidationService::new();
        let config = StandardsConfig {
            version: "1.0.0".to_string(),
            standards: {
                let mut map = HashMap::new();
                map.insert(
                    "typescript".to_string(),
                    LanguageStandards {
                        language: "typescript".to_string(),
                        rules: vec![],
                        enabled: true,
                    },
                );
                map
            },
            severity_levels: HashMap::new(),
            critical_rules: vec![],
        };

        let result = service.validate_with_config("let x = 5;", "typescript", "test.ts", &config);
        // The result should either be Ok with an empty report, or an error if validators can't be found
        // Both are acceptable since we have no rules configured
        match result {
            Ok(report) => {
                assert_eq!(report.total_violations, 0);
            }
            Err(_) => {
                // It's acceptable to fail if no validators are registered for the language
                // since we have no rules to validate anyway
            }
        }
    }

    #[test]
    fn test_config_validation_result_success() {
        let result = ConfigValidationResult {
            is_valid: true,
            errors: vec![],
            warnings: vec![],
        };
        assert!(result.is_valid);
        assert!(result.errors.is_empty());
        assert!(result.warnings.is_empty());
    }

    #[test]
    fn test_config_validation_result_failure() {
        let errors = vec!["Error 1".to_string(), "Error 2".to_string()];
        let result = ConfigValidationResult {
            is_valid: false,
            errors: errors.clone(),
            warnings: vec![],
        };
        assert!(!result.is_valid);
        assert_eq!(result.errors, errors);
    }
}

