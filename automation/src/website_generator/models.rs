//! Data models for website generation

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Website directory structure
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebsiteStructure {
    /// Root documentation directory
    pub root: PathBuf,
    /// docs/ directory
    pub docs_dir: PathBuf,
    /// docs/guides/ directory
    pub guides_dir: PathBuf,
    /// docs/api/ directory
    pub api_dir: PathBuf,
    /// docs/examples/ directory
    pub examples_dir: PathBuf,
    /// docs/assets/ directory
    pub assets_dir: PathBuf,
}

impl WebsiteStructure {
    /// Create a new website structure
    pub fn new(root: PathBuf) -> Self {
        let docs_dir = root.join("docs");
        let guides_dir = docs_dir.join("guides");
        let api_dir = docs_dir.join("api");
        let examples_dir = docs_dir.join("examples");
        let assets_dir = docs_dir.join("assets");

        Self {
            root,
            docs_dir,
            guides_dir,
            api_dir,
            examples_dir,
            assets_dir,
        }
    }

    /// Get all required directories
    pub fn all_directories(&self) -> Vec<&PathBuf> {
        vec![
            &self.docs_dir,
            &self.guides_dir,
            &self.api_dir,
            &self.examples_dir,
            &self.assets_dir,
        ]
    }
}

/// Project metadata extracted from Cargo.toml
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectMetadata {
    /// Project name
    pub name: String,
    /// Project version
    pub version: String,
    /// Project description
    pub description: String,
    /// Repository URL
    pub repository_url: Option<String>,
    /// Homepage URL
    pub homepage_url: Option<String>,
    /// Documentation URL
    pub documentation_url: Option<String>,
    /// Issue tracker URL
    pub issue_tracker_url: Option<String>,
    /// License
    pub license: Option<String>,
    /// Authors
    pub authors: Vec<String>,
    /// Keywords
    pub keywords: Vec<String>,
    /// Features
    pub features: Vec<Feature>,
}

impl ProjectMetadata {
    /// Create new project metadata
    pub fn new(name: String, version: String, description: String) -> Self {
        Self {
            name,
            version,
            description,
            repository_url: None,
            homepage_url: None,
            documentation_url: None,
            issue_tracker_url: None,
            license: None,
            authors: Vec::new(),
            keywords: Vec::new(),
            features: Vec::new(),
        }
    }

    /// Validate the metadata
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("Project name cannot be empty".to_string());
        }
        if self.version.is_empty() {
            return Err("Project version cannot be empty".to_string());
        }
        if self.description.is_empty() {
            return Err("Project description cannot be empty".to_string());
        }
        Ok(())
    }
}

/// Feature information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Feature {
    /// Feature name
    pub name: String,
    /// Feature description
    pub description: String,
    /// Whether enabled by default
    pub enabled_by_default: bool,
}

impl Feature {
    /// Create a new feature
    pub fn new(name: String, description: String) -> Self {
        Self {
            name,
            description,
            enabled_by_default: true,
        }
    }
}

/// CLI command information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandInfo {
    /// Command name
    pub name: String,
    /// Command description
    pub description: String,
    /// Subcommands
    pub subcommands: Vec<CommandInfo>,
    /// Command options
    pub options: Vec<OptionInfo>,
    /// Usage examples
    pub examples: Vec<String>,
}

impl CommandInfo {
    /// Create a new command
    pub fn new(name: String, description: String) -> Self {
        Self {
            name,
            description,
            subcommands: Vec::new(),
            options: Vec::new(),
            examples: Vec::new(),
        }
    }

    /// Validate the command
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("Command name cannot be empty".to_string());
        }
        if self.description.is_empty() {
            return Err("Command description cannot be empty".to_string());
        }
        Ok(())
    }
}

/// CLI option information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OptionInfo {
    /// Option name
    pub name: String,
    /// Short flag (e.g., "-v")
    pub short_flag: Option<char>,
    /// Long flag (e.g., "--verbose")
    pub long_flag: Option<String>,
    /// Option description
    pub description: String,
    /// Value type
    pub value_type: String,
    /// Whether required
    pub required: bool,
    /// Default value
    pub default_value: Option<String>,
}

impl OptionInfo {
    /// Create a new option
    pub fn new(name: String, description: String) -> Self {
        Self {
            name,
            description,
            short_flag: None,
            long_flag: None,
            value_type: "string".to_string(),
            required: false,
            default_value: None,
        }
    }

    /// Validate the option
    pub fn validate(&self) -> Result<(), String> {
        if self.name.is_empty() {
            return Err("Option name cannot be empty".to_string());
        }
        if self.description.is_empty() {
            return Err("Option description cannot be empty".to_string());
        }
        Ok(())
    }
}

/// Website generation report
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebsiteReport {
    /// Whether generation was successful
    pub success: bool,
    /// Directory structure created
    pub structure_created: bool,
    /// Metadata extracted successfully
    pub metadata_extracted: bool,
    /// Overview page generated
    pub overview_generated: bool,
    /// Installation guide generated
    pub installation_guide_generated: bool,
    /// CLI reference generated
    pub cli_reference_generated: bool,
    /// Content verified
    pub content_verified: bool,
    /// List of generated files
    pub generated_files: Vec<PathBuf>,
    /// List of issues found
    pub issues: Vec<WebsiteIssue>,
    /// Timestamp of generation
    pub timestamp: DateTime<Utc>,
}

impl WebsiteReport {
    /// Create a new website report
    pub fn new() -> Self {
        Self {
            success: false,
            structure_created: false,
            metadata_extracted: false,
            overview_generated: false,
            installation_guide_generated: false,
            cli_reference_generated: false,
            content_verified: false,
            generated_files: Vec::new(),
            issues: Vec::new(),
            timestamp: Utc::now(),
        }
    }
}

impl Default for WebsiteReport {
    fn default() -> Self {
        Self::new()
    }
}

/// Website generation issue
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WebsiteIssue {
    /// Issue severity (ERROR, WARNING, INFO)
    pub severity: String,
    /// Issue category
    pub category: String,
    /// File path where issue occurred
    pub file_path: Option<PathBuf>,
    /// Issue description
    pub description: String,
    /// Suggested remediation
    pub remediation: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_website_structure_creation() {
        let root = PathBuf::from("/tmp/test");
        let structure = WebsiteStructure::new(root.clone());
        assert_eq!(structure.root, root);
        assert_eq!(structure.docs_dir, root.join("docs"));
    }

    #[test]
    fn test_project_metadata_validation() {
        let metadata = ProjectMetadata::new(
            "test".to_string(),
            "1.0.0".to_string(),
            "Test project".to_string(),
        );
        assert!(metadata.validate().is_ok());
    }

    #[test]
    fn test_project_metadata_validation_empty_name() {
        let metadata = ProjectMetadata::new(
            "".to_string(),
            "1.0.0".to_string(),
            "Test project".to_string(),
        );
        assert!(metadata.validate().is_err());
    }

    #[test]
    fn test_command_info_creation() {
        let cmd = CommandInfo::new("test".to_string(), "Test command".to_string());
        assert_eq!(cmd.name, "test");
        assert!(cmd.validate().is_ok());
    }

    #[test]
    fn test_option_info_creation() {
        let opt = OptionInfo::new("verbose".to_string(), "Enable verbose output".to_string());
        assert_eq!(opt.name, "verbose");
        assert!(opt.validate().is_ok());
    }
}
