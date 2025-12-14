//! Content generation for website

use crate::website_generator::error::{Error, Result};
use crate::website_generator::models::{CommandInfo, ProjectMetadata, WebsiteStructure};
use std::fs;

/// Content generator
///
/// Responsible for generating Markdown content for the website.
#[derive(Debug, Clone)]
pub struct ContentGenerator;

impl ContentGenerator {
    /// Create a new content generator
    pub fn new() -> Self {
        Self
    }

    /// Generate overview page
    ///
    /// Creates an overview page with project name, version, description, features, and links.
    ///
    /// # Arguments
    ///
    /// * `metadata` - Project metadata
    /// * `structure` - Website directory structure
    ///
    /// # Returns
    ///
    /// Ok if successful, Err otherwise
    pub fn generate_overview(
        &self,
        metadata: &ProjectMetadata,
        structure: &WebsiteStructure,
    ) -> Result<()> {
        let mut content = String::new();

        // Title
        content.push_str(&format!("# {}\n\n", metadata.name));

        // Version and description
        content.push_str(&format!("**Version:** {}\n\n", metadata.version));
        content.push_str(&format!("{}\n\n", metadata.description));

        // Features
        if !metadata.features.is_empty() {
            content.push_str("## Features\n\n");
            for feature in &metadata.features {
                content.push_str(&format!(
                    "- **{}**: {}\n",
                    feature.name, feature.description
                ));
            }
            content.push('\n');
        }

        // Links
        content.push_str("## Links\n\n");
        if let Some(repo) = &metadata.repository_url {
            content.push_str(&format!("- [Repository]({})\n", repo));
        }
        if let Some(docs) = &metadata.documentation_url {
            content.push_str(&format!("- [Documentation]({})\n", docs));
        }
        if let Some(issues) = &metadata.issue_tracker_url {
            content.push_str(&format!("- [Issue Tracker]({})\n", issues));
        }
        if let Some(homepage) = &metadata.homepage_url {
            content.push_str(&format!("- [Homepage]({})\n", homepage));
        }

        // Write to file
        let overview_path = structure.docs_dir.join("index.md");
        fs::write(&overview_path, content).map_err(|e| {
            Error::ContentGeneration(format!("Failed to write overview page: {}", e))
        })?;

        Ok(())
    }

    /// Generate installation guide
    ///
    /// Creates installation guides for Linux, macOS, and Windows.
    ///
    /// # Arguments
    ///
    /// * `metadata` - Project metadata
    /// * `structure` - Website directory structure
    ///
    /// # Returns
    ///
    /// Ok if successful, Err otherwise
    pub fn generate_installation_guide(
        &self,
        metadata: &ProjectMetadata,
        structure: &WebsiteStructure,
    ) -> Result<()> {
        let mut content = String::new();

        content.push_str("# Installation Guide\n\n");

        // Linux
        content.push_str("## Linux\n\n");
        content.push_str("### Using Cargo\n\n");
        content.push_str("```bash\ncargo install ");
        content.push_str(&metadata.name);
        content.push_str("\n```\n\n");

        content.push_str("### Build from Source\n\n");
        content.push_str("```bash\ngit clone ");
        if let Some(repo) = &metadata.repository_url {
            content.push_str(repo);
        } else {
            content.push_str("<repository-url>");
        }
        content.push_str("\ncd ");
        content.push_str(&metadata.name);
        content.push_str("\ncargo build --release\n```\n\n");

        // macOS
        content.push_str("## macOS\n\n");
        content.push_str("### Using Homebrew\n\n");
        content.push_str("```bash\nbrew install ");
        content.push_str(&metadata.name);
        content.push_str("\n```\n\n");

        content.push_str("### Using Cargo\n\n");
        content.push_str("```bash\ncargo install ");
        content.push_str(&metadata.name);
        content.push_str("\n```\n\n");

        content.push_str("### Build from Source\n\n");
        content.push_str("```bash\ngit clone ");
        if let Some(repo) = &metadata.repository_url {
            content.push_str(repo);
        } else {
            content.push_str("<repository-url>");
        }
        content.push_str("\ncd ");
        content.push_str(&metadata.name);
        content.push_str("\ncargo build --release\n```\n\n");

        // Windows
        content.push_str("## Windows\n\n");
        content.push_str("### Using Cargo\n\n");
        content.push_str("```bash\ncargo install ");
        content.push_str(&metadata.name);
        content.push_str("\n```\n\n");

        content.push_str("### Build from Source\n\n");
        content.push_str("```bash\ngit clone ");
        if let Some(repo) = &metadata.repository_url {
            content.push_str(repo);
        } else {
            content.push_str("<repository-url>");
        }
        content.push_str("\ncd ");
        content.push_str(&metadata.name);
        content.push_str("\ncargo build --release\n```\n\n");

        // Write to file
        let install_path = structure.guides_dir.join("installation.md");
        fs::write(&install_path, content).map_err(|e| {
            Error::ContentGeneration(format!("Failed to write installation guide: {}", e))
        })?;

        Ok(())
    }

    /// Generate CLI reference
    ///
    /// Creates CLI reference documentation with all commands and options.
    ///
    /// # Arguments
    ///
    /// * `commands` - CLI commands
    /// * `structure` - Website directory structure
    ///
    /// # Returns
    ///
    /// Ok if successful, Err otherwise
    pub fn generate_cli_reference(
        &self,
        commands: &[CommandInfo],
        structure: &WebsiteStructure,
    ) -> Result<()> {
        let mut content = String::new();

        content.push_str("# CLI Reference\n\n");

        for command in commands {
            content.push_str(&format!("## {}\n\n", command.name));
            content.push_str(&format!("{}\n\n", command.description));

            if !command.options.is_empty() {
                content.push_str("### Options\n\n");
                for option in &command.options {
                    content.push_str(&format!("- `{}`", option.name));
                    if let Some(short) = option.short_flag {
                        content.push_str(&format!(", `-{}`", short));
                    }
                    if let Some(long) = &option.long_flag {
                        content.push_str(&format!(", `--{}`", long));
                    }
                    content.push_str(&format!(": {}\n", option.description));
                }
                content.push('\n');
            }

            if !command.examples.is_empty() {
                content.push_str("### Examples\n\n");
                for example in &command.examples {
                    content.push_str(&format!("```bash\n{}\n```\n\n", example));
                }
            }

            if !command.subcommands.is_empty() {
                content.push_str("### Subcommands\n\n");
                for subcmd in &command.subcommands {
                    content.push_str(&format!("- `{}`: {}\n", subcmd.name, subcmd.description));
                }
                content.push('\n');
            }
        }

        // Write to file
        let cli_ref_path = structure.api_dir.join("cli-reference.md");
        fs::write(&cli_ref_path, content).map_err(|e| {
            Error::ContentGeneration(format!("Failed to write CLI reference: {}", e))
        })?;

        Ok(())
    }
}

impl Default for ContentGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_generate_overview() {
        let temp_dir = TempDir::new().unwrap();
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.docs_dir).unwrap();

        let metadata = ProjectMetadata::new(
            "test".to_string(),
            "1.0.0".to_string(),
            "Test project".to_string(),
        );

        let generator = ContentGenerator::new();
        assert!(generator.generate_overview(&metadata, &structure).is_ok());

        let overview_path = structure.docs_dir.join("index.md");
        assert!(overview_path.exists());
    }

    #[test]
    fn test_generate_installation_guide() {
        let temp_dir = TempDir::new().unwrap();
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.guides_dir).unwrap();

        let metadata = ProjectMetadata::new(
            "test".to_string(),
            "1.0.0".to_string(),
            "Test project".to_string(),
        );

        let generator = ContentGenerator::new();
        assert!(generator
            .generate_installation_guide(&metadata, &structure)
            .is_ok());

        let install_path = structure.guides_dir.join("installation.md");
        assert!(install_path.exists());
    }

    #[test]
    fn test_generate_cli_reference() {
        let temp_dir = TempDir::new().unwrap();
        let structure = WebsiteStructure::new(temp_dir.path().to_path_buf());
        fs::create_dir_all(&structure.api_dir).unwrap();

        let commands = vec![CommandInfo::new(
            "test".to_string(),
            "Test command".to_string(),
        )];

        let generator = ContentGenerator::new();
        assert!(generator
            .generate_cli_reference(&commands, &structure)
            .is_ok());

        let cli_ref_path = structure.api_dir.join("cli-reference.md");
        assert!(cli_ref_path.exists());
    }
}
