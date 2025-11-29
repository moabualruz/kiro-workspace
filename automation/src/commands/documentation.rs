//! Documentation generation command
//!
//! Provides CLI command for generating documentation from source code.
//! Implements Requirements F27-1, F27-2, F27-3, F27-4

use anyhow::{Context, Result};
use std::path::PathBuf;

use crate::documentation::prelude::*;
use crate::documentation::{DefaultDocumentationGenerator, GenerationReport};
use crate::utils::*;

/// Documentation generation command handler
pub struct GenerateDocsCommandHandler;

impl GenerateDocsCommandHandler {
    /// Create a new documentation generation command handler
    pub fn new() -> Self {
        Self
    }

    /// Execute the documentation generation command
    pub fn execute(
        &self,
        source_dir: Option<String>,
        output_dir: Option<String>,
        project_name: Option<String>,
        project_description: Option<String>,
        readme: bool,
        cli_ref: bool,
        architecture: bool,
        api: bool,
    ) -> Result<()> {
        header("Documentation Generation");

        // Get workspace root
        let workspace_root = get_workspace_root()?;

        // Determine source directory
        let source_dir = if let Some(dir) = source_dir {
            PathBuf::from(dir)
        } else {
            workspace_root.join("src")
        };

        if !source_dir.exists() {
            error(&format!("Source directory not found: {}", source_dir.display()));
            return Ok(());
        }

        // Determine output directory
        let output_dir = if let Some(dir) = output_dir {
            PathBuf::from(dir)
        } else {
            workspace_root.join("docs")
        };

        // Get project name
        let project_name = if let Some(name) = project_name {
            name
        } else {
            // Try to read from Cargo.toml
            let cargo_toml_path = workspace_root.join("Cargo.toml");
            if cargo_toml_path.exists() {
                let content = std::fs::read_to_string(&cargo_toml_path)
                    .context("Failed to read Cargo.toml")?;
                extract_cargo_field(&content, "name")
                    .unwrap_or_else(|| "project".to_string())
            } else {
                "project".to_string()
            }
        };

        // Get project description
        let project_description = if let Some(desc) = project_description {
            desc
        } else {
            // Try to read from Cargo.toml
            let cargo_toml_path = workspace_root.join("Cargo.toml");
            if cargo_toml_path.exists() {
                let content = std::fs::read_to_string(&cargo_toml_path)
                    .context("Failed to read Cargo.toml")?;
                extract_cargo_field(&content, "description")
                    .unwrap_or_else(|| "A Rust project".to_string())
            } else {
                "A Rust project".to_string()
            }
        };

        // Create configuration
        let mut config = DocumentationConfig::new(
            project_name.clone(),
            project_description,
            source_dir.clone(),
            output_dir.clone(),
        );

        // Apply selective generation flags
        if !readme && !cli_ref && !architecture && !api {
            // If no flags specified, generate all
            config = config
                .with_readme(true)
                .with_cli_reference(true)
                .with_architecture(true)
                .with_api_docs(true);
        } else {
            // Apply specified flags
            config = config
                .with_readme(readme)
                .with_cli_reference(cli_ref)
                .with_architecture(architecture)
                .with_api_docs(api);
        }

        // Validate configuration
        config.validate().map_err(|e| anyhow::anyhow!("Invalid configuration: {}", e))?;

        // Generate documentation
        info(&format!("Generating documentation for '{}'...", project_name));
        info(&format!("Source directory: {}", source_dir.display()));
        info(&format!("Output directory: {}", output_dir.display()));

        let generator = DefaultDocumentationGenerator::new();
        let report = generator.generate(config)?;

        // Display results
        success(&report.summary());

        // Display generated files
        if !report.generated_files.is_empty() {
            println!("\nGenerated files:");
            for file in &report.generated_files {
                println!("  ✓ {}", file);
            }
        }

        // Display warnings
        if !report.warnings.is_empty() {
            println!("\nWarnings:");
            for warning in &report.warnings {
                println!("  ⚠ {}", warning);
            }
        }

        // Display errors
        if !report.errors.is_empty() {
            println!("\nErrors:");
            for err in &report.errors {
                error(&format!("  ✗ {}", err));
            }
        }

        Ok(())
    }
}

impl Default for GenerateDocsCommandHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Extract a field value from Cargo.toml content
fn extract_cargo_field(content: &str, field: &str) -> Option<String> {
    for line in content.lines() {
        if line.starts_with(&format!("{} =", field)) {
            // Extract value between quotes
            if let Some(start) = line.find('"') {
                if let Some(end) = line[start + 1..].find('"') {
                    return Some(line[start + 1..start + 1 + end].to_string());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_cargo_field_name() {
        let content = r#"[package]
name = "my-project"
version = "0.1.0"
"#;
        let name = extract_cargo_field(content, "name");
        assert_eq!(name, Some("my-project".to_string()));
    }

    #[test]
    fn test_extract_cargo_field_description() {
        let content = r#"[package]
name = "my-project"
description = "A test project"
"#;
        let desc = extract_cargo_field(content, "description");
        assert_eq!(desc, Some("A test project".to_string()));
    }

    #[test]
    fn test_extract_cargo_field_not_found() {
        let content = r#"[package]
name = "my-project"
"#;
        let desc = extract_cargo_field(content, "description");
        assert_eq!(desc, None);
    }

    #[test]
    fn test_handler_creation() {
        let handler = GenerateDocsCommandHandler::new();
        // Verify it can be created without errors
        assert_eq!(std::mem::size_of_val(&handler), 0);
    }
}
