//! CLI reference documentation renderer
//!
//! Renders CLI reference documents from extracted metadata.
//! Implements Requirements F27-2.1, F27-2.2, F27-2.3, F27-2.4, F27-2.5

use crate::documentation::{CliCommand, DocumentationConfig, Result};
use std::collections::BTreeMap;

/// Renders CLI reference documentation
pub struct CliReferenceRenderer;

impl CliReferenceRenderer {
    /// Create a new CLI reference renderer
    pub fn new() -> Self {
        Self
    }

    /// Render CLI reference content
    ///
    /// # Arguments
    ///
    /// * `commands` - CLI commands extracted from source code
    /// * `_config` - Documentation generation configuration
    ///
    /// # Returns
    ///
    /// Formatted CLI reference content as a string
    pub fn render(&self, commands: &[CliCommand], _config: &DocumentationConfig) -> Result<String> {
        let mut content = String::new();

        // Add title
        content.push_str("# CLI Reference\n\n");
        content.push_str("Complete reference for all available CLI commands.\n\n");

        // Group commands by category
        let mut categories: BTreeMap<String, Vec<&CliCommand>> = BTreeMap::new();
        for cmd in commands {
            categories
                .entry(cmd.category.clone())
                .or_insert_with(Vec::new)
                .push(cmd);
        }

        // Render each category
        for (category, cmds) in categories {
            content.push_str(&format!("## {}\n\n", category));

            for cmd in cmds {
                // Command name and description
                content.push_str(&format!("### `{}`\n\n", cmd.name));
                content.push_str(&format!("{}\n\n", cmd.description));

                // Purpose
                if !cmd.purpose.is_empty() {
                    content.push_str(&format!("**Purpose:** {}\n\n", cmd.purpose));
                }

                // Options
                if !cmd.options.is_empty() {
                    content.push_str("**Options:**\n\n");
                    for option in &cmd.options {
                        let mut flag_str = String::new();
                        if let Some(short) = &option.short_flag {
                            flag_str.push_str(short);
                            flag_str.push_str(", ");
                        }
                        flag_str.push_str(&option.long_flag);

                        content.push_str(&format!(
                            "- `{}` ({}): {}\n",
                            flag_str, option.value_type, option.description
                        ));

                        if let Some(default) = &option.default_value {
                            content.push_str(&format!("  - Default: `{}`\n", default));
                        }
                    }
                    content.push_str("\n");
                }

                // Examples
                if !cmd.examples.is_empty() {
                    content.push_str("**Examples:**\n\n");
                    for example in &cmd.examples {
                        content.push_str(&format!("```bash\n{}\n```\n\n", example.code));
                    }
                }
            }
        }

        Ok(content)
    }
}

impl Default for CliReferenceRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documentation::{CodeExample, CommandOption};

    #[test]
    fn test_cli_renderer_creation() {
        let renderer = CliReferenceRenderer::new();
        assert_eq!(std::mem::size_of_val(&renderer), 0);
    }

    #[test]
    fn test_cli_rendering() {
        let renderer = CliReferenceRenderer::new();
        let mut cmd = CliCommand::new(
            "build".to_string(),
            "Build the project".to_string(),
            "build".to_string(),
        );
        cmd.purpose = "Compile the project in release mode".to_string();
        cmd.options = vec![
            CommandOption::new(
                "verbose".to_string(),
                "-v, --verbose".to_string(),
                "Enable verbose output".to_string(),
            ),
        ];
        cmd.examples = vec![
            CodeExample::new("Build".to_string(), "wst build".to_string(), "bash".to_string()),
        ];

        let config = DocumentationConfig::new(
            "test".to_string(),
            "test".to_string(),
            "./src".into(),
            "./docs".into(),
        );

        let content = renderer.render(&[cmd], &config).expect("Failed to render");
        
        assert!(content.contains("# CLI Reference"));
        assert!(content.contains("### `build`"));
        assert!(content.contains("Build the project"));
        assert!(content.contains("**Options:**"));
        assert!(content.contains("verbose"));
        assert!(content.contains("**Examples:**"));
    }
}
