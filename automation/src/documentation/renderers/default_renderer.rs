//! Default implementation of DocumentationRenderer
//!
//! Orchestrates all documentation renderers to generate formatted documentation.
//! Implements Requirements F27-1, F27-2, F27-3, F27-4

use crate::documentation::{
    ApiItem, ArchitectureInfo, CliCommand, DocumentationConfig, DocumentationRenderer, ReadmeInfo,
    Result,
};

use super::{ApiRenderer, ArchitectureRenderer, CliReferenceRenderer, ReadmeRenderer};

/// Default implementation of DocumentationRenderer
///
/// Orchestrates all documentation renderers to generate formatted documentation
/// for different documentation types.
pub struct DefaultDocumentationRenderer {
    readme_renderer: ReadmeRenderer,
    cli_renderer: CliReferenceRenderer,
    architecture_renderer: ArchitectureRenderer,
    api_renderer: ApiRenderer,
}

impl DefaultDocumentationRenderer {
    /// Create a new default documentation renderer
    pub fn new() -> Self {
        Self {
            readme_renderer: ReadmeRenderer::new(),
            cli_renderer: CliReferenceRenderer::new(),
            architecture_renderer: ArchitectureRenderer::new(),
            api_renderer: ApiRenderer::new(),
        }
    }
}

impl Default for DefaultDocumentationRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl DocumentationRenderer for DefaultDocumentationRenderer {
    fn render_readme(&self, info: &ReadmeInfo, config: &DocumentationConfig) -> Result<String> {
        self.readme_renderer.render(info, config)
    }

    fn render_cli_reference(
        &self,
        commands: &[CliCommand],
        config: &DocumentationConfig,
    ) -> Result<String> {
        self.cli_renderer.render(commands, config)
    }

    fn render_architecture(
        &self,
        info: &ArchitectureInfo,
        config: &DocumentationConfig,
    ) -> Result<String> {
        self.architecture_renderer.render(info, config)
    }

    fn render_api_docs(&self, items: &[ApiItem], config: &DocumentationConfig) -> Result<String> {
        self.api_renderer.render(items, config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_renderer_creation() {
        let renderer = DefaultDocumentationRenderer::new();
        // Verify it can be created without errors
        assert_eq!(std::mem::size_of_val(&renderer.readme_renderer), 0);
    }

    #[test]
    fn test_default_renderer_default_trait() {
        let renderer = DefaultDocumentationRenderer::default();
        // Verify default trait implementation works
        assert_eq!(std::mem::size_of_val(&renderer.readme_renderer), 0);
    }
}
