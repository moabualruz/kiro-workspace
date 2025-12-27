//! Config Markdown module - Markdown configuration parsing with frontmatter
//!
//! Translated from: packages/opencode/src/config/markdown.ts

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_yaml;
use std::collections::HashMap;
use std::error::Error;

/// Frontmatter parsing result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrontmatterResult {
    pub data: HashMap<String, serde_yaml::Value>,
    pub content: String,
    pub excerpt: Option<String>,
    pub orig: String,
}

/// Config Markdown namespace - handles markdown configuration parsing
pub mod config_markdown {
    use super::*;

    /// Regex for finding file references in templates
    pub const FILE_REGEX: &str = r"(?<![\w`])@(\.?[^\s`,.]*(?:\.[^\s`,.]+)*)";

    /// Regex for finding shell commands in templates
    pub const SHELL_REGEX: &str = r"!`([^`]+)`";

    /// Find file references in template
    pub fn files(template: &str) -> Vec<String> {
        let re = Regex::new(FILE_REGEX).unwrap();
        re.captures_iter(template)
            .filter_map(|cap| cap.get(1).map(|m| m.as_str().to_string()))
            .collect()
    }

    /// Find shell commands in template
    pub fn shell(template: &str) -> Vec<String> {
        let re = Regex::new(SHELL_REGEX).unwrap();
        re.captures_iter(template)
            .filter_map(|cap| cap.get(1).map(|m| m.as_str().to_string()))
            .collect()
    }

    /// Parse markdown file with frontmatter
    pub async fn parse(file_path: &str) -> Result<FrontmatterResult, Box<dyn Error + Send + Sync>> {
        let template = std::fs::read_to_string(file_path)?;

        // Simple frontmatter parsing (simplified - would use a proper YAML frontmatter parser)
        let mut data = HashMap::new();
        let mut content = template.clone();
        let mut in_frontmatter = false;
        let mut frontmatter_lines = Vec::new();

        for line in template.lines() {
            if line.trim() == "---" {
                if !in_frontmatter {
                    in_frontmatter = true;
                    continue;
                } else {
                    // End of frontmatter
                    in_frontmatter = false;
                    // Parse YAML
                    let yaml_content = frontmatter_lines.join("\n");
                    if !yaml_content.trim().is_empty() {
                        data = serde_yaml::from_str(&yaml_content)?;
                    }
                    break;
                }
            }

            if in_frontmatter {
                frontmatter_lines.push(line.to_string());
            } else if !in_frontmatter && !frontmatter_lines.is_empty() {
                // We've passed the frontmatter, rest is content
                break;
            }
        }

        // Extract content after frontmatter
        if let Some(pos) = template.find("\n---\n") {
            if let Some(second_pos) = template[pos + 5..].find("\n---\n") {
                content = template[pos + 5 + second_pos + 5..].to_string();
            }
        }

        Ok(FrontmatterResult {
            data,
            content,
            excerpt: None, // Would extract excerpt if needed
            orig: template,
        })
    }

    /// Frontmatter parsing error
    #[derive(Debug)]
    pub struct FrontmatterError {
        pub path: String,
        pub message: String,
        pub cause: Option<Box<dyn Error + Send + Sync>>,
    }

    impl std::fmt::Display for FrontmatterError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "Frontmatter error at {}: {}", self.path, self.message)
        }
    }

    impl Error for FrontmatterError {
        fn source(&self) -> Option<&(dyn Error + 'static)> {
            self.cause.as_ref().map(|e| e.as_ref() as &(dyn Error + 'static))
        }
    }
}

// Re-export main types and functions
pub use config_markdown::*;