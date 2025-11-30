//! Project metadata extraction

use crate::website_generator::error::{Error, Result};
use crate::website_generator::models::{CommandInfo, Feature, OptionInfo, ProjectMetadata};
use std::fs;
use std::path::Path;
use toml::Value;

/// Metadata extractor
///
/// Responsible for extracting project metadata from Cargo.toml and CLI definitions.
#[derive(Debug, Clone)]
pub struct MetadataExtractor;

impl MetadataExtractor {
    /// Create a new metadata extractor
    pub fn new() -> Self {
        Self
    }

    /// Extract project metadata from Cargo.toml
    ///
    /// Extracts:
    /// - Project name, version, description
    /// - Repository, homepage, documentation URLs
    /// - License, authors, keywords
    ///
    /// # Arguments
    ///
    /// * `project_root` - Path to the project root
    ///
    /// # Returns
    ///
    /// ProjectMetadata with extracted information
    pub fn extract_project_metadata(&self, project_root: &Path) -> Result<ProjectMetadata> {
        let cargo_toml_path = project_root.join("Cargo.toml");

        if !cargo_toml_path.exists() {
            return Err(Error::MetadataExtraction(
                "Cargo.toml not found".to_string(),
            ));
        }

        let content = fs::read_to_string(&cargo_toml_path)
            .map_err(|e| Error::MetadataExtraction(format!("Failed to read Cargo.toml: {}", e)))?;

        let toml: Value = toml::from_str(&content)
            .map_err(|e| Error::MetadataExtraction(format!("Failed to parse Cargo.toml: {}", e)))?;

        let package = toml
            .get("package")
            .ok_or_else(|| Error::MetadataExtraction("[package] section not found".to_string()))?;

        let name = package
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| Error::MetadataExtraction("Package name not found".to_string()))?
            .to_string();

        let version = package
            .get("version")
            .and_then(|v| v.as_str())
            .ok_or_else(|| Error::MetadataExtraction("Package version not found".to_string()))?
            .to_string();

        let description = package
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("No description provided")
            .to_string();

        let repository_url = package
            .get("repository")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let homepage_url = package
            .get("homepage")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let documentation_url = package
            .get("documentation")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let license = package
            .get("license")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let authors = package
            .get("authors")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        let keywords = package
            .get("keywords")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        let mut metadata = ProjectMetadata::new(name, version, description);
        metadata.repository_url = repository_url;
        metadata.homepage_url = homepage_url;
        metadata.documentation_url = documentation_url;
        metadata.license = license;
        metadata.authors = authors;
        metadata.keywords = keywords;

        // Extract issue tracker URL from repository if available
        if let Some(repo_url) = &metadata.repository_url {
            if repo_url.contains("github.com") {
                metadata.issue_tracker_url = Some(format!("{}/issues", repo_url));
            }
        }

        metadata.validate().map_err(Error::MetadataExtraction)?;

        Ok(metadata)
    }

    /// Extract CLI commands from the project
    ///
    /// # Arguments
    ///
    /// * `_project_root` - Path to the project root
    ///
    /// # Returns
    ///
    /// Vector of CommandInfo for all CLI commands
    pub fn extract_cli_commands(&self, _project_root: &Path) -> Result<Vec<CommandInfo>> {
        // For now, return a basic set of commands
        // In a real implementation, this would parse the CLI definitions
        let mut commands = Vec::new();

        // Example commands
        let mut help_cmd =
            CommandInfo::new("help".to_string(), "Show help information".to_string());
        help_cmd.examples.push("cargo run -- help".to_string());
        commands.push(help_cmd);

        let mut version_cmd = CommandInfo::new(
            "version".to_string(),
            "Show version information".to_string(),
        );
        version_cmd
            .examples
            .push("cargo run -- version".to_string());
        commands.push(version_cmd);

        Ok(commands)
    }
}

impl Default for MetadataExtractor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn test_extract_project_metadata() {
        let temp_dir = TempDir::new().unwrap();
        let cargo_toml_path = temp_dir.path().join("Cargo.toml");

        let cargo_content = r#"
[package]
name = "test-project"
version = "0.1.0"
description = "A test project"
repository = "https://github.com/test/project"
"#;

        let mut file = File::create(&cargo_toml_path).unwrap();
        file.write_all(cargo_content.as_bytes()).unwrap();

        let extractor = MetadataExtractor::new();
        let metadata = extractor.extract_project_metadata(temp_dir.path()).unwrap();

        assert_eq!(metadata.name, "test-project");
        assert_eq!(metadata.version, "0.1.0");
        assert_eq!(metadata.description, "A test project");
        assert_eq!(
            metadata.repository_url,
            Some("https://github.com/test/project".to_string())
        );
    }

    #[test]
    fn test_extract_cli_commands() {
        let temp_dir = TempDir::new().unwrap();
        let extractor = MetadataExtractor::new();
        let commands = extractor.extract_cli_commands(temp_dir.path()).unwrap();

        assert!(!commands.is_empty());
    }

    #[test]
    fn test_extract_metadata_missing_cargo_toml() {
        let temp_dir = TempDir::new().unwrap();
        let extractor = MetadataExtractor::new();
        let result = extractor.extract_project_metadata(temp_dir.path());

        assert!(result.is_err());
    }
}
