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
        vec![".kiro/hooks/".to_string(), "projects/".to_string()]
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
            "Generate framework-specific boilerplates using the structural rules in: {path}"
                .to_string(),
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
            "Generate requirements, analysis breakdowns, and architectural steps following: {path}"
                .to_string(),
        );
        templates.insert(
            FileType::WorkspacePopulationRule,
            "Follow these rules when generating new project structures: {path}".to_string(),
        );
        templates.insert(
            FileType::AutoCorrectionLogic,
            "Apply auto-correction rules and logical transformations defined in: {path}"
                .to_string(),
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
        let content =
            std::fs::read_to_string(path).map_err(|e| DatasetBuilderError::ConfigParseError {
                path: path.to_path_buf(),
                error: format!("Failed to read file: {}", e),
            })?;

        // Parse based on file extension
        let partial: PartialConfig = if path.extension().and_then(|s| s.to_str()) == Some("yaml")
            || path.extension().and_then(|s| s.to_str()) == Some("yml")
        {
            serde_yaml::from_str(&content).map_err(|e| DatasetBuilderError::ConfigParseError {
                path: path.to_path_buf(),
                error: format!("Invalid YAML syntax: {}", e),
            })?
        } else if path.extension().and_then(|s| s.to_str()) == Some("toml") {
            toml::from_str(&content).map_err(|e| DatasetBuilderError::ConfigParseError {
                path: path.to_path_buf(),
                error: format!("Invalid TOML syntax: {}", e),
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
            ignore_extensions: partial
                .ignore_extensions
                .unwrap_or(defaults.ignore_extensions),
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
        self.ignore_extensions.iter().try_for_each(|ext| {
            if !ext.starts_with('.') {
                return Err(DatasetBuilderError::ConfigError(format!(
                    "Invalid extension '{}': extensions must start with a dot (e.g., '.log')",
                    ext
                )));
            }
            Ok(())
        })?;

        // Validate classification rules have both pattern and type
        self.classification_rules.iter().try_for_each(|rule| {
            if rule.pattern.is_empty() {
                return Err(DatasetBuilderError::ConfigError(
                    "Classification rule has empty pattern".to_string(),
                ));
            }
            Ok(())
        })?;

        // Validate instruction templates contain {path} placeholder
        self.instruction_templates
            .iter()
            .try_for_each(|(file_type, template)| {
                if !template.contains("{path}") {
                    return Err(DatasetBuilderError::ConfigError(format!(
                        "Instruction template for {:?} must contain {{path}} placeholder",
                        file_type
                    )));
                }
                Ok(())
            })?;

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

        self.blocklist.iter().any(|blocked| {
            // Match if path starts with the blocked pattern or contains it as a directory component
            path_with_slash.starts_with(blocked)
                || path_with_slash.contains(&format!("/{}", blocked))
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

        self.allowlist.iter().any(|allowed| {
            // Match if path starts with the allowed pattern or contains it as a directory component
            path_with_slash.starts_with(allowed)
                || path_with_slash.contains(&format!("/{}", allowed))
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
