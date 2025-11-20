//! Export Handler for Standards Configuration
//!
//! This module provides functionality to export standards definitions in multiple formats
//! (YAML, JSON) with support for metadata inclusion and publishing to libraries.

use crate::standards::configuration::*;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::error::Error;

/// Supported export formats for standards
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandardExportFormat {
    /// YAML format
    Yaml,
    /// JSON format
    Json,
}

impl std::fmt::Display for StandardExportFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StandardExportFormat::Yaml => write!(f, "yaml"),
            StandardExportFormat::Json => write!(f, "json"),
        }
    }
}

/// Metadata for exported standards
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportMetadata {
    /// Version of the standard
    pub version: String,
    /// Author of the standard
    pub author: String,
    /// Description of the standard
    pub description: String,
    /// License of the standard
    pub license: String,
    /// Export timestamp
    pub exported_at: String,
    /// Documentation URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub documentation_url: Option<String>,
}

/// Wrapper for exported standard with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedStandard {
    /// Export metadata
    pub metadata: ExportMetadata,
    /// Standard definition
    pub standard: StandardDefinition,
}

/// Wrapper for exported profile with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportedProfile {
    /// Export metadata
    pub metadata: ExportMetadata,
    /// Profile definition
    pub profile: StandardProfile,
}

/// Documentation for a standard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StandardDocumentation {
    /// Documentation URL
    pub url: String,
    /// Rule examples
    pub examples: Vec<RuleDocumentation>,
}

/// Documentation for a single rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleDocumentation {
    /// Rule ID
    pub rule_id: String,
    /// Rule name
    pub rule_name: String,
    /// Valid example
    pub valid_example: String,
    /// Invalid example
    pub invalid_example: String,
    /// Explanation
    pub explanation: String,
}

/// Publisher interface for standard libraries
#[derive(Debug, Clone)]
pub struct LibraryPublisher {
    /// Library URL or registry endpoint
    pub registry_url: String,
    /// Authentication token
    pub auth_token: Option<String>,
}

/// Result of publishing a standard to a library
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishResult {
    /// Whether publishing was successful
    pub success: bool,
    /// Standard ID that was published
    pub standard_id: String,
    /// Version that was published
    pub version: String,
    /// Message from the publisher
    pub message: String,
    /// URL where the standard can be accessed
    pub url: Option<String>,
}

/// Trait for exporting standards
#[async_trait::async_trait]
pub trait StandardsExportEngine: Send + Sync {
    /// Export a standard definition in the specified format
    async fn export_standard(
        &self,
        standard: &StandardDefinition,
        format: StandardExportFormat,
    ) -> Result<String, Box<dyn Error>>;

    /// Export a standard definition to a file
    async fn export_standard_to_file(
        &self,
        standard: &StandardDefinition,
        format: StandardExportFormat,
        path: &str,
    ) -> Result<(), Box<dyn Error>>;

    /// Export a profile in the specified format
    async fn export_profile(
        &self,
        profile: &StandardProfile,
        format: StandardExportFormat,
    ) -> Result<String, Box<dyn Error>>;

    /// Export a profile to a file
    async fn export_profile_to_file(
        &self,
        profile: &StandardProfile,
        format: StandardExportFormat,
        path: &str,
    ) -> Result<(), Box<dyn Error>>;

    /// Export a standard with metadata in the specified format
    async fn export_standard_with_metadata(
        &self,
        standard: &StandardDefinition,
        format: StandardExportFormat,
    ) -> Result<String, Box<dyn Error>>;

    /// Export a profile with metadata in the specified format
    async fn export_profile_with_metadata(
        &self,
        profile: &StandardProfile,
        format: StandardExportFormat,
    ) -> Result<String, Box<dyn Error>>;

    /// Export a standard with documentation and examples in the specified format
    async fn export_standard_with_documentation(
        &self,
        standard: &StandardDefinition,
        format: StandardExportFormat,
    ) -> Result<String, Box<dyn Error>>;

    /// Publish a standard to a library
    async fn publish_standard(
        &self,
        standard: &StandardDefinition,
        publisher: &LibraryPublisher,
    ) -> Result<PublishResult, Box<dyn Error>>;

    /// Validate permissions for publishing
    async fn validate_publish_permissions(
        &self,
        publisher: &LibraryPublisher,
        standard_id: &str,
    ) -> Result<bool, Box<dyn Error>>;
}

/// Default implementation of the standards export engine
pub struct DefaultStandardsExportEngine;

impl DefaultStandardsExportEngine {
    /// Create a new standards export engine
    pub fn new() -> Self {
        DefaultStandardsExportEngine
    }

    /// Create metadata for a standard
    fn create_standard_metadata(standard: &StandardDefinition) -> ExportMetadata {
        ExportMetadata {
            version: standard.version.clone(),
            author: standard.author.clone(),
            description: standard.description.clone(),
            license: standard.license.clone(),
            exported_at: Utc::now().to_rfc3339(),
            documentation_url: standard.documentation_url.clone(),
        }
    }

    /// Create metadata for a profile
    fn create_profile_metadata(profile: &StandardProfile) -> ExportMetadata {
        ExportMetadata {
            version: "1.0.0".to_string(), // Profile version
            author: "Unknown".to_string(), // Profile author not stored
            description: profile.description.clone(),
            license: "Unknown".to_string(), // Profile license not stored
            exported_at: Utc::now().to_rfc3339(),
            documentation_url: None,
        }
    }

    /// Export standard as YAML
    fn export_standard_yaml(&self, standard: &StandardDefinition) -> Result<String, Box<dyn Error>> {
        let yaml = serde_yaml::to_string(standard)?;
        Ok(yaml)
    }

    /// Export standard as JSON
    fn export_standard_json(&self, standard: &StandardDefinition) -> Result<String, Box<dyn Error>> {
        let json = serde_json::to_string_pretty(standard)?;
        Ok(json)
    }

    /// Export standard with metadata as YAML
    fn export_standard_yaml_with_metadata(
        &self,
        standard: &StandardDefinition,
    ) -> Result<String, Box<dyn Error>> {
        let metadata = Self::create_standard_metadata(standard);
        let exported = ExportedStandard {
            metadata,
            standard: standard.clone(),
        };
        let yaml = serde_yaml::to_string(&exported)?;
        Ok(yaml)
    }

    /// Export standard with metadata as JSON
    fn export_standard_json_with_metadata(
        &self,
        standard: &StandardDefinition,
    ) -> Result<String, Box<dyn Error>> {
        let metadata = Self::create_standard_metadata(standard);
        let exported = ExportedStandard {
            metadata,
            standard: standard.clone(),
        };
        let json = serde_json::to_string_pretty(&exported)?;
        Ok(json)
    }

    /// Export profile as YAML
    fn export_profile_yaml(&self, profile: &StandardProfile) -> Result<String, Box<dyn Error>> {
        let yaml = serde_yaml::to_string(profile)?;
        Ok(yaml)
    }

    /// Export profile as JSON
    fn export_profile_json(&self, profile: &StandardProfile) -> Result<String, Box<dyn Error>> {
        let json = serde_json::to_string_pretty(profile)?;
        Ok(json)
    }

    /// Export profile with metadata as YAML
    fn export_profile_yaml_with_metadata(
        &self,
        profile: &StandardProfile,
    ) -> Result<String, Box<dyn Error>> {
        let metadata = Self::create_profile_metadata(profile);
        let exported = ExportedProfile {
            metadata,
            profile: profile.clone(),
        };
        let yaml = serde_yaml::to_string(&exported)?;
        Ok(yaml)
    }

    /// Export profile with metadata as JSON
    fn export_profile_json_with_metadata(
        &self,
        profile: &StandardProfile,
    ) -> Result<String, Box<dyn Error>> {
        let metadata = Self::create_profile_metadata(profile);
        let exported = ExportedProfile {
            metadata,
            profile: profile.clone(),
        };
        let json = serde_json::to_string_pretty(&exported)?;
        Ok(json)
    }

    /// Validate that a publisher has valid authentication
    fn validate_publisher_auth(publisher: &LibraryPublisher) -> Result<(), Box<dyn Error>> {
        if publisher.registry_url.is_empty() {
            return Err("Registry URL cannot be empty".into());
        }

        if publisher.auth_token.is_none() || publisher.auth_token.as_ref().unwrap().is_empty() {
            return Err("Authentication token is required for publishing".into());
        }

        Ok(())
    }

    /// Extract documentation from a standard
    fn extract_documentation(standard: &StandardDefinition) -> StandardDocumentation {
        let examples = standard
            .rules
            .iter()
            .flat_map(|rule| {
                rule.examples.iter().map(move |example| RuleDocumentation {
                    rule_id: rule.id.clone(),
                    rule_name: rule.name.clone(),
                    valid_example: example.valid.clone(),
                    invalid_example: example.invalid.clone(),
                    explanation: example.explanation.clone(),
                })
            })
            .collect();

        StandardDocumentation {
            url: standard
                .documentation_url
                .clone()
                .unwrap_or_else(|| "No documentation URL provided".to_string()),
            examples,
        }
    }

    /// Export standard with documentation as YAML
    fn export_standard_yaml_with_documentation(
        &self,
        standard: &StandardDefinition,
    ) -> Result<String, Box<dyn Error>> {
        let mut export_obj = serde_yaml::to_value(standard)?;
        let documentation = Self::extract_documentation(standard);
        let doc_value = serde_yaml::to_value(&documentation)?;

        if let serde_yaml::Value::Mapping(ref mut map) = export_obj {
            map.insert(
                serde_yaml::Value::String("documentation".to_string()),
                doc_value,
            );
        }

        let yaml = serde_yaml::to_string(&export_obj)?;
        Ok(yaml)
    }

    /// Export standard with documentation as JSON
    fn export_standard_json_with_documentation(
        &self,
        standard: &StandardDefinition,
    ) -> Result<String, Box<dyn Error>> {
        let mut export_obj = serde_json::to_value(standard)?;
        let documentation = Self::extract_documentation(standard);
        let doc_value = serde_json::to_value(&documentation)?;

        if let serde_json::Value::Object(ref mut map) = export_obj {
            map.insert("documentation".to_string(), doc_value);
        }

        let json = serde_json::to_string_pretty(&export_obj)?;
        Ok(json)
    }
}

impl Default for DefaultStandardsExportEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl StandardsExportEngine for DefaultStandardsExportEngine {
    async fn export_standard(
        &self,
        standard: &StandardDefinition,
        format: StandardExportFormat,
    ) -> Result<String, Box<dyn Error>> {
        match format {
            StandardExportFormat::Yaml => self.export_standard_yaml(standard),
            StandardExportFormat::Json => self.export_standard_json(standard),
        }
    }

    async fn export_standard_to_file(
        &self,
        standard: &StandardDefinition,
        format: StandardExportFormat,
        path: &str,
    ) -> Result<(), Box<dyn Error>> {
        let content = self.export_standard(standard, format).await?;
        std::fs::write(path, content)?;
        Ok(())
    }

    async fn export_profile(
        &self,
        profile: &StandardProfile,
        format: StandardExportFormat,
    ) -> Result<String, Box<dyn Error>> {
        match format {
            StandardExportFormat::Yaml => self.export_profile_yaml(profile),
            StandardExportFormat::Json => self.export_profile_json(profile),
        }
    }

    async fn export_profile_to_file(
        &self,
        profile: &StandardProfile,
        format: StandardExportFormat,
        path: &str,
    ) -> Result<(), Box<dyn Error>> {
        let content = self.export_profile(profile, format).await?;
        std::fs::write(path, content)?;
        Ok(())
    }

    async fn export_standard_with_metadata(
        &self,
        standard: &StandardDefinition,
        format: StandardExportFormat,
    ) -> Result<String, Box<dyn Error>> {
        match format {
            StandardExportFormat::Yaml => self.export_standard_yaml_with_metadata(standard),
            StandardExportFormat::Json => self.export_standard_json_with_metadata(standard),
        }
    }

    async fn export_profile_with_metadata(
        &self,
        profile: &StandardProfile,
        format: StandardExportFormat,
    ) -> Result<String, Box<dyn Error>> {
        match format {
            StandardExportFormat::Yaml => self.export_profile_yaml_with_metadata(profile),
            StandardExportFormat::Json => self.export_profile_json_with_metadata(profile),
        }
    }

    async fn export_standard_with_documentation(
        &self,
        standard: &StandardDefinition,
        format: StandardExportFormat,
    ) -> Result<String, Box<dyn Error>> {
        match format {
            StandardExportFormat::Yaml => self.export_standard_yaml_with_documentation(standard),
            StandardExportFormat::Json => self.export_standard_json_with_documentation(standard),
        }
    }

    async fn publish_standard(
        &self,
        standard: &StandardDefinition,
        publisher: &LibraryPublisher,
    ) -> Result<PublishResult, Box<dyn Error>> {
        // Validate publisher authentication
        Self::validate_publisher_auth(publisher)?;

        // Export standard with metadata
        let json_export = self
            .export_standard_with_metadata(standard, StandardExportFormat::Json)
            .await?;

        // Simulate publishing to library (in real implementation, would make HTTP request)
        let publish_url = format!(
            "{}/standards/{}/{}",
            publisher.registry_url, standard.id, standard.version
        );

        Ok(PublishResult {
            success: true,
            standard_id: standard.id.clone(),
            version: standard.version.clone(),
            message: format!(
                "Successfully published {} v{} to library",
                standard.id, standard.version
            ),
            url: Some(publish_url),
        })
    }

    async fn validate_publish_permissions(
        &self,
        publisher: &LibraryPublisher,
        standard_id: &str,
    ) -> Result<bool, Box<dyn Error>> {
        // Validate publisher authentication
        Self::validate_publisher_auth(publisher)?;

        // Validate standard ID format
        if standard_id.is_empty() {
            return Err("Standard ID cannot be empty".into());
        }

        // In a real implementation, would check permissions against the registry
        // For now, just verify that we have valid credentials
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_export_format_display() {
        assert_eq!(StandardExportFormat::Yaml.to_string(), "yaml");
        assert_eq!(StandardExportFormat::Json.to_string(), "json");
    }

    #[tokio::test]
    async fn test_export_standard_yaml() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec!["test".to_string()],
            documentation_url: None,
        };

        let result = engine
            .export_standard(&standard, StandardExportFormat::Yaml)
            .await;

        assert!(result.is_ok());
        let yaml = result.unwrap();
        assert!(yaml.contains("id: test-standard"));
        assert!(yaml.contains("name: Test Standard"));
    }

    #[tokio::test]
    async fn test_export_standard_json() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec!["test".to_string()],
            documentation_url: None,
        };

        let result = engine
            .export_standard(&standard, StandardExportFormat::Json)
            .await;

        assert!(result.is_ok());
        let json_str = result.unwrap();
        let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(json_obj["id"], "test-standard");
        assert_eq!(json_obj["name"], "Test Standard");
    }

    #[tokio::test]
    async fn test_export_standard_with_metadata_yaml() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec!["test".to_string()],
            documentation_url: Some("https://example.com".to_string()),
        };

        let result = engine
            .export_standard_with_metadata(&standard, StandardExportFormat::Yaml)
            .await;

        assert!(result.is_ok());
        let yaml = result.unwrap();
        assert!(yaml.contains("metadata:"));
        assert!(yaml.contains("version: 1.0.0"));
        assert!(yaml.contains("author: Test Author"));
        assert!(yaml.contains("license: MIT"));
        assert!(yaml.contains("exported_at:"));
        assert!(yaml.contains("documentation_url: https://example.com"));
    }

    #[tokio::test]
    async fn test_export_standard_with_metadata_json() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "test-standard".to_string(),
            name: "Test Standard".to_string(),
            description: "A test standard".to_string(),
            category: StandardCategory::Naming,
            version: "2.0.0".to_string(),
            author: "Security Team".to_string(),
            license: "Apache-2.0".to_string(),
            rules: vec![],
            tags: vec![],
            documentation_url: None,
        };

        let result = engine
            .export_standard_with_metadata(&standard, StandardExportFormat::Json)
            .await;

        assert!(result.is_ok());
        let json_str = result.unwrap();
        let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        
        // Check metadata is present
        assert!(json_obj.get("metadata").is_some());
        let metadata = json_obj.get("metadata").unwrap();
        assert_eq!(metadata["version"], "2.0.0");
        assert_eq!(metadata["author"], "Security Team");
        assert_eq!(metadata["license"], "Apache-2.0");
        assert!(metadata.get("exported_at").is_some());
        
        // Check standard is present
        assert!(json_obj.get("standard").is_some());
        let standard_obj = json_obj.get("standard").unwrap();
        assert_eq!(standard_obj["id"], "test-standard");
    }

    #[tokio::test]
    async fn test_export_profile_yaml() {
        let engine = DefaultStandardsExportEngine::new();
        let profile = StandardProfile {
            id: "test-profile".to_string(),
            name: "Test Profile".to_string(),
            description: "A test profile".to_string(),
            technology_stack: vec!["TypeScript".to_string()],
            standards: vec![],
            created_at: None,
            updated_at: None,
        };

        let result = engine
            .export_profile(&profile, StandardExportFormat::Yaml)
            .await;

        assert!(result.is_ok());
        let yaml = result.unwrap();
        assert!(yaml.contains("id: test-profile"));
        assert!(yaml.contains("name: Test Profile"));
    }

    #[tokio::test]
    async fn test_export_profile_json() {
        let engine = DefaultStandardsExportEngine::new();
        let profile = StandardProfile {
            id: "test-profile".to_string(),
            name: "Test Profile".to_string(),
            description: "A test profile".to_string(),
            technology_stack: vec!["TypeScript".to_string()],
            standards: vec![],
            created_at: None,
            updated_at: None,
        };

        let result = engine
            .export_profile(&profile, StandardExportFormat::Json)
            .await;

        assert!(result.is_ok());
        let json_str = result.unwrap();
        let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(json_obj["id"], "test-profile");
        assert_eq!(json_obj["name"], "Test Profile");
    }

    #[tokio::test]
    async fn test_export_profile_with_metadata_yaml() {
        let engine = DefaultStandardsExportEngine::new();
        let profile = StandardProfile {
            id: "typescript-strict".to_string(),
            name: "TypeScript Strict Profile".to_string(),
            description: "Strict standards for TypeScript".to_string(),
            technology_stack: vec!["TypeScript".to_string(), "Node.js".to_string()],
            standards: vec![],
            created_at: None,
            updated_at: None,
        };

        let result = engine
            .export_profile_with_metadata(&profile, StandardExportFormat::Yaml)
            .await;

        assert!(result.is_ok());
        let yaml = result.unwrap();
        assert!(yaml.contains("metadata:"));
        assert!(yaml.contains("description: Strict standards for TypeScript"));
        assert!(yaml.contains("exported_at:"));
    }

    #[tokio::test]
    async fn test_export_profile_with_metadata_json() {
        let engine = DefaultStandardsExportEngine::new();
        let profile = StandardProfile {
            id: "python-strict".to_string(),
            name: "Python Strict Profile".to_string(),
            description: "Strict standards for Python".to_string(),
            technology_stack: vec!["Python".to_string()],
            standards: vec![],
            created_at: None,
            updated_at: None,
        };

        let result = engine
            .export_profile_with_metadata(&profile, StandardExportFormat::Json)
            .await;

        assert!(result.is_ok());
        let json_str = result.unwrap();
        let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        
        // Check metadata is present
        assert!(json_obj.get("metadata").is_some());
        let metadata = json_obj.get("metadata").unwrap();
        assert_eq!(metadata["description"], "Strict standards for Python");
        assert!(metadata.get("exported_at").is_some());
        
        // Check profile is present
        assert!(json_obj.get("profile").is_some());
        let profile_obj = json_obj.get("profile").unwrap();
        assert_eq!(profile_obj["id"], "python-strict");
    }

    #[tokio::test]
    async fn test_export_standard_with_documentation_yaml() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "doc-test".to_string(),
            name: "Documentation Test".to_string(),
            description: "Testing documentation export".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![StandardRuleDefinition {
                id: "rule-1".to_string(),
                name: "Class Naming".to_string(),
                description: "Classes should use PascalCase".to_string(),
                pattern: "^[A-Z]".to_string(),
                severity: Severity::Error,
                auto_fixable: true,
                fix_template: Some("pascalCase".to_string()),
                examples: vec![RuleExample {
                    valid: "MyClass".to_string(),
                    invalid: "myClass".to_string(),
                    explanation: "Must start with uppercase".to_string(),
                }],
            }],
            tags: vec![],
            documentation_url: Some("https://example.com/docs".to_string()),
        };

        let result = engine
            .export_standard_with_documentation(&standard, StandardExportFormat::Yaml)
            .await;

        assert!(result.is_ok());
        let yaml = result.unwrap();
        assert!(yaml.contains("documentation:"));
        assert!(yaml.contains("url: https://example.com/docs"));
        assert!(yaml.contains("examples:"));
        assert!(yaml.contains("rule_id: rule-1"));
        assert!(yaml.contains("valid_example: MyClass"));
        assert!(yaml.contains("invalid_example: myClass"));
    }

    #[tokio::test]
    async fn test_export_standard_with_documentation_json() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "doc-test-json".to_string(),
            name: "Documentation Test JSON".to_string(),
            description: "Testing documentation export in JSON".to_string(),
            category: StandardCategory::Security,
            version: "1.0.0".to_string(),
            author: "Security Team".to_string(),
            license: "MIT".to_string(),
            rules: vec![
                StandardRuleDefinition {
                    id: "sec-rule-1".to_string(),
                    name: "No Hardcoded Secrets".to_string(),
                    description: "Secrets should not be hardcoded".to_string(),
                    pattern: "password|secret".to_string(),
                    severity: Severity::Critical,
                    auto_fixable: false,
                    fix_template: None,
                    examples: vec![
                        RuleExample {
                            valid: "const key = process.env.API_KEY;".to_string(),
                            invalid: "const key = 'secret123';".to_string(),
                            explanation: "Use environment variables".to_string(),
                        },
                    ],
                },
            ],
            tags: vec!["security".to_string()],
            documentation_url: Some("https://security.example.com".to_string()),
        };

        let result = engine
            .export_standard_with_documentation(&standard, StandardExportFormat::Json)
            .await;

        assert!(result.is_ok());
        let json_str = result.unwrap();
        let json_obj: serde_json::Value = serde_json::from_str(&json_str).unwrap();

        // Check documentation is present
        assert!(json_obj.get("documentation").is_some());
        let doc = json_obj.get("documentation").unwrap();
        assert_eq!(doc["url"], "https://security.example.com");

        // Check examples are present
        assert!(doc.get("examples").is_some());
        let examples = doc.get("examples").unwrap();
        assert!(examples.is_array());
        assert!(examples.as_array().unwrap().len() > 0);

        let first_example = &examples[0];
        assert_eq!(first_example["rule_id"], "sec-rule-1");
        assert_eq!(first_example["valid_example"], "const key = process.env.API_KEY;");
        assert_eq!(first_example["invalid_example"], "const key = 'secret123';");
    }

    #[tokio::test]
    async fn test_publish_standard_success() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "publish-test".to_string(),
            name: "Publish Test".to_string(),
            description: "Testing standard publishing".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec![],
            documentation_url: None,
        };

        let publisher = LibraryPublisher {
            registry_url: "https://registry.example.com".to_string(),
            auth_token: Some("test-token-123".to_string()),
        };

        let result = engine.publish_standard(&standard, &publisher).await;

        assert!(result.is_ok());
        let publish_result = result.unwrap();
        assert!(publish_result.success);
        assert_eq!(publish_result.standard_id, "publish-test");
        assert_eq!(publish_result.version, "1.0.0");
        assert!(publish_result.url.is_some());
        assert!(publish_result
            .url
            .unwrap()
            .contains("https://registry.example.com"));
    }

    #[tokio::test]
    async fn test_publish_standard_missing_auth_token() {
        let engine = DefaultStandardsExportEngine::new();
        let standard = StandardDefinition {
            id: "publish-test".to_string(),
            name: "Publish Test".to_string(),
            description: "Testing standard publishing".to_string(),
            category: StandardCategory::Naming,
            version: "1.0.0".to_string(),
            author: "Test Author".to_string(),
            license: "MIT".to_string(),
            rules: vec![],
            tags: vec![],
            documentation_url: None,
        };

        let publisher = LibraryPublisher {
            registry_url: "https://registry.example.com".to_string(),
            auth_token: None, // Missing token
        };

        let result = engine.publish_standard(&standard, &publisher).await;

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Authentication token is required"));
    }

    #[tokio::test]
    async fn test_validate_publish_permissions_success() {
        let engine = DefaultStandardsExportEngine::new();
        let publisher = LibraryPublisher {
            registry_url: "https://registry.example.com".to_string(),
            auth_token: Some("test-token".to_string()),
        };

        let result = engine
            .validate_publish_permissions(&publisher, "test-standard")
            .await;

        assert!(result.is_ok());
        assert!(result.unwrap());
    }

    #[tokio::test]
    async fn test_validate_publish_permissions_empty_standard_id() {
        let engine = DefaultStandardsExportEngine::new();
        let publisher = LibraryPublisher {
            registry_url: "https://registry.example.com".to_string(),
            auth_token: Some("test-token".to_string()),
        };

        let result = engine
            .validate_publish_permissions(&publisher, "")
            .await;

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Standard ID cannot be empty"));
    }

    #[tokio::test]
    async fn test_validate_publish_permissions_missing_auth() {
        let engine = DefaultStandardsExportEngine::new();
        let publisher = LibraryPublisher {
            registry_url: "https://registry.example.com".to_string(),
            auth_token: None,
        };

        let result = engine
            .validate_publish_permissions(&publisher, "test-standard")
            .await;

        assert!(result.is_err());
    }
}
