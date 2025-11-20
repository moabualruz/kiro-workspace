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
}
