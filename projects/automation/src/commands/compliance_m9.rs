//! Legal Compliance Verification Commands for M9 Release
//!
//! Provides CLI commands for verifying legal compliance including:
//! - LICENSE file validation
//! - Copyright header scanning
//! - Dependency license compatibility checking
//! - Private reference detection and removal
//!
//! Implements Requirements M9-1.1, M9-1.2, M9-1.3, M9-1.4

use crate::infrastructure::legal::ComplianceManager;
use anyhow::Result;
use std::fs;
use std::path::PathBuf;

/// Verify legal compliance for a project
///
/// Runs all four compliance checks:
/// 1. LICENSE file verification
/// 2. Copyright header validation
/// 3. Dependency license compatibility checking
/// 4. Private reference detection
///
/// Generates a compliance report and saves it to compliance-report.md
pub async fn verify_compliance(project_root: Option<PathBuf>, license_type: String) -> Result<()> {
    let project_root = project_root.unwrap_or_else(|| PathBuf::from("."));

    println!(
        "Verifying legal compliance for project at: {}",
        project_root.display()
    );
    println!("License type: {}", license_type);
    println!();

    // Create compliance manager
    let manager = ComplianceManager::new(&project_root, &license_type)?;

    // Run all compliance checks
    println!("Running compliance checks...");
    let results = manager.verify_all()?;

    // Generate compliance report
    println!("Generating compliance report...");
    let report = manager.generate_compliance_report()?;

    // Display results
    println!();
    println!("=== Compliance Verification Results ===");
    println!();

    // License check
    println!("License File:");
    if report.license_valid {
        println!("  ✓ LICENSE file is valid");
    } else {
        println!("  ✗ LICENSE file is invalid or missing");
    }

    // Copyright headers
    println!();
    println!("Copyright Headers:");
    if report.copyright_headers_complete {
        println!("  ✓ All source files have copyright headers");
    } else {
        println!("  ✗ Some source files are missing copyright headers");
        println!(
            "    Coverage: {:.1}%",
            results.header_scan.coverage_percentage()
        );
    }

    // Dependency licenses
    println!();
    println!("Dependency Licenses:");
    if report.dependency_licenses_compatible {
        println!("  ✓ All dependencies have compatible licenses");
        println!(
            "    Compatible: {}",
            results.dependency_check.compatible_count
        );
    } else {
        println!("  ✗ Some dependencies have incompatible licenses");
        println!(
            "    Compatible: {}",
            results.dependency_check.compatible_count
        );
        println!(
            "    Incompatible: {}",
            results.dependency_check.incompatible_count
        );
    }

    // Private references
    println!();
    println!("Private References:");
    if report.private_references_removed {
        println!("  ✓ No private references detected");
    } else {
        println!(
            "  ✗ Private references detected: {}",
            results.private_refs.len()
        );
        for private_ref in &results.private_refs {
            println!(
                "    - {} (line {}): {}",
                private_ref.file.display(),
                private_ref.line,
                private_ref.pattern_type
            );
        }
    }

    // Overall compliance status
    println!();
    println!("=== Overall Status ===");
    if results.is_compliant() {
        println!("✓ Project is fully compliant");
    } else {
        println!("✗ Project has compliance issues");
    }

    // Display issues
    if !report.issues.is_empty() {
        println!();
        println!("=== Issues Found ===");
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

    // Save report to file
    let report_path = project_root.join("compliance-report.md");
    save_compliance_report(&report, &results, &report_path)?;
    println!("✓ Compliance report saved to: {}", report_path.display());

    Ok(())
}

/// Save compliance report to a markdown file
fn save_compliance_report(
    report: &crate::infrastructure::legal::ComplianceReport,
    results: &crate::infrastructure::legal::ComplianceResults,
    path: &PathBuf,
) -> Result<()> {
    let mut content = String::new();

    content.push_str("# Legal Compliance Report\n\n");
    content.push_str(&format!(
        "Generated: {}\n\n",
        report.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
    ));

    // Summary
    content.push_str("## Summary\n\n");
    content.push_str(&format!(
        "- License Valid: {}\n",
        if report.license_valid { "✓" } else { "✗" }
    ));
    content.push_str(&format!(
        "- Copyright Headers Complete: {}\n",
        if report.copyright_headers_complete {
            "✓"
        } else {
            "✗"
        }
    ));
    content.push_str(&format!(
        "- Dependency Licenses Compatible: {}\n",
        if report.dependency_licenses_compatible {
            "✓"
        } else {
            "✗"
        }
    ));
    content.push_str(&format!(
        "- Private References Removed: {}\n\n",
        if report.private_references_removed {
            "✓"
        } else {
            "✗"
        }
    ));

    // License Check
    content.push_str("## License File\n\n");
    if results.license_check.exists {
        content.push_str("- **Status**: Valid\n");
        if let Some(license_type) = results.license_check.license_type {
            content.push_str(&format!("- **Type**: {}\n", license_type.display_name()));
        }
    } else {
        content.push_str("- **Status**: Missing or Invalid\n");
        content.push_str(&format!(
            "- **Message**: {}\n",
            results.license_check.message
        ));
    }
    content.push('\n');

    // Copyright Headers
    content.push_str("## Copyright Headers\n\n");
    content.push_str(&format!(
        "- **Total Files**: {}\n",
        results.header_scan.total_files
    ));
    content.push_str(&format!(
        "- **Files with Headers**: {}\n",
        results.header_scan.files_with_headers
    ));
    content.push_str(&format!(
        "- **Coverage**: {:.1}%\n",
        results.header_scan.coverage_percentage()
    ));

    if !results.header_scan.files_without_headers.is_empty() {
        content.push_str("\n### Files Missing Headers\n\n");
        for file in &results.header_scan.files_without_headers {
            content.push_str(&format!("- {}\n", file.display()));
        }
    }

    if !results.header_scan.malformed_headers.is_empty() {
        content.push_str("\n### Files with Malformed Headers\n\n");
        for (file, reason) in &results.header_scan.malformed_headers {
            content.push_str(&format!("- {}: {}\n", file.display(), reason));
        }
    }
    content.push('\n');

    // Dependency Licenses
    content.push_str("## Dependency Licenses\n\n");
    content.push_str(&format!(
        "- **Compatible**: {}\n",
        results.dependency_check.compatible_count
    ));
    content.push_str(&format!(
        "- **Incompatible**: {}\n",
        results.dependency_check.incompatible_count
    ));

    if !results.dependency_check.incompatibilities.is_empty() {
        content.push_str("\n### Incompatible Dependencies\n\n");
        for incomp in &results.dependency_check.incompatibilities {
            content.push_str(&format!(
                "- **{}**: {} (project uses {})\n",
                incomp.dependency, incomp.dependency_license, incomp.project_license
            ));
            content.push_str(&format!("  - Reason: {}\n", incomp.reason));
        }
    }
    content.push('\n');

    // Private References
    content.push_str("## Private References\n\n");
    if results.private_refs.is_empty() {
        content.push_str("No private references detected.\n");
    } else {
        content.push_str(&format!(
            "Found {} private references:\n\n",
            results.private_refs.len()
        ));
        for private_ref in &results.private_refs {
            content.push_str(&format!(
                "- **{}** (line {})\n",
                private_ref.file.display(),
                private_ref.line
            ));
            content.push_str(&format!("  - Type: {}\n", private_ref.pattern_type));
            content.push_str(&format!("  - Content: {}\n", private_ref.content));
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
    async fn test_verify_compliance_with_missing_license() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let result =
            verify_compliance(Some(temp_dir.path().to_path_buf()), "MIT".to_string()).await;

        // Should complete without error even if compliance fails
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_verify_compliance_with_valid_license() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let license_path = temp_dir.path().join("LICENSE");
        fs::write(
            &license_path,
            "MIT License\n\nPermission is hereby granted...",
        )
        .expect("Failed to write LICENSE");

        let result =
            verify_compliance(Some(temp_dir.path().to_path_buf()), "MIT".to_string()).await;

        assert!(result.is_ok());
    }

    #[test]
    fn test_save_compliance_report() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let report_path = temp_dir.path().join("test-report.md");

        let report = crate::infrastructure::legal::ComplianceReport {
            license_valid: true,
            copyright_headers_complete: true,
            dependency_licenses_compatible: true,
            private_references_removed: true,
            issues: vec![],
            timestamp: chrono::Utc::now(),
        };

        let results = crate::infrastructure::legal::ComplianceResults {
            license_check: crate::infrastructure::legal::LicenseCheckResult {
                exists: true,
                license_type: Some(crate::infrastructure::legal::LicenseType::MIT),
                format_valid: true,
                message: "Valid".to_string(),
            },
            header_scan: crate::infrastructure::legal::HeaderScanResult {
                total_files: 10,
                files_with_headers: 10,
                files_without_headers: vec![],
                malformed_headers: vec![],
            },
            dependency_check: crate::infrastructure::legal::CompatibilityReport {
                compatible_count: 5,
                incompatible_count: 0,
                incompatibilities: vec![],
            },
            private_refs: vec![],
            timestamp: chrono::Utc::now(),
        };

        let result = save_compliance_report(&report, &results, &report_path);
        assert!(result.is_ok());
        assert!(report_path.exists());

        let content = fs::read_to_string(&report_path).expect("Failed to read report");
        assert!(content.contains("Legal Compliance Report"));
        assert!(content.contains("License File"));
        assert!(content.contains("Copyright Headers"));
    }
}
