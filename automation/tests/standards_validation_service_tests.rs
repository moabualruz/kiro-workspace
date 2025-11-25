use std::collections::HashMap;
use workspace_tools::standards::validation_config_manager::{LanguageStandards, StandardsConfig};
use workspace_tools::standards::validation_service::{
    DefaultStandardsValidationService, StandardsValidationService,
};

#[test]
fn test_validation_service_creation() {
    let service = DefaultStandardsValidationService::new();
    assert!(service.config_manager().get_config().is_err());
}

#[test]
fn test_validation_service_update_config() {
    let service = DefaultStandardsValidationService::new();
    let config = StandardsConfig {
        version: "1.0.0".to_string(),
        standards: HashMap::new(),
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    assert!(service
        .update_standards_config("workspace-1", config)
        .is_ok());
    let retrieved = service.get_standards_config("workspace-1").unwrap();
    assert_eq!(retrieved.version, "1.0.0");
}

#[test]
fn test_validation_service_validate_config() {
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
fn test_validation_service_validate_code_no_config() {
    let service = DefaultStandardsValidationService::new();
    let result = service.validate_code("let x = 5;", "typescript", "test.ts");
    assert!(result.is_err());
}

#[test]
fn test_validation_service_validate_code_unsupported_language() {
    let service = DefaultStandardsValidationService::new();
    let config = StandardsConfig {
        version: "1.0.0".to_string(),
        standards: HashMap::new(),
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    service
        .update_standards_config("workspace-1", config)
        .unwrap();
    let result = service.validate_code("let x = 5;", "typescript", "test.ts");
    assert!(result.is_err());
}

#[test]
fn test_validation_service_validate_code_with_custom_config() {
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

    // Validators are registered by default, so validation should succeed
    // even with an empty rules list
    let result = service.validate_with_config("let x = 5;", "typescript", "test.ts", &config);
    assert!(result.is_ok());
}

#[test]
fn test_validation_service_validate_code_with_disabled_language() {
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
                    enabled: false,
                },
            );
            map
        },
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    let result = service.validate_with_config("let x = 5;", "typescript", "test.ts", &config);
    assert!(result.is_ok());
    let report = result.unwrap();
    assert_eq!(report.total_violations, 0);
}

#[test]
fn test_validation_service_multiple_languages() {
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
            map.insert(
                "python".to_string(),
                LanguageStandards {
                    language: "python".to_string(),
                    rules: vec![],
                    enabled: true,
                },
            );
            map
        },
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    service
        .update_standards_config("workspace-1", config)
        .unwrap();

    // Validators are registered by default, so validation should succeed
    // even with an empty rules list
    let ts_result = service.validate_code("let x = 5;", "typescript", "test.ts");
    assert!(ts_result.is_ok());

    let py_result = service.validate_code("x = 5", "python", "test.py");
    assert!(py_result.is_ok());
}

#[test]
fn test_validation_service_config_validation_with_errors() {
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
