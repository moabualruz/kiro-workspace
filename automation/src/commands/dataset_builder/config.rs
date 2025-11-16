//! Configuration module for the Dataset Builder
//!
//! This module provides configuration management including:
//! - Default allowlist/blocklist directories
//! - File extension filtering
//! - Classification rules for file types
//! - Instruction templates
//! - YAML/TOML configuration file parsing
//! - Configuration validation and merging
//!
//! Note: This module is part of the public API and will be used by the command handler.

use crate::commands::dataset_builder::error::{DatasetBuilderError, Result};
use crate::commands::dataset_builder::models::FileType;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// Classification rule mapping directory patterns to file types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassificationRule {
    /// Directory path pattern to match (e.g., "/boilerplates/")
    pub pattern: String,
    
    /// File type to assign when pattern matches
    #[serde(rename = "type")]
    pub file_type: FileType,
}

/// Complete dataset builder configuration
#[derive(Debug, Clone)]
pub struct DatasetConfig {
    /// Directories to include in scanning
    pub allowlist: Vec<String>,
    
    /// Directories to completely ignore
    pub blocklist: Vec<String>,
    
    /// File extensions to ignore
    pub ignore_extensions: Vec<String>,
    
    /// Classification rules (directory pattern -> file type)
    pub classification_rules: Vec<ClassificationRule>,
    
    /// Instruction templates (file type -> instruction template)
    pub instruction_templates: HashMap<FileType, String>,
    
    /// Enable split-mode output (three separate datasets)
    pub split_mode: bool,
}

/// Partial configuration for user-provided values
#[derive(Debug, Deserialize)]
pub struct PartialConfig {
    pub allowlist: Option<Vec<String>>,
    pub blocklist: Option<Vec<String>>,
    pub ignore_extensions: Option<Vec<String>>,
    pub classification_rules: Option<Vec<ClassificationRule>>,
    pub instruction_templates: Option<HashMap<FileType, String>>,
    pub split_mode: Option<bool>,
}

impl Default for DatasetConfig {
    /// Create default configuration matching specification
    fn default() -> Self {
        Self {
            allowlist: Self::default_allowlist(),
            blocklist: Self::default_blocklist(),
            ignore_extensions: Self::default_ignore_extensions(),
            classification_rules: Self::default_classification_rules(),
            instruction_templates: Self::default_instruction_templates(),
            split_mode: false,
        }
    }
}

impl DatasetConfig {

    /// Default allowlist directories (Requirement 12.1)
    fn default_allowlist() -> Vec<String> {
        vec![
            "boilerplates/".to_string(),
            "language_ecosystem_boilerplate_templates/".to_string(),
            "best-practices/".to_string(),
            "automated_workspace_population/".to_string(),
            ".kiro/specs/".to_string(),
            "rust-auto-correction/".to_string(),
            "examples/".to_string(),
            "templates/".to_string(),
            "docs/analysis/".to_string(),
            "knowledge-base/".to_string(),
        ]
    }

    /// Default blocklist directories (Requirement 12.2)
    fn default_blocklist() -> Vec<String> {
        vec![
            ".kiro/hooks/".to_string(),
            "projects/".to_string(),
        ]
    }

    /// Default ignored file extensions (Requirement 12.3)
    fn default_ignore_extensions() -> Vec<String> {
        vec![
            ".log".to_string(),
            ".lock".to_string(),
            ".exe".to_string(),
            ".dll".to_string(),
            ".o".to_string(),
            ".so".to_string(),
            ".png".to_string(),
            ".jpg".to_string(),
            ".jpeg".to_string(),
            ".gif".to_string(),
            ".zip".to_string(),
        ]
    }

    /// Default classification rules (Requirement 12.4)
    fn default_classification_rules() -> Vec<ClassificationRule> {
        vec![
            ClassificationRule {
                pattern: "/boilerplates/".to_string(),
                file_type: FileType::Boilerplate,
            },
            ClassificationRule {
                pattern: "/language_ecosystem_boilerplate_templates/".to_string(),
                file_type: FileType::FrameworkTemplate,
            },
            ClassificationRule {
                pattern: "/best-practices/".to_string(),
                file_type: FileType::BestPractice,
            },
            ClassificationRule {
                pattern: "/examples/".to_string(),
                file_type: FileType::Example,
            },
            ClassificationRule {
                pattern: "/templates/".to_string(),
                file_type: FileType::Template,
            },
            ClassificationRule {
                pattern: "/rust-auto-correction/".to_string(),
                file_type: FileType::AutoCorrectionLogic,
            },
            ClassificationRule {
                pattern: "/automated_workspace_population/".to_string(),
                file_type: FileType::WorkspacePopulationRule,
            },
            ClassificationRule {
                pattern: "/.kiro/specs/".to_string(),
                file_type: FileType::DesignAnalysisExample,
            },
            ClassificationRule {
                pattern: "/docs/analysis/".to_string(),
                file_type: FileType::DesignAnalysis,
            },
            ClassificationRule {
                pattern: "/knowledge-base/".to_string(),
                file_type: FileType::Example,
            },
        ]
    }

    /// Default instruction templates (Requirement 12.5)
    fn default_instruction_templates() -> HashMap<FileType, String> {
        let mut templates = HashMap::new();
        templates.insert(
            FileType::Boilerplate,
            "Generate files following the boilerplate conventions shown in: {path}".to_string(),
        );
        templates.insert(
            FileType::FrameworkTemplate,
            "Generate framework-specific boilerplates using the structural rules in: {path}".to_string(),
        );
        templates.insert(
            FileType::BestPractice,
            "Explain and enforce the best-practice rules described in: {path}".to_string(),
        );
        templates.insert(
            FileType::Example,
            "Generate similar code following the example patterns in: {path}".to_string(),
        );
        templates.insert(
            FileType::Template,
            "Use this file as a template for structuring similar files: {path}".to_string(),
        );
        templates.insert(
            FileType::DesignAnalysisExample,
            "Learn how to break down user requests into requirements, design, and tasks based on the example in: {path}".to_string(),
        );
        templates.insert(
            FileType::DesignAnalysis,
            "Generate requirements, analysis breakdowns, and architectural steps following: {path}".to_string(),
        );
        templates.insert(
            FileType::WorkspacePopulationRule,
            "Follow these rules when generating new project structures: {path}".to_string(),
        );
        templates.insert(
            FileType::AutoCorrectionLogic,
            "Apply auto-correction rules and logical transformations defined in: {path}".to_string(),
        );
        templates.insert(
            FileType::Unknown,
            "Review and categorize this file: {path}".to_string(),
        );
        templates
    }

    /// Load configuration from YAML or TOML file (Requirement 11.1)
    ///
    /// # Errors
    ///
    /// Returns `ConfigNotFound` if the file doesn't exist
    /// Returns `ConfigParseError` if the file has invalid syntax
    /// Returns `ConfigError` if the file format is unsupported
    pub fn from_file(path: &Path) -> Result<Self> {
        // Check if file exists (Requirement 11.8)
        if !path.exists() {
            return Err(DatasetBuilderError::ConfigNotFound(path.to_path_buf()));
        }

        // Read file content
        let content = std::fs::read_to_string(path).map_err(|e| {
            DatasetBuilderError::ConfigParseError {
                path: path.to_path_buf(),
                error: format!("Failed to read file: {}", e),
            }
        })?;

        // Parse based on file extension
        let partial: PartialConfig = if path.extension().and_then(|s| s.to_str()) == Some("yaml")
            || path.extension().and_then(|s| s.to_str()) == Some("yml")
        {
            serde_yaml::from_str(&content).map_err(|e| {
                DatasetBuilderError::ConfigParseError {
                    path: path.to_path_buf(),
                    error: format!("Invalid YAML syntax: {}", e),
                }
            })?
        } else if path.extension().and_then(|s| s.to_str()) == Some("toml") {
            toml::from_str(&content).map_err(|e| {
                DatasetBuilderError::ConfigParseError {
                    path: path.to_path_buf(),
                    error: format!("Invalid TOML syntax: {}", e),
                }
            })?
        } else {
            return Err(DatasetBuilderError::ConfigError(
                "Unsupported configuration file format. Use .yaml, .yml, or .toml".to_string(),
            ));
        };

        Ok(Self::merge_with_defaults(partial))
    }

    /// Merge user configuration with defaults (Requirements 11.9, 12.6)
    pub fn merge_with_defaults(partial: PartialConfig) -> Self {
        let defaults = Self::default();

        Self {
            allowlist: partial.allowlist.unwrap_or(defaults.allowlist),
            blocklist: partial.blocklist.unwrap_or(defaults.blocklist),
            ignore_extensions: partial.ignore_extensions.unwrap_or(defaults.ignore_extensions),
            classification_rules: partial
                .classification_rules
                .unwrap_or(defaults.classification_rules),
            instruction_templates: partial
                .instruction_templates
                .unwrap_or(defaults.instruction_templates),
            split_mode: partial.split_mode.unwrap_or(defaults.split_mode),
        }
    }

    /// Validate configuration values (Requirements 11.10, 11.11)
    ///
    /// # Errors
    ///
    /// Returns `ConfigError` if any configuration values are invalid
    pub fn validate(&self) -> Result<()> {
        // Validate ignore_extensions start with dot (Requirement 11.11)
        for ext in &self.ignore_extensions {
            if !ext.starts_with('.') {
                return Err(DatasetBuilderError::ConfigError(format!(
                    "Invalid extension '{}': extensions must start with a dot (e.g., '.log')",
                    ext
                )));
            }
        }

        // Validate classification rules have both pattern and type
        for rule in &self.classification_rules {
            if rule.pattern.is_empty() {
                return Err(DatasetBuilderError::ConfigError(
                    "Classification rule has empty pattern".to_string()
                ));
            }
        }

        // Validate instruction templates contain {path} placeholder
        for (file_type, template) in &self.instruction_templates {
            if !template.contains("{path}") {
                return Err(DatasetBuilderError::ConfigError(
                    format!("Instruction template for {:?} must contain {{path}} placeholder", file_type)
                ));
            }
        }

        Ok(())
    }

    /// Check if a directory should be ignored (Requirement 11.4)
    pub fn is_blocked(&self, path: &Path) -> bool {
        let path_str = Self::normalize_path(path);
        // Ensure path ends with / for consistent matching
        let path_with_slash = if path_str.ends_with('/') {
            path_str
        } else {
            format!("{}/", path_str)
        };
        
        self.blocklist
            .iter()
            .any(|blocked| {
                // Match if path starts with the blocked pattern or contains it as a directory component
                path_with_slash.starts_with(blocked) || path_with_slash.contains(&format!("/{}", blocked))
            })
    }

    /// Check if a directory is in the allowlist (Requirement 11.3)
    pub fn is_allowed(&self, path: &Path) -> bool {
        let path_str = Self::normalize_path(path);
        // Ensure path ends with / for consistent matching
        let path_with_slash = if path_str.ends_with('/') {
            path_str
        } else {
            format!("{}/", path_str)
        };
        
        self.allowlist
            .iter()
            .any(|allowed| {
                // Match if path starts with the allowed pattern or contains it as a directory component
                path_with_slash.starts_with(allowed) || path_with_slash.contains(&format!("/{}", allowed))
            })
    }

    /// Check if a file extension should be ignored (Requirement 11.5)
    pub fn should_ignore_extension(&self, path: &Path) -> bool {
        if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
            let ext_with_dot = format!(".{}", ext);
            self.ignore_extensions.contains(&ext_with_dot)
        } else {
            false
        }
    }

    /// Normalize path for cross-platform compatibility
    fn normalize_path(path: &Path) -> String {
        path.to_string_lossy().replace('\\', "/")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_default_allowlist() {
        let config = DatasetConfig::default();
        assert!(config.allowlist.contains(&"boilerplates/".to_string()));
        assert!(config.allowlist.contains(&"best-practices/".to_string()));
        assert!(config.allowlist.contains(&".kiro/specs/".to_string()));
        assert_eq!(config.allowlist.len(), 10);
    }

    #[test]
    fn test_default_blocklist() {
        let config = DatasetConfig::default();
        assert!(config.blocklist.contains(&".kiro/hooks/".to_string()));
        assert!(config.blocklist.contains(&"projects/".to_string()));
        assert_eq!(config.blocklist.len(), 2);
    }

    #[test]
    fn test_default_ignore_extensions() {
        let config = DatasetConfig::default();
        assert!(config.ignore_extensions.contains(&".log".to_string()));
        assert!(config.ignore_extensions.contains(&".exe".to_string()));
        assert!(config.ignore_extensions.contains(&".png".to_string()));
        assert_eq!(config.ignore_extensions.len(), 11);
    }

    #[test]
    fn test_default_classification_rules() {
        let config = DatasetConfig::default();
        assert_eq!(config.classification_rules.len(), 10);
        
        let boilerplate_rule = config
            .classification_rules
            .iter()
            .find(|r| r.pattern == "/boilerplates/")
            .unwrap();
        assert_eq!(boilerplate_rule.file_type, FileType::Boilerplate);
    }

    #[test]
    fn test_default_instruction_templates() {
        let config = DatasetConfig::default();
        assert_eq!(config.instruction_templates.len(), 10);
        
        let template = config.instruction_templates.get(&FileType::Boilerplate).unwrap();
        assert!(template.contains("{path}"));
        assert!(template.contains("boilerplate"));
    }

    #[test]
    fn test_is_blocked() {
        let config = DatasetConfig::default();
        
        assert!(config.is_blocked(&PathBuf::from(".kiro/hooks/test.sh")));
        assert!(config.is_blocked(&PathBuf::from("projects/my-app/src/main.rs")));
        assert!(!config.is_blocked(&PathBuf::from("boilerplates/rust/main.rs")));
    }

    #[test]
    fn test_is_allowed() {
        let config = DatasetConfig::default();
        
        assert!(config.is_allowed(&PathBuf::from("boilerplates/rust/main.rs")));
        assert!(config.is_allowed(&PathBuf::from("best-practices/coding.md")));
        assert!(!config.is_allowed(&PathBuf::from("random/file.txt")));
    }

    #[test]
    fn test_should_ignore_extension() {
        let config = DatasetConfig::default();
        
        assert!(config.should_ignore_extension(&PathBuf::from("test.log")));
        assert!(config.should_ignore_extension(&PathBuf::from("image.png")));
        assert!(!config.should_ignore_extension(&PathBuf::from("code.rs")));
    }

    #[test]
    fn test_validate_valid_config() {
        let config = DatasetConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_validate_invalid_extension() {
        let mut config = DatasetConfig::default();
        config.ignore_extensions.push("log".to_string()); // Missing dot
        
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("must start with a dot"));
    }

    #[test]
    fn test_validate_empty_pattern() {
        let mut config = DatasetConfig::default();
        config.classification_rules.push(ClassificationRule {
            pattern: "".to_string(),
            file_type: FileType::Unknown,
        });
        
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("empty pattern"));
    }

    #[test]
    fn test_validate_missing_path_placeholder() {
        let mut config = DatasetConfig::default();
        config.instruction_templates.insert(
            FileType::Unknown,
            "Invalid template without placeholder".to_string(),
        );
        
        let result = config.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("{path}"));
    }

    #[test]
    fn test_merge_with_defaults_full_override() {
        let partial = PartialConfig {
            allowlist: Some(vec!["custom/".to_string()]),
            blocklist: Some(vec!["ignore/".to_string()]),
            ignore_extensions: Some(vec![".tmp".to_string()]),
            classification_rules: Some(vec![]),
            instruction_templates: Some(HashMap::new()),
            split_mode: None,
        };

        let config = DatasetConfig::merge_with_defaults(partial);
        
        assert_eq!(config.allowlist, vec!["custom/".to_string()]);
        assert_eq!(config.blocklist, vec!["ignore/".to_string()]);
        assert_eq!(config.ignore_extensions, vec![".tmp".to_string()]);
    }

    #[test]
    fn test_merge_with_defaults_partial_override() {
        let partial = PartialConfig {
            allowlist: Some(vec!["custom/".to_string()]),
            blocklist: None,
            ignore_extensions: None,
            classification_rules: None,
            instruction_templates: None,
            split_mode: None,
        };

        let config = DatasetConfig::merge_with_defaults(partial);
        
        assert_eq!(config.allowlist, vec!["custom/".to_string()]);
        assert_eq!(config.blocklist, DatasetConfig::default().blocklist);
        assert_eq!(config.ignore_extensions, DatasetConfig::default().ignore_extensions);
    }

    #[test]
    fn test_normalize_path_windows() {
        let path = PathBuf::from("boilerplates\\rust\\main.rs");
        let normalized = DatasetConfig::normalize_path(&path);
        assert_eq!(normalized, "boilerplates/rust/main.rs");
    }

    #[test]
    fn test_normalize_path_unix() {
        let path = PathBuf::from("boilerplates/rust/main.rs");
        let normalized = DatasetConfig::normalize_path(&path);
        assert_eq!(normalized, "boilerplates/rust/main.rs");
    }

    #[test]
    fn test_default_split_mode() {
        let config = DatasetConfig::default();
        assert_eq!(config.split_mode, false);
    }

    #[test]
    fn test_merge_with_defaults_split_mode_override() {
        let partial = PartialConfig {
            allowlist: None,
            blocklist: None,
            ignore_extensions: None,
            classification_rules: None,
            instruction_templates: None,
            split_mode: Some(true),
        };

        let config = DatasetConfig::merge_with_defaults(partial);
        assert_eq!(config.split_mode, true);
    }

    #[test]
    fn test_merge_with_defaults_split_mode_default() {
        let partial = PartialConfig {
            allowlist: None,
            blocklist: None,
            ignore_extensions: None,
            classification_rules: None,
            instruction_templates: None,
            split_mode: None,
        };

        let config = DatasetConfig::merge_with_defaults(partial);
        assert_eq!(config.split_mode, false);
    }

    #[test]
    fn test_from_file_yaml_full_config() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let yaml_content = r#"
allowlist:
  - "custom-dir/"
  - "another-dir/"
blocklist:
  - "ignore-this/"
ignore_extensions:
  - ".tmp"
  - ".bak"
split_mode: true
classification_rules:
  - pattern: "/custom-dir/"
    type: "boilerplate"
instruction_templates:
  boilerplate: "Custom instruction for {path}"
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("yaml");
        std::fs::write(&temp_path, yaml_content).unwrap();

        let config = DatasetConfig::from_file(&temp_path).unwrap();

        assert_eq!(config.allowlist, vec!["custom-dir/", "another-dir/"]);
        assert_eq!(config.blocklist, vec!["ignore-this/"]);
        assert_eq!(config.ignore_extensions, vec![".tmp", ".bak"]);
        assert_eq!(config.split_mode, true);
        assert_eq!(config.classification_rules.len(), 1);
        assert_eq!(config.instruction_templates.len(), 1);

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_toml_full_config() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let toml_content = r#"
allowlist = ["custom-dir/", "another-dir/"]
blocklist = ["ignore-this/"]
ignore_extensions = [".tmp", ".bak"]
split_mode = true

[[classification_rules]]
pattern = "/custom-dir/"
type = "boilerplate"

[instruction_templates]
boilerplate = "Custom instruction for {path}"
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("toml");
        std::fs::write(&temp_path, toml_content).unwrap();

        let config = DatasetConfig::from_file(&temp_path).unwrap();

        assert_eq!(config.allowlist, vec!["custom-dir/", "another-dir/"]);
        assert_eq!(config.blocklist, vec!["ignore-this/"]);
        assert_eq!(config.ignore_extensions, vec![".tmp", ".bak"]);
        assert_eq!(config.split_mode, true);
        assert_eq!(config.classification_rules.len(), 1);
        assert_eq!(config.instruction_templates.len(), 1);

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_yaml_partial_config() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let yaml_content = r#"
allowlist:
  - "custom-dir/"
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("yaml");
        std::fs::write(&temp_path, yaml_content).unwrap();

        let partial: PartialConfig = serde_yaml::from_str(yaml_content).unwrap();
        let config = DatasetConfig::merge_with_defaults(partial);

        // Custom allowlist
        assert_eq!(config.allowlist, vec!["custom-dir/"]);
        
        // Default values for other fields
        assert_eq!(config.blocklist, DatasetConfig::default().blocklist);
        assert_eq!(config.ignore_extensions, DatasetConfig::default().ignore_extensions);
        assert_eq!(config.split_mode, false);

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_toml_partial_config() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let toml_content = r#"
blocklist = ["custom-ignore/"]
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("toml");
        std::fs::write(&temp_path, toml_content).unwrap();

        let partial: PartialConfig = toml::from_str(toml_content).unwrap();
        let config = DatasetConfig::merge_with_defaults(partial);

        // Custom blocklist
        assert_eq!(config.blocklist, vec!["custom-ignore/"]);
        
        // Default values for other fields
        assert_eq!(config.allowlist, DatasetConfig::default().allowlist);
        assert_eq!(config.ignore_extensions, DatasetConfig::default().ignore_extensions);

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_invalid_yaml_syntax() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let invalid_yaml = r#"
allowlist:
  - "dir1/"
  invalid syntax here
blocklist:
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("yaml");
        std::fs::write(&temp_path, invalid_yaml).unwrap();

        let result = DatasetConfig::from_file(&temp_path);
        assert!(result.is_err());
        
        if let Err(e) = result {
            assert!(e.to_string().contains("Invalid YAML syntax"));
        }

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_invalid_toml_syntax() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let invalid_toml = r#"
allowlist = ["dir1/"
blocklist = invalid
"#;

        let mut temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("toml");
        std::fs::write(&temp_path, invalid_toml).unwrap();

        let result = DatasetConfig::from_file(&temp_path);
        assert!(result.is_err());
        
        if let Err(e) = result {
            assert!(e.to_string().contains("Invalid TOML syntax"));
        }

        std::fs::remove_file(&temp_path).ok();
    }

    #[test]
    fn test_from_file_missing_file() {
        let non_existent = PathBuf::from("/tmp/non_existent_config_file_12345.yaml");
        
        let result = DatasetConfig::from_file(&non_existent);
        assert!(result.is_err());
        
        if let Err(e) = result {
            assert!(e.to_string().contains("not found"));
        }
    }

    #[test]
    fn test_from_file_unsupported_format() {
        use std::io::Write;
        use tempfile::NamedTempFile;

        let mut temp_file = NamedTempFile::new().unwrap();
        let temp_path = temp_file.path().with_extension("json");
        std::fs::write(&temp_path, "{}").unwrap();

        let result = DatasetConfig::from_file(&temp_path);
        assert!(result.is_err());
        
        if let Err(e) = result {
            assert!(e.to_string().contains("Unsupported configuration file format"));
        }

        std::fs::remove_file(&temp_path).ok();
    }

}
