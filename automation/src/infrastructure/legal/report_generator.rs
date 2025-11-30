use crate::infrastructure::legal::error::LegalResult;
use crate::infrastructure::legal::traits::ReportGenerator;
use crate::infrastructure::legal::types::*;

/// Implementation of the report generator
pub struct ReportGeneratorImpl;

impl ReportGeneratorImpl {
    /// Create a new report generator
    pub fn new() -> Self {
        ReportGeneratorImpl
    }

    /// Format a section header
    fn format_header(title: &str) -> String {
        format!("\n{}\n{}\n", title, "=".repeat(title.len()))
    }

    /// Format a subsection header
    fn format_subheader(title: &str) -> String {
        format!("\n{}\n{}\n", title, "-".repeat(title.len()))
    }

    /// Generate recommendations based on compliance results
    fn generate_recommendations(results: &ComplianceResults) -> Vec<String> {
        let mut recommendations = Vec::new();

        // License check recommendations
        if !results.license_check.exists {
            recommendations.push(
                "1. Create a LICENSE file in the project root with the appropriate open-source license text.".to_string()
            );
        } else if !results.license_check.format_valid {
            recommendations.push(
                "1. Ensure the LICENSE file is in plain text or markdown format (no binary encoding).".to_string()
            );
        } else if results.license_check.license_type.is_none() {
            recommendations.push(
                "1. Update the LICENSE file to contain a recognized open-source license (MIT, Apache 2.0, GPL, BSD, etc.).".to_string()
            );
        }

        // Header validation recommendations
        if !results.header_scan.files_without_headers.is_empty() {
            recommendations.push(format!(
                "2. Add copyright headers to {} source file(s) that are missing them.",
                results.header_scan.files_without_headers.len()
            ));
        }

        if !results.header_scan.malformed_headers.is_empty() {
            recommendations.push(format!(
                "3. Fix {} malformed copyright header(s) to match the standard format.",
                results.header_scan.malformed_headers.len()
            ));
        }

        // Dependency compatibility recommendations
        if results.dependency_check.incompatible_count > 0 {
            recommendations.push(format!(
                "4. Resolve {} license incompatibility/incompatibilities with dependencies.",
                results.dependency_check.incompatible_count
            ));
        }

        // Private reference recommendations
        if !results.private_refs.is_empty() {
            recommendations.push(format!(
                "5. Remove or replace {} private reference(s) found in the codebase.",
                results.private_refs.len()
            ));
        }

        recommendations
    }
}

impl Default for ReportGeneratorImpl {
    fn default() -> Self {
        Self::new()
    }
}

impl ReportGenerator for ReportGeneratorImpl {
    fn generate_report(&self, results: &ComplianceResults) -> LegalResult<String> {
        let mut report = String::new();

        // Title
        report.push_str("LEGAL COMPLIANCE REPORT\n");
        report.push_str("=======================\n");

        // Timestamp
        report.push_str(&format!(
            "Generated: {}\n",
            results.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
        ));

        // Overall Status
        report.push_str(&Self::format_header("OVERALL STATUS"));
        if results.is_compliant() {
            report.push_str("✓ COMPLIANT - All legal compliance checks passed.\n");
        } else {
            report.push_str("✗ NON-COMPLIANT - Issues found that require attention.\n");
        }

        // Summary Statistics
        report.push_str(&Self::format_header("SUMMARY"));
        report.push_str(&format!(
            "License File: {}\n",
            if results.license_check.exists {
                "✓ Present"
            } else {
                "✗ Missing"
            }
        ));
        report.push_str(&format!(
            "Copyright Headers: {:.1}% coverage ({}/{})\n",
            results.header_scan.coverage_percentage(),
            results.header_scan.files_with_headers,
            results.header_scan.total_files
        ));
        report.push_str(&format!(
            "Dependency Licenses: {} compatible, {} incompatible\n",
            results.dependency_check.compatible_count, results.dependency_check.incompatible_count
        ));
        report.push_str(&format!(
            "Private References: {} detected\n",
            results.private_refs.len()
        ));

        // License Check Details
        report.push_str(&Self::format_header("LICENSE FILE VERIFICATION"));
        if results.license_check.exists {
            report.push_str("✓ LICENSE file exists at project root\n");
            if results.license_check.format_valid {
                report.push_str("✓ File format is valid (plain text or markdown)\n");
            } else {
                report.push_str("✗ File format is invalid (must be plain text or markdown)\n");
            }
            if let Some(license_type) = results.license_check.license_type {
                report.push_str(&format!(
                    "✓ Identified license: {}\n",
                    license_type.display_name()
                ));
            } else {
                report.push_str("✗ Could not identify a recognized open-source license\n");
            }
        } else {
            report.push_str("✗ LICENSE file not found at project root\n");
        }
        report.push_str(&format!("  Details: {}\n", results.license_check.message));

        // Header Validation Details
        report.push_str(&Self::format_header("COPYRIGHT HEADER VALIDATION"));
        report.push_str(&format!(
            "Total source files scanned: {}\n",
            results.header_scan.total_files
        ));
        report.push_str(&format!(
            "Files with valid headers: {} ({:.1}%)\n",
            results.header_scan.files_with_headers,
            results.header_scan.coverage_percentage()
        ));

        if !results.header_scan.files_without_headers.is_empty() {
            report.push_str(&Self::format_subheader("Files Missing Headers"));
            for file in &results.header_scan.files_without_headers {
                report.push_str(&format!("  - {}\n", file.display()));
            }
        }

        if !results.header_scan.malformed_headers.is_empty() {
            report.push_str(&Self::format_subheader("Malformed Headers"));
            for (file, issue) in &results.header_scan.malformed_headers {
                report.push_str(&format!("  - {}: {}\n", file.display(), issue));
            }
        }

        // Dependency License Compatibility Details
        report.push_str(&Self::format_header("DEPENDENCY LICENSE COMPATIBILITY"));
        report.push_str(&format!(
            "Compatible dependencies: {}\n",
            results.dependency_check.compatible_count
        ));
        report.push_str(&format!(
            "Incompatible dependencies: {}\n",
            results.dependency_check.incompatible_count
        ));

        if !results.dependency_check.incompatibilities.is_empty() {
            report.push_str(&Self::format_subheader("Incompatibilities Found"));
            for incomp in &results.dependency_check.incompatibilities {
                report.push_str(&format!(
                    "  - {}: {} license\n",
                    incomp.dependency, incomp.dependency_license
                ));
                report.push_str(&format!("    Reason: {}\n", incomp.reason));
            }
        }

        // Private Reference Detection Details
        report.push_str(&Self::format_header("PRIVATE REFERENCE DETECTION"));
        if results.private_refs.is_empty() {
            report.push_str("✓ No private references detected\n");
        } else {
            report.push_str(&format!(
                "✗ {} private reference(s) detected:\n",
                results.private_refs.len()
            ));
            for private_ref in &results.private_refs {
                report.push_str(&format!(
                    "  - {} (line {}): [{}]\n",
                    private_ref.file.display(),
                    private_ref.line,
                    private_ref.pattern_type
                ));
                report.push_str(&format!("    Content: {}\n", private_ref.content));
            }
        }

        // Recommendations
        let recommendations = Self::generate_recommendations(results);
        if !recommendations.is_empty() {
            report.push_str(&Self::format_header("RECOMMENDATIONS"));
            for rec in recommendations {
                report.push_str(&format!("{}\n", rec));
            }
        }

        // Footer
        report.push('\n');
        report.push_str("For more information on legal compliance, see the documentation.\n");

        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use std::path::PathBuf;

    #[test]
    fn test_report_generator_creation() {
        let generator = ReportGeneratorImpl::new();
        let default_generator = ReportGeneratorImpl::default();
        // Both should be created successfully
        let _ = generator;
        let _ = default_generator;
    }

    #[test]
    fn test_generate_compliant_report() {
        let generator = ReportGeneratorImpl::new();
        let results = ComplianceResults {
            license_check: LicenseCheckResult {
                exists: true,
                license_type: Some(LicenseType::MIT),
                format_valid: true,
                message: "License file is valid".to_string(),
            },
            header_scan: HeaderScanResult {
                total_files: 10,
                files_with_headers: 10,
                files_without_headers: vec![],
                malformed_headers: vec![],
            },
            dependency_check: CompatibilityReport {
                compatible_count: 5,
                incompatible_count: 0,
                incompatibilities: vec![],
            },
            private_refs: vec![],
            timestamp: Utc::now(),
        };

        let report = generator.generate_report(&results).unwrap();
        assert!(report.contains("COMPLIANT"));
        assert!(report.contains("MIT"));
        assert!(report.contains("100.0%"));
    }

    #[test]
    fn test_generate_non_compliant_report() {
        let generator = ReportGeneratorImpl::new();
        let results = ComplianceResults {
            license_check: LicenseCheckResult {
                exists: false,
                license_type: None,
                format_valid: false,
                message: "License file not found".to_string(),
            },
            header_scan: HeaderScanResult {
                total_files: 10,
                files_with_headers: 5,
                files_without_headers: vec![PathBuf::from("src/main.rs")],
                malformed_headers: vec![(PathBuf::from("src/lib.rs"), "Missing year".to_string())],
            },
            dependency_check: CompatibilityReport {
                compatible_count: 3,
                incompatible_count: 2,
                incompatibilities: vec![IncompatibilityDetail {
                    dependency: "some-lib".to_string(),
                    dependency_license: "GPL".to_string(),
                    project_license: "MIT".to_string(),
                    reason: "GPL is incompatible with MIT".to_string(),
                }],
            },
            private_refs: vec![PrivateReference {
                file: PathBuf::from("src/config.rs"),
                line: 42,
                pattern_type: "internal_url".to_string(),
                content: "internal.company.com".to_string(),
            }],
            timestamp: Utc::now(),
        };

        let report = generator.generate_report(&results).unwrap();
        assert!(report.contains("NON-COMPLIANT"));
        assert!(report.contains("Missing"));
        assert!(report.contains("50.0%"));
        assert!(report.contains("GPL"));
        assert!(report.contains("internal.company.com"));
        assert!(report.contains("RECOMMENDATIONS"));
    }

    #[test]
    fn test_report_contains_all_sections() {
        let generator = ReportGeneratorImpl::new();
        let results = ComplianceResults {
            license_check: LicenseCheckResult {
                exists: true,
                license_type: Some(LicenseType::Apache2),
                format_valid: true,
                message: "Valid".to_string(),
            },
            header_scan: HeaderScanResult {
                total_files: 5,
                files_with_headers: 5,
                files_without_headers: vec![],
                malformed_headers: vec![],
            },
            dependency_check: CompatibilityReport {
                compatible_count: 3,
                incompatible_count: 0,
                incompatibilities: vec![],
            },
            private_refs: vec![],
            timestamp: Utc::now(),
        };

        let report = generator.generate_report(&results).unwrap();
        assert!(report.contains("LEGAL COMPLIANCE REPORT"));
        assert!(report.contains("OVERALL STATUS"));
        assert!(report.contains("SUMMARY"));
        assert!(report.contains("LICENSE FILE VERIFICATION"));
        assert!(report.contains("COPYRIGHT HEADER VALIDATION"));
        assert!(report.contains("DEPENDENCY LICENSE COMPATIBILITY"));
        assert!(report.contains("PRIVATE REFERENCE DETECTION"));
    }

    #[test]
    fn test_format_header() {
        let header = ReportGeneratorImpl::format_header("Test Header");
        assert!(header.contains("Test Header"));
        assert!(header.contains("="));
    }

    #[test]
    fn test_format_subheader() {
        let subheader = ReportGeneratorImpl::format_subheader("Test Subheader");
        assert!(subheader.contains("Test Subheader"));
        assert!(subheader.contains("-"));
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use chrono::Utc;
    use std::path::PathBuf;

    /// **Feature: f29-legal, Property 5: Report Accuracy**
    /// **Validates: Requirements F29-1.4, F29-2.4, F29-3.4, F29-4.4**
    ///
    /// For any compliance check execution, the generated report SHALL accurately
    /// reflect the results of all four checks and provide actionable recommendations.
    #[test]
    fn property_report_accuracy_reflects_all_checks() {
        let generator = ReportGeneratorImpl::new();

        // Test case 1: All checks pass
        let results_pass = ComplianceResults {
            license_check: LicenseCheckResult {
                exists: true,
                license_type: Some(LicenseType::MIT),
                format_valid: true,
                message: "Valid".to_string(),
            },
            header_scan: HeaderScanResult {
                total_files: 5,
                files_with_headers: 5,
                files_without_headers: vec![],
                malformed_headers: vec![],
            },
            dependency_check: CompatibilityReport {
                compatible_count: 3,
                incompatible_count: 0,
                incompatibilities: vec![],
            },
            private_refs: vec![],
            timestamp: Utc::now(),
        };

        let report = generator.generate_report(&results_pass).unwrap();
        assert!(report.contains("COMPLIANT"));
        assert!(report.contains("MIT"));
        assert!(report.contains("100.0%"));
        assert!(report.contains("3 compatible"));
        assert!(report.contains("0 detected"));

        // Test case 2: License check fails
        let results_license_fail = ComplianceResults {
            license_check: LicenseCheckResult {
                exists: false,
                license_type: None,
                format_valid: false,
                message: "Missing".to_string(),
            },
            header_scan: HeaderScanResult {
                total_files: 5,
                files_with_headers: 5,
                files_without_headers: vec![],
                malformed_headers: vec![],
            },
            dependency_check: CompatibilityReport {
                compatible_count: 3,
                incompatible_count: 0,
                incompatibilities: vec![],
            },
            private_refs: vec![],
            timestamp: Utc::now(),
        };

        let report = generator.generate_report(&results_license_fail).unwrap();
        assert!(report.contains("NON-COMPLIANT"));
        assert!(report.contains("Missing"));

        // Test case 3: Header check fails
        let results_header_fail = ComplianceResults {
            license_check: LicenseCheckResult {
                exists: true,
                license_type: Some(LicenseType::Apache2),
                format_valid: true,
                message: "Valid".to_string(),
            },
            header_scan: HeaderScanResult {
                total_files: 10,
                files_with_headers: 5,
                files_without_headers: vec![PathBuf::from("src/main.rs")],
                malformed_headers: vec![],
            },
            dependency_check: CompatibilityReport {
                compatible_count: 3,
                incompatible_count: 0,
                incompatibilities: vec![],
            },
            private_refs: vec![],
            timestamp: Utc::now(),
        };

        let report = generator.generate_report(&results_header_fail).unwrap();
        assert!(report.contains("50.0%"));
        assert!(report.contains("Files Missing Headers"));

        // Test case 4: Dependency check fails
        let results_dep_fail = ComplianceResults {
            license_check: LicenseCheckResult {
                exists: true,
                license_type: Some(LicenseType::MIT),
                format_valid: true,
                message: "Valid".to_string(),
            },
            header_scan: HeaderScanResult {
                total_files: 5,
                files_with_headers: 5,
                files_without_headers: vec![],
                malformed_headers: vec![],
            },
            dependency_check: CompatibilityReport {
                compatible_count: 2,
                incompatible_count: 1,
                incompatibilities: vec![IncompatibilityDetail {
                    dependency: "gpl-lib".to_string(),
                    dependency_license: "GPL".to_string(),
                    project_license: "MIT".to_string(),
                    reason: "Incompatible".to_string(),
                }],
            },
            private_refs: vec![],
            timestamp: Utc::now(),
        };

        let report = generator.generate_report(&results_dep_fail).unwrap();
        assert!(report.contains("2 compatible"));
        assert!(report.contains("1 incompatible"));
        assert!(report.contains("gpl-lib"));

        // Test case 5: Private refs detected
        let results_private_fail = ComplianceResults {
            license_check: LicenseCheckResult {
                exists: true,
                license_type: Some(LicenseType::MIT),
                format_valid: true,
                message: "Valid".to_string(),
            },
            header_scan: HeaderScanResult {
                total_files: 5,
                files_with_headers: 5,
                files_without_headers: vec![],
                malformed_headers: vec![],
            },
            dependency_check: CompatibilityReport {
                compatible_count: 3,
                incompatible_count: 0,
                incompatibilities: vec![],
            },
            private_refs: vec![PrivateReference {
                file: PathBuf::from("config.rs"),
                line: 10,
                pattern_type: "internal_url".to_string(),
                content: "internal.example.com".to_string(),
            }],
            timestamp: Utc::now(),
        };

        let report = generator.generate_report(&results_private_fail).unwrap();
        assert!(report.contains("1 detected"));
        assert!(report.contains("internal.example.com"));
    }

    /// **Feature: f29-legal, Property 5: Report Accuracy**
    /// **Validates: Requirements F29-1.4, F29-2.4, F29-3.4, F29-4.4**
    ///
    /// For any compliance results, the generated report SHALL include
    /// appropriate recommendations based on the findings.
    #[test]
    fn property_report_includes_recommendations() {
        let generator = ReportGeneratorImpl::new();

        // Test case 1: No issues - no recommendations
        let results_compliant = ComplianceResults {
            license_check: LicenseCheckResult {
                exists: true,
                license_type: Some(LicenseType::MIT),
                format_valid: true,
                message: "Valid".to_string(),
            },
            header_scan: HeaderScanResult {
                total_files: 5,
                files_with_headers: 5,
                files_without_headers: vec![],
                malformed_headers: vec![],
            },
            dependency_check: CompatibilityReport {
                compatible_count: 3,
                incompatible_count: 0,
                incompatibilities: vec![],
            },
            private_refs: vec![],
            timestamp: Utc::now(),
        };

        let report = generator.generate_report(&results_compliant).unwrap();
        // Compliant report should not have recommendations section or minimal recommendations
        let has_recommendations = report.contains("RECOMMENDATIONS");
        // If recommendations exist, they should be minimal for compliant projects
        if has_recommendations {
            assert!(!report.contains("Create a LICENSE file"));
        }

        // Test case 2: Multiple issues - multiple recommendations
        let results_issues = ComplianceResults {
            license_check: LicenseCheckResult {
                exists: false,
                license_type: None,
                format_valid: false,
                message: "Missing".to_string(),
            },
            header_scan: HeaderScanResult {
                total_files: 10,
                files_with_headers: 5,
                files_without_headers: vec![PathBuf::from("src/main.rs")],
                malformed_headers: vec![(PathBuf::from("src/lib.rs"), "Bad format".to_string())],
            },
            dependency_check: CompatibilityReport {
                compatible_count: 1,
                incompatible_count: 2,
                incompatibilities: vec![
                    IncompatibilityDetail {
                        dependency: "lib1".to_string(),
                        dependency_license: "GPL".to_string(),
                        project_license: "MIT".to_string(),
                        reason: "Incompatible".to_string(),
                    },
                    IncompatibilityDetail {
                        dependency: "lib2".to_string(),
                        dependency_license: "AGPL".to_string(),
                        project_license: "MIT".to_string(),
                        reason: "Incompatible".to_string(),
                    },
                ],
            },
            private_refs: vec![PrivateReference {
                file: PathBuf::from("config.rs"),
                line: 10,
                pattern_type: "internal_url".to_string(),
                content: "internal.example.com".to_string(),
            }],
            timestamp: Utc::now(),
        };

        let report = generator.generate_report(&results_issues).unwrap();
        assert!(report.contains("RECOMMENDATIONS"));
        assert!(report.contains("Create a LICENSE file"));
        assert!(report.contains("Add copyright headers"));
        assert!(report.contains("Fix"));
        assert!(report.contains("malformed"));
        assert!(report.contains("Resolve"));
        assert!(report.contains("incompatibility"));
        assert!(report.contains("Remove or replace"));
        assert!(report.contains("private reference"));
    }

    /// **Feature: f29-legal, Property 5: Report Accuracy**
    /// **Validates: Requirements F29-1.4, F29-2.4, F29-3.4, F29-4.4**
    ///
    /// For any compliance results, the generated report SHALL be
    /// well-formatted and human-readable.
    #[test]
    fn property_report_is_well_formatted() {
        let generator = ReportGeneratorImpl::new();

        let results = ComplianceResults {
            license_check: LicenseCheckResult {
                exists: true,
                license_type: Some(LicenseType::GPL3),
                format_valid: true,
                message: "Valid GPL3 license".to_string(),
            },
            header_scan: HeaderScanResult {
                total_files: 20,
                files_with_headers: 18,
                files_without_headers: vec![
                    PathBuf::from("src/test.rs"),
                    PathBuf::from("src/util.rs"),
                ],
                malformed_headers: vec![],
            },
            dependency_check: CompatibilityReport {
                compatible_count: 5,
                incompatible_count: 0,
                incompatibilities: vec![],
            },
            private_refs: vec![],
            timestamp: Utc::now(),
        };

        let report = generator.generate_report(&results).unwrap();

        // Check for proper structure
        assert!(report.contains("LEGAL COMPLIANCE REPORT"));
        assert!(report.contains("Generated:"));
        assert!(report.contains("OVERALL STATUS"));
        assert!(report.contains("SUMMARY"));
        assert!(report.contains("LICENSE FILE VERIFICATION"));
        assert!(report.contains("COPYRIGHT HEADER VALIDATION"));
        assert!(report.contains("DEPENDENCY LICENSE COMPATIBILITY"));
        assert!(report.contains("PRIVATE REFERENCE DETECTION"));

        // Check for proper formatting
        assert!(report.contains("="));
        assert!(report.contains("-"));
        assert!(report.contains("✓") || report.contains("✗"));

        // Check for readability
        assert!(report.len() > 500); // Report should have substantial content
        assert!(report.lines().count() > 20); // Report should have multiple lines
    }
}
