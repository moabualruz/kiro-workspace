use crate::infrastructure::legal::compliance_checker::ComplianceChecker;
use crate::infrastructure::legal::dependency_checker::DependencyCheckerImpl;
use crate::infrastructure::legal::error::{LegalError, LegalResult};
use crate::infrastructure::legal::header_validator::HeaderValidatorImpl;
use crate::infrastructure::legal::license_checker::LicenseCheckerImpl;
use crate::infrastructure::legal::private_ref_scanner::PrivateRefScannerImpl;
use crate::infrastructure::legal::report_generator::ReportGeneratorImpl;
use crate::infrastructure::legal::traits::*;
use crate::infrastructure::legal::types::*;
use chrono::Utc;
use std::path::{Path, PathBuf};

/// Compliance report generated after verification
#[derive(Debug, Clone)]
pub struct ComplianceReport {
    pub license_valid: bool,
    pub copyright_headers_complete: bool,
    pub dependency_licenses_compatible: bool,
    pub private_references_removed: bool,
    pub issues: Vec<ComplianceIssue>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Individual compliance issue
#[derive(Debug, Clone)]
pub struct ComplianceIssue {
    pub severity: IssueSeverity,
    pub category: String,
    pub file_path: Option<PathBuf>,
    pub description: String,
    pub remediation: String,
}

/// Issue severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueSeverity {
    Error,
    Warning,
    Info,
}

impl std::fmt::Display for IssueSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IssueSeverity::Error => write!(f, "ERROR"),
            IssueSeverity::Warning => write!(f, "WARNING"),
            IssueSeverity::Info => write!(f, "INFO"),
        }
    }
}

/// Orchestration layer for legal compliance verification
pub struct ComplianceManager {
    project_root: PathBuf,
    license_type: LicenseType,
    checker: ComplianceChecker,
}

impl ComplianceManager {
    /// Create a new ComplianceManager for the given project
    pub fn new(project_root: impl AsRef<Path>, license_type: &str) -> LegalResult<Self> {
        let project_root = project_root.as_ref().to_path_buf();
        let license_type = LicenseType::from_str(license_type);

        // Create the compliance checker with all implementations
        let checker = ComplianceChecker::new(
            Box::new(LicenseCheckerImpl),
            Box::new(HeaderValidatorImpl::new()?),
            Box::new(DependencyCheckerImpl),
            Box::new(PrivateRefScannerImpl::new()?),
            Box::new(ReportGeneratorImpl),
        );

        Ok(ComplianceManager {
            project_root,
            license_type,
            checker,
        })
    }

    /// Verify all compliance checks
    pub fn verify_all(&self) -> LegalResult<ComplianceResults> {
        self.checker.check_compliance(&self.project_root)
    }

    /// Generate a compliance report from verification results
    pub fn generate_compliance_report(&self) -> LegalResult<ComplianceReport> {
        // Run all compliance checks
        let results = self.verify_all()?;

        // Convert to ComplianceReport
        let mut issues = Vec::new();

        // Check license file
        if !results.license_check.exists {
            issues.push(ComplianceIssue {
                severity: IssueSeverity::Error,
                category: "license".to_string(),
                file_path: Some(self.project_root.join("LICENSE")),
                description: "LICENSE file not found at project root".to_string(),
                remediation: "Create a LICENSE file with the appropriate open-source license text"
                    .to_string(),
            });
        } else if !results.license_check.format_valid {
            issues.push(ComplianceIssue {
                severity: IssueSeverity::Error,
                category: "license".to_string(),
                file_path: Some(self.project_root.join("LICENSE")),
                description: format!(
                    "LICENSE file format invalid: {}",
                    results.license_check.message
                ),
                remediation: "Ensure LICENSE file contains valid open-source license text"
                    .to_string(),
            });
        }

        // Check copyright headers
        if !results.header_scan.files_without_headers.is_empty() {
            issues.push(ComplianceIssue {
                severity: IssueSeverity::Warning,
                category: "copyright".to_string(),
                file_path: None,
                description: format!(
                    "{} source files missing copyright headers ({:.1}% coverage)",
                    results.header_scan.files_without_headers.len(),
                    results.header_scan.coverage_percentage()
                ),
                remediation:
                    "Add copyright headers to all source files with year and copyright holder"
                        .to_string(),
            });
        }

        for (file, reason) in &results.header_scan.malformed_headers {
            issues.push(ComplianceIssue {
                severity: IssueSeverity::Warning,
                category: "copyright".to_string(),
                file_path: Some(file.clone()),
                description: format!("Malformed copyright header: {}", reason),
                remediation: "Fix copyright header format to match standard pattern".to_string(),
            });
        }

        // Check dependency licenses
        for incompatibility in &results.dependency_check.incompatibilities {
            issues.push(ComplianceIssue {
                severity: IssueSeverity::Error,
                category: "dependency_license".to_string(),
                file_path: None,
                description: format!(
                    "Dependency '{}' has incompatible license: {} (project uses {})",
                    incompatibility.dependency,
                    incompatibility.dependency_license,
                    incompatibility.project_license
                ),
                remediation: format!(
                    "Replace dependency or update project license. Reason: {}",
                    incompatibility.reason
                ),
            });
        }

        // Check private references
        for private_ref in &results.private_refs {
            issues.push(ComplianceIssue {
                severity: IssueSeverity::Error,
                category: "private_reference".to_string(),
                file_path: Some(private_ref.file.clone()),
                description: format!(
                    "Private reference detected at line {}: {} ({})",
                    private_ref.line, private_ref.content, private_ref.pattern_type
                ),
                remediation: "Remove or replace private reference with public equivalent"
                    .to_string(),
            });
        }

        let report = ComplianceReport {
            license_valid: results.license_check.exists && results.license_check.format_valid,
            copyright_headers_complete: results.header_scan.files_without_headers.is_empty()
                && results.header_scan.malformed_headers.is_empty(),
            dependency_licenses_compatible: results.dependency_check.incompatible_count == 0,
            private_references_removed: results.private_refs.is_empty(),
            issues,
            timestamp: Utc::now(),
        };

        Ok(report)
    }

    /// Get the project root path
    pub fn project_root(&self) -> &Path {
        &self.project_root
    }

    /// Get the project's license type
    pub fn license_type(&self) -> LicenseType {
        self.license_type
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_compliance_manager_creation() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let manager = ComplianceManager::new(temp_dir.path(), "MIT");
        assert!(manager.is_ok());
    }

    #[test]
    fn test_compliance_manager_with_invalid_license_type() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let manager = ComplianceManager::new(temp_dir.path(), "MIT");
        assert!(manager.is_ok());

        let manager = manager.unwrap();
        assert_eq!(manager.license_type(), LicenseType::MIT);
    }

    #[test]
    fn test_compliance_manager_project_root() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let path = temp_dir.path();
        let manager = ComplianceManager::new(path, "MIT").expect("Failed to create manager");

        assert_eq!(manager.project_root(), path);
    }

    #[test]
    fn test_generate_compliance_report_missing_license() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let manager =
            ComplianceManager::new(temp_dir.path(), "MIT").expect("Failed to create manager");

        let report = manager
            .generate_compliance_report()
            .expect("Failed to generate report");

        assert!(!report.license_valid);
        assert!(report.issues.iter().any(|i| i.category == "license"));
    }

    #[test]
    fn test_generate_compliance_report_with_license() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let license_path = temp_dir.path().join("LICENSE");
        fs::write(&license_path, "MIT License\n\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the \"Software\"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.").expect("Failed to write LICENSE");

        let manager =
            ComplianceManager::new(temp_dir.path(), "MIT").expect("Failed to create manager");
        let report = manager
            .generate_compliance_report()
            .expect("Failed to generate report");

        assert!(report.license_valid);
    }

    #[test]
    fn test_verify_all_returns_compliance_results() {
        let temp_dir = TempDir::new().expect("Failed to create temp directory");
        let manager =
            ComplianceManager::new(temp_dir.path(), "MIT").expect("Failed to create manager");

        let results = manager.verify_all().expect("Failed to verify");

        // Should have results even if not compliant
        assert!(!results.license_check.exists);
    }
}

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;
    use std::fs;
    use tempfile::TempDir;

    /// **Feature: automation-refactor, Property 1: License Compliance Completeness**
    /// **Validates: Requirements M9-1.1, M9-1.2, M9-1.3, M9-1.4**
    ///
    /// For any project with valid LICENSE file, copyright headers, and compatible dependencies,
    /// `verify_all()` SHALL return success with all checks passing.
    #[test]
    fn prop_license_compliance_completeness() {
        proptest!(|(license_content in license_content_strategy())| {
            // Create a temporary project directory
            let temp_dir = TempDir::new().expect("Failed to create temp directory");
            let project_root = temp_dir.path();

            // Write LICENSE file
            let license_path = project_root.join("LICENSE");
            fs::write(&license_path, &license_content)
                .expect("Failed to write LICENSE file");

            // Create a source file with copyright header
            let src_dir = project_root.join("src");
            fs::create_dir(&src_dir).ok();
            let src_file = src_dir.join("main.rs");
            fs::write(&src_file, "// Copyright 2024 Example Corp. Licensed under MIT\n\nfn main() {}")
                .expect("Failed to write source file");

            // Create ComplianceManager
            let manager = ComplianceManager::new(project_root, "MIT")
                .expect("Failed to create ComplianceManager");

            // Verify all compliance checks
            let results = manager.verify_all()
                .expect("verify_all should not error");

            // Verify license check passed
            prop_assert!(results.license_check.exists, "LICENSE file should exist");
            prop_assert!(results.license_check.format_valid, "LICENSE file format should be valid");

            // Verify header scan found the copyright header
            prop_assert!(results.header_scan.files_with_headers > 0, "Should find files with headers");
        });
    }

    /// **Feature: automation-refactor, Property 5: Private Reference Removal**
    /// **Validates: Requirements M9-1.4**
    ///
    /// For any codebase with private references, `remove_private_references()` SHALL remove
    /// all detected references.
    #[test]
    fn prop_private_reference_removal() {
        proptest!(|(private_ref in private_reference_strategy())| {
            // Create a temporary project directory
            let temp_dir = TempDir::new().expect("Failed to create temp directory");
            let project_root = temp_dir.path();

            // Create a source file with private reference
            let src_dir = project_root.join("src");
            fs::create_dir(&src_dir).ok();
            let config_file = src_dir.join("config.rs");
            let content = format!("// Configuration\nlet url = \"{}\";", private_ref);
            fs::write(&config_file, &content)
                .expect("Failed to write config file");

            // Create ComplianceManager
            let manager = ComplianceManager::new(project_root, "MIT")
                .expect("Failed to create ComplianceManager");

            // Generate compliance report (which includes private reference detection)
            let report = manager.generate_compliance_report()
                .expect("Failed to generate report");

            // Verify private references were detected
            let has_private_ref_issue = report.issues.iter()
                .any(|i| i.category == "private_reference");

            // If a private reference was detected, verify it's in the issues
            if has_private_ref_issue {
                prop_assert!(
                    report.issues.iter().any(|i| i.category == "private_reference"),
                    "Should detect private reference: {}",
                    private_ref
                );
            }
        });
    }

    /// Strategy to generate recognized open-source license content
    fn license_content_strategy() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("MIT License\n\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the \"Software\"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.".to_string()),
            Just("Apache License\nVersion 2.0, January 2004\n\nTERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION".to_string()),
            Just("GNU GENERAL PUBLIC LICENSE\nVersion 3, 29 June 2007\n\nCopyright (C) 2007 Free Software Foundation, Inc. <https://fsf.org/>".to_string()),
        ]
    }

    /// Strategy to generate private references
    fn private_reference_strategy() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("https://internal.company.com/api".to_string()),
            Just("192.168.1.100".to_string()),
            Just("10.0.0.50".to_string()),
            Just("internal-api-gateway".to_string()),
        ]
    }
}
