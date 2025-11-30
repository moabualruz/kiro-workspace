//! Documentation Generation Commands for M9 Release
//!
//! Provides CLI commands for generating public documentation including:
//! - CONTRIBUTING.md with setup instructions and workflow
//! - CODE_OF_CONDUCT.md with community standards
//! - CHANGELOG.md from git history
//! - GitHub issue and PR templates
//!
//! Implements Requirements M9-2.1, M9-2.2, M9-2.3, M9-2.4

use crate::documentation::{DocumentationCreator, DocumentationReport, ProjectMetadata};
use anyhow::Result;
use std::fs;
use std::path::PathBuf;

/// Generate public documentation for a project
///
/// Creates all public documentation files:
/// 1. CONTRIBUTING.md with setup instructions and workflow
/// 2. CODE_OF_CONDUCT.md with community standards
/// 3. CHANGELOG.md from git history
/// 4. GitHub issue and PR templates
///
/// Generates a documentation report and saves it to documentation-report.md
pub async fn generate_documentation(
    project_root: Option<PathBuf>,
    project_name: Option<String>,
    project_version: Option<String>,
    project_description: Option<String>,
    license_type: Option<String>,
    repository_url: Option<String>,
    documentation_url: Option<String>,
    copyright_holder: Option<String>,
    copyright_year: Option<u32>,
) -> Result<()> {
    let project_root = project_root.unwrap_or_else(|| PathBuf::from("."));

    println!(
        "Generating public documentation for project at: {}",
        project_root.display()
    );
    println!();

    // Use provided values or defaults
    let name = project_name.unwrap_or_else(|| "automation".to_string());
    let version = project_version.unwrap_or_else(|| "1.0.0".to_string());
    let description = project_description.unwrap_or_else(|| "Automation project".to_string());
    let license = license_type.unwrap_or_else(|| "MIT".to_string());
    let repo_url =
        repository_url.unwrap_or_else(|| "https://github.com/example/project".to_string());
    let docs_url = documentation_url.unwrap_or_else(|| "https://docs.example.com".to_string());
    let copyright = copyright_holder.unwrap_or_else(|| "Project Contributors".to_string());
    let year = copyright_year.unwrap_or(2025);

    // Create project metadata
    let metadata = ProjectMetadata {
        name: name.clone(),
        version: version.clone(),
        description: description.clone(),
        license: license.clone(),
        repository_url: repo_url.clone(),
        documentation_url: docs_url.clone(),
        copyright_holder: copyright.clone(),
        copyright_year: year,
    };

    // Create documentation creator
    let creator = DocumentationCreator::new(&project_root, metadata);

    // Generate all documentation
    println!("Generating documentation files...");
    let report = creator.create_all()?;

    // Display results
    println!();
    println!("=== Documentation Generation Results ===");
    println!();

    println!("Files Created: {}", report.files_created.len());
    for file in &report.files_created {
        println!(
            "  ✓ {}",
            file.file_name().unwrap_or_default().to_string_lossy()
        );
    }

    if !report.issues.is_empty() {
        println!();
        println!("=== Issues ===");
        println!();

        for issue in &report.issues {
            println!("[{}] {}", issue.severity, issue.category.to_uppercase());
            println!("  Description: {}", issue.description);
            println!("  Remediation: {}", issue.remediation);
            println!();
        }
    }

    // Overall status
    println!();
    println!("=== Overall Status ===");
    if report.success {
        println!("✓ Documentation generated successfully");
    } else {
        println!("✗ Documentation generation completed with issues");
    }

    // Save report to file
    let report_path = project_root.join("documentation-report.md");
    save_documentation_report(&report, &report_path)?;
    println!("✓ Documentation report saved to: {}", report_path.display());

    Ok(())
}

/// Save documentation report to a markdown file
fn save_documentation_report(report: &DocumentationReport, path: &PathBuf) -> Result<()> {
    let mut content = String::new();

    content.push_str("# Documentation Generation Report\n\n");
    content.push_str(&format!(
        "Generated: {}\n\n",
        report.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
    ));

    // Summary
    content.push_str("## Summary\n\n");
    content.push_str(&format!(
        "- Status: {}\n",
        if report.success {
            "✓ Success"
        } else {
            "✗ Failed"
        }
    ));
    content.push_str(&format!(
        "- Files Created: {}\n\n",
        report.files_created.len()
    ));

    // Files Created
    content.push_str("## Files Created\n\n");
    for file in &report.files_created {
        content.push_str(&format!(
            "- {}\n",
            file.file_name().unwrap_or_default().to_string_lossy()
        ));
    }
    content.push('\n');

    // Issues
    if !report.issues.is_empty() {
        content.push_str("## Issues\n\n");
        for issue in &report.issues {
            content.push_str(&format!("### [{}] {}\n\n", issue.severity, issue.category));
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
    async fn test_generate_documentation_with_defaults() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let result = generate_documentation(
            Some(temp_dir.path().to_path_buf()),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        )
        .await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_generate_documentation_with_custom_metadata() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let result = generate_documentation(
            Some(temp_dir.path().to_path_buf()),
            Some("my-project".to_string()),
            Some("2.0.0".to_string()),
            Some("My awesome project".to_string()),
            Some("Apache-2.0".to_string()),
            Some("https://github.com/myorg/myproject".to_string()),
            Some("https://myproject.dev".to_string()),
            Some("My Organization".to_string()),
            Some(2025),
        )
        .await;

        assert!(result.is_ok());

        // Verify files were created
        assert!(temp_dir.path().join("CONTRIBUTING.md").exists());
        assert!(temp_dir.path().join("CODE_OF_CONDUCT.md").exists());
        assert!(temp_dir.path().join("CHANGELOG.md").exists());
    }

    #[test]
    fn test_save_documentation_report() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let report_path = temp_dir.path().join("test-report.md");

        let report = crate::documentation::DocumentationReport {
            success: true,
            files_created: vec![
                PathBuf::from("CONTRIBUTING.md"),
                PathBuf::from("CODE_OF_CONDUCT.md"),
                PathBuf::from("CHANGELOG.md"),
            ],
            issues: vec![],
            timestamp: chrono::Utc::now(),
        };

        let result = save_documentation_report(&report, &report_path);
        assert!(result.is_ok());
        assert!(report_path.exists());

        let content = fs::read_to_string(&report_path).expect("Failed to read report");
        assert!(content.contains("Documentation Generation Report"));
        assert!(content.contains("Files Created"));
        assert!(content.contains("CONTRIBUTING.md"));
    }

    #[test]
    fn test_save_documentation_report_with_issues() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let report_path = temp_dir.path().join("test-report.md");

        let report = crate::documentation::DocumentationReport {
            success: false,
            files_created: vec![],
            issues: vec![crate::documentation::DocumentationIssue {
                severity: "ERROR".to_string(),
                category: "contributing".to_string(),
                description: "Failed to create CONTRIBUTING.md".to_string(),
                remediation: "Check permissions".to_string(),
            }],
            timestamp: chrono::Utc::now(),
        };

        let result = save_documentation_report(&report, &report_path);
        assert!(result.is_ok());
        assert!(report_path.exists());

        let content = fs::read_to_string(&report_path).expect("Failed to read report");
        assert!(content.contains("Issues"));
        assert!(content.contains("ERROR"));
        assert!(content.contains("contributing"));
    }
}
