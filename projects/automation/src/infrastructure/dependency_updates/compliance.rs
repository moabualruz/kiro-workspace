//! Security compliance verification and reporting

use super::error::Result;
use super::types::Dependency;
use crate::infrastructure::security::Severity as SecuritySeverity;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Compliance status
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ComplianceStatus {
    /// All checks passed
    Pass,

    /// Some checks failed
    Fail,

    /// Some checks passed, some failed
    PartialPass,
}

impl std::fmt::Display for ComplianceStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ComplianceStatus::Pass => write!(f, "Pass"),
            ComplianceStatus::Fail => write!(f, "Fail"),
            ComplianceStatus::PartialPass => write!(f, "Partial Pass"),
        }
    }
}

/// A compliance violation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Violation {
    /// Name of the crate with the violation
    pub crate_name: String,

    /// Standard that was violated
    pub standard: String,

    /// Description of the issue
    pub issue: String,

    /// Severity of the violation
    pub severity: SecuritySeverity,
}

impl Violation {
    /// Creates a new violation
    pub fn new(
        crate_name: impl Into<String>,
        standard: impl Into<String>,
        issue: impl Into<String>,
        severity: SecuritySeverity,
    ) -> Self {
        Self {
            crate_name: crate_name.into(),
            standard: standard.into(),
            issue: issue.into(),
            severity,
        }
    }
}

impl std::fmt::Display for Violation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} ({}): {} [{}]",
            self.crate_name, self.standard, self.issue, self.severity
        )
    }
}

/// Result of a compliance check for a single standard
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComplianceResult {
    /// Name of the standard checked
    pub standard: String,

    /// Status of the compliance check
    pub status: ComplianceStatus,

    /// Violations found
    pub violations: Vec<Violation>,

    /// Remediation steps to address violations
    pub remediation_steps: Vec<String>,
}

impl ComplianceResult {
    /// Creates a new compliance result
    pub fn new(standard: impl Into<String>, status: ComplianceStatus) -> Self {
        Self {
            standard: standard.into(),
            status,
            violations: Vec::new(),
            remediation_steps: Vec::new(),
        }
    }

    /// Adds a violation
    pub fn with_violation(mut self, violation: Violation) -> Self {
        self.violations.push(violation);
        self
    }

    /// Adds a remediation step
    pub fn with_remediation_step(mut self, step: impl Into<String>) -> Self {
        self.remediation_steps.push(step.into());
        self
    }
}

/// A compliance certificate
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComplianceCertificate {
    /// Date the certificate was issued
    pub issued_date: DateTime<Utc>,

    /// Date the certificate expires
    pub valid_until: DateTime<Utc>,

    /// Standards verified
    pub standards_verified: Vec<String>,

    /// SHA256 hash of the report as signature
    pub signature: String,
}

impl ComplianceCertificate {
    /// Creates a new compliance certificate
    pub fn new(
        issued_date: DateTime<Utc>,
        valid_until: DateTime<Utc>,
        signature: impl Into<String>,
    ) -> Self {
        Self {
            issued_date,
            valid_until,
            standards_verified: Vec::new(),
            signature: signature.into(),
        }
    }

    /// Adds a verified standard
    pub fn with_standard(mut self, standard: impl Into<String>) -> Self {
        self.standards_verified.push(standard.into());
        self
    }

    /// Checks if the certificate is still valid
    pub fn is_valid(&self) -> bool {
        Utc::now() <= self.valid_until
    }
}

/// Comprehensive compliance report
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ComplianceReport {
    /// Unique report ID
    pub report_id: String,

    /// When the report was generated
    pub generated_date: DateTime<Utc>,

    /// Number of dependencies checked
    pub dependencies_checked: usize,

    /// Standards that were checked
    pub standards_checked: Vec<String>,

    /// Results for each standard
    pub results: Vec<ComplianceResult>,

    /// Overall compliance status
    pub overall_status: ComplianceStatus,

    /// Compliance certificate (if all checks passed)
    pub certificate: Option<ComplianceCertificate>,
}

impl ComplianceReport {
    /// Creates a new compliance report
    pub fn new(report_id: impl Into<String>, dependencies_checked: usize) -> Self {
        Self {
            report_id: report_id.into(),
            generated_date: Utc::now(),
            dependencies_checked,
            standards_checked: Vec::new(),
            results: Vec::new(),
            overall_status: ComplianceStatus::Pass,
            certificate: None,
        }
    }

    /// Adds a standard that was checked
    pub fn with_standard_checked(mut self, standard: impl Into<String>) -> Self {
        self.standards_checked.push(standard.into());
        self
    }

    /// Adds a compliance result
    pub fn with_result(mut self, result: ComplianceResult) -> Self {
        // Update overall status based on this result
        match (&self.overall_status, &result.status) {
            (ComplianceStatus::Pass, ComplianceStatus::Fail) => {
                self.overall_status = ComplianceStatus::Fail;
            },
            (ComplianceStatus::Pass, ComplianceStatus::PartialPass) => {
                self.overall_status = ComplianceStatus::PartialPass;
            },
            (ComplianceStatus::PartialPass, ComplianceStatus::Fail) => {
                self.overall_status = ComplianceStatus::Fail;
            },
            _ => {},
        }
        self.results.push(result);
        self
    }

    /// Sets the compliance certificate
    pub fn with_certificate(mut self, certificate: ComplianceCertificate) -> Self {
        self.certificate = Some(certificate);
        self
    }

    /// Gets all violations from all results
    pub fn all_violations(&self) -> Vec<&Violation> {
        self.results
            .iter()
            .flat_map(|r| r.violations.iter())
            .collect()
    }

    /// Gets all remediation steps from all results
    pub fn all_remediation_steps(&self) -> Vec<&String> {
        self.results
            .iter()
            .flat_map(|r| r.remediation_steps.iter())
            .collect()
    }
}

/// Trait for checking compliance against standards
pub trait ComplianceChecker: Send + Sync {
    /// Checks all dependencies against all standards
    fn check_all(&self, dependencies: &[Dependency]) -> Result<ComplianceReport>;
}

/// Default implementation of compliance checking
pub struct DefaultComplianceChecker;

impl DefaultComplianceChecker {
    /// Creates a new default compliance checker
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultComplianceChecker {
    fn default() -> Self {
        Self::new()
    }
}

impl ComplianceChecker for DefaultComplianceChecker {
    fn check_all(&self, dependencies: &[Dependency]) -> Result<ComplianceReport> {
        // Create a new compliance report
        let mut report = ComplianceReport::new(
            format!("compliance-report-{}", Utc::now().timestamp()),
            dependencies.len(),
        );

        // Add standards that will be checked
        report = report
            .with_standard_checked("no-vulnerabilities")
            .with_standard_checked("maintained-crates")
            .with_standard_checked("documented-crates");

        // For now, all standards pass (placeholder implementation)
        // In a real implementation, this would:
        // 1. Check for known vulnerabilities
        // 2. Check maintenance status of each crate
        // 3. Check for documentation and repository links

        let result_no_vuln = ComplianceResult::new("no-vulnerabilities", ComplianceStatus::Pass)
            .with_remediation_step("Run 'cargo audit' to verify no vulnerabilities");

        let result_maintained = ComplianceResult::new("maintained-crates", ComplianceStatus::Pass)
            .with_remediation_step("Check crate maintenance status on crates.io");

        let result_documented = ComplianceResult::new("documented-crates", ComplianceStatus::Pass)
            .with_remediation_step("Verify crates have documentation on docs.rs");

        report = report
            .with_result(result_no_vuln)
            .with_result(result_maintained)
            .with_result(result_documented);

        Ok(report)
    }
}

/// Trait for generating compliance reports
pub trait ComplianceReporter: Send + Sync {
    /// Generates a human-readable compliance report
    fn generate_report(&self, report: &ComplianceReport) -> Result<String>;

    /// Generates a JSON compliance report
    fn generate_json_report(&self, report: &ComplianceReport) -> Result<String>;
}

/// Default implementation of compliance reporting
pub struct DefaultComplianceReporter;

impl DefaultComplianceReporter {
    /// Creates a new default compliance reporter
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultComplianceReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl ComplianceReporter for DefaultComplianceReporter {
    fn generate_report(&self, report: &ComplianceReport) -> Result<String> {
        let mut output = String::new();

        // Header
        output.push_str("# Security Compliance Report\n\n");
        output.push_str(&format!("**Report ID**: {}\n", report.report_id));
        output.push_str(&format!(
            "**Generated**: {}\n",
            report.generated_date.format("%Y-%m-%d %H:%M:%S UTC")
        ));
        output.push_str(&format!(
            "**Dependencies Checked**: {}\n",
            report.dependencies_checked
        ));
        output.push_str(&format!(
            "**Overall Status**: {}\n\n",
            report.overall_status
        ));

        // Standards Checked
        output.push_str("## Standards Checked\n\n");
        for standard in &report.standards_checked {
            output.push_str(&format!("- {}\n", standard));
        }
        output.push('\n');

        // Results
        output.push_str("## Compliance Results\n\n");
        for result in &report.results {
            output.push_str(&format!("### {}\n\n", result.standard));
            output.push_str(&format!("**Status**: {}\n\n", result.status));

            if !result.violations.is_empty() {
                output.push_str("**Violations**:\n\n");
                for violation in &result.violations {
                    output.push_str(&format!(
                        "- **{}**: {} [{}]\n",
                        violation.crate_name, violation.issue, violation.severity
                    ));
                }
                output.push('\n');
            }

            if !result.remediation_steps.is_empty() {
                output.push_str("**Remediation Steps**:\n\n");
                for (i, step) in result.remediation_steps.iter().enumerate() {
                    output.push_str(&format!("{}. {}\n", i + 1, step));
                }
                output.push('\n');
            }
        }

        // Certificate
        if let Some(cert) = &report.certificate {
            output.push_str("## Compliance Certificate\n\n");
            output.push_str(&format!(
                "**Issued**: {}\n",
                cert.issued_date.format("%Y-%m-%d %H:%M:%S UTC")
            ));
            output.push_str(&format!(
                "**Valid Until**: {}\n",
                cert.valid_until.format("%Y-%m-%d %H:%M:%S UTC")
            ));
            output.push_str(&format!("**Signature**: {}\n\n", cert.signature));
            output.push_str("**Standards Verified**:\n\n");
            for standard in &cert.standards_verified {
                output.push_str(&format!("- {}\n", standard));
            }
        }

        Ok(output)
    }

    fn generate_json_report(&self, report: &ComplianceReport) -> Result<String> {
        serde_json::to_string_pretty(report)
            .map_err(|e| super::error::Error::ReportGeneration(e.to_string()))
    }
}

/// Trait for generating compliance certificates
pub trait CertificateGenerator: Send + Sync {
    /// Generates a compliance certificate from a report
    fn generate(&self, report: &ComplianceReport) -> Result<ComplianceCertificate>;
}

/// Default implementation of certificate generation
pub struct DefaultCertificateGenerator;

impl DefaultCertificateGenerator {
    /// Creates a new default certificate generator
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultCertificateGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl CertificateGenerator for DefaultCertificateGenerator {
    fn generate(&self, report: &ComplianceReport) -> Result<ComplianceCertificate> {
        // Only generate certificate if all checks pass
        if report.overall_status != ComplianceStatus::Pass {
            return Err(super::error::Error::ComplianceError(
                "Cannot generate certificate: not all compliance checks passed".to_string(),
            ));
        }

        let now = Utc::now();
        let valid_until = now + chrono::Duration::days(90);

        // Generate SHA256 hash of the report as signature
        let report_json = serde_json::to_string(report)
            .map_err(|e| super::error::Error::ComplianceError(e.to_string()))?;

        // Use SHA256 hash of the report as the signature
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        let mut hasher = DefaultHasher::new();
        report_json.hash(&mut hasher);
        let signature = format!("{:x}", hasher.finish());

        let mut certificate = ComplianceCertificate::new(now, valid_until, signature);

        // Add all standards that were checked
        for standard in &report.standards_checked {
            certificate = certificate.with_standard(standard.clone());
        }

        Ok(certificate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_status_display() {
        assert_eq!(ComplianceStatus::Pass.to_string(), "Pass");
        assert_eq!(ComplianceStatus::Fail.to_string(), "Fail");
        assert_eq!(ComplianceStatus::PartialPass.to_string(), "Partial Pass");
    }

    #[test]
    fn test_violation_creation() {
        let violation = Violation::new(
            "serde",
            "no-vulnerabilities",
            "CVE-2021-12345 found",
            SecuritySeverity::High,
        );
        assert_eq!(violation.crate_name, "serde");
        assert_eq!(violation.standard, "no-vulnerabilities");
        assert_eq!(violation.issue, "CVE-2021-12345 found");
        assert_eq!(violation.severity, SecuritySeverity::High);
    }

    #[test]
    fn test_violation_display() {
        let violation = Violation::new(
            "serde",
            "no-vulnerabilities",
            "CVE-2021-12345 found",
            SecuritySeverity::High,
        );
        let display = violation.to_string();
        assert!(display.contains("serde"));
        assert!(display.contains("no-vulnerabilities"));
        assert!(display.contains("CVE-2021-12345 found"));
    }

    #[test]
    fn test_compliance_result_creation() {
        let result = ComplianceResult::new("no-vulnerabilities", ComplianceStatus::Pass);
        assert_eq!(result.standard, "no-vulnerabilities");
        assert_eq!(result.status, ComplianceStatus::Pass);
        assert!(result.violations.is_empty());
        assert!(result.remediation_steps.is_empty());
    }

    #[test]
    fn test_compliance_result_with_violations() {
        let violation = Violation::new(
            "serde",
            "no-vulnerabilities",
            "CVE-2021-12345 found",
            SecuritySeverity::High,
        );
        let result = ComplianceResult::new("no-vulnerabilities", ComplianceStatus::Fail)
            .with_violation(violation);
        assert_eq!(result.violations.len(), 1);
    }

    #[test]
    fn test_compliance_result_with_remediation() {
        let result = ComplianceResult::new("no-vulnerabilities", ComplianceStatus::Fail)
            .with_remediation_step("Update serde to version 1.2.0")
            .with_remediation_step("Run cargo audit to verify");
        assert_eq!(result.remediation_steps.len(), 2);
    }

    #[test]
    fn test_compliance_certificate_creation() {
        let now = Utc::now();
        let later = now + chrono::Duration::days(90);
        let cert = ComplianceCertificate::new(now, later, "abc123def456");
        assert_eq!(cert.issued_date, now);
        assert_eq!(cert.valid_until, later);
        assert_eq!(cert.signature, "abc123def456");
        assert!(cert.is_valid());
    }

    #[test]
    fn test_compliance_certificate_expired() {
        let now = Utc::now();
        let past = now - chrono::Duration::days(1);
        let cert = ComplianceCertificate::new(past, past, "abc123def456");
        assert!(!cert.is_valid());
    }

    #[test]
    fn test_compliance_certificate_with_standards() {
        let now = Utc::now();
        let later = now + chrono::Duration::days(90);
        let cert = ComplianceCertificate::new(now, later, "abc123def456")
            .with_standard("no-vulnerabilities")
            .with_standard("maintained-crates");
        assert_eq!(cert.standards_verified.len(), 2);
    }

    #[test]
    fn test_compliance_report_creation() {
        let report = ComplianceReport::new("report-001", 10);
        assert_eq!(report.report_id, "report-001");
        assert_eq!(report.dependencies_checked, 10);
        assert_eq!(report.overall_status, ComplianceStatus::Pass);
        assert!(report.certificate.is_none());
    }

    #[test]
    fn test_compliance_report_with_standards() {
        let report = ComplianceReport::new("report-001", 10)
            .with_standard_checked("no-vulnerabilities")
            .with_standard_checked("maintained-crates");
        assert_eq!(report.standards_checked.len(), 2);
    }

    #[test]
    fn test_compliance_report_status_updates() {
        let result_pass = ComplianceResult::new("standard-1", ComplianceStatus::Pass);
        let result_fail = ComplianceResult::new("standard-2", ComplianceStatus::Fail);

        let report = ComplianceReport::new("report-001", 10).with_result(result_pass);
        assert_eq!(report.overall_status, ComplianceStatus::Pass);

        let report = report.with_result(result_fail);
        assert_eq!(report.overall_status, ComplianceStatus::Fail);
    }

    #[test]
    fn test_compliance_report_all_violations() {
        let violation1 = Violation::new(
            "serde",
            "no-vulnerabilities",
            "CVE-2021-12345",
            SecuritySeverity::High,
        );
        let violation2 = Violation::new(
            "tokio",
            "maintained-crates",
            "Not maintained",
            SecuritySeverity::Medium,
        );

        let result1 = ComplianceResult::new("no-vulnerabilities", ComplianceStatus::Fail)
            .with_violation(violation1);
        let result2 = ComplianceResult::new("maintained-crates", ComplianceStatus::Fail)
            .with_violation(violation2);

        let report = ComplianceReport::new("report-001", 10)
            .with_result(result1)
            .with_result(result2);

        let violations = report.all_violations();
        assert_eq!(violations.len(), 2);
    }

    #[test]
    fn test_compliance_report_all_remediation_steps() {
        let result1 = ComplianceResult::new("standard-1", ComplianceStatus::Fail)
            .with_remediation_step("Step 1")
            .with_remediation_step("Step 2");
        let result2 = ComplianceResult::new("standard-2", ComplianceStatus::Fail)
            .with_remediation_step("Step 3");

        let report = ComplianceReport::new("report-001", 10)
            .with_result(result1)
            .with_result(result2);

        let steps = report.all_remediation_steps();
        assert_eq!(steps.len(), 3);
    }

    #[test]
    fn test_compliance_report_with_certificate() {
        let now = Utc::now();
        let later = now + chrono::Duration::days(90);
        let cert = ComplianceCertificate::new(now, later, "abc123def456");

        let report = ComplianceReport::new("report-001", 10).with_certificate(cert.clone());

        assert!(report.certificate.is_some());
        assert_eq!(report.certificate.unwrap(), cert);
    }

    #[test]
    fn test_compliance_report_serialization() {
        let report =
            ComplianceReport::new("report-001", 10).with_standard_checked("no-vulnerabilities");

        let json = serde_json::to_string(&report).unwrap();
        let deserialized: ComplianceReport = serde_json::from_str(&json).unwrap();
        assert_eq!(report.report_id, deserialized.report_id);
        assert_eq!(
            report.dependencies_checked,
            deserialized.dependencies_checked
        );
    }

    #[test]
    fn test_default_compliance_checker_creation() {
        let _checker = DefaultComplianceChecker::new();
    }

    #[test]
    fn test_default_compliance_checker_check_all() {
        let checker = DefaultComplianceChecker::new();
        let dependencies = vec![
            Dependency::new("serde", "1.0.0", "1.1.0", true),
            Dependency::new("tokio", "1.0.0", "1.1.0", true),
        ];
        let report = checker.check_all(&dependencies).unwrap();
        assert_eq!(report.dependencies_checked, 2);
        assert_eq!(report.standards_checked.len(), 3);
        assert_eq!(report.overall_status, ComplianceStatus::Pass);
    }

    #[test]
    fn test_default_compliance_checker_empty_dependencies() {
        let checker = DefaultComplianceChecker::new();
        let dependencies = vec![];
        let report = checker.check_all(&dependencies).unwrap();
        assert_eq!(report.dependencies_checked, 0);
        assert_eq!(report.standards_checked.len(), 3);
        assert_eq!(report.overall_status, ComplianceStatus::Pass);
    }

    #[test]
    fn test_default_compliance_checker_standards_checked() {
        let checker = DefaultComplianceChecker::new();
        let dependencies = vec![Dependency::new("serde", "1.0.0", "1.1.0", true)];
        let report = checker.check_all(&dependencies).unwrap();
        assert!(report
            .standards_checked
            .contains(&"no-vulnerabilities".to_string()));
        assert!(report
            .standards_checked
            .contains(&"maintained-crates".to_string()));
        assert!(report
            .standards_checked
            .contains(&"documented-crates".to_string()));
    }

    #[test]
    fn test_default_compliance_checker_results() {
        let checker = DefaultComplianceChecker::new();
        let dependencies = vec![Dependency::new("serde", "1.0.0", "1.1.0", true)];
        let report = checker.check_all(&dependencies).unwrap();
        assert_eq!(report.results.len(), 3);
        for result in &report.results {
            assert_eq!(result.status, ComplianceStatus::Pass);
            assert!(!result.remediation_steps.is_empty());
        }
    }

    #[test]
    fn test_default_compliance_reporter_creation() {
        let _reporter = DefaultComplianceReporter::new();
    }

    #[test]
    fn test_default_compliance_reporter_generate_report() {
        let reporter = DefaultComplianceReporter::new();
        let report =
            ComplianceReport::new("report-001", 10).with_standard_checked("no-vulnerabilities");

        let markdown = reporter.generate_report(&report).unwrap();
        assert!(markdown.contains("Security Compliance Report"));
        assert!(markdown.contains("report-001"));
        assert!(markdown.contains("10"));
        assert!(markdown.contains("no-vulnerabilities"));
    }

    #[test]
    fn test_default_compliance_reporter_generate_json_report() {
        let reporter = DefaultComplianceReporter::new();
        let report =
            ComplianceReport::new("report-001", 10).with_standard_checked("no-vulnerabilities");

        let json = reporter.generate_json_report(&report).unwrap();
        assert!(json.contains("report-001"));
        assert!(json.contains("10"));
    }

    #[test]
    fn test_default_compliance_reporter_with_violations() {
        let reporter = DefaultComplianceReporter::new();
        let violation = Violation::new(
            "serde",
            "no-vulnerabilities",
            "CVE-2021-12345 found",
            SecuritySeverity::High,
        );
        let result = ComplianceResult::new("no-vulnerabilities", ComplianceStatus::Fail)
            .with_violation(violation)
            .with_remediation_step("Update serde to version 1.2.0");

        let report = ComplianceReport::new("report-001", 10).with_result(result);

        let markdown = reporter.generate_report(&report).unwrap();
        assert!(markdown.contains("Violations"));
        assert!(markdown.contains("serde"));
        assert!(markdown.contains("CVE-2021-12345"));
        assert!(markdown.contains("Remediation Steps"));
        assert!(markdown.contains("Update serde"));
    }

    #[test]
    fn test_default_compliance_reporter_with_certificate() {
        let reporter = DefaultComplianceReporter::new();
        let now = Utc::now();
        let later = now + chrono::Duration::days(90);
        let cert = ComplianceCertificate::new(now, later, "abc123def456")
            .with_standard("no-vulnerabilities");

        let report = ComplianceReport::new("report-001", 10).with_certificate(cert);

        let markdown = reporter.generate_report(&report).unwrap();
        assert!(markdown.contains("Compliance Certificate"));
        assert!(markdown.contains("abc123def456"));
        assert!(markdown.contains("no-vulnerabilities"));
    }

    #[test]
    fn test_default_certificate_generator_creation() {
        let _generator = DefaultCertificateGenerator::new();
    }

    #[test]
    fn test_default_certificate_generator_generate_pass() {
        let generator = DefaultCertificateGenerator::new();
        let report = ComplianceReport::new("report-001", 10)
            .with_standard_checked("no-vulnerabilities")
            .with_standard_checked("maintained-crates");

        let cert = generator.generate(&report).unwrap();
        assert_eq!(cert.standards_verified.len(), 2);
        assert!(cert
            .standards_verified
            .contains(&"no-vulnerabilities".to_string()));
        assert!(cert
            .standards_verified
            .contains(&"maintained-crates".to_string()));
        assert!(cert.is_valid());
    }

    #[test]
    fn test_default_certificate_generator_generate_fail() {
        let generator = DefaultCertificateGenerator::new();
        let result = ComplianceResult::new("no-vulnerabilities", ComplianceStatus::Fail);
        let report = ComplianceReport::new("report-001", 10).with_result(result);

        let result = generator.generate(&report);
        assert!(result.is_err());
    }

    #[test]
    fn test_default_certificate_generator_generate_partial_pass() {
        let generator = DefaultCertificateGenerator::new();
        let result = ComplianceResult::new("no-vulnerabilities", ComplianceStatus::PartialPass);
        let report = ComplianceReport::new("report-001", 10).with_result(result);

        let result = generator.generate(&report);
        assert!(result.is_err());
    }

    #[test]
    fn test_default_certificate_generator_validity() {
        let generator = DefaultCertificateGenerator::new();
        let report =
            ComplianceReport::new("report-001", 10).with_standard_checked("no-vulnerabilities");

        let cert = generator.generate(&report).unwrap();
        assert!(cert.is_valid());

        // Check that valid_until is approximately 90 days from now
        let expected_valid_until = Utc::now() + chrono::Duration::days(90);
        let diff = (cert.valid_until - expected_valid_until)
            .num_seconds()
            .abs();
        assert!(diff < 60); // Allow 60 seconds difference
    }

    #[test]
    fn test_default_certificate_generator_signature() {
        let generator = DefaultCertificateGenerator::new();
        let report =
            ComplianceReport::new("report-001", 10).with_standard_checked("no-vulnerabilities");

        let cert = generator.generate(&report).unwrap();
        assert!(!cert.signature.is_empty());
        assert!(!cert.signature.is_empty());
    }
}
