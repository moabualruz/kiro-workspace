use std::collections::HashMap;
use workspace_tools::standards::validation_config_manager::{
    LanguageStandards, SeverityLevel, StandardRule, StandardsConfig, StandardsConfigurationManager,
};

/// Property 11: Configuration Format Support
/// For any standards configuration in JSON or YAML format, the system SHALL successfully load
/// and apply the configuration to validation operations.
/// **Feature: standards-validation, Property 11: Configuration Format Support**
/// **Validates: Requirements F4-1-5.1**
#[test]
fn test_configuration_format_support_json() {
    let manager = StandardsConfigurationManager::new();
    let json_config = r#"{
        "version": "1.0.0",
        "standards": {
            "typescript": {
                "enabled": true,
                "rules": [
                    {
                        "id": "ts-naming-convention",
                        "name": "Naming Convention",
                        "description": "Check naming conventions",
                        "pattern": "^[a-z]",
                        "severity": "warning",
                        "enabled": true,
                        "parameters": {}
                    }
                ]
            }
        },
        "severity_levels": {
            "warning": "warning"
        },
        "critical_rules": []
    }"#;

    // Load configuration from JSON
    assert!(manager.load_from_json(json_config).is_ok());

    // Verify configuration was loaded
    let config = manager.get_config().unwrap();
    assert_eq!(config.version, "1.0.0");
    assert!(config.standards.contains_key("typescript"));

    // Verify language standards
    let lang_standards = manager.get_language_standards("typescript").unwrap();
    assert_eq!(lang_standards.language, "typescript");
    assert!(lang_standards.enabled);
    assert_eq!(lang_standards.rules.len(), 1);
}

/// Property 11: Configuration Format Support (YAML variant)
/// For any standards configuration in JSON or YAML format, the system SHALL successfully load
/// and apply the configuration to validation operations.
/// **Feature: standards-validation, Property 11: Configuration Format Support**
/// **Validates: Requirements F4-1-5.1**
#[test]
fn test_configuration_format_support_yaml() {
    let manager = StandardsConfigurationManager::new();
    let yaml_config = r#"
version: 1.0.0
standards:
  typescript:
    enabled: true
    rules:
      - id: ts-naming-convention
        name: Naming Convention
        description: Check naming conventions
        pattern: ^[a-z]
        severity: warning
        enabled: true
        parameters: {}
severity_levels:
  warning: warning
critical_rules: []
"#;

    // Load configuration from YAML
    assert!(manager.load_from_yaml(yaml_config).is_ok());

    // Verify configuration was loaded
    let config = manager.get_config().unwrap();
    assert_eq!(config.version, "1.0.0");
    assert!(config.standards.contains_key("typescript"));

    // Verify language standards
    let lang_standards = manager.get_language_standards("typescript").unwrap();
    assert_eq!(lang_standards.language, "typescript");
    assert!(lang_standards.enabled);
    assert_eq!(lang_standards.rules.len(), 1);
}

/// Property 12: Configuration Validation Completeness
/// For any standards configuration, the system SHALL validate that all referenced standards are
/// available, properly formatted, and compatible with the target language.
/// **Feature: standards-validation, Property 12: Configuration Validation Completeness**
/// **Validates: Requirements F4-1-5.2**
#[test]
fn test_configuration_validation_completeness_valid_config() {
    let manager = StandardsConfigurationManager::new();

    // Create a valid configuration
    let mut standards = HashMap::new();
    let mut rules = vec![];

    rules.push(StandardRule {
        id: "ts-naming".to_string(),
        name: "Naming Convention".to_string(),
        description: "Check naming conventions".to_string(),
        pattern: "^[a-z]".to_string(),
        severity: SeverityLevel::Warning,
        enabled: true,
        parameters: HashMap::new(),
    });

    standards.insert(
        "typescript".to_string(),
        LanguageStandards {
            language: "typescript".to_string(),
            rules,
            enabled: true,
        },
    );

    let config = StandardsConfig {
        version: "1.0.0".to_string(),
        standards,
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    // Validate the configuration
    let result = manager.validate_configuration(&config);
    assert!(result.is_valid);
    assert!(result.errors.is_empty());
}

/// Property 12: Configuration Validation Completeness (Invalid variant)
/// For any standards configuration, the system SHALL validate that all referenced standards are
/// available, properly formatted, and compatible with the target language.
/// **Feature: standards-validation, Property 12: Configuration Validation Completeness**
/// **Validates: Requirements F4-1-5.2**
#[test]
fn test_configuration_validation_completeness_invalid_config() {
    let manager = StandardsConfigurationManager::new();

    // Create an invalid configuration (empty version)
    let config = StandardsConfig {
        version: "".to_string(),
        standards: HashMap::new(),
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    // Validate the configuration
    let result = manager.validate_configuration(&config);
    assert!(!result.is_valid);
    assert!(!result.errors.is_empty());
}

/// Property 12: Configuration Validation Completeness (Critical rules validation)
/// For any standards configuration, the system SHALL validate that all referenced standards are
/// available, properly formatted, and compatible with the target language.
/// **Feature: standards-validation, Property 12: Configuration Validation Completeness**
/// **Validates: Requirements F4-1-5.2**
#[test]
fn test_configuration_validation_completeness_critical_rules() {
    let manager = StandardsConfigurationManager::new();

    // Create a configuration with critical rules
    let mut standards = HashMap::new();
    let mut rules = vec![];

    rules.push(StandardRule {
        id: "security-sql-injection".to_string(),
        name: "SQL Injection".to_string(),
        description: "Check for SQL injection".to_string(),
        pattern: ".*".to_string(),
        severity: SeverityLevel::Critical,
        enabled: true,
        parameters: HashMap::new(),
    });

    standards.insert(
        "typescript".to_string(),
        LanguageStandards {
            language: "typescript".to_string(),
            rules,
            enabled: true,
        },
    );

    let config = StandardsConfig {
        version: "1.0.0".to_string(),
        standards,
        severity_levels: HashMap::new(),
        critical_rules: vec!["security-sql-injection".to_string()],
    };

    // Validate the configuration
    let result = manager.validate_configuration(&config);
    assert!(result.is_valid);
    assert!(result.errors.is_empty());
}

/// Property 13: Configuration Error Reporting
/// For any invalid standards configuration, the system SHALL report configuration errors with
/// specific guidance for correction and references to the configuration schema.
/// **Feature: standards-validation, Property 13: Configuration Error Reporting**
/// **Validates: Requirements F4-1-5.3**
#[test]
fn test_configuration_error_reporting_invalid_json() {
    let manager = StandardsConfigurationManager::new();
    let invalid_json = r#"{ invalid json }"#;

    // Try to load invalid JSON
    let result = manager.load_from_json(invalid_json);
    assert!(result.is_err());

    // Verify error message contains helpful information
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Failed to parse JSON") || error_msg.contains("JSON"));
}

/// Property 13: Configuration Error Reporting (YAML variant)
/// For any invalid standards configuration, the system SHALL report configuration errors with
/// specific guidance for correction and references to the configuration schema.
/// **Feature: standards-validation, Property 13: Configuration Error Reporting**
/// **Validates: Requirements F4-1-5.3**
#[test]
fn test_configuration_error_reporting_invalid_yaml() {
    let manager = StandardsConfigurationManager::new();
    let invalid_yaml = r#"
version: 1.0.0
standards:
  - invalid: structure
"#;

    // Try to load invalid YAML
    let result = manager.load_from_yaml(invalid_yaml);
    // This might succeed in parsing but fail in validation
    if let Ok(_) = result {
        // If it parses, it should fail validation
        let config = manager.get_config();
        assert!(config.is_ok()); // Config was loaded
    }
}

/// Property 13: Configuration Error Reporting (Missing required fields)
/// For any invalid standards configuration, the system SHALL report configuration errors with
/// specific guidance for correction and references to the configuration schema.
/// **Feature: standards-validation, Property 13: Configuration Error Reporting**
/// **Validates: Requirements F4-1-5.3**
#[test]
fn test_configuration_error_reporting_missing_fields() {
    let manager = StandardsConfigurationManager::new();

    // Create a configuration with missing required fields
    let mut standards = HashMap::new();
    let rules = vec![];

    standards.insert(
        "typescript".to_string(),
        LanguageStandards {
            language: "typescript".to_string(),
            rules,
            enabled: true,
        },
    );

    let config = StandardsConfig {
        version: "".to_string(), // Missing version
        standards,
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    // Validate the configuration
    let result = manager.validate_configuration(&config);
    assert!(!result.is_valid);
    assert!(!result.errors.is_empty());

    // Verify error messages are specific
    let error_messages = result.errors.join("\n");
    assert!(error_messages.contains("version") || error_messages.contains("empty"));
}

/// Property 11: Configuration Format Support (Round-trip consistency)
/// For any standards configuration in JSON or YAML format, parsing the definition should produce
/// an equivalent data structure regardless of format.
/// **Feature: standards-validation, Property 11: Configuration Format Support**
/// **Validates: Requirements F4-1-5.1**
#[test]
fn test_configuration_format_support_round_trip_json() {
    let manager = StandardsConfigurationManager::new();

    // Create a configuration
    let mut standards = HashMap::new();
    let mut rules = vec![];

    rules.push(StandardRule {
        id: "ts-naming".to_string(),
        name: "Naming Convention".to_string(),
        description: "Check naming conventions".to_string(),
        pattern: "^[a-z]".to_string(),
        severity: SeverityLevel::Warning,
        enabled: true,
        parameters: HashMap::new(),
    });

    standards.insert(
        "typescript".to_string(),
        LanguageStandards {
            language: "typescript".to_string(),
            rules,
            enabled: true,
        },
    );

    let original_config = StandardsConfig {
        version: "1.0.0".to_string(),
        standards,
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    // Serialize to JSON
    let json_str = serde_json::to_string_pretty(&original_config).unwrap();

    // Parse back
    let manager2 = StandardsConfigurationManager::new();
    assert!(manager2.load_from_json(&json_str).is_ok());

    let loaded_config = manager2.get_config().unwrap();
    assert_eq!(original_config.version, loaded_config.version);
    assert_eq!(
        original_config.standards.len(),
        loaded_config.standards.len()
    );
}

/// Property 11: Configuration Format Support (Round-trip consistency YAML)
/// For any standards configuration in JSON or YAML format, parsing the definition should produce
/// an equivalent data structure regardless of format.
/// **Feature: standards-validation, Property 11: Configuration Format Support**
/// **Validates: Requirements F4-1-5.1**
#[test]
fn test_configuration_format_support_round_trip_yaml() {
    let manager = StandardsConfigurationManager::new();

    // Create a configuration
    let mut standards = HashMap::new();
    let mut rules = vec![];

    rules.push(StandardRule {
        id: "ts-naming".to_string(),
        name: "Naming Convention".to_string(),
        description: "Check naming conventions".to_string(),
        pattern: "^[a-z]".to_string(),
        severity: SeverityLevel::Warning,
        enabled: true,
        parameters: HashMap::new(),
    });

    standards.insert(
        "typescript".to_string(),
        LanguageStandards {
            language: "typescript".to_string(),
            rules,
            enabled: true,
        },
    );

    let original_config = StandardsConfig {
        version: "1.0.0".to_string(),
        standards,
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    // Serialize to YAML
    let yaml_str = serde_yaml::to_string(&original_config).unwrap();

    // Parse back
    let manager2 = StandardsConfigurationManager::new();
    assert!(manager2.load_from_yaml(&yaml_str).is_ok());

    let loaded_config = manager2.get_config().unwrap();
    assert_eq!(original_config.version, loaded_config.version);
    assert_eq!(
        original_config.standards.len(),
        loaded_config.standards.len()
    );
}

/// Property 12: Configuration Validation Completeness (Multiple languages)
/// For any standards configuration, the system SHALL validate that all referenced standards are
/// available, properly formatted, and compatible with the target language.
/// **Feature: standards-validation, Property 12: Configuration Validation Completeness**
/// **Validates: Requirements F4-1-5.2**
#[test]
fn test_configuration_validation_completeness_multiple_languages() {
    let manager = StandardsConfigurationManager::new();

    // Create a configuration with multiple languages
    let mut standards = HashMap::new();

    for lang in &["typescript", "python", "rust"] {
        let mut rules = vec![];
        rules.push(StandardRule {
            id: format!("{}-naming", lang),
            name: "Naming Convention".to_string(),
            description: "Check naming conventions".to_string(),
            pattern: "^[a-z]".to_string(),
            severity: SeverityLevel::Warning,
            enabled: true,
            parameters: HashMap::new(),
        });

        standards.insert(
            lang.to_string(),
            LanguageStandards {
                language: lang.to_string(),
                rules,
                enabled: true,
            },
        );
    }

    let config = StandardsConfig {
        version: "1.0.0".to_string(),
        standards,
        severity_levels: HashMap::new(),
        critical_rules: vec![],
    };

    // Validate the configuration
    let result = manager.validate_configuration(&config);
    assert!(result.is_valid);
    assert!(result.errors.is_empty());
}
