//! Property-Based Tests for Standards Export Documentation
//!
//! These tests verify that exported standards include documentation and examples
//! and that documentation is correctly formatted and accessible.
//!
//! **Feature: standards-configuration**

use workspace_tools::standards::{
    StandardDefinition, Severity,
};
use workspace_tools::standards::export_handler::{
    DefaultStandardsExportEngine, StandardExportFormat, StandardsExportEngine,
};
use workspace_tools::standards::configuration::{
    RuleExample, StandardCategory, StandardRuleDefinition,
};

/// Property 16: Export Documentation Inclusion
/// For any exported standard, the export SHALL include documentation and examples.
/// **Feature: standards-configuration, Property 16: Export Documentation Inclusion**
/// **Validates: Requirements F4-3-5.4**
#[tokio::test]
async fn property_export_documentation_inclusion_yaml() {
    let engine = DefaultStandardsExportEngine::new();

    let standard = StandardDefinition {
        id: "doc-standard".to_string(),
        name: "Documentation Standard".to_string(),
        description: "A standard with comprehensive documentation".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Documentation Team".to_string(),
        license: "MIT".to_string(),
        rules: vec![
            StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Class Naming".to_string(),
                description: "Classes should use PascalCase".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: true,
                fix_template: Some("pascalCase".to_string()),
                examples: vec![
                    RuleExample {
                        valid: "MyClass".to_string(),
                        invalid: "myClass".to_string(),
                        explanation: "Class names must start with uppercase".to_string(),
                    },
                    RuleExample {
                        valid: "UserService".to_string(),
                        invalid: "userService".to_string(),
                        explanation: "Service classes must also use PascalCase".to_string(),
                    },
                ],
            },
            StandardRuleDefinition {
                id: "rule-2".to_string(),
                name: "Function Naming".to_string(),
                description: "Functions should use camelCase".to_string(),
                pattern: "^[a-z]".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![RuleExample {
                    valid: "getUserById".to_string(),
                    invalid: "GetUserById".to_string(),
                    explanation: "Function names must start with lowercase".to_string(),
                }],
            },
        ],
        tags: vec!["naming".to_string()],
        documentation_url: Some("https://docs.example.com/naming".to_string()),
    };

    // Export with documentation
    let yaml_export = engine
        .export_standard_with_documentation(&standard, StandardExportFormat::Yaml)
        .await
        .expect("Failed to export with documentation");

    // Property: Documentation section must be present
    assert!(
        yaml_export.contains("documentation:"),
        "YAML export must include documentation section"
    );

    // Property: Documentation URL must be included
    assert!(
        yaml_export.contains("url: https://docs.example.com/naming"),
        "YAML export must include documentation URL"
    );

    // Property: Examples section must be present
    assert!(
        yaml_export.contains("examples:"),
        "YAML export must include examples section"
    );

    // Property: All rule examples must be included
    assert!(
        yaml_export.contains("rule_id: rule-1"),
        "YAML export must include rule-1 examples"
    );
    assert!(
        yaml_export.contains("rule_id: rule-2"),
        "YAML export must include rule-2 examples"
    );

    // Property: Valid examples must be included
    assert!(
        yaml_export.contains("valid_example: MyClass"),
        "YAML export must include valid examples"
    );
    assert!(
        yaml_export.contains("valid_example: getUserById"),
        "YAML export must include all valid examples"
    );

    // Property: Invalid examples must be included
    assert!(
        yaml_export.contains("invalid_example: myClass"),
        "YAML export must include invalid examples"
    );
    assert!(
        yaml_export.contains("invalid_example: GetUserById"),
        "YAML export must include all invalid examples"
    );

    // Property: Explanations must be included
    assert!(
        yaml_export.contains("explanation: Class names must start with uppercase"),
        "YAML export must include explanations"
    );
}

#[tokio::test]
async fn property_export_documentation_inclusion_json() {
    let engine = DefaultStandardsExportEngine::new();

    let standard = StandardDefinition {
        id: "security-doc".to_string(),
        name: "Security Documentation".to_string(),
        description: "Security standards with examples".to_string(),
        category: StandardCategory::Security,
        version: "2.0.0".to_string(),
        author: "Security Team".to_string(),
        license: "Apache-2.0".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "sec-rule-1".to_string(),
            name: "No Hardcoded Secrets".to_string(),
            description: "Secrets should not be hardcoded".to_string(),
            pattern: "password|secret|api_key".to_string(),
            severity: Severity::Critical,
            auto_fixable: false,
            fix_template: None,
            examples: vec![
                RuleExample {
                    valid: "const apiKey = process.env.API_KEY;".to_string(),
                    invalid: "const apiKey = 'secret123';".to_string(),
                    explanation: "Use environment variables for secrets".to_string(),
                },
                RuleExample {
                    valid: "const password = getPasswordFromVault();".to_string(),
                    invalid: "const password = 'admin123';".to_string(),
                    explanation: "Retrieve secrets from secure storage".to_string(),
                },
            ],
        }],
        tags: vec!["security".to_string(), "secrets".to_string()],
        documentation_url: Some("https://security.example.com/secrets".to_string()),
    };

    // Export with documentation
    let json_export = engine
        .export_standard_with_documentation(&standard, StandardExportFormat::Json)
        .await
        .expect("Failed to export with documentation");

    let json_obj: serde_json::Value =
        serde_json::from_str(&json_export).expect("Failed to parse JSON export");

    // Property: Documentation object must exist
    assert!(
        json_obj.get("documentation").is_some(),
        "JSON export must include documentation object"
    );

    let doc = json_obj.get("documentation").unwrap();

    // Property: Documentation URL must be included
    assert_eq!(
        doc["url"], "https://security.example.com/secrets",
        "Documentation must include URL"
    );

    // Property: Examples array must exist
    assert!(
        doc.get("examples").is_some(),
        "Documentation must include examples array"
    );

    let examples = doc.get("examples").unwrap();
    assert!(examples.is_array(), "Examples must be an array");

    // Property: All examples must be present
    let examples_array = examples.as_array().unwrap();
    assert_eq!(
        examples_array.len(),
        2,
        "All rule examples must be included"
    );

    // Property: Each example must have required fields
    for example in examples_array {
        assert!(
            example.get("rule_id").is_some(),
            "Each example must have rule_id"
        );
        assert!(
            example.get("rule_name").is_some(),
            "Each example must have rule_name"
        );
        assert!(
            example.get("valid_example").is_some(),
            "Each example must have valid_example"
        );
        assert!(
            example.get("invalid_example").is_some(),
            "Each example must have invalid_example"
        );
        assert!(
            example.get("explanation").is_some(),
            "Each example must have explanation"
        );
    }

    // Property: Specific examples must be present
    let first_example = &examples_array[0];
    assert_eq!(first_example["rule_id"], "sec-rule-1");
    assert_eq!(
        first_example["valid_example"],
        "const apiKey = process.env.API_KEY;"
    );
    assert_eq!(
        first_example["invalid_example"],
        "const apiKey = 'secret123';"
    );
    assert_eq!(
        first_example["explanation"],
        "Use environment variables for secrets"
    );
}

#[tokio::test]
async fn property_export_documentation_multiple_examples_per_rule() {
    let engine = DefaultStandardsExportEngine::new();

    let standard = StandardDefinition {
        id: "multi-example".to_string(),
        name: "Multiple Examples Standard".to_string(),
        description: "Standard with multiple examples per rule".to_string(),
        category: StandardCategory::Formatting,
        version: "1.0.0".to_string(),
        author: "Formatting Team".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "format-rule".to_string(),
            name: "Indentation".to_string(),
            description: "Use 2-space indentation".to_string(),
            pattern: "^  ".to_string(),
            severity: Severity::Warning,
            auto_fixable: true,
            fix_template: Some("indent(2)".to_string()),
            examples: vec![
                RuleExample {
                    valid: "  const x = 1;".to_string(),
                    invalid: "    const x = 1;".to_string(),
                    explanation: "Use 2 spaces, not 4".to_string(),
                },
                RuleExample {
                    valid: "  if (true) {".to_string(),
                    invalid: "\tif (true) {".to_string(),
                    explanation: "Use spaces, not tabs".to_string(),
                },
                RuleExample {
                    valid: "  function test() {".to_string(),
                    invalid: "function test() {".to_string(),
                    explanation: "Indent function bodies".to_string(),
                },
            ],
        }],
        tags: vec!["formatting".to_string()],
        documentation_url: Some("https://style.example.com/indentation".to_string()),
    };

    // Export with documentation
    let json_export = engine
        .export_standard_with_documentation(&standard, StandardExportFormat::Json)
        .await
        .expect("Failed to export with documentation");

    let json_obj: serde_json::Value =
        serde_json::from_str(&json_export).expect("Failed to parse JSON export");

    let doc = json_obj.get("documentation").unwrap();
    let examples = doc.get("examples").unwrap().as_array().unwrap();

    // Property: All examples for the rule must be included
    assert_eq!(
        examples.len(),
        3,
        "All examples for the rule must be included"
    );

    // Property: Each example must be distinct
    let valid_examples: Vec<String> = examples
        .iter()
        .map(|e| e["valid_example"].as_str().unwrap().to_string())
        .collect();

    assert_eq!(valid_examples.len(), 3);
    assert!(valid_examples.contains(&"  const x = 1;".to_string()));
    assert!(valid_examples.contains(&"  if (true) {".to_string()));
    assert!(valid_examples.contains(&"  function test() {".to_string()));
}

#[tokio::test]
async fn property_export_documentation_no_examples() {
    let engine = DefaultStandardsExportEngine::new();

    let standard = StandardDefinition {
        id: "no-examples".to_string(),
        name: "No Examples Standard".to_string(),
        description: "Standard without examples".to_string(),
        category: StandardCategory::Other,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-no-examples".to_string(),
            name: "Rule Without Examples".to_string(),
            description: "A rule without examples".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Info,
            auto_fixable: false,
            fix_template: None,
            examples: vec![], // No examples
        }],
        tags: vec![],
        documentation_url: Some("https://example.com".to_string()),
    };

    // Export with documentation
    let json_export = engine
        .export_standard_with_documentation(&standard, StandardExportFormat::Json)
        .await
        .expect("Failed to export with documentation");

    let json_obj: serde_json::Value =
        serde_json::from_str(&json_export).expect("Failed to parse JSON export");

    let doc = json_obj.get("documentation").unwrap();

    // Property: Documentation URL must still be included
    assert_eq!(doc["url"], "https://example.com");

    // Property: Examples array must exist but be empty
    let examples = doc.get("examples").unwrap();
    assert!(examples.is_array());
    assert_eq!(examples.as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn property_export_documentation_no_url() {
    let engine = DefaultStandardsExportEngine::new();

    let standard = StandardDefinition {
        id: "no-url".to_string(),
        name: "No URL Standard".to_string(),
        description: "Standard without documentation URL".to_string(),
        category: StandardCategory::Other,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule".to_string(),
            name: "Rule".to_string(),
            description: "A rule".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Info,
            auto_fixable: false,
            fix_template: None,
            examples: vec![RuleExample {
                valid: "valid".to_string(),
                invalid: "invalid".to_string(),
                explanation: "Example".to_string(),
            }],
        }],
        tags: vec![],
        documentation_url: None, // No URL
    };

    // Export with documentation
    let json_export = engine
        .export_standard_with_documentation(&standard, StandardExportFormat::Json)
        .await
        .expect("Failed to export with documentation");

    let json_obj: serde_json::Value =
        serde_json::from_str(&json_export).expect("Failed to parse JSON export");

    let doc = json_obj.get("documentation").unwrap();

    // Property: Default message must be used when no URL provided
    assert_eq!(
        doc["url"], "No documentation URL provided",
        "Default message must be used when no URL provided"
    );

    // Property: Examples must still be included
    let examples = doc.get("examples").unwrap();
    assert!(examples.is_array());
    assert!(examples.as_array().unwrap().len() > 0);
}
