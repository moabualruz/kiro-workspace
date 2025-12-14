//! Release Preparation Commands for M9 Release
//!
//! Provides CLI commands for preparing release artifacts including:
//! - Creating semantic version tags
//! - Generating release notes
//! - Building platform-specific binaries
//! - Verifying all artifacts
//!
//! Implements Requirements M9-4.1, M9-4.2, M9-4.3, M9-4.4

use crate::infrastructure::release::ReleaseManager;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

/// Prepare a release with all artifacts
///
/// Runs the complete release pipeline:
/// 1. Create semantic version tag
/// 2. Generate release notes
/// 3. Build platform-specific binaries
/// 4. Verify all artifacts
///
/// Generates a release report and saves it to release-report.md
pub async fn prepare_release(project_root: Option<PathBuf>, version: Option<String>) -> Result<()> {
    let project_root = project_root.unwrap_or_else(|| PathBuf::from("."));

    println!(
        "Preparing release for project at: {}",
        project_root.display()
    );
    if let Some(ref v) = version {
        println!("Target version: {}", v);
    }
    println!();

    // Create release manager
    let manager = ReleaseManager::new(project_root.clone())?;

    // Validate preconditions
    println!("Validating release preconditions...");
    manager.validate_preconditions()?;
    println!("✓ Preconditions validated");
    println!();

    // Execute full release
    println!("Executing full release pipeline...");
    println!();

    let release_info = manager.execute_full_release()?;

    // Display results
    println!();
    println!("=== Release Preparation Complete ===");
    println!();
    println!("Release Information:");
    println!("  Version: {}", release_info.version);
    println!("  Tag: {}", release_info.tag_name);
    println!(
        "  Timestamp: {}",
        release_info.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
    );
    println!();

    println!("Release Notes:");
    println!(
        "  Features: {}",
        release_info.release_notes.categories.features.len()
    );
    println!(
        "  Bug Fixes: {}",
        release_info.release_notes.categories.bug_fixes.len()
    );
    println!(
        "  Breaking Changes: {}",
        release_info.release_notes.categories.breaking_changes.len()
    );
    println!(
        "  Documentation: {}",
        release_info.release_notes.categories.documentation.len()
    );
    println!();

    println!("Artifacts:");
    println!("  Binaries: {}", release_info.binaries.len());
    for binary in &release_info.binaries {
        println!(
            "    - {} {} ({} bytes)",
            binary.target.platform_name(),
            binary.target.arch_name(),
            binary.size_bytes
        );
    }
    println!();

    println!("Verification:");
    println!(
        "  Status: {}",
        if release_info.verification_report.passed {
            "PASSED"
        } else {
            "FAILED"
        }
    );
    println!(
        "  Checks: {}",
        release_info.verification_report.checks.len()
    );
    println!("  Summary: {}", release_info.verification_report.summary);
    println!();

    // Generate and save release report
    println!("Generating release report...");
    let report = manager.generate_release_report()?;
    save_release_report(&report, &release_info, &project_root)?;
    println!(
        "✓ Release report saved to: {}",
        project_root.join("release-report.md").display()
    );

    println!();
    if release_info.verification_report.passed {
        println!("✓ Release preparation completed successfully!");
        println!("✓ All artifacts are ready for publication");
    } else {
        println!("⚠ Release preparation completed with verification warnings");
        println!("⚠ Please review the verification report before publishing");
    }

    Ok(())
}

/// Save release report to a markdown file
fn save_release_report(
    report: &crate::infrastructure::release::ReleaseReport,
    release_info: &crate::infrastructure::release::ReleaseInfo,
    project_root: &Path,
) -> Result<()> {
    let mut content = String::new();

    content.push_str("# Release Report\n\n");
    content.push_str(&format!(
        "Generated: {}\n\n",
        report.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
    ));

    // Summary
    content.push_str("## Summary\n\n");
    content.push_str(&format!("- **Version**: {}\n", report.version));
    content.push_str(&format!("- **Tag**: {}\n", report.tag_name));
    content.push_str(&format!("- **Binaries**: {}\n", report.binaries_count));
    content.push_str(&format!(
        "- **Verification**: {}\n\n",
        if report.verification_passed {
            "PASSED"
        } else {
            "FAILED"
        }
    ));

    // Release Notes
    content.push_str("## Release Notes\n\n");
    content.push_str(&format!("{}\n\n", report.release_notes_summary));

    // Release Notes Details
    content.push_str("### Features\n\n");
    for feature in &release_info.release_notes.categories.features {
        content.push_str(&format!("- {}\n", feature.title));
    }
    content.push('\n');

    content.push_str("### Bug Fixes\n\n");
    for fix in &release_info.release_notes.categories.bug_fixes {
        content.push_str(&format!("- {}\n", fix.title));
    }
    content.push('\n');

    if !release_info
        .release_notes
        .categories
        .breaking_changes
        .is_empty()
    {
        content.push_str("### Breaking Changes\n\n");
        for breaking in &release_info.release_notes.categories.breaking_changes {
            content.push_str(&format!("- {}\n", breaking.title));
        }
        content.push('\n');
    }

    if !release_info
        .release_notes
        .categories
        .documentation
        .is_empty()
    {
        content.push_str("### Documentation\n\n");
        for doc in &release_info.release_notes.categories.documentation {
            content.push_str(&format!("- {}\n", doc.title));
        }
        content.push('\n');
    }

    // Artifacts
    content.push_str("## Artifacts\n\n");
    content.push_str(&format!(
        "Total binaries: {}\n\n",
        release_info.binaries.len()
    ));

    for binary in &release_info.binaries {
        content.push_str(&format!(
            "### {} {}\n\n",
            binary.target.platform_name(),
            binary.target.arch_name()
        ));
        content.push_str(&format!("- **Size**: {} bytes\n", binary.size_bytes));
        content.push_str(&format!("- **SHA256**: {}\n", binary.checksum_sha256));
        content.push_str(&format!("- **Path**: {}\n\n", binary.path.display()));
    }

    // Verification
    content.push_str("## Verification\n\n");
    content.push_str(&format!(
        "**Status**: {}\n\n",
        if report.verification_passed {
            "PASSED"
        } else {
            "FAILED"
        }
    ));
    content.push_str(&format!("**Summary**: {}\n\n", report.verification_summary));

    content.push_str("### Verification Checks\n\n");
    for check in &release_info.verification_report.checks {
        let status_symbol = match check.status {
            crate::infrastructure::release::CheckStatus::Passed => "✓",
            crate::infrastructure::release::CheckStatus::Failed => "✗",
            crate::infrastructure::release::CheckStatus::Skipped => "⊘",
        };
        content.push_str(&format!(
            "{} **{}**: {}\n",
            status_symbol, check.name, check.details
        ));
    }
    content.push('\n');

    // Next Steps
    content.push_str("## Next Steps\n\n");
    if report.verification_passed {
        content.push_str("1. Review the release notes and artifacts\n");
        content.push_str("2. Create a GitHub release with the tag and release notes\n");
        content.push_str("3. Upload the binaries to the release\n");
        content.push_str("4. Publish the release\n");
    } else {
        content.push_str("1. Review the verification report for failures\n");
        content.push_str("2. Fix the failing checks\n");
        content.push_str("3. Re-run the release preparation\n");
    }

    let report_path = project_root.join("release-report.md");
    fs::write(&report_path, content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_prepare_release_with_missing_repo() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let result = prepare_release(Some(temp_dir.path().to_path_buf()), None).await;

        // Should fail because it's not a git repository
        assert!(result.is_err());
    }

    #[test]
    fn test_save_release_report() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let report_path = temp_dir.path().join("release-report.md");

        let report = crate::infrastructure::release::ReleaseReport {
            version: "1.0.0".to_string(),
            tag_name: "v1.0.0".to_string(),
            timestamp: chrono::Utc::now(),
            release_notes_summary: "Features: 5, Bug Fixes: 3, Breaking Changes: 0".to_string(),
            binaries_count: 3,
            verification_passed: true,
            verification_summary: "All checks passed".to_string(),
        };

        let release_info = crate::infrastructure::release::ReleaseInfo {
            version: "1.0.0".to_string(),
            tag_name: "v1.0.0".to_string(),
            release_notes: crate::infrastructure::release::ReleaseNotes {
                version: "1.0.0".to_string(),
                date: chrono::Utc::now(),
                categories: crate::infrastructure::release::CommitCategories {
                    features: vec![],
                    bug_fixes: vec![],
                    breaking_changes: vec![],
                    documentation: vec![],
                    other: vec![],
                },
                markdown: "# Release 1.0.0".to_string(),
            },
            binaries: vec![],
            verification_report: crate::infrastructure::release::VerificationReport {
                timestamp: chrono::Utc::now(),
                version: "1.0.0".to_string(),
                checks: vec![],
                passed: true,
                summary: "All checks passed".to_string(),
            },
            timestamp: chrono::Utc::now(),
        };

        let result = save_release_report(&report, &release_info, &temp_dir.path().to_path_buf());
        assert!(result.is_ok());
        assert!(report_path.exists());

        let content = fs::read_to_string(&report_path).expect("Failed to read report");
        assert!(content.contains("Release Report"));
        assert!(content.contains("1.0.0"));
        assert!(content.contains("Verification"));
    }
}
