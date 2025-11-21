use crate::standards::configuration::{StandardDefinition, StandardProfile};
use anyhow::{anyhow, Result};
use std::path::Path;

/// Parser for standard definitions and profiles in YAML and JSON formats
pub struct ConfigurationParser;

impl ConfigurationParser {
    /// Parse a standard definition from a YAML string
    pub fn parse_standard_yaml(content: &str) -> Result<StandardDefinition> {
        serde_yaml::from_str(content).map_err(|e| anyhow!("Failed to parse YAML standard: {}", e))
    }

    /// Parse a standard definition from a JSON string
    pub fn parse_standard_json(content: &str) -> Result<StandardDefinition> {
        serde_json::from_str(content)
            .map_err(|e| anyhow!("Failed to parse JSON standard: {}", e))
    }

    /// Parse a standard definition from a file (auto-detects format)
    pub fn parse_standard_file(path: &Path) -> Result<StandardDefinition> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| anyhow!("Failed to read standard file: {}", e))?;

        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");

        match extension {
            "yaml" | "yml" => Self::parse_standard_yaml(&content),
            "json" => Self::parse_standard_json(&content),
            _ => Err(anyhow!(
                "Unsupported file format: {}. Expected .yaml, .yml, or .json",
                extension
            )),
        }
    }

    /// Parse a profile from a YAML string
    pub fn parse_profile_yaml(content: &str) -> Result<StandardProfile> {
        serde_yaml::from_str(content).map_err(|e| anyhow!("Failed to parse YAML profile: {}", e))
    }

    /// Parse a profile from a JSON string
    pub fn parse_profile_json(content: &str) -> Result<StandardProfile> {
        serde_json::from_str(content)
            .map_err(|e| anyhow!("Failed to parse JSON profile: {}", e))
    }

    /// Parse a profile from a file (auto-detects format)
    pub fn parse_profile_file(path: &Path) -> Result<StandardProfile> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| anyhow!("Failed to read profile file: {}", e))?;

        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");

        match extension {
            "yaml" | "yml" => Self::parse_profile_yaml(&content),
            "json" => Self::parse_profile_json(&content),
            _ => Err(anyhow!(
                "Unsupported file format: {}. Expected .yaml, .yml, or .json",
                extension
            )),
        }
    }

    /// Serialize a standard definition to YAML
    pub fn serialize_standard_yaml(standard: &StandardDefinition) -> Result<String> {
        serde_yaml::to_string(standard)
            .map_err(|e| anyhow!("Failed to serialize standard to YAML: {}", e))
    }

    /// Serialize a standard definition to JSON
    pub fn serialize_standard_json(standard: &StandardDefinition) -> Result<String> {
        serde_json::to_string_pretty(standard)
            .map_err(|e| anyhow!("Failed to serialize standard to JSON: {}", e))
    }

    /// Serialize a profile to YAML
    pub fn serialize_profile_yaml(profile: &StandardProfile) -> Result<String> {
        serde_yaml::to_string(profile)
            .map_err(|e| anyhow!("Failed to serialize profile to YAML: {}", e))
    }

    /// Serialize a profile to JSON
    pub fn serialize_profile_json(profile: &StandardProfile) -> Result<String> {
        serde_json::to_string_pretty(profile)
            .map_err(|e| anyhow!("Failed to serialize profile to JSON: {}", e))
    }

    /// Write a standard definition to a file
    pub fn write_standard_file(
        path: &Path,
        standard: &StandardDefinition,
        format: &str,
    ) -> Result<()> {
        let content = match format {
            "yaml" | "yml" => Self::serialize_standard_yaml(standard)?,
            "json" => Self::serialize_standard_json(standard)?,
            _ => {
                return Err(anyhow!(
                    "Unsupported format: {}. Expected 'yaml' or 'json'",
                    format
                ))
            }
        };

        std::fs::write(path, content)
            .map_err(|e| anyhow!("Failed to write standard file: {}", e))
    }

    /// Write a profile to a file
    pub fn write_profile_file(
        path: &Path,
        profile: &StandardProfile,
        format: &str,
    ) -> Result<()> {
        let content = match format {
            "yaml" | "yml" => Self::serialize_profile_yaml(profile)?,
            "json" => Self::serialize_profile_json(profile)?,
            _ => {
                return Err(anyhow!(
                    "Unsupported format: {}. Expected 'yaml' or 'json'",
                    format
                ))
            }
        };

        std::fs::write(path, content)
            .map_err(|e| anyhow!("Failed to write profile file: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::configuration::{StandardCategory, StandardRuleDefinition, Severity};

    #[test]
    fn test_parse_standard_yaml() {
        let yaml = r#"
id: test-standard
name: Test Standard
description: A test standard
category: naming
version: 1.0.0
author: Test Author
license: MIT
rules: []
tags: []
"#;

        let result = ConfigurationParser::parse_standard_yaml(yaml);
        assert!(result.is_ok());
        let standard = result.unwrap();
        assert_eq!(standard.id, "test-standard");
        assert_eq!(standard.name, "Test Standard");
    }

    #[test]
    fn test_parse_standard_json() {
        let json = r#"{
  "id": "test-standard",
  "name": "Test Standard",
  "description": "A test standard",
  "category": "naming",
  "version": "1.0.0",
  "author": "Test Author",
  "license": "MIT",
  "rules": [],
  "tags": []
}"#;

        let result = ConfigurationParser::parse_standard_json(json);
        assert!(result.is_ok());
        let standard = result.unwrap();
        assert_eq!(standard.id, "test-standard");
        assert_eq!(standard.name, "Test Standard");
    }

    #[test]
    fn test_serialize_standard_yaml() {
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

        let result = ConfigurationParser::serialize_standard_yaml(&standard);
        assert!(result.is_ok());
        let yaml = result.unwrap();
        assert!(yaml.contains("id: test-standard"));
        assert!(yaml.contains("name: Test Standard"));
    }

    #[test]
    fn test_serialize_standard_json() {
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

        let result = ConfigurationParser::serialize_standard_json(&standard);
        assert!(result.is_ok());
        let json = result.unwrap();
        assert!(json.contains("\"id\": \"test-standard\""));
        assert!(json.contains("\"name\": \"Test Standard\""));
    }

    #[test]
    fn test_round_trip_yaml() {
        let original = StandardDefinition {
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
            tags: vec!["test".to_string()],
            documentation_url: None,
        };

        let yaml = ConfigurationParser::serialize_standard_yaml(&original).unwrap();
        let deserialized = ConfigurationParser::parse_standard_yaml(&yaml).unwrap();

        assert_eq!(original.id, deserialized.id);
        assert_eq!(original.name, deserialized.name);
        assert_eq!(original.rules.len(), deserialized.rules.len());
    }

    #[test]
    fn test_round_trip_json() {
        let original = StandardDefinition {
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
            tags: vec!["test".to_string()],
            documentation_url: None,
        };

        let json = ConfigurationParser::serialize_standard_json(&original).unwrap();
        let deserialized = ConfigurationParser::parse_standard_json(&json).unwrap();

        assert_eq!(original.id, deserialized.id);
        assert_eq!(original.name, deserialized.name);
        assert_eq!(original.rules.len(), deserialized.rules.len());
    }

    // Property-based tests
    use proptest::prelude::*;

    /// Generators for creating arbitrary StandardDefinition values
    mod generators {
        use super::*;
        use crate::standards::configuration::{RuleExample, StandardCategory, StandardRuleDefinition, Severity};
        use proptest::prelude::*;
        use proptest::collection::vec as prop_vec;

        /// Generate valid standard IDs (alphanumeric with hyphens)
        pub fn standard_id_strategy() -> impl Strategy<Value = String> {
            r"[a-z0-9]([a-z0-9\-]{0,30}[a-z0-9])?"
                .prop_map(|s| s.to_string())
        }

        /// Generate valid standard names
        pub fn standard_name_strategy() -> impl Strategy<Value = String> {
            r"[A-Z][a-zA-Z0-9 ]{0,50}"
                .prop_map(|s| s.to_string())
        }

        /// Generate valid descriptions
        pub fn description_strategy() -> impl Strategy<Value = String> {
            r"[a-zA-Z0-9 .,\-]{10,100}"
                .prop_map(|s| s.to_string())
        }

        /// Generate valid version strings (semantic versioning)
        pub fn version_strategy() -> impl Strategy<Value = String> {
            r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)"
                .prop_map(|s| s.to_string())
        }

        /// Generate valid author names
        pub fn author_strategy() -> impl Strategy<Value = String> {
            r"[A-Z][a-zA-Z ]{2,30}"
                .prop_map(|s| s.to_string())
        }

        /// Generate valid license strings
        pub fn license_strategy() -> impl Strategy<Value = String> {
            prop_oneof![
                Just("MIT".to_string()),
                Just("Apache-2.0".to_string()),
                Just("GPL-3.0".to_string()),
                Just("BSD-3-Clause".to_string()),
            ]
        }

        /// Generate valid rule IDs
        pub fn rule_id_strategy() -> impl Strategy<Value = String> {
            r"[a-z0-9]([a-z0-9\-]{0,20}[a-z0-9])?"
                .prop_map(|s| s.to_string())
        }

        /// Generate valid regex patterns
        pub fn pattern_strategy() -> impl Strategy<Value = String> {
            r"[a-zA-Z0-9_]{3,30}"
                .prop_map(|s| s.to_string())
        }

        /// Generate severity levels
        pub fn severity_strategy() -> impl Strategy<Value = Severity> {
            prop_oneof![
                Just(Severity::Info),
                Just(Severity::Warning),
                Just(Severity::Error),
                Just(Severity::Critical),
            ]
        }

        /// Generate standard categories
        pub fn category_strategy() -> impl Strategy<Value = StandardCategory> {
            prop_oneof![
                Just(StandardCategory::Naming),
                Just(StandardCategory::Formatting),
                Just(StandardCategory::Architecture),
                Just(StandardCategory::Security),
                Just(StandardCategory::Performance),
                Just(StandardCategory::Testing),
                Just(StandardCategory::Documentation),
                Just(StandardCategory::Other),
            ]
        }

        /// Generate rule examples
        pub fn rule_example_strategy() -> impl Strategy<Value = RuleExample> {
            (
                r"[a-zA-Z0-9_]{3,20}",
                r"[a-zA-Z0-9_]{3,20}",
                r"[a-zA-Z0-9 ]{10,50}",
            )
                .prop_map(|(valid, invalid, explanation)| RuleExample {
                    valid: valid.to_string(),
                    invalid: invalid.to_string(),
                    explanation: explanation.to_string(),
                })
        }

        /// Generate standard rule definitions
        pub fn standard_rule_strategy() -> impl Strategy<Value = StandardRuleDefinition> {
            (
                rule_id_strategy(),
                standard_name_strategy(),
                description_strategy(),
                pattern_strategy(),
                severity_strategy(),
                any::<bool>(),
                prop_vec(rule_example_strategy(), 0..3),
            )
                .prop_map(
                    |(id, name, description, pattern, severity, auto_fixable, examples)| {
                        StandardRuleDefinition {
                            id,
                            name,
                            description,
                            pattern,
                            severity,
                            auto_fixable,
                            fix_template: None,
                            examples,
                        }
                    },
                )
        }

        /// Generate standard definitions
        pub fn standard_definition_strategy() -> impl Strategy<Value = StandardDefinition> {
            (
                standard_id_strategy(),
                standard_name_strategy(),
                description_strategy(),
                category_strategy(),
                version_strategy(),
                author_strategy(),
                license_strategy(),
                prop_vec(standard_rule_strategy(), 0..5),
                prop_vec(r"[a-z0-9\-]{3,20}", 0..3),
            )
                .prop_map(
                    |(
                        id,
                        name,
                        description,
                        category,
                        version,
                        author,
                        license,
                        rules,
                        tags,
                    )| {
                        StandardDefinition {
                            id,
                            name,
                            description,
                            category,
                            version,
                            author,
                            license,
                            rules,
                            tags: tags.iter().map(|s| s.to_string()).collect(),
                            documentation_url: None,
                        }
                    },
                )
        }
    }

    proptest! {
        /// Property 3: Definition Consistency
        ///
        /// **Feature: standards-configuration, Property 3: Definition Consistency**
        ///
        /// For any valid standard definition, when serialized to YAML and then parsed back,
        /// the resulting definition SHALL be equivalent to the original definition.
        /// This ensures that standard definitions can be reliably stored and retrieved
        /// without data loss or corruption.
        ///
        /// **Validates: Requirements REQ-F4-3-1.1**
        #[test]
        fn prop_standard_definition_yaml_round_trip(
            standard in generators::standard_definition_strategy()
        ) {
            // Serialize to YAML
            let yaml = ConfigurationParser::serialize_standard_yaml(&standard)
                .expect("Failed to serialize to YAML");

            // Parse back from YAML
            let deserialized = ConfigurationParser::parse_standard_yaml(&yaml)
                .expect("Failed to parse from YAML");

            // Property: All core fields must be preserved
            prop_assert_eq!(standard.id, deserialized.id, "ID mismatch after round-trip");
            prop_assert_eq!(standard.name, deserialized.name, "Name mismatch after round-trip");
            prop_assert_eq!(standard.description, deserialized.description, "Description mismatch after round-trip");
            prop_assert_eq!(standard.category, deserialized.category, "Category mismatch after round-trip");
            prop_assert_eq!(standard.version, deserialized.version, "Version mismatch after round-trip");
            prop_assert_eq!(standard.author, deserialized.author, "Author mismatch after round-trip");
            prop_assert_eq!(standard.license, deserialized.license, "License mismatch after round-trip");

            // Property: Rules must be preserved
            prop_assert_eq!(standard.rules.len(), deserialized.rules.len(), "Rule count mismatch after round-trip");
            for (original_rule, deserialized_rule) in standard.rules.iter().zip(deserialized.rules.iter()) {
                prop_assert_eq!(&original_rule.id, &deserialized_rule.id, "Rule ID mismatch");
                prop_assert_eq!(&original_rule.name, &deserialized_rule.name, "Rule name mismatch");
                prop_assert_eq!(&original_rule.description, &deserialized_rule.description, "Rule description mismatch");
                prop_assert_eq!(&original_rule.pattern, &deserialized_rule.pattern, "Rule pattern mismatch");
                prop_assert_eq!(original_rule.severity, deserialized_rule.severity, "Rule severity mismatch");
                prop_assert_eq!(original_rule.auto_fixable, deserialized_rule.auto_fixable, "Rule auto_fixable mismatch");
            }

            // Property: Tags must be preserved
            prop_assert_eq!(&standard.tags, &deserialized.tags, "Tags mismatch after round-trip");
        }

        /// Property 3: Definition Consistency (JSON format)
        ///
        /// For any valid standard definition, when serialized to JSON and then parsed back,
        /// the resulting definition SHALL be equivalent to the original definition.
        /// This ensures that standard definitions can be reliably stored and retrieved
        /// in JSON format without data loss or corruption.
        ///
        /// **Validates: Requirements REQ-F4-3-1.1**
        #[test]
        fn prop_standard_definition_json_round_trip(
            standard in generators::standard_definition_strategy()
        ) {
            // Serialize to JSON
            let json = ConfigurationParser::serialize_standard_json(&standard)
                .expect("Failed to serialize to JSON");

            // Parse back from JSON
            let deserialized = ConfigurationParser::parse_standard_json(&json)
                .expect("Failed to parse from JSON");

            // Property: All core fields must be preserved
            prop_assert_eq!(&standard.id, &deserialized.id, "ID mismatch after round-trip");
            prop_assert_eq!(&standard.name, &deserialized.name, "Name mismatch after round-trip");
            prop_assert_eq!(&standard.description, &deserialized.description, "Description mismatch after round-trip");
            prop_assert_eq!(standard.category, deserialized.category, "Category mismatch after round-trip");
            prop_assert_eq!(&standard.version, &deserialized.version, "Version mismatch after round-trip");
            prop_assert_eq!(&standard.author, &deserialized.author, "Author mismatch after round-trip");
            prop_assert_eq!(&standard.license, &deserialized.license, "License mismatch after round-trip");

            // Property: Rules must be preserved
            prop_assert_eq!(standard.rules.len(), deserialized.rules.len(), "Rule count mismatch after round-trip");
            for (original_rule, deserialized_rule) in standard.rules.iter().zip(deserialized.rules.iter()) {
                prop_assert_eq!(&original_rule.id, &deserialized_rule.id, "Rule ID mismatch");
                prop_assert_eq!(&original_rule.name, &deserialized_rule.name, "Rule name mismatch");
                prop_assert_eq!(&original_rule.description, &deserialized_rule.description, "Rule description mismatch");
                prop_assert_eq!(&original_rule.pattern, &deserialized_rule.pattern, "Rule pattern mismatch");
                prop_assert_eq!(original_rule.severity, deserialized_rule.severity, "Rule severity mismatch");
                prop_assert_eq!(original_rule.auto_fixable, deserialized_rule.auto_fixable, "Rule auto_fixable mismatch");
            }

            // Property: Tags must be preserved
            prop_assert_eq!(&standard.tags, &deserialized.tags, "Tags mismatch after round-trip");
        }
    }
}
