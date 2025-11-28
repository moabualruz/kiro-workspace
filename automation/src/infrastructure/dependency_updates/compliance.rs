//! Security compliance verification and reporting

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use crate::infrastructure::security::Severity as SecuritySeverity;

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
            }
            (ComplianceStatus::Pass, ComplianceStatus::PartialPass) => {
                self.overall_status = ComplianceStatus::PartialPass;
            }
            (ComplianceStatus::PartialPass, ComplianceStatus::Fail) => {
                self.overall_status = ComplianceStatus::Fail;
            }
            _ => {}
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

        let report = ComplianceReport::new("report-001", 10)
            .with_result(result_pass);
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

        let report = ComplianceReport::new("report-001", 10)
            .with_certificate(cert.clone());

        assert!(report.certificate.is_some());
        assert_eq!(report.certificate.unwrap(), cert);
    }

    #[test]
    fn test_compliance_report_serialization() {
        let report = ComplianceReport::new("report-001", 10)
            .with_standard_checked("no-vulnerabilities");

        let json = serde_json::to_string(&report).unwrap();
        let deserialized: ComplianceReport = serde_json::from_str(&json).unwrap();
        assert_eq!(report.report_id, deserialized.report_id);
        assert_eq!(report.dependencies_checked, deserialized.dependencies_checked);
    }
}
