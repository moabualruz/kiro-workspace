//! README documentation renderer
//!
//! Renders README.md files from extracted metadata.
//! Implements Requirements F27-1.1, F27-1.2, F27-1.3, F27-1.4

use crate::documentation::{ReadmeInfo, DocumentationConfig, Result};

/// Renders README documentation
pub struct ReadmeRenderer;

impl ReadmeRenderer {
    /// Create a new README renderer
    pub fn new() -> Self {
        Self
    }

    /// Render README content
    ///
    /// # Arguments
    ///
    /// * `info` - README information extracted from source code
    /// * `_config` - Documentation generation configuration
    ///
    /// # Returns
    ///
    /// Formatted README content as a string
    pub fn render(&self, info: &ReadmeInfo, _config: &DocumentationConfig) -> Result<String> {
        let mut content = String::new();

        // Add title
        content.push_str(&format!("# {}\n\n", info.project_name));

        // Add description
        content.push_str(&format!("{}\n\n", info.description));

        // Add features section
        if !info.features.is_empty() {
            content.push_str("## Features\n\n");
            for feature in &info.features {
                content.push_str(&format!("- {}\n", feature));
            }
            content.push_str("\n");
        }

        // Add installation section
        if !info.installation_steps.is_empty() {
            content.push_str("## Installation\n\n");
            for step in &info.installation_steps {
                content.push_str(&format!("1. {}\n", step));
            }
            content.push_str("\n");
        }

        // Add usage section
        if !info.examples.is_empty() {
            content.push_str("## Usage\n\n");
            for example in &info.examples {
                content.push_str(&format!("### {}\n\n", example.title));
                content.push_str(&format!("```{}\n", example.language));
                content.push_str(&example.code);
                content.push_str("\n```\n\n");
            }
        }

        // Add links to other documentation
        content.push_str("## Documentation\n\n");
        content.push_str("- [Architecture Documentation](./architecture.md)\n");
        content.push_str("- [API Reference](./api-reference.md)\n");
        content.push_str("- [CLI Reference](./cli-reference.md)\n");

        Ok(content)
    }
}

impl Default for ReadmeRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documentation::{CodeExample};

    #[test]
    fn test_readme_renderer_creation() {
        let renderer = ReadmeRenderer::new();
        assert_eq!(std::mem::size_of_val(&renderer), 0);
    }

    #[test]
    fn test_readme_rendering() {
        let renderer = ReadmeRenderer::new();
        let mut info = ReadmeInfo::new(
            "test-project".to_string(),
            "A test project".to_string(),
        );
        info.features = vec!["Feature 1".to_string(), "Feature 2".to_string()];
        info.installation_steps = vec!["Step 1".to_string(), "Step 2".to_string()];
        info.examples = vec![
            CodeExample::new("Example 1".to_string(), "code".to_string(), "rust".to_string()),
        ];

        let config = DocumentationConfig::new(
            "test-project".to_string(),
            "A test project".to_string(),
            "./src".into(),
            "./docs".into(),
        );

        let content = renderer.render(&info, &config).expect("Failed to render");
        
        assert!(content.contains("# test-project"));
        assert!(content.contains("A test project"));
        assert!(content.contains("## Features"));
        assert!(content.contains("Feature 1"));
        assert!(content.contains("## Installation"));
        assert!(content.contains("## Usage"));
        assert!(content.contains("## Documentation"));
        assert!(content.contains("architecture.md"));
    }
}
