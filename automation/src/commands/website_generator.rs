//! Website generator command
//!
//! Provides CLI command for generating static project websites.
//! Implements Requirements F31-1, F31-2, F31-3, F31-4

use crate::website_generator::{DefaultWebsiteGenerator, WebsiteGenerator};
use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;

/// Website generation command
#[derive(Parser, Debug)]
pub struct WebsiteGeneratorCommand {
    /// Project root directory
    #[arg(short, long, default_value = ".")]
    project_root: PathBuf,

    /// Output directory for generated website
    #[arg(short, long, default_value = "docs")]
    output_dir: PathBuf,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

impl WebsiteGeneratorCommand {
    /// Execute the website generator command
    pub fn execute(&self) -> Result<()> {
        if self.verbose {
            println!(
                "Generating website for project at: {}",
                self.project_root.display()
            );
            println!("Output directory: {}", self.output_dir.display());
        }

        let generator = DefaultWebsiteGenerator::new();

        generator
            .generate(&self.project_root)
            .context("Failed to generate website")?;

        if self.verbose {
            println!("Website generated successfully!");
            println!("Generated files:");
            println!("  - {}/index.md (Overview)", self.output_dir.display());
            println!(
                "  - {}/guides/installation.md (Installation Guide)",
                self.output_dir.display()
            );
            println!(
                "  - {}/api/cli-reference.md (CLI Reference)",
                self.output_dir.display()
            );
        } else {
            println!("Website generated successfully!");
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_website_generator_command_creation() {
        let cmd = WebsiteGeneratorCommand {
            project_root: PathBuf::from("."),
            output_dir: PathBuf::from("docs"),
            verbose: false,
        };
        assert_eq!(cmd.project_root, PathBuf::from("."));
        assert_eq!(cmd.output_dir, PathBuf::from("docs"));
    }
}
