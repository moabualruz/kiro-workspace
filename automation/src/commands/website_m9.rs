//! Website Generation Commands for M9 Release
//!
//! Provides CLI commands for generating project websites including:
//! - Directory structure creation
//! - Project metadata extraction
//! - Overview page generation
//! - Installation guide generation
//! - CLI reference documentation generation
//! - Content verification
//!
//! Implements Requirements M9-3.1, M9-3.2, M9-3.3, M9-3.4

use crate::website_generator::{DefaultWebsiteGenerator, WebsiteGenerator};
use anyhow::Result;
use std::fs;
use std::path::PathBuf;

/// Generate a project website
///
/// Creates a complete project website with:
/// 1. Directory structure (docs/, docs/guides/, docs/api/, docs/examples/, docs/assets/)
/// 2. Project metadata extraction from Cargo.toml
/// 3. Overview page with project description and features
/// 4. Installation guides for all supported platforms
/// 5. CLI reference documentation with all commands and options
/// 6. Content verification for Markdown syntax, links, and code examples
///
/// Generates a website report and saves it to website-report.md
pub async fn generate_website(
    project_root: Option<PathBuf>,
    output_dir: Option<PathBuf>,
) -> Result<()> {
    let project_root = project_root.unwrap_or_else(|| PathBuf::from("."));
    let _output_dir = output_dir.unwrap_or_else(|| project_root.join("docs"));

    println!("Generating project website at: {}", project_root.display());
    println!();

    // Create website generator
    let generator = DefaultWebsiteGenerator::new();

    // Generate website
    println!("Generating website...");
    match generator.generate(&project_root) {
        Ok(()) => {
            println!("✓ Website generated successfully");
        },
        Err(e) => {
            println!("✗ Website generation failed: {}", e);
        },
    }

    // Generate website report
    println!("Generating website report...");
    let report = generator.generate_website_report(&project_root)?;

    // Display results
    println!();
    println!("=== Website Generation Results ===");
    println!();

    println!(
        "Structure Created: {}",
        if report.structure_created {
            "✓"
        } else {
            "✗"
        }
    );
    println!(
        "Metadata Extracted: {}",
        if report.metadata_extracted {
            "✓"
        } else {
            "✗"
        }
    );
    println!(
        "Overview Generated: {}",
        if report.overview_generated {
            "✓"
        } else {
            "✗"
        }
    );
    println!(
        "Installation Guide Generated: {}",
        if report.installation_guide_generated {
            "✓"
        } else {
            "✗"
        }
    );
    println!(
        "CLI Reference Generated: {}",
        if report.cli_reference_generated {
            "✓"
        } else {
            "✗"
        }
    );
    println!(
        "Content Verified: {}",
        if report.content_verified {
            "✓"
        } else {
            "✗"
        }
    );

    println!();
    println!("Generated Files: {}", report.generated_files.len());
    for file in &report.generated_files {
        println!("  ✓ {}", file.display());
    }

    if !report.issues.is_empty() {
        println!();
        println!("=== Issues ===");
        println!();

        for issue in &report.issues {
            println!("[{}] {}", issue.severity, issue.category.to_uppercase());
            if let Some(file) = &issue.file_path {
                println!("  File: {}", file.display());
            }
            println!("  Description: {}", issue.description);
            println!("  Remediation: {}", issue.remediation);
            println!();
        }
    }

    // Overall status
    println!();
    println!("=== Overall Status ===");
    if report.success {
        println!("✓ Website generated successfully");
    } else {
        println!("✗ Website generation completed with issues");
    }

    // Save report to file
    let report_path = project_root.join("website-report.md");
    save_website_report(&report, &report_path)?;
    println!("✓ Website report saved to: {}", report_path.display());

    Ok(())
}

/// Save website report to a markdown file
fn save_website_report(
    report: &crate::website_generator::WebsiteReport,
    path: &PathBuf,
) -> Result<()> {
    let mut content = String::new();

    content.push_str("# Website Generation Report\n\n");
    content.push_str(&format!(
        "Generated: {}\n\n",
        report.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
    ));

    // Summary
    content.push_str("## Summary\n\n");
    content.push_str(&format!(
        "- Overall Success: {}\n",
        if report.success { "✓" } else { "✗" }
    ));
    content.push_str(&format!(
        "- Structure Created: {}\n",
        if report.structure_created {
            "✓"
        } else {
            "✗"
        }
    ));
    content.push_str(&format!(
        "- Metadata Extracted: {}\n",
        if report.metadata_extracted {
            "✓"
        } else {
            "✗"
        }
    ));
    content.push_str(&format!(
        "- Overview Generated: {}\n",
        if report.overview_generated {
            "✓"
        } else {
            "✗"
        }
    ));
    content.push_str(&format!(
        "- Installation Guide Generated: {}\n",
        if report.installation_guide_generated {
            "✓"
        } else {
            "✗"
        }
    ));
    content.push_str(&format!(
        "- CLI Reference Generated: {}\n",
        if report.cli_reference_generated {
            "✓"
        } else {
            "✗"
        }
    ));
    content.push_str(&format!(
        "- Content Verified: {}\n\n",
        if report.content_verified {
            "✓"
        } else {
            "✗"
        }
    ));

    // Generated Files
    content.push_str("## Generated Files\n\n");
    if report.generated_files.is_empty() {
        content.push_str("No files generated.\n");
    } else {
        for file in &report.generated_files {
            content.push_str(&format!("- {}\n", file.display()));
        }
    }
    content.push('\n');

    // Issues
    if !report.issues.is_empty() {
        content.push_str("## Issues\n\n");
        for issue in &report.issues {
            content.push_str(&format!("### [{}] {}\n\n", issue.severity, issue.category));
            if let Some(file) = &issue.file_path {
                content.push_str(&format!("**File**: {}\n\n", file.display()));
            }
            content.push_str(&format!("**Description**: {}\n\n", issue.description));
            content.push_str(&format!("**Remediation**: {}\n\n", issue.remediation));
        }
    }

    fs::write(path, content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_generate_website_with_missing_cargo_toml() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let result = generate_website(Some(temp_dir.path().to_path_buf()), None).await;

        // Should complete without error even if generation fails
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_generate_website_with_valid_cargo_toml() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let cargo_toml_path = temp_dir.path().join("Cargo.toml");
        let cargo_content = r#"
[package]
name = "test-project"
version = "1.0.0"
description = "Test project"
"#;
        fs::write(&cargo_toml_path, cargo_content).expect("Failed to write Cargo.toml");

        let result = generate_website(Some(temp_dir.path().to_path_buf()), None).await;

        assert!(result.is_ok());
    }

    #[test]
    fn test_save_website_report() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let report_path = temp_dir.path().join("test-report.md");

        let report = crate::website_generator::WebsiteReport {
            success: true,
            structure_created: true,
            metadata_extracted: true,
            overview_generated: true,
            installation_guide_generated: true,
            cli_reference_generated: true,
            content_verified: true,
            generated_files: vec![
                PathBuf::from("docs/index.md"),
                PathBuf::from("docs/guides/installation.md"),
                PathBuf::from("docs/api/cli-reference.md"),
            ],
            issues: vec![],
            timestamp: chrono::Utc::now(),
        };

        let result = save_website_report(&report, &report_path);
        assert!(result.is_ok());
        assert!(report_path.exists());

        let content = fs::read_to_string(&report_path).expect("Failed to read report");
        assert!(content.contains("Website Generation Report"));
        assert!(content.contains("Generated Files"));
        assert!(content.contains("docs/index.md"));
    }
}
