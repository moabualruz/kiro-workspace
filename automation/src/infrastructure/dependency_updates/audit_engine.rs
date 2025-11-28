//! Audit engine for vulnerability detection and reporting
//!
//! This module provides functionality to audit project dependencies for known vulnerabilities
//! using `cargo audit`, parse vulnerability data, categorize by severity, and generate reports.

use crate::infrastructure::dependency_updates::types::{RemediationInfo, Severity, Vulnerability};
use crate::infrastructure::dependency_updates::error::{Error, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::process::Command;

/// Trait for executing cargo audit
pub trait CargoAuditExecutor {
    /// Execute cargo audit and return JSON output
    fn execute(&self) -> Result<String>;
}

/// Default implementation of CargoAuditExecutor
#[derive(Debug, Clone)]
pub struct DefaultCargoAuditExecutor;

impl DefaultCargoAuditExecutor {
    /// Creates a new DefaultCargoAuditExecutor
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultCargoAuditExecutor {
    fn default() -> Self {
        Self::new()
    }
}

impl CargoAuditExecutor for DefaultCargoAuditExecutor {
    fn execute(&self) -> Result<String> {
        let output = Command::new("cargo")
            .args(&["audit", "--json"])
            .output()
            .map_err(|e| Error::AuditError(format!("Failed to execute cargo audit: {}", e)))?;

        if !output.status.success() {
            // cargo audit returns non-zero when vulnerabilities are found, which is expected
            // We still want to parse the JSON output
        }

        String::from_utf8(output.stdout)
            .map_err(|e| Error::AuditError(format!("Failed to parse cargo audit output: {}", e)))
    }
}

/// Trait for parsing vulnerability data from cargo audit JSON
pub trait VulnerabilityParser {
    /// Parse JSON output from cargo audit into vulnerabilities
    fn parse(&self, json: &str) -> Result<Vec<Vulnerability>>;
}

/// Cargo audit JSON structures for deserialization
#[derive(Debug, Deserialize)]
struct CargoAuditOutput {
    vulnerabilities: CargoAuditVulnerabilities,
}

#[derive(Debug, Deserialize)]
struct CargoAuditVulnerabilities {
    vulnerabilities: Vec<CargoAuditVulnerability>,
}

#[derive(Debug, Deserialize)]
struct CargoAuditVulnerability {
    advisory: CargoAuditAdvisory,
    versions: CargoAuditVersions,
}

#[derive(Debug, Deserialize)]
struct CargoAuditAdvisory {
    id: String,
    crate_name: String,
    title: String,
    description: String,
    severity: String,
}

#[derive(Debug, Deserialize)]
struct CargoAuditVersions {
    patched: Vec<String>,
}

/// Default implementation of VulnerabilityParser
#[derive(Debug, Clone)]
pub struct DefaultVulnerabilityParser;

impl DefaultVulnerabilityParser {
    /// Creates a new DefaultVulnerabilityParser
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultVulnerabilityParser {
    fn default() -> Self {
        Self::new()
    }
}

impl VulnerabilityParser for DefaultVulnerabilityParser {
    fn parse(&self, json: &str) -> Result<Vec<Vulnerability>> {
        if json.trim().is_empty() {
            return Ok(Vec::new());
        }

        let output: CargoAuditOutput = serde_json::from_str(json)
            .map_err(|e| Error::AuditError(format!("Failed to parse cargo audit JSON: {}", e)))?;

        let mut vulnerabilities = Vec::new();

        for vuln in output.vulnerabilities.vulnerabilities {
            let severity = match vuln.advisory.severity.to_lowercase().as_str() {
                "critical" => Severity::Critical,
                "high" => Severity::High,
                "medium" => Severity::Medium,
                "low" => Severity::Low,
                _ => Severity::Medium, // Default to medium for unknown severities
            };

            let patched_version = vuln.versions.patched.first().cloned();
            let recommendation = if patched_version.is_some() {
                "Update to patched version".to_string()
            } else {
                "No patch available - review advisory for workarounds".to_string()
            };

            let remediation = RemediationInfo {
                patched_version,
                workaround: None,
                recommendation,
            };

            let mut vulnerability = Vulnerability::new(
                vuln.advisory.id,
                vuln.advisory.crate_name,
                severity,
                vuln.advisory.description,
                remediation,
            );

            // Add affected versions (we use the title as a placeholder for version info)
            vulnerability = vulnerability.with_affected_version(vuln.advisory.title);

            vulnerabilities.push(vulnerability);
        }

        Ok(vulnerabilities)
    }
}

/// Trait for categorizing vulnerabilities by severity
pub trait SeverityCategorizer {
    /// Categorize a vulnerability advisory string to Severity
    fn categorize(&self, advisory: &str) -> Severity;
}

/// Default implementation of SeverityCategorizer
#[derive(Debug, Clone)]
pub struct DefaultSeverityCategorizer;

impl DefaultSeverityCategorizer {
    /// Creates a new DefaultSeverityCategorizer
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultSeverityCategorizer {
    fn default() -> Self {
        Self::new()
    }
}

impl SeverityCategorizer for DefaultSeverityCategorizer {
    fn categorize(&self, advisory: &str) -> Severity {
        let lower = advisory.to_lowercase();
        if lower.contains("critical") {
            Severity::Critical
        } else if lower.contains("high") {
            Severity::High
        } else if lower.contains("medium") {
            Severity::Medium
        } else if lower.contains("low") {
            Severity::Low
        } else {
            Severity::Medium // Default to medium
        }
    }
}

/// Trait for generating audit reports
pub trait AuditReporter {
    /// Generate a report from vulnerabilities
    fn generate_report(&self, vulnerabilities: &[Vulnerability]) -> Result<String>;

    /// Generate a JSON report from vulnerabilities
    fn generate_json_report(&self, vulnerabilities: &[Vulnerability]) -> Result<String>;
}

/// Audit report in JSON format
#[derive(Debug, Serialize, Deserialize)]
pub struct AuditReportJson {
    /// Total vulnerabilities found
    pub total_vulnerabilities: usize,

    /// Vulnerabilities by severity
    pub by_severity: SeverityCount,

    /// List of vulnerabilities
    pub vulnerabilities: Vec<VulnerabilityJson>,
}

/// Severity count in report
#[derive(Debug, Serialize, Deserialize)]
pub struct SeverityCount {
    /// Critical vulnerabilities
    pub critical: usize,

    /// High severity vulnerabilities
    pub high: usize,

    /// Medium severity vulnerabilities
    pub medium: usize,

    /// Low severity vulnerabilities
    pub low: usize,
}

/// Vulnerability in JSON format
#[derive(Debug, Serialize, Deserialize)]
pub struct VulnerabilityJson {
    /// CVE identifier
    pub cve_id: String,

    /// Affected crate name
    pub crate_name: String,

    /// Affected versions
    pub affected_versions: Vec<String>,

    /// Severity level
    pub severity: String,

    /// Description
    pub description: String,

    /// Patched version if available
    pub patched_version: Option<String>,

    /// Recommendation
    pub recommendation: String,
}

/// Default implementation of AuditReporter
#[derive(Debug, Clone)]
pub struct DefaultAuditReporter;

impl DefaultAuditReporter {
    /// Creates a new DefaultAuditReporter
    pub fn new() -> Self {
        Self
    }
}

impl Default for DefaultAuditReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl AuditReporter for DefaultAuditReporter {
    fn generate_report(&self, vulnerabilities: &[Vulnerability]) -> Result<String> {
        if vulnerabilities.is_empty() {
            return Ok("# Audit Report\n\nNo vulnerabilities found.".to_string());
        }

        let mut report = String::from("# Audit Report\n\n");
        report.push_str(&format!(
            "## Summary\n\nTotal vulnerabilities found: {}\n\n",
            vulnerabilities.len()
        ));

        // Count by severity
        let critical_count = vulnerabilities
            .iter()
            .filter(|v| v.severity == Severity::Critical)
            .count();
        let high_count = vulnerabilities
            .iter()
            .filter(|v| v.severity == Severity::High)
            .count();
        let medium_count = vulnerabilities
            .iter()
            .filter(|v| v.severity == Severity::Medium)
            .count();
        let low_count = vulnerabilities
            .iter()
            .filter(|v| v.severity == Severity::Low)
            .count();

        report.push_str("### By Severity\n\n");
        report.push_str(&format!("- **Critical**: {}\n", critical_count));
        report.push_str(&format!("- **High**: {}\n", high_count));
        report.push_str(&format!("- **Medium**: {}\n", medium_count));
        report.push_str(&format!("- **Low**: {}\n\n", low_count));

        // Sort by severity (highest first)
        let mut sorted = vulnerabilities.to_vec();
        sorted.sort_by(|a, b| b.severity.cmp(&a.severity));

        report.push_str("## Vulnerabilities\n\n");

        for vuln in sorted {
            report.push_str(&format!("### {} - {}\n\n", vuln.cve_id, vuln.crate_name));
            report.push_str(&format!("**Severity**: {:?}\n\n", vuln.severity));
            report.push_str(&format!("**Description**: {}\n\n", vuln.description));

            if !vuln.affected_versions.is_empty() {
                report.push_str("**Affected Versions**:\n\n");
                for version in &vuln.affected_versions {
                    report.push_str(&format!("- {}\n", version));
                }
                report.push_str("\n");
            }

            report.push_str("**Remediation**:\n\n");
            if let Some(patched) = &vuln.remediation.patched_version {
                report.push_str(&format!("- Update to version: {}\n", patched));
            }
            if let Some(workaround) = &vuln.remediation.workaround {
                report.push_str(&format!("- Workaround: {}\n", workaround));
            }
            report.push_str(&format!("- {}\n\n", vuln.remediation.recommendation));
        }

        Ok(report)
    }

    fn generate_json_report(&self, vulnerabilities: &[Vulnerability]) -> Result<String> {
        let mut critical = 0;
        let mut high = 0;
        let mut medium = 0;
        let mut low = 0;

        for vuln in vulnerabilities {
            match vuln.severity {
                Severity::Critical => critical += 1,
                Severity::High => high += 1,
                Severity::Medium => medium += 1,
                Severity::Low => low += 1,
            }
        }

        let vuln_jsons: Vec<VulnerabilityJson> = vulnerabilities
            .iter()
            .map(|v| VulnerabilityJson {
                cve_id: v.cve_id.clone(),
                crate_name: v.crate_name.clone(),
                affected_versions: v.affected_versions.clone(),
                severity: format!("{:?}", v.severity),
                description: v.description.clone(),
                patched_version: v.remediation.patched_version.clone(),
                recommendation: v.remediation.recommendation.clone(),
            })
            .collect();

        let report = AuditReportJson {
            total_vulnerabilities: vulnerabilities.len(),
            by_severity: SeverityCount {
                critical,
                high,
                medium,
                low,
            },
            vulnerabilities: vuln_jsons,
        };

        serde_json::to_string_pretty(&report)
            .map_err(|e| Error::ReportGeneration(format!("Failed to generate JSON report: {}", e)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_cargo_audit_executor_creation() {
        let executor = DefaultCargoAuditExecutor::new();
        assert_eq!(format!("{:?}", executor), "DefaultCargoAuditExecutor");
    }

    #[test]
    fn test_default_vulnerability_parser_creation() {
        let parser = DefaultVulnerabilityParser::new();
        assert_eq!(format!("{:?}", parser), "DefaultVulnerabilityParser");
    }

    #[test]
    fn test_default_severity_categorizer_creation() {
        let categorizer = DefaultSeverityCategorizer::new();
        assert_eq!(format!("{:?}", categorizer), "DefaultSeverityCategorizer");
    }

    #[test]
    fn test_severity_categorizer_critical() {
        let categorizer = DefaultSeverityCategorizer::new();
        assert_eq!(categorizer.categorize("critical"), Severity::Critical);
        assert_eq!(categorizer.categorize("CRITICAL"), Severity::Critical);
        assert_eq!(
            categorizer.categorize("This is a critical vulnerability"),
            Severity::Critical
        );
    }

    #[test]
    fn test_severity_categorizer_high() {
        let categorizer = DefaultSeverityCategorizer::new();
        assert_eq!(categorizer.categorize("high"), Severity::High);
        assert_eq!(categorizer.categorize("HIGH"), Severity::High);
        assert_eq!(
            categorizer.categorize("This is a high severity issue"),
            Severity::High
        );
    }

    #[test]
    fn test_severity_categorizer_medium() {
        let categorizer = DefaultSeverityCategorizer::new();
        assert_eq!(categorizer.categorize("medium"), Severity::Medium);
        assert_eq!(categorizer.categorize("MEDIUM"), Severity::Medium);
    }

    #[test]
    fn test_severity_categorizer_low() {
        let categorizer = DefaultSeverityCategorizer::new();
        assert_eq!(categorizer.categorize("low"), Severity::Low);
        assert_eq!(categorizer.categorize("LOW"), Severity::Low);
    }

    #[test]
    fn test_severity_categorizer_default() {
        let categorizer = DefaultSeverityCategorizer::new();
        assert_eq!(categorizer.categorize("unknown"), Severity::Medium);
        assert_eq!(categorizer.categorize(""), Severity::Medium);
    }

    #[test]
    fn test_default_audit_reporter_empty_vulnerabilities() {
        let reporter = DefaultAuditReporter::new();
        let report = reporter.generate_report(&[]).unwrap();
        assert!(report.contains("No vulnerabilities found"));
    }

    #[test]
    fn test_default_audit_reporter_with_vulnerabilities() {
        let reporter = DefaultAuditReporter::new();
        let remediation = RemediationInfo::with_patch("1.2.0", "Update to patched version");
        let vuln = Vulnerability::new(
            "CVE-2021-12345",
            "serde",
            Severity::High,
            "Deserialization vulnerability",
            remediation,
        )
        .with_affected_version("1.0.0");

        let report = reporter.generate_report(&[vuln]).unwrap();
        assert!(report.contains("CVE-2021-12345"));
        assert!(report.contains("serde"));
        assert!(report.contains("High"));
        assert!(report.contains("Deserialization vulnerability"));
    }

    #[test]
    fn test_default_audit_reporter_json_empty() {
        let reporter = DefaultAuditReporter::new();
        let report = reporter.generate_json_report(&[]).unwrap();
        let parsed: AuditReportJson = serde_json::from_str(&report).unwrap();
        assert_eq!(parsed.total_vulnerabilities, 0);
        assert_eq!(parsed.by_severity.critical, 0);
    }

    #[test]
    fn test_default_audit_reporter_json_with_vulnerabilities() {
        let reporter = DefaultAuditReporter::new();
        let remediation = RemediationInfo::with_patch("1.2.0", "Update to patched version");
        let vuln = Vulnerability::new(
            "CVE-2021-12345",
            "serde",
            Severity::High,
            "Deserialization vulnerability",
            remediation,
        )
        .with_affected_version("1.0.0");

        let report = reporter.generate_json_report(&[vuln]).unwrap();
        let parsed: AuditReportJson = serde_json::from_str(&report).unwrap();
        assert_eq!(parsed.total_vulnerabilities, 1);
        assert_eq!(parsed.by_severity.high, 1);
        assert_eq!(parsed.vulnerabilities[0].cve_id, "CVE-2021-12345");
    }

    #[test]
    fn test_vulnerability_parser_empty_json() {
        let parser = DefaultVulnerabilityParser::new();
        let result = parser.parse("").unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn test_vulnerability_parser_invalid_json() {
        let parser = DefaultVulnerabilityParser::new();
        let result = parser.parse("invalid json");
        assert!(result.is_err());
    }
}
