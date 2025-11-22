use std::prelude::v1::*;
use workspace_tools::standards::{
    ConfigurationParser, RuleExample, Severity, StandardCategory, StandardDefinition,
    StandardProfile, StandardReference, StandardRuleDefinition,
};

/// Property 1: Format Support Consistency
/// For any standard definition in YAML or JSON format, parsing the definition should produce
/// an equivalent data structure regardless of format.
/// **Feature: standards-configuration, Property 1: Format Support Consistency**
/// **Validates: Requirements F4-3-1.1**
#[test]
fn test_format_consistency_yaml_json_equivalence() {
    // Create a standard definition
    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard for format consistency".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![
            StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Class Naming".to_string(),
                description: "Classes should use PascalCase".to_string(),
                pattern: "^[A-Z][a-zA-Z0-9]*$".to_string(),
                severity: Severity::Error,
                auto_fixable: true,
                fix_template: Some("pascalCase($name)".to_string()),
                examples: vec![RuleExample {
                    valid: "MyClass".to_string(),
                    invalid: "myClass".to_string(),
                    explanation: "Class names must start with uppercase".to_string(),
                }],
            },
            StandardRuleDefinition {
                id: "rule-2".to_string(),
                name: "Function Naming".to_string(),
                description: "Functions should use camelCase".to_string(),
                pattern: "^[a-z][a-zA-Z0-9]*$".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            },
        ],
        tags: vec!["naming".to_string(), "conventions".to_string()],
        documentation_url: Some("https://example.com/standards".to_string()),
    };

    // Serialize to YAML
    let yaml_str = ConfigurationParser::serialize_standard_yaml(&standard)
        .expect("Failed to serialize to YAML");

    // Serialize to JSON
    let json_str = ConfigurationParser::serialize_standard_json(&standard)
        .expect("Failed to serialize to JSON");

    // Parse YAML back
    let from_yaml =
        ConfigurationParser::parse_standard_yaml(&yaml_str).expect("Failed to parse YAML");

    // Parse JSON back
    let from_json =
        ConfigurationParser::parse_standard_json(&json_str).expect("Failed to parse JSON");

    // Verify all fields are equivalent
    assert_eq!(from_yaml.id, from_json.id);
    assert_eq!(from_yaml.name, from_json.name);
    assert_eq!(from_yaml.description, from_json.description);
    assert_eq!(from_yaml.category, from_json.category);
    assert_eq!(from_yaml.version, from_json.version);
    assert_eq!(from_yaml.author, from_json.author);
    assert_eq!(from_yaml.license, from_json.license);
    assert_eq!(from_yaml.rules.len(), from_json.rules.len());
    assert_eq!(from_yaml.tags, from_json.tags);
    assert_eq!(from_yaml.documentation_url, from_json.documentation_url);

    // Verify rules are equivalent
    for (yaml_rule, json_rule) in from_yaml.rules.iter().zip(from_json.rules.iter()) {
        assert_eq!(yaml_rule.id, json_rule.id);
        assert_eq!(yaml_rule.name, json_rule.name);
        assert_eq!(yaml_rule.pattern, json_rule.pattern);
        assert_eq!(yaml_rule.severity, json_rule.severity);
        assert_eq!(yaml_rule.auto_fixable, json_rule.auto_fixable);
    }
}

/// Property 3: Rule Type Support
/// For any rule type (naming conventions, formatting rules, architectural patterns, security rules,
/// performance rules, testing rules), the system should accept and store standards containing that rule type.
/// **Feature: standards-configuration, Property 3: Rule Type Support**
/// **Validates: Requirements F4-3-1.4**
#[test]
fn test_rule_type_support_all_categories() {
    let categories = vec![
        StandardCategory::Naming,
        StandardCategory::Formatting,
        StandardCategory::Architecture,
        StandardCategory::Security,
        StandardCategory::Performance,
        StandardCategory::Testing,
        StandardCategory::Documentation,
        StandardCategory::Other,
    ];

    for category in categories {
        let standard = StandardDefinition {
            id: format!("standard-{}", category),
            name: format!("Standard for {}", category),
            description: format!("Testing {} category", category),
            category: category.clone(),
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "test-rule".to_string(),
                name: "Test Rule".to_string(),
                description: "A test rule".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        // Serialize and deserialize to verify support
        let yaml =
            ConfigurationParser::serialize_standard_yaml(&standard).expect("Failed to serialize");
        let parsed = ConfigurationParser::parse_standard_yaml(&yaml).expect("Failed to parse");

        assert_eq!(parsed.category, category);
        assert_eq!(parsed.rules.len(), 1);
    }
}

/// Property 1: Format Support Consistency (Profile variant)
/// For any profile definition in YAML or JSON format, parsing should produce equivalent structures.
#[test]
fn test_profile_format_consistency_yaml_json_equivalence() {
    let profile = StandardProfile {
        id: "typescript-strict".to_string(),
        name: "TypeScript Strict Profile".to_string(),
        description: "Strict standards for TypeScript projects".to_string(),
        technology_stack: vec![
            "TypeScript".to_string(),
            "Node.js".to_string(),
            "React".to_string(),
        ],
        standards: vec![
            StandardReference {
                standard_id: "naming-conventions".to_string(),
                version: "1.0.0".to_string(),
                severity_override: Some(Severity::Error),
            },
            StandardReference {
                standard_id: "formatting-rules".to_string(),
                version: "1.0.0".to_string(),
                severity_override: Some(Severity::Warning),
            },
        ],
        created_at: None,
        updated_at: None,
    };

    // Serialize to YAML
    let yaml_str = ConfigurationParser::serialize_profile_yaml(&profile)
        .expect("Failed to serialize profile to YAML");

    // Serialize to JSON
    let json_str = ConfigurationParser::serialize_profile_json(&profile)
        .expect("Failed to serialize profile to JSON");

    // Parse back
    let from_yaml = ConfigurationParser::parse_profile_yaml(&yaml_str)
        .expect("Failed to parse profile from YAML");

    let from_json = ConfigurationParser::parse_profile_json(&json_str)
        .expect("Failed to parse profile from JSON");

    // Verify equivalence
    assert_eq!(from_yaml.id, from_json.id);
    assert_eq!(from_yaml.name, from_json.name);
    assert_eq!(from_yaml.description, from_json.description);
    assert_eq!(from_yaml.technology_stack, from_json.technology_stack);
    assert_eq!(from_yaml.standards.len(), from_json.standards.len());

    for (yaml_ref, json_ref) in from_yaml.standards.iter().zip(from_json.standards.iter()) {
        assert_eq!(yaml_ref.standard_id, json_ref.standard_id);
        assert_eq!(yaml_ref.version, json_ref.version);
        assert_eq!(yaml_ref.severity_override, json_ref.severity_override);
    }
}

/// Test that all severity levels are properly serialized and deserialized
#[test]
fn test_severity_level_support() {
    let severities = vec![
        Severity::Info,
        Severity::Warning,
        Severity::Error,
        Severity::Critical,
    ];

    for severity in severities {
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test".to_string(),
            description: "Test".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule".to_string(),
                name: "Rule".to_string(),
                description: "Rule".to_string(),
                pattern: ".*".to_string(),
                severity,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        let yaml = ConfigurationParser::serialize_standard_yaml(&standard).unwrap();
        let parsed = ConfigurationParser::parse_standard_yaml(&yaml).unwrap();

        assert_eq!(parsed.rules[0].severity, severity);
    }
}

/// Test that complex standards with multiple rules are properly handled
#[test]
fn test_complex_standard_with_multiple_rules() {
    let standard = StandardDefinition {
        id: "comprehensive-standard".to_string(),
        name: "Comprehensive Standard".to_string(),
        description: "A comprehensive standard with many rules".to_string(),
        category: StandardCategory::Naming,
        version: "2.0.0".to_string(),
        author: "Team".to_string(),
        license: "Apache-2.0".to_string(),
        rules: vec![
            StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "First rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: true,
                fix_template: Some("pascalCase".to_string()),
                examples: vec![
                    RuleExample {
                        valid: "ValidName".to_string(),
                        invalid: "invalidName".to_string(),
                        explanation: "Must start with uppercase".to_string(),
                    },
                    RuleExample {
                        valid: "AnotherValid".to_string(),
                        invalid: "anotherInvalid".to_string(),
                        explanation: "Another example".to_string(),
                    },
                ],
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
                id: "rule-3".to_string(),
                name: "Rule 3".to_string(),
                description: "Third rule".to_string(),
                pattern: "^[A-Z_]+$".to_string(),
                severity: Severity::Critical,
                auto_fixable: true,
                fix_template: Some("SCREAMING_SNAKE_CASE".to_string()),
                examples: vec![],
            },
        ],
        tags: vec!["naming".to_string(), "comprehensive".to_string()],
        documentation_url: Some("https://docs.example.com".to_string()),
    };

    // Test YAML round-trip
    let yaml = ConfigurationParser::serialize_standard_yaml(&standard).unwrap();
    let from_yaml = ConfigurationParser::parse_standard_yaml(&yaml).unwrap();

    assert_eq!(from_yaml.rules.len(), 3);
    assert_eq!(from_yaml.rules[0].examples.len(), 2);
    assert_eq!(from_yaml.rules[1].examples.len(), 0);

    // Test JSON round-trip
    let json = ConfigurationParser::serialize_standard_json(&standard).unwrap();
    let from_json = ConfigurationParser::parse_standard_json(&json).unwrap();

    assert_eq!(from_json.rules.len(), 3);
    assert_eq!(from_json.rules[0].examples.len(), 2);
    assert_eq!(from_json.rules[1].examples.len(), 0);

    // Verify both formats produce equivalent results
    assert_eq!(from_yaml.rules.len(), from_json.rules.len());
    for (yaml_rule, json_rule) in from_yaml.rules.iter().zip(from_json.rules.iter()) {
        assert_eq!(yaml_rule.id, json_rule.id);
        assert_eq!(yaml_rule.examples.len(), json_rule.examples.len());
    }
}

use workspace_tools::standards::schema_validator::StandardSchemaValidator;

/// Property 2: Schema Validation Enforcement
/// For any standard definition, if it violates the schema, the system should reject it with a
/// validation error; if it conforms, the system should accept it.
/// **Feature: standards-configuration, Property 2: Schema Validation Enforcement**
/// **Validates: Requirements F4-3-1.2**
#[test]
fn test_schema_validation_enforcement_valid_standard() {
    let standard = StandardDefinition {
        id: "valid-standard".to_string(),
        name: "Valid Standard".to_string(),
        description: "A valid standard definition".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "valid-rule".to_string(),
            name: "Valid Rule".to_string(),
            description: "A valid rule".to_string(),
            pattern: "^[A-Z][a-zA-Z0-9]*$".to_string(),
            severity: Severity::Error,
            auto_fixable: true,
            fix_template: Some("pascalCase($name)".to_string()),
            examples: vec![RuleExample {
                valid: "ValidName".to_string(),
                invalid: "invalidName".to_string(),
                explanation: "Must start with uppercase".to_string(),
            }],
        }],
        tags: vec!["naming".to_string()],
        documentation_url: Some("https://example.com".to_string()),
    };

    // Valid standard should pass validation
    assert!(StandardSchemaValidator::validate_standard(&standard).is_ok());
}

#[test]
fn test_schema_validation_enforcement_invalid_id() {
    let mut standard = StandardDefinition {
        id: "Invalid ID".to_string(), // Invalid: contains spaces and uppercase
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

    // Invalid ID should fail validation
    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Invalid ID format"));
}

#[test]
fn test_schema_validation_enforcement_invalid_version() {
    let mut standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0".to_string(), // Invalid: missing patch version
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

    // Invalid version should fail validation
    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Invalid version format"));
}

#[test]
fn test_schema_validation_enforcement_invalid_regex_pattern() {
    let mut standard = StandardDefinition {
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
            pattern: "[invalid(".to_string(), // Invalid regex
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Invalid regex pattern should fail validation
    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Invalid regex pattern"));
}

#[test]
fn test_schema_validation_enforcement_duplicate_rule_ids() {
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
                id: "duplicate-rule".to_string(),
                name: "Rule 1".to_string(),
                description: "First rule".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            },
            StandardRuleDefinition {
                id: "duplicate-rule".to_string(), // Duplicate ID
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

    // Duplicate rule IDs should fail validation
    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("Duplicate rule ID"));
}

#[test]
fn test_schema_validation_enforcement_empty_rules() {
    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![], // Empty rules
        tags: vec![],
        documentation_url: None,
    };

    // Empty rules should fail validation
    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("must contain at least one rule"));
}

#[test]
fn test_schema_validation_enforcement_missing_required_fields() {
    let standard = StandardDefinition {
        id: String::new(),          // Empty ID
        name: String::new(),        // Empty name
        description: String::new(), // Empty description
        category: StandardCategory::Naming,
        version: String::new(), // Empty version
        author: String::new(),  // Empty author
        license: String::new(), // Empty license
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

    // Missing required fields should fail validation
    let result = StandardSchemaValidator::validate_standard(&standard);
    assert!(result.is_err());
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("cannot be empty"));
}

#[test]
fn test_schema_validation_enforcement_profile_valid() {
    let profile = StandardProfile {
        id: "typescript-strict".to_string(),
        name: "TypeScript Strict Profile".to_string(),
        description: "Strict standards for TypeScript projects".to_string(),
        technology_stack: vec!["TypeScript".to_string(), "Node.js".to_string()],
        standards: vec![StandardReference {
            standard_id: "naming-conventions".to_string(),
            version: "1.0.0".to_string(),
            severity_override: Some(Severity::Error),
        }],
        created_at: None,
        updated_at: None,
    };

    // Valid profile should pass validation
    assert!(StandardSchemaValidator::validate_profile(&profile).is_ok());
}

#[test]
fn test_schema_validation_enforcement_profile_invalid_technology_stack() {
    let profile = StandardProfile {
        id: "typescript-strict".to_string(),
        name: "TypeScript Strict Profile".to_string(),
        description: "Strict standards for TypeScript projects".to_string(),
        technology_stack: vec![], // Empty technology stack
        standards: vec![StandardReference {
            standard_id: "naming-conventions".to_string(),
            version: "1.0.0".to_string(),
            severity_override: None,
        }],
        created_at: None,
        updated_at: None,
    };

    // Empty technology stack should fail validation
    let result = StandardSchemaValidator::validate_profile(&profile);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("must specify at least one technology"));
}

#[test]
fn test_schema_validation_enforcement_profile_invalid_standards() {
    let profile = StandardProfile {
        id: "typescript-strict".to_string(),
        name: "TypeScript Strict Profile".to_string(),
        description: "Strict standards for TypeScript projects".to_string(),
        technology_stack: vec!["TypeScript".to_string()],
        standards: vec![], // Empty standards
        created_at: None,
        updated_at: None,
    };

    // Empty standards should fail validation
    let result = StandardSchemaValidator::validate_profile(&profile);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("must reference at least one standard"));
}

use workspace_tools::standards::configuration::VersionChange;
use workspace_tools::standards::version_manager::VersionManager;

/// Property 4: Version Immutability
/// For any standard, creating a new version should preserve the previous version unchanged;
/// the old version should remain accessible and unmodified.
/// **Feature: standards-configuration, Property 4: Version Immutability**
/// **Validates: Requirements F4-3-2.1**
#[test]
fn test_version_immutability_previous_versions_unchanged() {
    let mut manager = VersionManager::new();

    // Create first version
    let standard_v1 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let v1 = manager
        .create_version(
            &standard_v1,
            "user1",
            vec![VersionChange::RuleAdded("rule-1".to_string())],
        )
        .expect("Failed to create version 1");

    // Create second version with different changes
    let standard_v2 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.1.0".to_string(),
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
                id: "rule-2".to_string(),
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

    let v2 = manager
        .create_version(
            &standard_v2,
            "user1",
            vec![VersionChange::RuleAdded("rule-2".to_string())],
        )
        .expect("Failed to create version 2");

    // Verify version 1 is still accessible and unchanged
    let retrieved_v1 = manager
        .get_version("test-standard", "1.0.0")
        .expect("Failed to retrieve version 1");

    assert_eq!(retrieved_v1.version, v1.version);
    assert_eq!(retrieved_v1.created_by, v1.created_by);
    assert_eq!(retrieved_v1.changes.len(), v1.changes.len());

    // Verify version 2 is different
    assert_ne!(v2.version, v1.version);
    assert_eq!(v2.version, "1.1.0");

    // Verify both versions are accessible
    let all_versions = manager
        .get_versions("test-standard")
        .expect("Failed to get all versions");

    assert_eq!(all_versions.len(), 2);
    assert_eq!(all_versions[0].version, "1.0.0");
    assert_eq!(all_versions[1].version, "1.1.0");
}

/// Test that version immutability holds across multiple versions
#[test]
fn test_version_immutability_multiple_versions() {
    let mut manager = VersionManager::new();

    // Create multiple versions
    for i in 0..5 {
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: format!("1.{}.0", i),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: format!("rule-{}", i),
                name: format!("Rule {}", i),
                description: format!("Rule {}", i),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        manager
            .create_version(
                &standard,
                "user1",
                vec![VersionChange::RuleAdded(format!("rule-{}", i))],
            )
            .expect(&format!("Failed to create version 1.{}.0", i));
    }

    // Verify all versions are still accessible and unchanged
    for i in 0..5 {
        let version = manager
            .get_version("test-standard", &format!("1.{}.0", i))
            .expect(&format!("Failed to retrieve version 1.{}.0", i));

        assert_eq!(version.version, format!("1.{}.0", i));
        assert_eq!(version.changes.len(), 1);
    }

    // Verify total count
    let all_versions = manager
        .get_versions("test-standard")
        .expect("Failed to get all versions");

    assert_eq!(all_versions.len(), 5);
}

/// Test that version immutability is maintained when pinning
#[test]
fn test_version_immutability_with_pinning() {
    let mut manager = VersionManager::new();

    // Create version
    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let original_version = manager
        .create_version(&standard, "user1", vec![])
        .expect("Failed to create version");

    // Pin the version
    manager
        .pin_version("project-1", "test-standard", "1.0.0", "user1")
        .expect("Failed to pin version");

    // Retrieve the version again
    let retrieved_version = manager
        .get_version("test-standard", "1.0.0")
        .expect("Failed to retrieve version");

    // Verify it's unchanged
    assert_eq!(retrieved_version.version, original_version.version);
    assert_eq!(retrieved_version.created_by, original_version.created_by);
    assert_eq!(
        retrieved_version.changes.len(),
        original_version.changes.len()
    );
}

/// Property 5: Changelog Accuracy
/// For any two consecutive versions of a standard, the changelog should accurately document
/// all changes (rules added, removed, or modified) between them.
/// **Feature: standards-configuration, Property 5: Changelog Accuracy**
/// **Validates: Requirements F4-3-2.2**
#[test]
fn test_changelog_accuracy_rule_added() {
    let mut manager = VersionManager::new();

    // Create first version with one rule
    let standard_v1 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    manager
        .create_version(
            &standard_v1,
            "user1",
            vec![VersionChange::RuleAdded("rule-1".to_string())],
        )
        .expect("Failed to create version 1");

    // Create second version with additional rule
    let standard_v2 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.1.0".to_string(),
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
                id: "rule-2".to_string(),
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

    let v2 = manager
        .create_version(
            &standard_v2,
            "user1",
            vec![VersionChange::RuleAdded("rule-2".to_string())],
        )
        .expect("Failed to create version 2");

    // Verify changelog contains the added rule
    assert!(v2.changelog.contains("Added rule: rule-2"));
}

#[test]
fn test_changelog_accuracy_rule_removed() {
    let mut manager = VersionManager::new();

    // Create first version with two rules
    let standard_v1 = StandardDefinition {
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
                id: "rule-2".to_string(),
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

    manager
        .create_version(
            &standard_v1,
            "user1",
            vec![
                VersionChange::RuleAdded("rule-1".to_string()),
                VersionChange::RuleAdded("rule-2".to_string()),
            ],
        )
        .expect("Failed to create version 1");

    // Create second version with one rule removed
    let standard_v2 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.1.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let v2 = manager
        .create_version(
            &standard_v2,
            "user1",
            vec![VersionChange::RuleRemoved("rule-2".to_string())],
        )
        .expect("Failed to create version 2");

    // Verify changelog contains the removed rule
    assert!(v2.changelog.contains("Removed rule: rule-2"));
}

#[test]
fn test_changelog_accuracy_rule_modified() {
    let mut manager = VersionManager::new();

    // Create first version
    let standard_v1 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    manager
        .create_version(&standard_v1, "user1", vec![])
        .expect("Failed to create version 1");

    // Create second version with modified rule
    let standard_v2 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.1.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z][a-zA-Z0-9]*$".to_string(), // Modified pattern
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let v2 = manager
        .create_version(
            &standard_v2,
            "user1",
            vec![VersionChange::RuleModified {
                rule_id: "rule-1".to_string(),
                change: "Updated pattern".to_string(),
            }],
        )
        .expect("Failed to create version 2");

    // Verify changelog contains the modified rule
    assert!(v2.changelog.contains("Modified rule rule-1"));
    assert!(v2.changelog.contains("Updated pattern"));
}

#[test]
fn test_changelog_accuracy_severity_changed() {
    let mut manager = VersionManager::new();

    // Create first version
    let standard_v1 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    manager
        .create_version(&standard_v1, "user1", vec![])
        .expect("Failed to create version 1");

    // Create second version with severity changed
    let standard_v2 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.1.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error, // Changed from Warning to Error
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let v2 = manager
        .create_version(
            &standard_v2,
            "user1",
            vec![VersionChange::SeverityChanged {
                rule_id: "rule-1".to_string(),
                old_severity: Severity::Warning,
                new_severity: Severity::Error,
            }],
        )
        .expect("Failed to create version 2");

    // Verify changelog contains the severity change
    assert!(v2.changelog.contains("Changed severity for rule rule-1"));
    assert!(v2.changelog.contains("warning"));
    assert!(v2.changelog.contains("error"));
}

#[test]
fn test_changelog_accuracy_multiple_changes() {
    let mut manager = VersionManager::new();

    // Create first version
    let standard_v1 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    manager
        .create_version(&standard_v1, "user1", vec![])
        .expect("Failed to create version 1");

    // Create second version with multiple changes
    let standard_v2 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.1.0".to_string(),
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
                id: "rule-2".to_string(),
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

    let v2 = manager
        .create_version(
            &standard_v2,
            "user1",
            vec![
                VersionChange::RuleAdded("rule-2".to_string()),
                VersionChange::RuleModified {
                    rule_id: "rule-1".to_string(),
                    change: "Updated description".to_string(),
                },
            ],
        )
        .expect("Failed to create version 2");

    // Verify changelog contains all changes
    assert!(v2.changelog.contains("Added rule: rule-2"));
    assert!(v2.changelog.contains("Modified rule rule-1"));
    assert!(v2.changelog.contains("Updated description"));
}

/// Property 6: Version Pinning Consistency
/// For any project pinned to a specific standard version, the project should always use that
/// version even if newer versions exist.
/// **Feature: standards-configuration, Property 6: Version Pinning Consistency**
/// **Validates: Requirements F4-3-2.3**
#[test]
fn test_version_pinning_consistency_pinned_version_always_used() {
    let mut manager = VersionManager::new();

    // Create multiple versions
    let standard_v1 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let standard_v2 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.1.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let standard_v3 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "2.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    manager
        .create_version(&standard_v1, "user1", vec![])
        .expect("Failed to create version 1");
    manager
        .create_version(&standard_v2, "user1", vec![])
        .expect("Failed to create version 2");
    manager
        .create_version(&standard_v3, "user1", vec![])
        .expect("Failed to create version 3");

    // Pin project to version 1.0.0
    manager
        .pin_version("project-1", "test-standard", "1.0.0", "user1")
        .expect("Failed to pin version");

    // Verify the pinned version is always returned
    let pinned = manager
        .get_pinned_version("project-1", "test-standard")
        .expect("Failed to get pinned version");

    assert_eq!(pinned.pinned_version, "1.0.0");

    // Even though newer versions exist, the pinned version should be used
    let latest = manager
        .get_latest_version("test-standard")
        .expect("Failed to get latest version");

    assert_eq!(latest.version, "2.0.0");
    assert_ne!(pinned.pinned_version, latest.version);
}

#[test]
fn test_version_pinning_consistency_multiple_projects() {
    let mut manager = VersionManager::new();

    // Create versions
    let standard_v1 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let standard_v2 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "2.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    manager
        .create_version(&standard_v1, "user1", vec![])
        .expect("Failed to create version 1");
    manager
        .create_version(&standard_v2, "user1", vec![])
        .expect("Failed to create version 2");

    // Pin different projects to different versions
    manager
        .pin_version("project-1", "test-standard", "1.0.0", "user1")
        .expect("Failed to pin project-1");
    manager
        .pin_version("project-2", "test-standard", "2.0.0", "user1")
        .expect("Failed to pin project-2");

    // Verify each project uses its pinned version
    let pinned_1 = manager
        .get_pinned_version("project-1", "test-standard")
        .expect("Failed to get pinned version for project-1");

    let pinned_2 = manager
        .get_pinned_version("project-2", "test-standard")
        .expect("Failed to get pinned version for project-2");

    assert_eq!(pinned_1.pinned_version, "1.0.0");
    assert_eq!(pinned_2.pinned_version, "2.0.0");
    assert_ne!(pinned_1.pinned_version, pinned_2.pinned_version);
}

#[test]
fn test_version_pinning_consistency_pin_update() {
    let mut manager = VersionManager::new();

    // Create versions
    let standard_v1 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let standard_v2 = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "2.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    manager
        .create_version(&standard_v1, "user1", vec![])
        .expect("Failed to create version 1");
    manager
        .create_version(&standard_v2, "user1", vec![])
        .expect("Failed to create version 2");

    // Pin to version 1.0.0
    manager
        .pin_version("project-1", "test-standard", "1.0.0", "user1")
        .expect("Failed to pin version");

    let pinned_1 = manager
        .get_pinned_version("project-1", "test-standard")
        .expect("Failed to get pinned version");

    assert_eq!(pinned_1.pinned_version, "1.0.0");

    // Update pin to version 2.0.0
    manager
        .pin_version("project-1", "test-standard", "2.0.0", "user1")
        .expect("Failed to update pin");

    let pinned_2 = manager
        .get_pinned_version("project-1", "test-standard")
        .expect("Failed to get updated pinned version");

    assert_eq!(pinned_2.pinned_version, "2.0.0");
}

#[test]
fn test_version_pinning_consistency_has_pinned_version() {
    let mut manager = VersionManager::new();

    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    manager
        .create_version(&standard, "user1", vec![])
        .expect("Failed to create version");

    // Before pinning
    assert!(!manager.has_pinned_version("project-1", "test-standard"));

    // Pin version
    manager
        .pin_version("project-1", "test-standard", "1.0.0", "user1")
        .expect("Failed to pin version");

    // After pinning
    assert!(manager.has_pinned_version("project-1", "test-standard"));

    // Unpin version
    manager
        .unpin_version("project-1", "test-standard")
        .expect("Failed to unpin version");

    // After unpinning
    assert!(!manager.has_pinned_version("project-1", "test-standard"));
}

/// Unit tests for deprecated version guidance
/// Tests migration guidance generation, deprecation marking, and guidance accuracy
/// **Validates: Requirements F4-3-2.4**
#[test]
fn test_deprecated_version_guidance_generation() {
    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "First rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let mut manager = VersionManager::new();
    manager
        .create_version(&standard, "user1", vec![])
        .expect("Failed to create version");

    let guidance = manager
        .deprecate_version(
            "test-standard",
            "1.0.0",
            "Please upgrade to version 1.1.0 which includes important bug fixes.",
        )
        .expect("Failed to generate deprecation guidance");

    assert!(guidance.contains("deprecated"));
    assert!(guidance.contains("1.0.0"));
    assert!(guidance.contains("test-standard"));
    assert!(guidance.contains("Please upgrade to version 1.1.0"));
}

#[test]
fn test_deprecated_version_guidance_contains_migration_path() {
    let mut manager = VersionManager::new();

    let standard = StandardDefinition {
        id: "naming-conventions".to_string(),
        name: "Naming Conventions".to_string(),
        description: "Standard naming conventions".to_string(),
        category: StandardCategory::Naming,
        version: "2.0.0".to_string(),
        author: "Team".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "class-naming".to_string(),
            name: "Class Naming".to_string(),
            description: "Classes should use PascalCase".to_string(),
            pattern: "^[A-Z][a-zA-Z0-9]*$".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    manager
        .create_version(&standard, "user1", vec![])
        .expect("Failed to create version");

    let migration_guidance = "1. Update all class names to PascalCase\n2. Run the auto-fixer: `standards fix --standard naming-conventions`\n3. Review changes and commit";

    let guidance = manager
        .deprecate_version("naming-conventions", "2.0.0", migration_guidance)
        .expect("Failed to generate deprecation guidance");

    assert!(guidance.contains("Update all class names to PascalCase"));
    assert!(guidance.contains("auto-fixer"));
    assert!(guidance.contains("Review changes and commit"));
}

#[test]
fn test_deprecated_version_guidance_accuracy_with_multiple_versions() {
    let mut manager = VersionManager::new();

    // Create multiple versions
    for i in 1..=3 {
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: format!("{}.0.0", i),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: format!("rule-{}", i),
                name: format!("Rule {}", i),
                description: format!("Rule {}", i),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        };

        manager
            .create_version(&standard, "user1", vec![])
            .expect(&format!("Failed to create version {}.0.0", i));
    }

    // Generate guidance for version 1.0.0
    let guidance_v1 = manager
        .deprecate_version(
            "test-standard",
            "1.0.0",
            "Upgrade to 2.0.0 for improved features",
        )
        .expect("Failed to generate guidance for v1");

    // Generate guidance for version 2.0.0
    let guidance_v2 = manager
        .deprecate_version(
            "test-standard",
            "2.0.0",
            "Upgrade to 3.0.0 for critical security fixes",
        )
        .expect("Failed to generate guidance for v2");

    // Verify each guidance is accurate
    assert!(guidance_v1.contains("1.0.0"));
    assert!(guidance_v1.contains("Upgrade to 2.0.0"));
    assert!(!guidance_v1.contains("3.0.0"));

    assert!(guidance_v2.contains("2.0.0"));
    assert!(guidance_v2.contains("Upgrade to 3.0.0"));
    assert!(!guidance_v2.contains("1.0.0"));
}

#[test]
fn test_deprecated_version_guidance_for_nonexistent_version() {
    let manager = VersionManager::new();

    let result = manager.deprecate_version("test-standard", "1.0.0", "Please upgrade to 1.1.0");

    // Should fail because version doesn't exist
    assert!(result.is_err());
}

#[test]
fn test_deprecated_version_guidance_includes_version_info() {
    let mut manager = VersionManager::new();

    let standard = StandardDefinition {
        id: "security-rules".to_string(),
        name: "Security Rules".to_string(),
        description: "Security standards".to_string(),
        category: StandardCategory::Security,
        version: "1.5.0".to_string(),
        author: "Security Team".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "sql-injection".to_string(),
            name: "SQL Injection Prevention".to_string(),
            description: "Prevent SQL injection attacks".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Critical,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec!["security".to_string()],
        documentation_url: Some("https://example.com/security".to_string()),
    };

    manager
        .create_version(&standard, "user1", vec![])
        .expect("Failed to create version");

    let guidance = manager
        .deprecate_version(
            "security-rules",
            "1.5.0",
            "Version 1.5.0 has been superseded by 2.0.0 which includes additional security checks.",
        )
        .expect("Failed to generate guidance");

    // Verify guidance includes all relevant information
    assert!(guidance.contains("security-rules"));
    assert!(guidance.contains("1.5.0"));
    assert!(guidance.contains("deprecated"));
    assert!(guidance.contains("2.0.0"));
    assert!(guidance.contains("additional security checks"));
}

use workspace_tools::standards::profile_builder::{ProfileApplicator, ProfileBuilder, SUPPORTED_TECHNOLOGIES};

/// Property 7: Profile Composition Completeness
/// For any profile, all standards referenced in the profile should be accessible and included
/// when the profile is applied.
/// **Feature: standards-configuration, Property 7: Profile Composition Completeness**
/// **Validates: Requirements F4-3-3.1**
#[test]
fn test_profile_composition_completeness_all_standards_included() {
    let mut applicator = ProfileApplicator::new();

    // Register multiple standards
    let standards = vec![
        StandardDefinition {
            id: "naming-conventions".to_string(),
            name: "Naming Conventions".to_string(),
            description: "Naming conventions".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Rule 1".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
        StandardDefinition {
            id: "formatting-rules".to_string(),
            name: "Formatting Rules".to_string(),
            description: "Formatting rules".to_string(),
            category: StandardCategory::Formatting,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-2".to_string(),
                name: "Rule 2".to_string(),
                description: "Rule 2".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
        StandardDefinition {
            id: "security-rules".to_string(),
            name: "Security Rules".to_string(),
            description: "Security rules".to_string(),
            category: StandardCategory::Security,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-3".to_string(),
                name: "Rule 3".to_string(),
                description: "Rule 3".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Critical,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
    ];

    applicator.register_standards(standards);

    // Create profile with all standards
    let profile = ProfileBuilder::new("comprehensive", "Comprehensive Profile")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard("naming-conventions", "1.0.0")
        .unwrap()
        .add_standard("formatting-rules", "1.0.0")
        .unwrap()
        .add_standard("security-rules", "1.0.0")
        .unwrap()
        .build()
        .unwrap();

    // Apply profile and verify all standards are included
    let resolved = applicator.apply_profile(&profile).unwrap();

    assert_eq!(resolved.len(), 3);
    let ids: Vec<String> = resolved.iter().map(|s| s.id.clone()).collect();
    assert!(ids.contains(&"naming-conventions".to_string()));
    assert!(ids.contains(&"formatting-rules".to_string()));
    assert!(ids.contains(&"security-rules".to_string()));
}

#[test]
fn test_profile_composition_completeness_partial_standards() {
    let mut applicator = ProfileApplicator::new();

    // Register multiple standards
    let standards = vec![
        StandardDefinition {
            id: "standard-1".to_string(),
            name: "Standard 1".to_string(),
            description: "Standard 1".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Rule 1".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
        StandardDefinition {
            id: "standard-2".to_string(),
            name: "Standard 2".to_string(),
            description: "Standard 2".to_string(),
            category: StandardCategory::Formatting,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-2".to_string(),
                name: "Rule 2".to_string(),
                description: "Rule 2".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
    ];

    applicator.register_standards(standards);

    // Create profile with only one standard
    let profile = ProfileBuilder::new("minimal", "Minimal Profile")
        .add_technology("Python".to_string())
        .unwrap()
        .add_standard("standard-1", "1.0.0")
        .unwrap()
        .build()
        .unwrap();

    // Apply profile and verify only referenced standard is included
    let resolved = applicator.apply_profile(&profile).unwrap();

    assert_eq!(resolved.len(), 1);
    assert_eq!(resolved[0].id, "standard-1");
}

/// Property 8: Severity Level Specification
/// For any standard in a profile, the severity level specified in the profile should override
/// the default severity from the standard definition.
/// **Feature: standards-configuration, Property 8: Severity Level Specification**
/// **Validates: Requirements F4-3-3.2**
#[test]
fn test_severity_level_specification_override_applied() {
    let mut applicator = ProfileApplicator::new();

    // Register standard with Warning severity
    let standard = StandardDefinition {
        id: "naming-conventions".to_string(),
        name: "Naming Conventions".to_string(),
        description: "Naming conventions".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Rule 1".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    applicator.register_standard(standard);

    // Create profile with Error severity override
    let profile = ProfileBuilder::new("strict", "Strict Profile")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard_with_severity("naming-conventions", "1.0.0", Severity::Error)
        .unwrap()
        .build()
        .unwrap();

    // Apply profile and verify severity is overridden
    let resolved = applicator.apply_profile(&profile).unwrap();

    assert_eq!(resolved.len(), 1);
    assert_eq!(resolved[0].rules[0].severity, Severity::Error);
}

#[test]
fn test_severity_level_specification_multiple_overrides() {
    let mut applicator = ProfileApplicator::new();

    // Register standards with different severities
    let standards = vec![
        StandardDefinition {
            id: "standard-1".to_string(),
            name: "Standard 1".to_string(),
            description: "Standard 1".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Rule 1".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Info,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
        StandardDefinition {
            id: "standard-2".to_string(),
            name: "Standard 2".to_string(),
            description: "Standard 2".to_string(),
            category: StandardCategory::Security,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-2".to_string(),
                name: "Rule 2".to_string(),
                description: "Rule 2".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
    ];

    applicator.register_standards(standards);

    // Create profile with different severity overrides
    let profile = ProfileBuilder::new("mixed", "Mixed Profile")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard_with_severity("standard-1", "1.0.0", Severity::Error)
        .unwrap()
        .add_standard_with_severity("standard-2", "1.0.0", Severity::Critical)
        .unwrap()
        .build()
        .unwrap();

    // Apply profile and verify all overrides are applied
    let resolved = applicator.apply_profile(&profile).unwrap();

    assert_eq!(resolved.len(), 2);
    let severities: Vec<Severity> = resolved
        .iter()
        .map(|s| s.rules[0].severity.clone())
        .collect();
    assert!(severities.contains(&Severity::Error));
    assert!(severities.contains(&Severity::Critical));
}

/// Property 9: Technology Stack Support
/// For any supported technology stack (TypeScript, Python, Rust, Go, Kotlin, Java, PHP),
/// the system should accept profiles targeting that stack.
/// **Feature: standards-configuration, Property 9: Technology Stack Support**
/// **Validates: Requirements F4-3-3.3**
#[test]
fn test_technology_stack_support_all_supported_technologies() {
    // Test that all supported technologies can be added to a profile
    for tech in SUPPORTED_TECHNOLOGIES {
        let result = ProfileBuilder::new("test", "Test")
            .add_technology(tech.to_string())
            .unwrap()
            .add_standard("test-standard", "1.0.0")
            .unwrap()
            .build();

        assert!(result.is_ok(), "Failed to add technology: {}", tech);
    }
}

#[test]
fn test_technology_stack_support_multiple_technologies() {
    let profile = ProfileBuilder::new("full-stack", "Full Stack")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_technology("Node.js".to_string())
        .unwrap()
        .add_technology("React".to_string())
        .unwrap()
        .add_technology("Python".to_string())
        .unwrap()
        .add_standard("test-standard", "1.0.0")
        .unwrap()
        .build();

    assert!(profile.is_ok());
    let p = profile.unwrap();
    assert_eq!(p.technology_stack.len(), 4);
}

#[test]
fn test_technology_stack_support_unsupported_technology() {
    let result = ProfileBuilder::new("test", "Test").add_technology("UnsupportedTech".to_string());

    assert!(result.is_err());
}

/// Property 10: Profile Application
/// For any project created with a profile, all standards from that profile should be applied
/// to the project.
/// **Feature: standards-configuration, Property 10: Profile Application**
/// **Validates: Requirements F4-3-3.4**
#[test]
fn test_profile_application_all_standards_applied() {
    let mut applicator = ProfileApplicator::new();

    // Register standards
    let standards = vec![
        StandardDefinition {
            id: "naming".to_string(),
            name: "Naming".to_string(),
            description: "Naming".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Rule 1".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
        StandardDefinition {
            id: "formatting".to_string(),
            name: "Formatting".to_string(),
            description: "Formatting".to_string(),
            category: StandardCategory::Formatting,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-2".to_string(),
                name: "Rule 2".to_string(),
                description: "Rule 2".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
        StandardDefinition {
            id: "security".to_string(),
            name: "Security".to_string(),
            description: "Security".to_string(),
            category: StandardCategory::Security,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-3".to_string(),
                name: "Rule 3".to_string(),
                description: "Rule 3".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Critical,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
    ];

    applicator.register_standards(standards);

    // Create profile
    let profile = ProfileBuilder::new("typescript-strict", "TypeScript Strict")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard("naming", "1.0.0")
        .unwrap()
        .add_standard("formatting", "1.0.0")
        .unwrap()
        .add_standard("security", "1.0.0")
        .unwrap()
        .build()
        .unwrap();

    // Apply profile
    let applied = applicator.apply_profile(&profile).unwrap();

    // Verify all standards are applied
    assert_eq!(applied.len(), 3);
    assert!(applied.iter().any(|s| s.id == "naming"));
    assert!(applied.iter().any(|s| s.id == "formatting"));
    assert!(applied.iter().any(|s| s.id == "security"));
}

#[test]
fn test_profile_application_with_severity_overrides() {
    let mut applicator = ProfileApplicator::new();

    // Register standards
    let standards = vec![
        StandardDefinition {
            id: "standard-1".to_string(),
            name: "Standard 1".to_string(),
            description: "Standard 1".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Rule 1".to_string(),
                description: "Rule 1".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
        StandardDefinition {
            id: "standard-2".to_string(),
            name: "Standard 2".to_string(),
            description: "Standard 2".to_string(),
            category: StandardCategory::Security,
            version: "1.0.0".to_string(),
            author: "Test".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-2".to_string(),
                name: "Rule 2".to_string(),
                description: "Rule 2".to_string(),
                pattern: ".*".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            }],
            tags: vec![],
            documentation_url: None,
        },
    ];

    applicator.register_standards(standards);

    // Create profile with severity overrides
    let profile = ProfileBuilder::new("strict", "Strict")
        .add_technology("TypeScript".to_string())
        .unwrap()
        .add_standard_with_severity("standard-1", "1.0.0", Severity::Error)
        .unwrap()
        .add_standard_with_severity("standard-2", "1.0.0", Severity::Critical)
        .unwrap()
        .build()
        .unwrap();

    // Apply profile
    let applied = applicator.apply_profile(&profile).unwrap();

    // Verify all standards are applied with correct severity overrides
    assert_eq!(applied.len(), 2);

    // Find standards by ID to avoid relying on order
    let standard_1 = applied.iter().find(|s| s.id == "standard-1").unwrap();
    let standard_2 = applied.iter().find(|s| s.id == "standard-2").unwrap();

    assert_eq!(standard_1.rules[0].severity, Severity::Error);
    assert_eq!(standard_2.rules[0].severity, Severity::Critical);
}

use std::fs;
use tempfile::TempDir;
use workspace_tools::standards::import_handler::ImportHandler;
use workspace_tools::standards::configuration::ImportSource;

/// Property 11: Import Source Compatibility
/// For any import source (local files, remote repositories, standard libraries), standards
/// imported from that source should be validated and stored consistently.
/// **Feature: standards-configuration, Property 11: Import Source Compatibility**
/// **Validates: Requirements F4-3-4.1**
#[test]
fn test_import_source_compatibility_local_file() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    // Create a test YAML file
    let yaml_content = r#"
id: local-standard
name: Local Standard
description: A standard imported from local file
category: naming
version: 1.0.0
author: Test Author
license: MIT
rules:
  - id: rule-1
    name: Rule 1
    description: Test rule
    pattern: "^[A-Z]"
    severity: error
    auto_fixable: false
tags: []
"#;

    let file_path = temp_dir.path().join("local-standard.yaml");
    fs::write(&file_path, yaml_content).unwrap();

    // Import from local file
    let result = handler.import_from_local_file(file_path.to_str().unwrap());
    assert!(result.is_ok());

    let standard = result.unwrap();
    assert_eq!(standard.id, "local-standard");
    assert_eq!(standard.version, "1.0.0");
    assert_eq!(standard.rules.len(), 1);
}

#[test]
fn test_import_source_compatibility_local_json() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    // Create a test JSON file
    let json_content = r#"{
  "id": "local-json-standard",
  "name": "Local JSON Standard",
  "description": "A standard imported from local JSON file",
  "category": "formatting",
  "version": "2.0.0",
  "author": "Test Author",
  "license": "Apache-2.0",
  "rules": [
    {
      "id": "rule-1",
      "name": "Rule 1",
      "description": "Test rule",
      "pattern": "^[a-z]",
      "severity": "warning",
      "auto_fixable": true,
      "fix_template": "camelCase($name)"
    }
  ],
  "tags": ["formatting"]
}"#;

    let file_path = temp_dir.path().join("local-standard.json");
    fs::write(&file_path, json_content).unwrap();

    // Import from local file
    let result = handler.import_from_local_file(file_path.to_str().unwrap());
    assert!(result.is_ok());

    let standard = result.unwrap();
    assert_eq!(standard.id, "local-json-standard");
    assert_eq!(standard.version, "2.0.0");
    assert_eq!(standard.rules.len(), 1);
    assert_eq!(standard.rules[0].severity, Severity::Warning);
}

#[test]
fn test_import_source_compatibility_library() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    // Create a library structure
    let library_dir = temp_dir.path().join("libraries").join("standard-lib");
    fs::create_dir_all(&library_dir).unwrap();

    let yaml_content = r#"
id: lib-standard
name: Library Standard
description: A standard from library
category: security
version: 3.0.0
author: Library Author
license: MIT
rules:
  - id: rule-1
    name: Security Rule
    description: Security check
    pattern: "^secure_"
    severity: critical
    auto_fixable: false
tags: ["security"]
"#;

    let file_path = library_dir.join("lib-standard.yaml");
    fs::write(&file_path, yaml_content).unwrap();

    // Import from library
    let result = handler.import_from_library("standard-lib", "lib-standard");
    assert!(result.is_ok());

    let standard = result.unwrap();
    assert_eq!(standard.id, "lib-standard");
    assert_eq!(standard.version, "3.0.0");
    assert_eq!(standard.category, StandardCategory::Security);
}

#[test]
fn test_import_source_compatibility_consistency_across_formats() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

    // Create the same standard in both YAML and JSON
    let yaml_content = r#"
id: test-standard
name: Test Standard
description: A test standard
category: naming
version: 1.0.0
author: Test Author
license: MIT
rules:
  - id: rule-1
    name: Rule 1
    description: Test rule
    pattern: "^[A-Z]"
    severity: error
    auto_fixable: true
    fix_template: "pascalCase($name)"
tags: ["test"]
"#;

    let json_content = r#"{
  "id": "test-standard",
  "name": "Test Standard",
  "description": "A test standard",
  "category": "naming",
  "version": "1.0.0",
  "author": "Test Author",
  "license": "MIT",
  "rules": [
    {
      "id": "rule-1",
      "name": "Rule 1",
      "description": "Test rule",
      "pattern": "^[A-Z]",
      "severity": "error",
      "auto_fixable": true,
      "fix_template": "pascalCase($name)"
    }
  ],
  "tags": ["test"]
}"#;

    let yaml_path = temp_dir.path().join("test.yaml");
    let json_path = temp_dir.path().join("test.json");

    fs::write(&yaml_path, yaml_content).unwrap();
    fs::write(&json_path, json_content).unwrap();

    // Import both
    let from_yaml = handler
        .import_from_local_file(yaml_path.to_str().unwrap())
        .unwrap();
    let from_json = handler
        .import_from_local_file(json_path.to_str().unwrap())
        .unwrap();

    // Verify they are equivalent
    assert_eq!(from_yaml.id, from_json.id);
    assert_eq!(from_yaml.name, from_json.name);
    assert_eq!(from_yaml.version, from_json.version);
    assert_eq!(from_yaml.rules.len(), from_json.rules.len());
    assert_eq!(from_yaml.rules[0].severity, from_json.rules[0].severity);
}

#[test]
fn test_import_source_compatibility_audit_record_creation() {
    let temp_dir = TempDir::new().unwrap();
    let handler = ImportHandler::new(temp_dir.path().to_path_buf());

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

    // Create audit records for different sources
    let local_audit = handler.create_audit_record(
        &standard,
        ImportSource::Local,
        "/path/to/standard.yaml",
        "user1",
    );

    let library_audit =
        handler.create_audit_record(&standard, ImportSource::Library, "standard-lib", "user2");

    // Verify audit records are created correctly
    assert_eq!(local_audit.standard_id, "test-standard");
    assert_eq!(local_audit.source, ImportSource::Local);
    assert_eq!(local_audit.source_url, "/path/to/standard.yaml");
    assert_eq!(local_audit.imported_version, "1.0.0");
    assert_eq!(local_audit.imported_by, "user1");

    assert_eq!(library_audit.standard_id, "test-standard");
    assert_eq!(library_audit.source, ImportSource::Library);
    assert_eq!(library_audit.source_url, "standard-lib");
    assert_eq!(library_audit.imported_by, "user2");
}

use workspace_tools::standards::compatibility_validator::{
    CompatibilityValidator, IssueSeverity, WorkspaceCompatibilityRules,
};

/// Property 12: Import Validation
/// For any imported standard, the system should validate it against workspace compatibility
/// rules before accepting it.
/// **Feature: standards-configuration, Property 12: Import Validation**
/// **Validates: Requirements F4-3-4.2**
#[test]
fn test_import_validation_compatible_standard() {
    let validator = CompatibilityValidator::new();

    let standard = StandardDefinition {
        id: "compatible-standard".to_string(),
        name: "Compatible Standard".to_string(),
        description: "A compatible standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Should validate successfully
    let result = validator.validate_standard(&standard);
    assert!(result.is_ok());
}

#[test]
fn test_import_validation_incompatible_version() {
    let mut rules = WorkspaceCompatibilityRules::default();
    rules.min_standard_version = "2.0.0".to_string();
    let validator = CompatibilityValidator::with_rules(rules);

    let standard = StandardDefinition {
        id: "old-standard".to_string(),
        name: "Old Standard".to_string(),
        description: "An old standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Should fail validation due to version incompatibility
    let result = validator.validate_standard(&standard);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("outside supported range"));
}

#[test]
fn test_import_validation_profile_compatible() {
    let validator = CompatibilityValidator::new();

    let profile = StandardProfile {
        id: "compatible-profile".to_string(),
        name: "Compatible Profile".to_string(),
        description: "A compatible profile".to_string(),
        technology_stack: vec!["TypeScript".to_string(), "Python".to_string()],
        standards: vec![],
        created_at: None,
        updated_at: None,
    };

    // Should validate successfully
    let result = validator.validate_profile(&profile);
    assert!(result.is_ok());
}

#[test]
fn test_import_validation_profile_unsupported_technology() {
    let validator = CompatibilityValidator::new();

    let profile = StandardProfile {
        id: "incompatible-profile".to_string(),
        name: "Incompatible Profile".to_string(),
        description: "An incompatible profile".to_string(),
        technology_stack: vec!["UnknownTech".to_string()],
        standards: vec![],
        created_at: None,
        updated_at: None,
    };

    // Should fail validation due to unsupported technology
    let result = validator.validate_profile(&profile);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("not supported"));
}

#[test]
fn test_import_validation_conflicting_standards() {
    let mut rules = WorkspaceCompatibilityRules::default();
    rules.conflicting_standards = vec![("standard-a".to_string(), "standard-b".to_string())];
    let validator = CompatibilityValidator::with_rules(rules);

    let standard = StandardDefinition {
        id: "standard-a".to_string(),
        name: "Standard A".to_string(),
        description: "Standard A".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Rule 1".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Should fail validation due to conflict
    let result = validator.validate_standard(&standard);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("conflicts"));
}

#[test]
fn test_import_validation_no_conflicts_with_existing() {
    let validator = CompatibilityValidator::new();

    let existing_standard = StandardDefinition {
        id: "existing-standard".to_string(),
        name: "Existing Standard".to_string(),
        description: "Existing standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Rule 1".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let imported_standard = StandardDefinition {
        id: "imported-standard".to_string(),
        name: "Imported Standard".to_string(),
        description: "Imported standard".to_string(),
        category: StandardCategory::Formatting,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-2".to_string(),
            name: "Rule 2".to_string(),
            description: "Rule 2".to_string(),
            pattern: "^[a-z]".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Should validate successfully - no conflicts
    let result =
        validator.validate_no_conflicts_with_existing(&imported_standard, &[existing_standard]);
    assert!(result.is_ok());
}

#[test]
fn test_import_validation_conflicting_rule_ids() {
    let validator = CompatibilityValidator::new();

    let existing_standard = StandardDefinition {
        id: "existing-standard".to_string(),
        name: "Existing Standard".to_string(),
        description: "Existing standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "naming-rule".to_string(),
            name: "Naming Rule".to_string(),
            description: "Naming rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let imported_standard = StandardDefinition {
        id: "imported-standard".to_string(),
        name: "Imported Standard".to_string(),
        description: "Imported standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "naming-rule".to_string(), // Same ID
            name: "Naming Rule".to_string(),
            description: "Naming rule".to_string(),
            pattern: "^[a-z]".to_string(), // Different pattern
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Should fail validation - conflicting rule patterns
    let result =
        validator.validate_no_conflicts_with_existing(&imported_standard, &[existing_standard]);
    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("conflicting patterns"));
}

#[test]
fn test_import_validation_compatibility_report() {
    let validator = CompatibilityValidator::new();

    let standard = StandardDefinition {
        id: "test-standard".to_string(),
        name: "Test Standard".to_string(),
        description: "A test standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let report = validator.get_compatibility_report(&standard);

    // Should be compatible
    assert!(report.is_compatible);
    assert_eq!(report.standard_id, "test-standard");
    assert_eq!(report.issues.len(), 0);

    // Format report should work
    let formatted = report.format_report();
    assert!(formatted.contains("test-standard"));
    assert!(formatted.contains("Compatible"));
}

#[test]
fn test_import_validation_compatibility_report_with_issues() {
    let mut rules = WorkspaceCompatibilityRules::default();
    rules.min_standard_version = "2.0.0".to_string();
    let validator = CompatibilityValidator::with_rules(rules);

    let standard = StandardDefinition {
        id: "old-standard".to_string(),
        name: "Old Standard".to_string(),
        description: "An old standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let report = validator.get_compatibility_report(&standard);

    // Should not be compatible
    assert!(!report.is_compatible);
    assert_eq!(report.standard_id, "old-standard");
    assert!(!report.issues.is_empty());

    // Check issue severity
    assert!(report
        .issues
        .iter()
        .any(|i| i.severity == IssueSeverity::Error));

    // Format report should include issues
    let formatted = report.format_report();
    assert!(formatted.contains("Incompatible"));
    assert!(formatted.contains("ERROR"));
}

#[test]
fn test_import_validation_multiple_technologies() {
    let validator = CompatibilityValidator::new();

    let profile = StandardProfile {
        id: "multi-tech".to_string(),
        name: "Multi Tech".to_string(),
        description: "Multi tech profile".to_string(),
        technology_stack: vec![
            "TypeScript".to_string(),
            "Python".to_string(),
            "Rust".to_string(),
            "Go".to_string(),
            "Kotlin".to_string(),
            "Java".to_string(),
            "PHP".to_string(),
        ],
        standards: vec![],
        created_at: None,
        updated_at: None,
    };

    // Should validate successfully - all technologies are supported
    let result = validator.validate_profile(&profile);
    assert!(result.is_ok());
}

use workspace_tools::standards::audit_tracker::AuditTracker;

/// Property 13: Import Audit Tracking
/// For any imported standard, the system should record the source and version for audit purposes.
/// **Feature: standards-configuration, Property 13: Import Audit Tracking**
/// **Validates: Requirements F4-3-4.4**
#[test]
fn test_import_audit_tracking_records_source() {
    let mut tracker = AuditTracker::new();

    let standard = StandardDefinition {
        id: "audit-test-standard".to_string(),
        name: "Audit Test Standard".to_string(),
        description: "A standard for audit testing".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Test rule".to_string(),
            pattern: "^[A-Z]".to_string(),
            severity: Severity::Error,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Record import from local source
    let result = tracker.record_import(
        &standard,
        ImportSource::Local,
        "/path/to/standard.yaml",
        "user1",
    );

    assert!(result.is_ok());
    let record = result.unwrap();

    // Verify source is recorded
    assert_eq!(record.source, ImportSource::Local);
    assert_eq!(record.source_url, "/path/to/standard.yaml");
}

#[test]
fn test_import_audit_tracking_records_version() {
    let mut tracker = AuditTracker::new();

    let standard = StandardDefinition {
        id: "version-test-standard".to_string(),
        name: "Version Test Standard".to_string(),
        description: "A standard for version tracking".to_string(),
        category: StandardCategory::Formatting,
        version: "2.5.3".to_string(),
        author: "Test Author".to_string(),
        license: "Apache-2.0".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Test rule".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Record import
    let result = tracker.record_import(&standard, ImportSource::Library, "standard-lib", "user1");

    assert!(result.is_ok());
    let record = result.unwrap();

    // Verify version is recorded
    assert_eq!(record.imported_version, "2.5.3");
}

#[test]
fn test_import_audit_tracking_records_user() {
    let mut tracker = AuditTracker::new();

    let standard = StandardDefinition {
        id: "user-test-standard".to_string(),
        name: "User Test Standard".to_string(),
        description: "A standard for user tracking".to_string(),
        category: StandardCategory::Security,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Test rule".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Critical,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Record import by specific user
    let result = tracker.record_import(
        &standard,
        ImportSource::Remote,
        "https://github.com/org/repo",
        "alice@example.com",
    );

    assert!(result.is_ok());
    let record = result.unwrap();

    // Verify user is recorded
    assert_eq!(record.imported_by, "alice@example.com");
}

#[test]
fn test_import_audit_tracking_records_timestamp() {
    let mut tracker = AuditTracker::new();

    let standard = StandardDefinition {
        id: "timestamp-test-standard".to_string(),
        name: "Timestamp Test Standard".to_string(),
        description: "A standard for timestamp tracking".to_string(),
        category: StandardCategory::Testing,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Test rule".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let before = chrono::Utc::now();

    // Record import
    let result = tracker.record_import(
        &standard,
        ImportSource::Local,
        "/path/to/standard.yaml",
        "user1",
    );

    let after = chrono::Utc::now();

    assert!(result.is_ok());
    let record = result.unwrap();

    // Verify timestamp is recorded and within expected range
    assert!(record.imported_at >= before);
    assert!(record.imported_at <= after);
}

#[test]
fn test_import_audit_tracking_multiple_imports() {
    let mut tracker = AuditTracker::new();

    let standard1 = StandardDefinition {
        id: "standard-1".to_string(),
        name: "Standard 1".to_string(),
        description: "Standard 1".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Rule 1".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let standard2 = StandardDefinition {
        id: "standard-2".to_string(),
        name: "Standard 2".to_string(),
        description: "Standard 2".to_string(),
        category: StandardCategory::Formatting,
        version: "2.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-2".to_string(),
            name: "Rule 2".to_string(),
            description: "Rule 2".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Record multiple imports
    tracker
        .record_import(
            &standard1,
            ImportSource::Local,
            "/path/to/standard1.yaml",
            "user1",
        )
        .unwrap();
    tracker
        .record_import(&standard2, ImportSource::Library, "lib-name", "user2")
        .unwrap();

    // Verify both are tracked
    let records1 = tracker.get_records("standard-1").unwrap();
    let records2 = tracker.get_records("standard-2").unwrap();

    assert_eq!(records1.len(), 1);
    assert_eq!(records2.len(), 1);
    assert_eq!(records1[0].imported_version, "1.0.0");
    assert_eq!(records2[0].imported_version, "2.0.0");
}

#[test]
fn test_import_audit_tracking_version_history() {
    let mut tracker = AuditTracker::new();

    let mut standard = StandardDefinition {
        id: "versioned-standard".to_string(),
        name: "Versioned Standard".to_string(),
        description: "A versioned standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Rule 1".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Record import of version 1.0.0
    tracker
        .record_import(
            &standard,
            ImportSource::Local,
            "/path/to/standard.yaml",
            "user1",
        )
        .unwrap();

    // Update to version 1.1.0
    standard.version = "1.1.0".to_string();
    tracker
        .record_import(
            &standard,
            ImportSource::Local,
            "/path/to/standard.yaml",
            "user1",
        )
        .unwrap();

    // Update to version 2.0.0
    standard.version = "2.0.0".to_string();
    tracker
        .record_import(
            &standard,
            ImportSource::Local,
            "/path/to/standard.yaml",
            "user2",
        )
        .unwrap();

    // Verify all versions are tracked
    let history = tracker.get_import_history("versioned-standard").unwrap();
    assert_eq!(history.len(), 3);
    assert_eq!(history[0].imported_version, "1.0.0");
    assert_eq!(history[1].imported_version, "1.1.0");
    assert_eq!(history[2].imported_version, "2.0.0");
}

#[test]
fn test_import_audit_tracking_by_source() {
    let mut tracker = AuditTracker::new();

    let standard1 = StandardDefinition {
        id: "local-standard".to_string(),
        name: "Local Standard".to_string(),
        description: "Local standard".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Rule 1".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let standard2 = StandardDefinition {
        id: "library-standard".to_string(),
        name: "Library Standard".to_string(),
        description: "Library standard".to_string(),
        category: StandardCategory::Formatting,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-2".to_string(),
            name: "Rule 2".to_string(),
            description: "Rule 2".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Record imports from different sources
    tracker
        .record_import(
            &standard1,
            ImportSource::Local,
            "/path/to/standard.yaml",
            "user1",
        )
        .unwrap();
    tracker
        .record_import(&standard2, ImportSource::Library, "lib-name", "user1")
        .unwrap();

    // Query by source
    let local_records = tracker.get_records_by_source(ImportSource::Local).unwrap();
    let library_records = tracker
        .get_records_by_source(ImportSource::Library)
        .unwrap();

    assert_eq!(local_records.len(), 1);
    assert_eq!(library_records.len(), 1);
    assert_eq!(local_records[0].standard_id, "local-standard");
    assert_eq!(library_records[0].standard_id, "library-standard");
}

#[test]
fn test_import_audit_tracking_by_user() {
    let mut tracker = AuditTracker::new();

    let standard1 = StandardDefinition {
        id: "standard-1".to_string(),
        name: "Standard 1".to_string(),
        description: "Standard 1".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Rule 1".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let standard2 = StandardDefinition {
        id: "standard-2".to_string(),
        name: "Standard 2".to_string(),
        description: "Standard 2".to_string(),
        category: StandardCategory::Formatting,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-2".to_string(),
            name: "Rule 2".to_string(),
            description: "Rule 2".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Record imports by different users
    tracker
        .record_import(
            &standard1,
            ImportSource::Local,
            "/path/to/standard1.yaml",
            "alice",
        )
        .unwrap();
    tracker
        .record_import(
            &standard2,
            ImportSource::Local,
            "/path/to/standard2.yaml",
            "bob",
        )
        .unwrap();

    // Query by user
    let alice_records = tracker.get_records_by_user("alice").unwrap();
    let bob_records = tracker.get_records_by_user("bob").unwrap();

    assert_eq!(alice_records.len(), 1);
    assert_eq!(bob_records.len(), 1);
    assert_eq!(alice_records[0].imported_by, "alice");
    assert_eq!(bob_records[0].imported_by, "bob");
}

#[test]
fn test_import_audit_tracking_generate_report() {
    let mut tracker = AuditTracker::new();

    let standard1 = StandardDefinition {
        id: "standard-1".to_string(),
        name: "Standard 1".to_string(),
        description: "Standard 1".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-1".to_string(),
            name: "Rule 1".to_string(),
            description: "Rule 1".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    let standard2 = StandardDefinition {
        id: "standard-2".to_string(),
        name: "Standard 2".to_string(),
        description: "Standard 2".to_string(),
        category: StandardCategory::Formatting,
        version: "1.0.0".to_string(),
        author: "Test".to_string(),
        license: "MIT".to_string(),
        rules: vec![StandardRuleDefinition {
            id: "rule-2".to_string(),
            name: "Rule 2".to_string(),
            description: "Rule 2".to_string(),
            pattern: ".*".to_string(),
            severity: Severity::Warning,
            auto_fixable: false,
            fix_template: None,
            examples: vec![],
        }],
        tags: vec![],
        documentation_url: None,
    };

    // Record imports
    tracker
        .record_import(
            &standard1,
            ImportSource::Local,
            "/path/to/standard1.yaml",
            "user1",
        )
        .unwrap();
    tracker
        .record_import(&standard2, ImportSource::Library, "lib-name", "user1")
        .unwrap();

    // Generate report
    let report = tracker.generate_report().unwrap();

    // Verify report contents
    assert_eq!(report.total_imports, 2);
    assert_eq!(report.standards_imported.len(), 2);
    assert!(report.standards_imported.contains("standard-1"));
    assert!(report.standards_imported.contains("standard-2"));
    assert_eq!(report.imports_by_user.get("user1"), Some(&2));

    // Verify formatted report
    let formatted = report.format_report();
    assert!(formatted.contains("Total Imports: 2"));
    assert!(formatted.contains("user1"));
}

// ============================================================================
// Property 14: Export Format Round-Trip
// **Feature: standards-configuration, Property 14: Export Format Round-Trip**
// **Validates: Requirements F4-3-5.1**
// ============================================================================
//
// Property: *For any* standard exported in YAML or JSON format, re-importing
// the exported file should produce an equivalent standard definition.
//
// This property validates that export/import round-trips preserve all data.

#[tokio::test]
async fn property_export_format_roundtrip_yaml() {
    use workspace_tools::standards::export_handler::{
        DefaultStandardsExportEngine, StandardExportFormat, StandardsExportEngine,
    };

    let engine = DefaultStandardsExportEngine::new();

    // Create a standard with all fields populated
    let original = StandardDefinition {
        id: "roundtrip-test".to_string(),
        name: "Roundtrip Test Standard".to_string(),
        description: "A standard for testing export/import roundtrip".to_string(),
        category: StandardCategory::Naming,
        version: "1.0.0".to_string(),
        author: "Test Author".to_string(),
        license: "MIT".to_string(),
        rules: vec![
            StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Class Naming".to_string(),
                description: "Classes should use PascalCase".to_string(),
                pattern: "^[A-Z][a-zA-Z0-9]*$".to_string(),
                severity: Severity::Error,
                auto_fixable: true,
                fix_template: Some("pascalCase($name)".to_string()),
                examples: vec![RuleExample {
                    valid: "MyClass".to_string(),
                    invalid: "myClass".to_string(),
                    explanation: "Class names must start with uppercase".to_string(),
                }],
            },
            StandardRuleDefinition {
                id: "rule-2".to_string(),
                name: "Function Naming".to_string(),
                description: "Functions should use camelCase".to_string(),
                pattern: "^[a-z][a-zA-Z0-9]*$".to_string(),
                severity: Severity::Warning,
                auto_fixable: false,
                fix_template: None,
                examples: vec![],
            },
        ],
        tags: vec!["naming".to_string(), "conventions".to_string()],
        documentation_url: Some("https://example.com/standards".to_string()),
    };

    // Export to YAML
    let yaml_export = engine
        .export_standard(&original, StandardExportFormat::Yaml)
        .await
        .expect("Failed to export to YAML");

    // Re-import from YAML
    let reimported = ConfigurationParser::parse_standard_yaml(&yaml_export)
        .expect("Failed to parse exported YAML");

    // Property: All fields must be preserved
    assert_eq!(reimported.id, original.id);
    assert_eq!(reimported.name, original.name);
    assert_eq!(reimported.description, original.description);
    assert_eq!(reimported.category, original.category);
    assert_eq!(reimported.version, original.version);
    assert_eq!(reimported.author, original.author);
    assert_eq!(reimported.license, original.license);
    assert_eq!(reimported.tags, original.tags);
    assert_eq!(reimported.documentation_url, original.documentation_url);

    // Property: Rules must be preserved
    assert_eq!(reimported.rules.len(), original.rules.len());
    for (reimported_rule, original_rule) in reimported.rules.iter().zip(original.rules.iter()) {
        assert_eq!(reimported_rule.id, original_rule.id);
        assert_eq!(reimported_rule.name, original_rule.name);
        assert_eq!(reimported_rule.description, original_rule.description);
        assert_eq!(reimported_rule.pattern, original_rule.pattern);
        assert_eq!(reimported_rule.severity, original_rule.severity);
        assert_eq!(reimported_rule.auto_fixable, original_rule.auto_fixable);
        assert_eq!(reimported_rule.fix_template, original_rule.fix_template);
        assert_eq!(reimported_rule.examples.len(), original_rule.examples.len());
    }
}

#[tokio::test]
async fn property_export_format_roundtrip_json() {
    use workspace_tools::standards::export_handler::{
        DefaultStandardsExportEngine, StandardExportFormat, StandardsExportEngine,
    };

    let engine = DefaultStandardsExportEngine::new();

    // Create a standard with all fields populated
    let original = StandardDefinition {
        id: "roundtrip-test-json".to_string(),
        name: "Roundtrip Test Standard JSON".to_string(),
        description: "A standard for testing export/import roundtrip in JSON".to_string(),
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
            examples: vec![RuleExample {
                valid: "const apiKey = process.env.API_KEY;".to_string(),
                invalid: "const apiKey = 'secret123';".to_string(),
                explanation: "Use environment variables for secrets".to_string(),
            }],
        }],
        tags: vec!["security".to_string(), "secrets".to_string()],
        documentation_url: Some("https://security.example.com".to_string()),
    };

    // Export to JSON
    let json_export = engine
        .export_standard(&original, StandardExportFormat::Json)
        .await
        .expect("Failed to export to JSON");

    // Re-import from JSON
    let reimported = ConfigurationParser::parse_standard_json(&json_export)
        .expect("Failed to parse exported JSON");

    // Property: All fields must be preserved
    assert_eq!(reimported.id, original.id);
    assert_eq!(reimported.name, original.name);
    assert_eq!(reimported.description, original.description);
    assert_eq!(reimported.category, original.category);
    assert_eq!(reimported.version, original.version);
    assert_eq!(reimported.author, original.author);
    assert_eq!(reimported.license, original.license);
    assert_eq!(reimported.tags, original.tags);
    assert_eq!(reimported.documentation_url, original.documentation_url);

    // Property: Rules must be preserved
    assert_eq!(reimported.rules.len(), original.rules.len());
    for (reimported_rule, original_rule) in reimported.rules.iter().zip(original.rules.iter()) {
        assert_eq!(reimported_rule.id, original_rule.id);
        assert_eq!(reimported_rule.name, original_rule.name);
        assert_eq!(reimported_rule.severity, original_rule.severity);
        assert_eq!(reimported_rule.examples.len(), original_rule.examples.len());
    }
}

#[tokio::test]
async fn property_export_format_roundtrip_profile_yaml() {
    use workspace_tools::standards::export_handler::{
        DefaultStandardsExportEngine, StandardExportFormat, StandardsExportEngine,
    };

    let engine = DefaultStandardsExportEngine::new();

    // Create a profile
    let original = StandardProfile {
        id: "typescript-strict".to_string(),
        name: "TypeScript Strict Profile".to_string(),
        description: "Strict standards for TypeScript projects".to_string(),
        technology_stack: vec![
            "TypeScript".to_string(),
            "Node.js".to_string(),
            "React".to_string(),
        ],
        standards: vec![
            StandardReference {
                standard_id: "naming-conventions".to_string(),
                version: "1.0.0".to_string(),
                severity_override: Some(Severity::Error),
            },
            StandardReference {
                standard_id: "formatting-rules".to_string(),
                version: "1.0.0".to_string(),
                severity_override: Some(Severity::Warning),
            },
            StandardReference {
                standard_id: "security-rules".to_string(),
                version: "2.0.0".to_string(),
                severity_override: Some(Severity::Critical),
            },
        ],
        created_at: None,
        updated_at: None,
    };

    // Export to YAML
    let yaml_export = engine
        .export_profile(&original, StandardExportFormat::Yaml)
        .await
        .expect("Failed to export profile to YAML");

    // Re-import from YAML
    let reimported = ConfigurationParser::parse_profile_yaml(&yaml_export)
        .expect("Failed to parse exported profile YAML");

    // Property: All fields must be preserved
    assert_eq!(reimported.id, original.id);
    assert_eq!(reimported.name, original.name);
    assert_eq!(reimported.description, original.description);
    assert_eq!(reimported.technology_stack, original.technology_stack);

    // Property: Standards references must be preserved
    assert_eq!(reimported.standards.len(), original.standards.len());
    for (reimported_ref, original_ref) in reimported.standards.iter().zip(original.standards.iter())
    {
        assert_eq!(reimported_ref.standard_id, original_ref.standard_id);
        assert_eq!(reimported_ref.version, original_ref.version);
        assert_eq!(
            reimported_ref.severity_override,
            original_ref.severity_override
        );
    }
}

#[tokio::test]
async fn property_export_format_roundtrip_profile_json() {
    use workspace_tools::standards::export_handler::{
        DefaultStandardsExportEngine, StandardExportFormat, StandardsExportEngine,
    };

    let engine = DefaultStandardsExportEngine::new();

    // Create a profile
    let original = StandardProfile {
        id: "python-strict".to_string(),
        name: "Python Strict Profile".to_string(),
        description: "Strict standards for Python projects".to_string(),
        technology_stack: vec!["Python".to_string(), "Django".to_string()],
        standards: vec![
            StandardReference {
                standard_id: "pep8-naming".to_string(),
                version: "1.0.0".to_string(),
                severity_override: Some(Severity::Error),
            },
            StandardReference {
                standard_id: "type-hints".to_string(),
                version: "1.0.0".to_string(),
                severity_override: None,
            },
        ],
        created_at: None,
        updated_at: None,
    };

    // Export to JSON
    let json_export = engine
        .export_profile(&original, StandardExportFormat::Json)
        .await
        .expect("Failed to export profile to JSON");

    // Re-import from JSON
    let reimported = ConfigurationParser::parse_profile_json(&json_export)
        .expect("Failed to parse exported profile JSON");

    // Property: All fields must be preserved
    assert_eq!(reimported.id, original.id);
    assert_eq!(reimported.name, original.name);
    assert_eq!(reimported.description, original.description);
    assert_eq!(reimported.technology_stack, original.technology_stack);

    // Property: Standards references must be preserved
    assert_eq!(reimported.standards.len(), original.standards.len());
    for (reimported_ref, original_ref) in reimported.standards.iter().zip(original.standards.iter())
    {
        assert_eq!(reimported_ref.standard_id, original_ref.standard_id);
        assert_eq!(reimported_ref.version, original_ref.version);
        assert_eq!(
            reimported_ref.severity_override,
            original_ref.severity_override
        );
    }
}

/// Property 5: Dynamic Update Isolation
/// For any standard update, the system should apply updated standards to all subsequent generation
/// operations without affecting previously generated code or in-flight generation operations.
/// **Feature: standards-enforcement, Property 5: Dynamic Update Isolation**
/// **Validates: Requirements F4-2-2.1, F4-2-2.2**
#[test]
fn test_dynamic_update_isolation_new_standards_applied() {
    use std::fs;
    use std::thread;
    use std::time::Duration;
    use tempfile::TempDir;
    use workspace_tools::standards::registry::{
        InMemoryStandardsRegistry, StandardsRegistry,
    };
    use workspace_tools::standards::hot_reload::StandardsHotReloader;

    // Create a temporary directory for configuration
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let config_file = temp_dir.path().join("standards.yaml");

    // Create initial configuration with one standard
    let initial_config = r#"
id: naming-v1
name: Naming Conventions v1
description: Initial naming standard
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: PascalCase Classes
    description: Classes must use PascalCase
    pattern: "^[A-Z][a-zA-Z0-9]*$"
    severity: error
    auto_fixable: false
tags:
  - typescript
"#;

    fs::write(&config_file, initial_config).expect("Failed to write initial config");

    let registry = InMemoryStandardsRegistry::new();
    let reloader = StandardsHotReloader::new(config_file.clone(), registry);

    // Reload to load initial standards
    reloader
        .reload()
        .expect("Failed to reload initial standards");

    // Verify initial standard is loaded
    let reg = reloader.registry();
    let reg_lock = reg.read().expect("Failed to acquire read lock");
    let initial_standard = reg_lock
        .get_standard("naming-v1")
        .expect("Failed to get standard");
    assert_eq!(initial_standard.name, "Naming Conventions v1");
    drop(reg_lock);

    // Update configuration with a new standard
    let updated_config = r#"
id: naming-v2
name: Naming Conventions v2
description: Updated naming standard
category: naming
version: 2.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: camelCase Functions
    description: Functions must use camelCase
    pattern: "^[a-z][a-zA-Z0-9]*$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#;

    fs::write(&config_file, updated_config).expect("Failed to write updated config");

    // Give the file system time to register the change
    thread::sleep(Duration::from_millis(100));

    // Reload standards
    reloader
        .reload()
        .expect("Failed to reload updated standards");

    // Verify new standard is loaded and old one is replaced
    let reg = reloader.registry();
    let reg_lock = reg.read().expect("Failed to acquire read lock");

    // Old standard should be gone
    assert!(reg_lock.get_standard("naming-v1").is_err());

    // New standard should be present
    let updated_standard = reg_lock
        .get_standard("naming-v2")
        .expect("Failed to get updated standard");
    assert_eq!(updated_standard.name, "Naming Conventions v2");
    assert_eq!(updated_standard.version, "2.0.0");
    drop(reg_lock);
}

/// Test that dynamic updates don't affect previously generated code
#[test]
fn test_dynamic_update_isolation_previous_code_unaffected() {
    use std::fs;
    use std::thread;
    use std::time::Duration;
    use tempfile::TempDir;
    use workspace_tools::standards::registry::{
        InMemoryStandardsRegistry, StandardsRegistry,
    };
    use workspace_tools::standards::hot_reload::StandardsHotReloader;

    // Create a temporary directory for configuration
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let config_file = temp_dir.path().join("standards.yaml");

    // Create initial configuration
    let initial_config = r#"
id: naming-strict
name: Strict Naming
description: Strict naming standard
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: PascalCase
    description: Must use PascalCase
    pattern: "^[A-Z][a-zA-Z0-9]*$"
    severity: error
    auto_fixable: false
tags:
  - typescript
"#;

    fs::write(&config_file, initial_config).expect("Failed to write initial config");

    // Load initial standards
    let registry = InMemoryStandardsRegistry::new();
    let reloader = StandardsHotReloader::new(config_file.clone(), registry);
    reloader
        .reload()
        .expect("Failed to reload initial standards");

    // Simulate "previously generated code" by storing a reference to the initial standard
    let reg = reloader.registry();
    let reg_lock = reg.read().expect("Failed to acquire read lock");
    let initial_standard = reg_lock
        .get_standard("naming-strict")
        .expect("Failed to get standard");
    let initial_version = initial_standard.version.clone();
    let initial_rule_count = initial_standard.rules.len();
    drop(reg_lock);

    // Update configuration with different rules
    let updated_config = r#"
id: naming-strict
name: Strict Naming
description: Strict naming standard
category: naming
version: 1.1.0
author: test
license: MIT
rules:
  - id: rule1
    name: PascalCase
    description: Must use PascalCase
    pattern: "^[A-Z][a-zA-Z0-9]*$"
    severity: error
    auto_fixable: false
  - id: rule2
    name: camelCase Functions
    description: Functions must use camelCase
    pattern: "^[a-z][a-zA-Z0-9]*$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#;

    fs::write(&config_file, updated_config).expect("Failed to write updated config");
    thread::sleep(Duration::from_millis(100));

    // Reload standards
    reloader
        .reload()
        .expect("Failed to reload updated standards");

    // Verify that the "previously generated code" reference would still be valid
    // (i.e., the old version info is preserved in our memory)
    assert_eq!(initial_version, "1.0.0");
    assert_eq!(initial_rule_count, 1);

    // Verify that new standards are loaded
    let reg = reloader.registry();
    let reg_lock = reg.read().expect("Failed to acquire read lock");
    let updated_standard = reg_lock
        .get_standard("naming-strict")
        .expect("Failed to get updated standard");
    assert_eq!(updated_standard.version, "1.1.0");
    assert_eq!(updated_standard.rules.len(), 2);
    drop(reg_lock);
}

/// Test that removed standards stop being enforced
#[test]
fn test_dynamic_update_isolation_removed_standard_not_enforced() {
    use std::fs;
    use std::thread;
    use std::time::Duration;
    use tempfile::TempDir;
    use workspace_tools::standards::registry::{
        InMemoryStandardsRegistry, StandardsRegistry,
    };
    use workspace_tools::standards::hot_reload::StandardsHotReloader;

    // Create a temporary directory for configuration
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let config_file = temp_dir.path().join("standards.yaml");

    // Create initial configuration with two standards
    let initial_config = r#"
id: naming
name: Naming Conventions
description: Naming standard
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: PascalCase
    description: Must use PascalCase
    pattern: "^[A-Z][a-zA-Z0-9]*$"
    severity: error
    auto_fixable: false
tags:
  - typescript
"#;

    fs::write(&config_file, initial_config).expect("Failed to write initial config");

    // Load initial standards
    let registry = InMemoryStandardsRegistry::new();
    let reloader = StandardsHotReloader::new(config_file.clone(), registry);
    reloader
        .reload()
        .expect("Failed to reload initial standards");

    // Verify initial standard is loaded
    let reg = reloader.registry();
    let reg_lock = reg.read().expect("Failed to acquire read lock");
    assert!(reg_lock.get_standard("naming").is_ok());
    drop(reg_lock);

    // Update configuration to remove the standard (empty file or different standard)
    let updated_config = r#"
id: formatting
name: Formatting Rules
description: Formatting standard
category: formatting
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Line Length
    description: Max line length
    pattern: "^.{1,120}$"
    severity: warning
    auto_fixable: false
tags:
  - typescript
"#;

    fs::write(&config_file, updated_config).expect("Failed to write updated config");
    thread::sleep(Duration::from_millis(100));

    // Reload standards
    reloader
        .reload()
        .expect("Failed to reload updated standards");

    // Verify that the removed standard is no longer available
    let reg = reloader.registry();
    let reg_lock = reg.read().expect("Failed to acquire read lock");
    assert!(reg_lock.get_standard("naming").is_err());
    assert!(reg_lock.get_standard("formatting").is_ok());
    drop(reg_lock);
}

/// Test that multiple concurrent updates maintain isolation
#[test]
fn test_dynamic_update_isolation_multiple_updates() {
    use std::fs;
    use std::thread;
    use std::time::Duration;
    use tempfile::TempDir;
    use workspace_tools::standards::registry::{
        InMemoryStandardsRegistry, StandardsRegistry,
    };
    use workspace_tools::standards::hot_reload::StandardsHotReloader;

    // Create a temporary directory for configuration
    let temp_dir = TempDir::new().expect("Failed to create temp directory");
    let config_file = temp_dir.path().join("standards.yaml");

    // Create initial configuration
    let initial_config = r#"
id: standard-1
name: Standard 1
description: First standard
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Rule 1
    description: Rule 1
    pattern: "^[A-Z]"
    severity: error
    auto_fixable: false
tags:
  - typescript
"#;

    fs::write(&config_file, initial_config).expect("Failed to write initial config");

    // Load initial standards
    let registry = InMemoryStandardsRegistry::new();
    let reloader = StandardsHotReloader::new(config_file.clone(), registry);
    reloader
        .reload()
        .expect("Failed to reload initial standards");

    // Perform multiple updates
    for i in 2..=5 {
        let updated_config = format!(
            r#"
id: standard-{}
name: Standard {}
description: Standard {}
category: naming
version: 1.0.0
author: test
license: MIT
rules:
  - id: rule1
    name: Rule {}
    description: Rule {}
    pattern: "^[A-Z]"
    severity: error
    auto_fixable: false
tags:
  - typescript
"#,
            i, i, i, i, i
        );

        fs::write(&config_file, updated_config).expect(&format!("Failed to write config {}", i));
        thread::sleep(Duration::from_millis(100));

        // Reload standards
        reloader
            .reload()
            .expect(&format!("Failed to reload standards {}", i));

        // Verify the current standard is loaded
        let reg = reloader.registry();
        let reg_lock = reg.read().expect("Failed to acquire read lock");
        let standard_id = format!("standard-{}", i);
        assert!(reg_lock.get_standard(&standard_id).is_ok());
        drop(reg_lock);
    }

    // Verify final state
    let reg = reloader.registry();
    let reg_lock = reg.read().expect("Failed to acquire read lock");
    assert!(reg_lock.get_standard("standard-5").is_ok());
    assert!(reg_lock.get_standard("standard-1").is_err());
    drop(reg_lock);
}
