//! M9 Release Orchestration Command
//!
//! Orchestrates the complete M9 release process by running all four phases in sequence:
//! 1. Legal compliance verification
//! 2. Documentation generation
//! 3. Website generation
//! 4. Release artifacts preparation
//!
//! Collects reports from each phase and generates a final comprehensive release report.
//!
//! Implements Requirements M9-1, M9-2, M9-3, M9-4

use anyhow::Result;
use chrono::Utc;
use std::fs;
use std::path::{Path, PathBuf};

/// M9 Release Orchestration Report
#[derive(Debug, Clone)]
pub struct M9ReleaseReport {
    pub timestamp: chrono::DateTime<Utc>,
    pub project_root: PathBuf,
    pub phase_1_compliance: PhaseReport,
    pub phase_2_documentation: PhaseReport,
    pub phase_3_website: PhaseReport,
    pub phase_4_release: PhaseReport,
    pub overall_status: ReleaseStatus,
    pub summary: String,
}

/// Status of each phase
#[derive(Debug, Clone, PartialEq)]
pub enum ReleaseStatus {
    Success,
    PartialSuccess,
    Failed,
}

/// Report for each phase
#[derive(Debug, Clone)]
pub struct PhaseReport {
    pub phase_name: String,
    pub status: ReleaseStatus,
    pub duration_ms: u128,
    pub message: String,
    pub details: Vec<String>,
}

impl PhaseReport {
    fn new(phase_name: &str) -> Self {
        Self {
            phase_name: phase_name.to_string(),
            status: ReleaseStatus::Success,
            duration_ms: 0,
            message: String::new(),
            details: Vec::new(),
        }
    }
}

/// Execute the complete M9 release process
///
/// Runs all four phases in sequence:
/// 1. Legal compliance verification
/// 2. Documentation generation
/// 3. Website generation
/// 4. Release artifacts preparation
///
/// Generates a comprehensive report and saves it to m9-release-report.md
pub async fn execute_m9_release(project_root: Option<PathBuf>) -> Result<M9ReleaseReport> {
    let project_root = project_root.unwrap_or_else(|| PathBuf::from("."));

    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║         M9 RELEASE ORCHESTRATION - FULL PIPELINE           ║");
    println!("╚════════════════════════════════════════════════════════════╝");
    println!();
    println!("Project: {}", project_root.display());
    println!("Started: {}", Utc::now().format("%Y-%m-%d %H:%M:%S UTC"));
    println!();

    let mut report = M9ReleaseReport {
        timestamp: Utc::now(),
        project_root: project_root.clone(),
        phase_1_compliance: PhaseReport::new("Legal Compliance Verification"),
        phase_2_documentation: PhaseReport::new("Documentation Generation"),
        phase_3_website: PhaseReport::new("Website Generation"),
        phase_4_release: PhaseReport::new("Release Artifacts Preparation"),
        overall_status: ReleaseStatus::Success,
        summary: String::new(),
    };

    // Phase 1: Legal Compliance Verification
    println!("═══════════════════════════════════════════════════════════");
    println!("PHASE 1: Legal Compliance Verification");
    println!("═══════════════════════════════════════════════════════════");
    println!();

    let start_time = std::time::Instant::now();
    match execute_phase_1_compliance(&project_root).await {
        Ok(details) => {
            report.phase_1_compliance.status = ReleaseStatus::Success;
            report.phase_1_compliance.message =
                "Legal compliance verification completed successfully".to_string();
            report.phase_1_compliance.details = details;
            println!("✓ Phase 1 completed successfully");
        },
        Err(e) => {
            report.phase_1_compliance.status = ReleaseStatus::Failed;
            report.phase_1_compliance.message =
                format!("Legal compliance verification failed: {}", e);
            report.overall_status = ReleaseStatus::Failed;
            println!("✗ Phase 1 failed: {}", e);
        },
    }
    report.phase_1_compliance.duration_ms = start_time.elapsed().as_millis().max(1);
    println!("Duration: {}ms", report.phase_1_compliance.duration_ms);
    println!();

    // Phase 2: Documentation Generation
    println!("═══════════════════════════════════════════════════════════");
    println!("PHASE 2: Documentation Generation");
    println!("═══════════════════════════════════════════════════════════");
    println!();

    let start_time = std::time::Instant::now();
    match execute_phase_2_documentation(&project_root).await {
        Ok(details) => {
            report.phase_2_documentation.status = ReleaseStatus::Success;
            report.phase_2_documentation.message =
                "Documentation generation completed successfully".to_string();
            report.phase_2_documentation.details = details;
            println!("✓ Phase 2 completed successfully");
        },
        Err(e) => {
            report.phase_2_documentation.status = ReleaseStatus::Failed;
            report.phase_2_documentation.message =
                format!("Documentation generation failed: {}", e);
            if report.overall_status == ReleaseStatus::Success {
                report.overall_status = ReleaseStatus::PartialSuccess;
            }
            println!("✗ Phase 2 failed: {}", e);
        },
    }
    report.phase_2_documentation.duration_ms = start_time.elapsed().as_millis().max(1);
    println!("Duration: {}ms", report.phase_2_documentation.duration_ms);
    println!();

    // Phase 3: Website Generation
    println!("═══════════════════════════════════════════════════════════");
    println!("PHASE 3: Website Generation");
    println!("═══════════════════════════════════════════════════════════");
    println!();

    let start_time = std::time::Instant::now();
    match execute_phase_3_website(&project_root).await {
        Ok(details) => {
            report.phase_3_website.status = ReleaseStatus::Success;
            report.phase_3_website.message =
                "Website generation completed successfully".to_string();
            report.phase_3_website.details = details;
            println!("✓ Phase 3 completed successfully");
        },
        Err(e) => {
            report.phase_3_website.status = ReleaseStatus::Failed;
            report.phase_3_website.message = format!("Website generation failed: {}", e);
            if report.overall_status == ReleaseStatus::Success {
                report.overall_status = ReleaseStatus::PartialSuccess;
            }
            println!("✗ Phase 3 failed: {}", e);
        },
    }
    report.phase_3_website.duration_ms = start_time.elapsed().as_millis().max(1);
    println!("Duration: {}ms", report.phase_3_website.duration_ms);
    println!();

    // Phase 4: Release Artifacts Preparation
    println!("═══════════════════════════════════════════════════════════");
    println!("PHASE 4: Release Artifacts Preparation");
    println!("═══════════════════════════════════════════════════════════");
    println!();

    let start_time = std::time::Instant::now();
    match execute_phase_4_release(&project_root).await {
        Ok(details) => {
            report.phase_4_release.status = ReleaseStatus::Success;
            report.phase_4_release.message =
                "Release artifacts preparation completed successfully".to_string();
            report.phase_4_release.details = details;
            println!("✓ Phase 4 completed successfully");
        },
        Err(e) => {
            report.phase_4_release.status = ReleaseStatus::Failed;
            report.phase_4_release.message = format!("Release artifacts preparation failed: {}", e);
            report.phase_4_release.details = vec![format!("✗ Release preparation failed: {}", e)];
            if report.overall_status == ReleaseStatus::Success {
                report.overall_status = ReleaseStatus::PartialSuccess;
            }
            println!("✗ Phase 4 failed: {}", e);
        },
    }
    report.phase_4_release.duration_ms = start_time.elapsed().as_millis().max(1);
    println!("Duration: {}ms", report.phase_4_release.duration_ms);
    println!();

    // Generate summary
    report.summary = generate_summary(&report);

    // Display final status
    println!("═══════════════════════════════════════════════════════════");
    println!("FINAL STATUS");
    println!("═══════════════════════════════════════════════════════════");
    println!();
    match report.overall_status {
        ReleaseStatus::Success => {
            println!("✓ All phases completed successfully!");
            println!("✓ Project is ready for public release");
        },
        ReleaseStatus::PartialSuccess => {
            println!("⚠ Some phases completed with issues");
            println!("⚠ Please review the report for details");
        },
        ReleaseStatus::Failed => {
            println!("✗ Release process failed");
            println!("✗ Please fix the issues and try again");
        },
    }
    println!();

    // Save report
    println!("Generating comprehensive release report...");
    save_m9_release_report(&report, &project_root)?;
    println!(
        "✓ Report saved to: {}",
        project_root.join("m9-release-report.md").display()
    );
    println!();

    Ok(report)
}

/// Execute Phase 1: Legal Compliance Verification
async fn execute_phase_1_compliance(project_root: &Path) -> Result<Vec<String>> {
    let mut details = Vec::new();

    // Call compliance verification
    match crate::commands::compliance_m9::verify_compliance(
        Some(project_root.to_path_buf()),
        "MIT".to_string(),
    )
    .await
    {
        Ok(_) => {
            details.push("✓ License file verified".to_string());
            details.push("✓ Copyright headers scanned".to_string());
            details.push("✓ Dependency licenses checked".to_string());
            details.push("✓ Private references removed".to_string());
        },
        Err(e) => {
            details.push(format!("✗ Compliance check failed: {}", e));
            return Err(e);
        },
    }

    Ok(details)
}

/// Execute Phase 2: Documentation Generation
async fn execute_phase_2_documentation(project_root: &Path) -> Result<Vec<String>> {
    let mut details = Vec::new();

    // Call documentation generation
    match crate::commands::documentation_m9::generate_documentation(
        Some(project_root.to_path_buf()),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    )
    .await
    {
        Ok(_) => {
            details.push("✓ CONTRIBUTING.md generated".to_string());
            details.push("✓ CODE_OF_CONDUCT.md generated".to_string());
            details.push("✓ CHANGELOG.md generated".to_string());
            details.push("✓ Issue and PR templates created".to_string());
        },
        Err(e) => {
            details.push(format!("✗ Documentation generation failed: {}", e));
            return Err(e);
        },
    }

    Ok(details)
}

/// Execute Phase 3: Website Generation
async fn execute_phase_3_website(project_root: &Path) -> Result<Vec<String>> {
    let mut details = Vec::new();

    // Call website generation
    match crate::commands::website_m9::generate_website(Some(project_root.to_path_buf()), None)
        .await
    {
        Ok(_) => {
            details.push("✓ Website directory structure created".to_string());
            details.push("✓ Project overview pages generated".to_string());
            details.push("✓ Installation guides created".to_string());
            details.push("✓ CLI reference documentation generated".to_string());
        },
        Err(e) => {
            details.push(format!("✗ Website generation failed: {}", e));
            return Err(e);
        },
    }

    Ok(details)
}

/// Execute Phase 4: Release Artifacts Preparation
async fn execute_phase_4_release(project_root: &Path) -> Result<Vec<String>> {
    let mut details = Vec::new();

    // Call release preparation
    match crate::commands::release_m9::prepare_release(Some(project_root.to_path_buf()), None).await
    {
        Ok(_) => {
            details.push("✓ Release tags created".to_string());
            details.push("✓ Release notes generated".to_string());
            details.push("✓ Platform-specific binaries built".to_string());
            details.push("✓ Artifacts verified".to_string());
        },
        Err(e) => {
            details.push(format!("✗ Release preparation failed: {}", e));
            return Err(e);
        },
    }

    Ok(details)
}

/// Generate summary of the release process
fn generate_summary(report: &M9ReleaseReport) -> String {
    let mut summary = String::new();

    let phase_1_status = match report.phase_1_compliance.status {
        ReleaseStatus::Success => "✓ PASSED",
        ReleaseStatus::PartialSuccess => "⚠ PARTIAL",
        ReleaseStatus::Failed => "✗ FAILED",
    };

    let phase_2_status = match report.phase_2_documentation.status {
        ReleaseStatus::Success => "✓ PASSED",
        ReleaseStatus::PartialSuccess => "⚠ PARTIAL",
        ReleaseStatus::Failed => "✗ FAILED",
    };

    let phase_3_status = match report.phase_3_website.status {
        ReleaseStatus::Success => "✓ PASSED",
        ReleaseStatus::PartialSuccess => "⚠ PARTIAL",
        ReleaseStatus::Failed => "✗ FAILED",
    };

    let phase_4_status = match report.phase_4_release.status {
        ReleaseStatus::Success => "✓ PASSED",
        ReleaseStatus::PartialSuccess => "⚠ PARTIAL",
        ReleaseStatus::Failed => "✗ FAILED",
    };

    summary.push_str(&format!(
        "Phase 1 (Legal Compliance): {} ({}ms)\n",
        phase_1_status, report.phase_1_compliance.duration_ms
    ));
    summary.push_str(&format!(
        "Phase 2 (Documentation): {} ({}ms)\n",
        phase_2_status, report.phase_2_documentation.duration_ms
    ));
    summary.push_str(&format!(
        "Phase 3 (Website): {} ({}ms)\n",
        phase_3_status, report.phase_3_website.duration_ms
    ));
    summary.push_str(&format!(
        "Phase 4 (Release): {} ({}ms)\n",
        phase_4_status, report.phase_4_release.duration_ms
    ));

    summary
}

/// Save M9 release report to markdown file
fn save_m9_release_report(report: &M9ReleaseReport, project_root: &Path) -> Result<()> {
    let mut content = String::new();

    content.push_str("# M9 Release Orchestration Report\n\n");
    content.push_str(&format!(
        "**Generated**: {}\n\n",
        report.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
    ));
    content.push_str(&format!(
        "**Project**: {}\n\n",
        report.project_root.display()
    ));

    // Overall Status
    content.push_str("## Overall Status\n\n");
    let status_text = match report.overall_status {
        ReleaseStatus::Success => "✓ SUCCESS - All phases completed successfully",
        ReleaseStatus::PartialSuccess => "⚠ PARTIAL SUCCESS - Some phases completed with issues",
        ReleaseStatus::Failed => "✗ FAILED - Release process encountered critical failures",
    };
    content.push_str(&format!("{}\n\n", status_text));

    // Phase Summary
    content.push_str("## Phase Summary\n\n");
    content.push_str(&report.summary);
    content.push('\n');

    // Phase 1: Legal Compliance
    content.push_str("## Phase 1: Legal Compliance Verification\n\n");
    content.push_str(&format!(
        "**Status**: {}\n",
        match report.phase_1_compliance.status {
            ReleaseStatus::Success => "✓ PASSED",
            ReleaseStatus::PartialSuccess => "⚠ PARTIAL",
            ReleaseStatus::Failed => "✗ FAILED",
        }
    ));
    content.push_str(&format!(
        "**Duration**: {}ms\n",
        report.phase_1_compliance.duration_ms
    ));
    content.push_str(&format!(
        "**Message**: {}\n\n",
        report.phase_1_compliance.message
    ));
    content.push_str("**Details**:\n");
    for detail in &report.phase_1_compliance.details {
        content.push_str(&format!("- {}\n", detail));
    }
    content.push('\n');

    // Phase 2: Documentation
    content.push_str("## Phase 2: Documentation Generation\n\n");
    content.push_str(&format!(
        "**Status**: {}\n",
        match report.phase_2_documentation.status {
            ReleaseStatus::Success => "✓ PASSED",
            ReleaseStatus::PartialSuccess => "⚠ PARTIAL",
            ReleaseStatus::Failed => "✗ FAILED",
        }
    ));
    content.push_str(&format!(
        "**Duration**: {}ms\n",
        report.phase_2_documentation.duration_ms
    ));
    content.push_str(&format!(
        "**Message**: {}\n\n",
        report.phase_2_documentation.message
    ));
    content.push_str("**Details**:\n");
    for detail in &report.phase_2_documentation.details {
        content.push_str(&format!("- {}\n", detail));
    }
    content.push('\n');

    // Phase 3: Website
    content.push_str("## Phase 3: Website Generation\n\n");
    content.push_str(&format!(
        "**Status**: {}\n",
        match report.phase_3_website.status {
            ReleaseStatus::Success => "✓ PASSED",
            ReleaseStatus::PartialSuccess => "⚠ PARTIAL",
            ReleaseStatus::Failed => "✗ FAILED",
        }
    ));
    content.push_str(&format!(
        "**Duration**: {}ms\n",
        report.phase_3_website.duration_ms
    ));
    content.push_str(&format!(
        "**Message**: {}\n\n",
        report.phase_3_website.message
    ));
    content.push_str("**Details**:\n");
    for detail in &report.phase_3_website.details {
        content.push_str(&format!("- {}\n", detail));
    }
    content.push('\n');

    // Phase 4: Release
    content.push_str("## Phase 4: Release Artifacts Preparation\n\n");
    content.push_str(&format!(
        "**Status**: {}\n",
        match report.phase_4_release.status {
            ReleaseStatus::Success => "✓ PASSED",
            ReleaseStatus::PartialSuccess => "⚠ PARTIAL",
            ReleaseStatus::Failed => "✗ FAILED",
        }
    ));
    content.push_str(&format!(
        "**Duration**: {}ms\n",
        report.phase_4_release.duration_ms
    ));
    content.push_str(&format!(
        "**Message**: {}\n\n",
        report.phase_4_release.message
    ));
    content.push_str("**Details**:\n");
    for detail in &report.phase_4_release.details {
        content.push_str(&format!("- {}\n", detail));
    }
    content.push('\n');

    // Next Steps
    content.push_str("## Next Steps\n\n");
    match report.overall_status {
        ReleaseStatus::Success => {
            content.push_str("1. Review all generated documentation and artifacts\n");
            content.push_str("2. Verify the website is accessible and complete\n");
            content.push_str("3. Test the release binaries on all supported platforms\n");
            content.push_str("4. Create a GitHub release with the generated artifacts\n");
            content.push_str("5. Publish the release to package registries\n");
            content.push_str("6. Announce the release to the community\n");
        },
        ReleaseStatus::PartialSuccess => {
            content.push_str("1. Review the failed phases in the report above\n");
            content.push_str("2. Fix the issues identified in each phase\n");
            content.push_str("3. Re-run the M9 release orchestration\n");
            content.push_str("4. Verify all phases pass before proceeding to publication\n");
        },
        ReleaseStatus::Failed => {
            content.push_str("1. Review the critical failures in the report above\n");
            content.push_str("2. Address the root causes of the failures\n");
            content.push_str("3. Ensure all prerequisites are met\n");
            content.push_str("4. Re-run the M9 release orchestration\n");
        },
    }

    let report_path = project_root.join("m9-release-report.md");
    fs::write(&report_path, content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_phase_report_creation() {
        let report = PhaseReport::new("Test Phase");
        assert_eq!(report.phase_name, "Test Phase");
        assert_eq!(report.status, ReleaseStatus::Success);
        assert_eq!(report.duration_ms, 0);
    }

    #[test]
    fn test_release_status_display() {
        assert_eq!(
            match ReleaseStatus::Success {
                ReleaseStatus::Success => "success",
                _ => "other",
            },
            "success"
        );
    }

    #[test]
    fn test_summary_generation() {
        let report = M9ReleaseReport {
            timestamp: Utc::now(),
            project_root: PathBuf::from("."),
            phase_1_compliance: PhaseReport::new("Phase 1"),
            phase_2_documentation: PhaseReport::new("Phase 2"),
            phase_3_website: PhaseReport::new("Phase 3"),
            phase_4_release: PhaseReport::new("Phase 4"),
            overall_status: ReleaseStatus::Success,
            summary: String::new(),
        };

        let summary = generate_summary(&report);
        assert!(summary.contains("Phase 1"));
        assert!(summary.contains("Phase 2"));
        assert!(summary.contains("Phase 3"));
        assert!(summary.contains("Phase 4"));
    }
}
