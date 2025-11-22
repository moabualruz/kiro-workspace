use crate::infrastructure::standards::configuration::{StandardDefinition, StandardProfile};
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

