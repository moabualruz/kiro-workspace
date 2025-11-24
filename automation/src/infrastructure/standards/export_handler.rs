//! Export Handler for Standards Configuration
//!
//! This module provides functionality to export standards definitions in multiple formats
//! (YAML, JSON) with support for metadata inclusion and publishing to libraries.

use crate::infrastructure::standards::configuration::*;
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
            version: "1.0.0".to_string(),  // Profile version
            author: "Unknown".to_string(), // Profile author not stored
            description: profile.description.clone(),
            license: "Unknown".to_string(), // Profile license not stored
            exported_at: Utc::now().to_rfc3339(),
            documentation_url: None,
        }
    }

    /// Export standard as YAML
    fn export_standard_yaml(
        &self,
        standard: &StandardDefinition,
    ) -> Result<String, Box<dyn Error>> {
        let yaml = serde_yaml::to_string(standard)?;
        Ok(yaml)
    }

    /// Export standard as JSON
    fn export_standard_json(
        &self,
        standard: &StandardDefinition,
    ) -> Result<String, Box<dyn Error>> {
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

        if publisher
            .auth_token
            .as_ref()
            .map(|token| token.is_empty())
            .unwrap_or(true)
        {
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
        let _json_export = self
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
