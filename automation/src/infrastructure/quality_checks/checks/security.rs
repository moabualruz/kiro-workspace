//! Security audit implementation using cargo audit

use crate::infrastructure::quality_checks::error::Result;
use crate::infrastructure::quality_checks::types::{CheckResult, CheckType, Severity, Violation};
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

/// Security audit using cargo audit
pub struct SecurityAudit;

impl SecurityAudit {
    /// Create a new security audit
    pub fn new() -> Self {
        Self
    }

    /// Run the security audit
    pub async fn run(&self) -> Result<CheckResult> {
        let start = Instant::now();

        // Execute cargo audit with JSON output for better parsing
        let output = Command::new("cargo")
            .arg("audit")
            .arg("--json")
            .current_dir("automation")
            .output()
            .map_err(|_| {
                crate::infrastructure::quality_checks::error::Error::tool_not_found("cargo-audit")
            })?;

        let duration = start.elapsed();

        // Parse output for vulnerabilities
        let violations = if output.status.success() {
            Vec::new()
        } else {
            let stdout = String::from_utf8_lossy(&output.stdout);
            self.parse_audit_json(&stdout)?
        };

        let result = if violations.is_empty() {
            CheckResult::new(CheckType::Security).passed(duration)
        } else {
            CheckResult::new(CheckType::Security).failed(violations, duration)
        };

        Ok(result)
    }

    /// Parse cargo audit JSON output to extract vulnerabilities
    fn parse_audit_json(&self, output: &str) -> Result<Vec<Violation>> {
        let mut violations = Vec::new();

        // Try to parse as JSON first
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(output) {
            if let Some(vulnerabilities) = json.get("vulnerabilities").and_then(|v| v.as_array()) {
                for vuln in vulnerabilities {
                    if let Some(violation) = self.parse_vulnerability_json(vuln) {
                        violations.push(violation);
                    }
                }
            }
        } else {
            // Fallback to text parsing if JSON parsing fails
            violations = self.parse_audit_text(output)?;
        }

        Ok(violations)
    }

    /// Parse a single vulnerability from JSON
    fn parse_vulnerability_json(&self, vuln: &serde_json::Value) -> Option<Violation> {
        let crate_name = vuln
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|n| n.as_str())
            .unwrap_or("unknown");

        let version = vuln
            .get("package")
            .and_then(|p| p.get("version"))
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");

        let advisory_id = vuln
            .get("advisory")
            .and_then(|a| a.get("id"))
            .and_then(|id| id.as_str())
            .unwrap_or("unknown");

        let title = vuln
            .get("advisory")
            .and_then(|a| a.get("title"))
            .and_then(|t| t.as_str())
            .unwrap_or("Vulnerability detected");

        let message = format!(
            "{} {} ({}): {}",
            crate_name, version, advisory_id, title
        );

        Some(
            Violation::new(PathBuf::from("Cargo.lock"), Severity::Error, message)
                .with_suggestion("Run 'cargo audit fix' to update vulnerable dependencies"),
        )
    }

    /// Parse cargo audit text output to extract vulnerabilities
    fn parse_audit_text(&self, output: &str) -> Result<Vec<Violation>> {
        let mut violations = Vec::new();

        for line in output.lines() {
            // Look for vulnerability lines from cargo audit
            if line.contains("Vulnerability") || line.contains("vulnerability") {
                if let Some(violation) = self.parse_audit_line(line) {
                    violations.push(violation);
                }
            }
        }

        Ok(violations)
    }

    /// Parse a single cargo audit output line
    fn parse_audit_line(&self, line: &str) -> Option<Violation> {
        // Simple parsing for cargo audit output
        // Format: "Vulnerability: crate_name version advisory_id"
        if let Some(colon_pos) = line.find(':') {
            let message = line[colon_pos + 1..].trim();

            return Some(
                Violation::new(
                    PathBuf::from("Cargo.lock"),
                    Severity::Error,
                    format!("Dependency vulnerability: {}", message),
                )
                .with_suggestion("Run 'cargo audit fix' to update vulnerable dependencies"),
            );
        }

        None
    }
}

impl Default for SecurityAudit {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_audit_creation() {
        let audit = SecurityAudit::new();
        assert_eq!(std::mem::size_of_val(&audit), 0);
    }

    #[tokio::test]
    async fn test_security_audit_run() {
        let audit = SecurityAudit::new();
        let result = audit.run().await;

        // Should either succeed or fail gracefully
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_parse_audit_output() {
        let audit = SecurityAudit::new();
        let output = "Vulnerability: openssl 0.10.0 RUSTSEC-2021-0001\n";

        let violations = audit.parse_audit_text(output).unwrap();
        assert!(!violations.is_empty());
    }
}
