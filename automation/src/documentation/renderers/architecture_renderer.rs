//! Architecture documentation renderer
//!
//! Renders architecture documentation from extracted metadata.
//! Implements Requirements F27-3.1, F27-3.2, F27-3.3, F27-3.4, F27-3.5

use crate::documentation::{ArchitectureInfo, DocumentationConfig, Result};

/// Renders architecture documentation
pub struct ArchitectureRenderer;

impl ArchitectureRenderer {
    /// Create a new architecture renderer
    pub fn new() -> Self {
        Self
    }

    /// Render architecture content
    ///
    /// # Arguments
    ///
    /// * `info` - Architecture information extracted from source code
    /// * `_config` - Documentation generation configuration
    ///
    /// # Returns
    ///
    /// Formatted architecture documentation content as a string
    pub fn render(&self, info: &ArchitectureInfo, _config: &DocumentationConfig) -> Result<String> {
        let mut content = String::new();

        // Add title
        content.push_str("# Architecture Documentation\n\n");

        // Add system design description
        content.push_str("## System Design\n\n");
        content.push_str(&format!("{}\n\n", info.design_description));

        // Add component diagram
        content.push_str("## Component Diagram\n\n");
        content.push_str("```mermaid\n");
        content.push_str("graph TB\n");

        for component in &info.components {
            content.push_str(&format!("    {}[{}]\n", component.name, component.name));
        }

        for relationship in &info.relationships {
            content.push_str(&format!(
                "    {} -->|{}| {}\n",
                relationship.source, relationship.relationship_type, relationship.target
            ));
        }

        content.push_str("```\n\n");

        // Add components section
        if !info.components.is_empty() {
            content.push_str("## Components\n\n");

            for component in &info.components {
                content.push_str(&format!("### {}\n\n", component.name));
                content.push_str(&format!("**Description:** {}\n\n", component.description));
                content.push_str(&format!(
                    "**Responsibility:** {}\n\n",
                    component.responsibility
                ));

                if !component.dependencies.is_empty() {
                    content.push_str("**Dependencies:**\n\n");
                    for dep in &component.dependencies {
                        content.push_str(&format!("- {}\n", dep));
                    }
                    content.push('\n');
                }

                if !component.public_interfaces.is_empty() {
                    content.push_str("**Public Interfaces:**\n\n");
                    for iface in &component.public_interfaces {
                        content.push_str(&format!("- {}\n", iface));
                    }
                    content.push('\n');
                }
            }
        }

        // Add design decisions section
        if !info.design_decisions.is_empty() {
            content.push_str("## Design Decisions\n\n");

            for decision in &info.design_decisions {
                content.push_str(&format!("### {}\n\n", decision.title));
                content.push_str(&format!("**Rationale:** {}\n\n", decision.rationale));
            }
        }

        Ok(content)
    }
}

impl Default for ArchitectureRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documentation::{Component, DesignDecision};

    #[test]
    fn test_architecture_renderer_creation() {
        let renderer = ArchitectureRenderer::new();
        assert_eq!(std::mem::size_of_val(&renderer), 0);
    }

    #[test]
    fn test_architecture_rendering() {
        let renderer = ArchitectureRenderer::new();
        let mut info = ArchitectureInfo::new("Layered architecture".to_string());

        let mut component = Component::new("domain".to_string(), "Domain layer".to_string());
        component.responsibility = "Business logic".to_string();
        component.dependencies = vec!["core".to_string()];
        info.components.push(component);

        let decision = DesignDecision {
            title: "Layered Architecture".to_string(),
            rationale: "Separation of concerns".to_string(),
        };
        info.design_decisions.push(decision);

        let config = DocumentationConfig::new(
            "test".to_string(),
            "test".to_string(),
            "./src".into(),
            "./docs".into(),
        );

        let content = renderer.render(&info, &config).expect("Failed to render");

        assert!(content.contains("# Architecture Documentation"));
        assert!(content.contains("## System Design"));
        assert!(content.contains("## Component Diagram"));
        assert!(content.contains("## Components"));
        assert!(content.contains("### domain"));
        assert!(content.contains("## Design Decisions"));
        assert!(content.contains("Layered Architecture"));
    }
}
