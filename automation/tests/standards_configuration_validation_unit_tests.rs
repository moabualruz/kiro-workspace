use workspace_tools::standards::{
    StandardDefinition, StandardProfile, StandardReference, Severity,
};
use workspace_tools::standards::configuration::{
    RuleExample, StandardCategory, StandardRuleDefinition,
};
use workspace_tools::standards::pattern_validator::PatternValidator;
use workspace_tools::standards::schema_validator::StandardSchemaValidator;
use workspace_tools::standards::configuration::ConfigurationParser;

/// Test invalid schema detection - empty ID
#[test]
fn test_invalid_schema_detection_empty_id() {
    let standard = StandardDefinition {
        id: String::new(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "test-rule".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("ID cannot be empty"));
}

/// Test invalid schema detection - invalid ID format
#[test]
fn test_invalid_schema_detection_invalid_id_format() {
    let standard = StandardDefinition {
        id: "Invalid ID With Spaces".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "test-rule".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Invalid ID format"));
}

/// Test invalid schema detection - ID starting with hyphen
#[test]
fn test_invalid_schema_detection_id_starting_with_hyphen() {
    let standard = StandardDefinition {
        id: "-invalid-id".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "test-rule".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Invalid ID format"));
}

/// Test duplicate rule ID detection
#[test]
fn test_duplicate_rule_id_detection() {
    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![
            StandardRuleDefinition {
                id: "duplicate-id".to_string(),
                name: "Rule 1".to_string(),
                description: "First rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            },
            StandardRuleDefinition {
                id: "duplicate-id".to_string(),
                name: "Rule 2".to_string(),
                description: "Second rule".to_string(),
                pattern: "^[a-z]".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            },
        ],
        tags: vec![],
        documentation_url: None,
    };

    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Duplicate rule ID"));
}

/// Test duplicate rule ID detection with multiple duplicates
#[test]
fn test_duplicate_rule_id_detection_multiple() {
    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![
            StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "First rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            },
            StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1 Duplicate".to_string(),
                description: "Duplicate of first rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            },
            StandardRuleDefinition {
                id: "rule-2".to_string(),
                name: "Rule 2".to_string(),
                description: "Second rule".to_string(),
                pattern: "^[a-z]".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            },
            StandardRuleDefinition {
                id: "rule-2".to_string(),
                name: "Rule 2 Duplicate".to_string(),
                description: "Duplicate of second rule".to_string(),
                pattern: "^[a-z]".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            },
        ],
        tags: vec![],
        documentation_url: None,
    };

    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    // Should detect at least one duplicate
    assert!(error_msg.contains("Duplicate rule ID"));
}

/// Test missing reference detection - empty standard ID in profile
#[test]
fn test_missing_reference_detection_empty_standard_id() {
    let profile = StandardProfile {
        id: "test-profile".to_string(),
        name: "Test Profile".to_string(),
        description: "A test profile".to_string(),
        technology_stack: vec!["TypeScript".to_string()],
        standards: vec![StandardReference {
            standard_id: String::new(),
            version: "1.0.0".to_string(),
            severity_override: None,
        }],
        created_at: None,
        updated_at: None,
    };

    let result = StandardSchemaValidator::validate_profile(&profile);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Standard ID cannot be empty"));
}

/// Test missing reference detection - empty version in profile
#[test]
fn test_missing_reference_detection_empty_version() {
    let profile = StandardProfile {
        id: "test-profile".to_string(),
        name: "Test Profile".to_string(),
        description: "A test profile".to_string(),
        technology_stack: vec!["TypeScript".to_string()],
        standards: vec![StandardReference {
            standard_id: "naming-conventions".to_string(),
            version: String::new(),
            severity_override: None,
        }],
        created_at: None,
        updated_at: None,
    };

    let result = StandardSchemaValidator::validate_profile(&profile);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("version cannot be empty"));
}

/// Test error message quality - includes field name
#[test]
fn test_error_message_quality_includes_field_name() {
    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: String::new(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "test-rule".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("name"));
}

/// Test error message quality - includes guidance
#[test]
fn test_error_message_quality_includes_guidance() {
    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "invalid-version".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "test-rule".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Guidance"));
}

/// Test error message quality - includes specific error details
#[test]
fn test_error_message_quality_includes_specific_details() {
    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "test-rule".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "[invalid(".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Invalid regex pattern"));
}

/// Test pattern validation error messages
#[test]
fn test_pattern_validation_error_messages() {
    let result = PatternValidator::validate_pattern_detailed("[invalid(");
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(!error.guidance.is_empty());
    assert!(error.guidance.contains("parentheses") || error.guidance.contains("bracket"));
}

/// Test pattern validation with unclosed group
#[test]
fn test_pattern_validation_unclosed_group_guidance() {
    let result = PatternValidator::validate_pattern_detailed("^[A-Z");
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(error.guidance.contains("bracket"));
}

/// Test pattern validation with invalid escape
#[test]
fn test_pattern_validation_invalid_escape_guidance() {
    let result = PatternValidator::validate_pattern_detailed("^[A-Z]\\q$");
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(!error.guidance.is_empty());
}

/// Test validation error for empty rules list
#[test]
fn test_validation_error_empty_rules_list() {
    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![],
        tags: vec![],
        documentation_url: None,
    };

    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("must contain at least one rule"));
}

/// Test validation error for empty profile standards
#[test]
fn test_validation_error_empty_profile_standards() {
    let profile = StandardProfile {
        id: "test-profile".to_string(),
        name: "Test Profile".to_string(),
        description: "A test profile".to_string(),
        technology_stack: vec!["TypeScript".to_string()],
        standards: vec![],
        created_at: None,
        updated_at: None,
    };

    let result = StandardSchemaValidator::validate_profile(&profile);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("must reference at least one standard"));
}

/// Test validation error for empty technology stack
#[test]
fn test_validation_error_empty_technology_stack() {
    let profile = StandardProfile {
        id: "test-profile".to_string(),
        name: "Test Profile".to_string(),
        description: "A test profile".to_string(),
        technology_stack: vec![],
        standards: vec![StandardReference {
            standard_id: "naming-conventions".to_string(),
            version: "1.0.0".to_string(),
            severity_override: None,
        }],
        created_at: None,
        updated_at: None,
    };

    let result = StandardSchemaValidator::validate_profile(&profile);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("must specify at least one technology"));
}

/// Test validation error for invalid version format
#[test]
fn test_validation_error_invalid_version_format() {
    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "test-rule".to_string(),
            name: "Test Rule".to_string(),
            description: "A test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Invalid version format"));
}

/// Test validation error for invalid version format in profile
#[test]
fn test_validation_error_invalid_version_format_in_profile() {
    let profile = StandardProfile {
        id: "test-profile".to_string(),
        name: "Test Profile".to_string(),
        description: "A test profile".to_string(),
        technology_stack: vec!["TypeScript".to_string()],
        standards: vec![StandardReference {
            standard_id: "naming-conventions".to_string(),
            version: "1.0".to_string(),
            severity_override: None,
        }],
        created_at: None,
        updated_at: None,
    };

    let result = StandardSchemaValidator::validate_profile(&profile);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("Invalid version format"));
}

/// Test multiple validation errors are reported
#[test]
fn test_multiple_validation_errors_reported() {
    let standard = StandardDefinition {
        id: String::new(),
        name: String::new(),
        description: String::new(),
        category: StandardCategory::Naming,
        version: String::new(),
        author: String::new(),
        license: String::new(),
        rules: vec![],
        tags: vec![],
        documentation_url: None,
    };

    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    // Should report multiple errors
    assert!(error_msg.contains("cannot be empty"));
}

/// Test guidance for specific fields
#[test]
fn test_guidance_for_specific_fields() {
    let guidance_id = StandardSchemaValidator::get_guidance_for_field("id");
    assert!(guidance_id.contains("lowercase"));

    let guidance_version = StandardSchemaValidator::get_guidance_for_field("version");
    assert!(guidance_version.contains("semantic"));

    let guidance_pattern = StandardSchemaValidator::get_guidance_for_field("pattern");
    assert!(guidance_pattern.contains("regex"));
}
