//! API documentation renderer
//!
//! Renders API reference documentation from extracted metadata.
//! Implements Requirements F27-4.1, F27-4.2, F27-4.3, F27-4.4, F27-4.5

use crate::documentation::{ApiItem, DocumentationConfig, Result};

/// Renders API documentation
pub struct ApiRenderer;

impl ApiRenderer {
    /// Create a new API renderer
    pub fn new() -> Self {
        Self
    }

    /// Render API documentation content
    ///
    /// # Arguments
    ///
    /// * `items` - API items extracted from source code
    /// * `_config` - Documentation generation configuration
    ///
    /// # Returns
    ///
    /// Formatted API documentation content as a string
    pub fn render(&self, items: &[ApiItem], _config: &DocumentationConfig) -> Result<String> {
        let mut content = String::new();

        // Add title
        content.push_str("# API Reference\n\n");
        content.push_str("Complete reference for all public APIs.\n\n");

        // Add table of contents
        if !items.is_empty() {
            content.push_str("## Table of Contents\n\n");
            for item in items {
                content.push_str(&format!(
                    "- [{}](#{})\n",
                    item.name,
                    item.name.to_lowercase()
                ));
            }
            content.push('\n');
        }

        // Add API items
        for item in items {
            content.push_str(&format!("## {}\n\n", item.name));
            content.push_str(&format!("**Type:** {:?}\n\n", item.item_type));
            content.push_str(&format!("**Description:** {}\n\n", item.description));

            // Signature
            if !item.signature.is_empty() {
                content.push_str("**Signature:**\n\n");
                content.push_str(&format!("```rust\n{}\n```\n\n", item.signature));
            }

            // Parameters
            if !item.parameters.is_empty() {
                content.push_str("**Parameters:**\n\n");
                for param in &item.parameters {
                    content.push_str(&format!(
                        "- `{}` ({}): {}\n",
                        param.name, param.param_type, param.description
                    ));
                    if param.required {
                        content.push_str("  - Required\n");
                    } else {
                        content.push_str("  - Optional\n");
                    }
                }
                content.push('\n');
            }

            // Return type
            if !item.return_type.is_empty() {
                content.push_str(&format!("**Returns:** {}\n\n", item.return_type));
            }

            // Examples
            if !item.examples.is_empty() {
                content.push_str("**Examples:**\n\n");
                for example in &item.examples {
                    content.push_str(&format!("```{}\n", example.language));
                    content.push_str(&example.code);
                    content.push_str("\n```\n\n");
                }
            }
        }

        Ok(content)
    }
}

impl Default for ApiRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documentation::{ApiItemType, CodeExample, Parameter};

    #[test]
    fn test_api_renderer_creation() {
        let renderer = ApiRenderer::new();
        assert_eq!(std::mem::size_of_val(&renderer), 0);
    }

    #[test]
    fn test_api_rendering() {
        let renderer = ApiRenderer::new();
        let mut item = ApiItem::new(
            "generate".to_string(),
            ApiItemType::Function,
            "pub fn generate(config: Config) -> Result<Report>".to_string(),
        );
        item.description = "Generate documentation".to_string();
        item.return_type = "Result<Report>".to_string();
        item.parameters = vec![Parameter::new("config".to_string(), "Config".to_string())];
        item.examples = vec![CodeExample::new(
            "Basic usage".to_string(),
            "generate(config)?".to_string(),
            "rust".to_string(),
        )];

        let config = DocumentationConfig::new(
            "test".to_string(),
            "test".to_string(),
            "./src".into(),
            "./docs".into(),
        );

        let content = renderer.render(&[item], &config).expect("Failed to render");

        assert!(content.contains("# API Reference"));
        assert!(content.contains("## generate"));
        assert!(content.contains("Generate documentation"));
        assert!(content.contains("**Signature:**"));
        assert!(content.contains("**Parameters:**"));
        assert!(content.contains("**Returns:**"));
        assert!(content.contains("**Examples:**"));
    }
}
