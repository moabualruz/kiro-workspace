//! Compliance violation reporting
//!
//! This module provides structured reporting of compliance violations with
//! clear remediation guidance and metrics.

use super::compliance::*;
use serde_json::json;

/// Compliance violation reporter
pub struct ComplianceViolationReporter;

impl ComplianceViolationReporter {
    /// Format a single violation as a human-readable string
    pub fn format_violation(violation: &ComplianceViolation) -> String {
        format!(
            r#"
╔════════════════════════════════════════════════════════════════╗
║ COMPLIANCE VIOLATION
╠════════════════════════════════════════════════════════════════╣
║ ID:           {}
║ Requirement:  {}
║ Type:         {}
║ Severity:     {:?}
║ Location:     {}:{}:{}
║ Entity:       {}
╠════════════════════════════════════════════════════════════════╣
║ Description:
║ {}
╠════════════════════════════════════════════════════════════════╣
║ Impact:
║ {}
╠════════════════════════════════════════════════════════════════╣
║ Evidence:
║ {}
╠════════════════════════════════════════════════════════════════╣
║ Remediation Steps:
{}
╠════════════════════════════════════════════════════════════════╣
║ Examples:
{}
║ Effort: {}
╚════════════════════════════════════════════════════════════════╝
"#,
            violation.id,
            violation.requirement_id,
            violation.violation_type,
            violation.severity,
            violation.location.file,
            violation
                .location
                .line
                .map(|l| l.to_string())
                .unwrap_or_else(|| "?".to_string()),
            violation
                .location
                .column
                .map(|c| c.to_string())
                .unwrap_or_else(|| "?".to_string()),
            violation
                .location
                .entity
                .as_ref()
                .unwrap_or(&"N/A".to_string()),
            Self::indent_text(&violation.description, 2),
            Self::indent_text(&violation.impact, 2),
            Self::indent_text(&violation.evidence, 2),
            Self::format_steps(&violation.remediation.steps),
            Self::format_examples(&violation.remediation.examples),
            violation.remediation.effort_estimate,
        )
    }

    /// Format a validation result as a human-readable report
    pub fn format_report(result: &ValidationResult) -> String {
        let status = if result.passed {
            "✓ PASSED"
        } else {
            "✗ FAILED"
        };
        let mut report = format!(
            r#"
╔════════════════════════════════════════════════════════════════╗
║ COMPLIANCE VALIDATION REPORT
╠════════════════════════════════════════════════════════════════╣
║ Status:       {}
║ Timestamp:    {}
║ Duration:     {}ms
║ Violations:   {}
║ Warnings:     {}
╚════════════════════════════════════════════════════════════════╝
"#,
            status,
            result.timestamp.format("%Y-%m-%d %H:%M:%S UTC"),
            result.duration_ms,
            result.violations.len(),
            result.warnings.len(),
        );

        if !result.violations.is_empty() {
            report.push_str("\n## VIOLATIONS\n");
            for violation in &result.violations {
                report.push_str(&Self::format_violation(violation));
            }
        }

        if !result.warnings.is_empty() {
            report.push_str("\n## WARNINGS\n");
            for warning in &result.warnings {
                report.push_str(&Self::format_warning(warning));
            }
        }

        report
    }

    /// Format a summary of validation results
    pub fn format_summary(result: &ValidationResult) -> String {
        let metrics = Self::calculate_metrics(result);
        format!(
            r#"
╔════════════════════════════════════════════════════════════════╗
║ COMPLIANCE SUMMARY
╠════════════════════════════════════════════════════════════════╣
║ Total Violations:  {}
║   Critical:        {}
║   High:            {}
║   Medium:          {}
║   Low:             {}
║ Compliance Rate:   {:.1}%
║ Violation Rate:    {:.2} per 1000 lines
╚════════════════════════════════════════════════════════════════╝
"#,
            metrics.total_violations,
            metrics.critical,
            metrics.high,
            metrics.medium,
            metrics.low,
            metrics.compliance_rate,
            metrics.violation_rate,
        )
    }

    /// Format violations as JSON
    pub fn format_json(result: &ValidationResult) -> serde_json::Value {
        let violations: Vec<_> = result
            .violations
            .iter()
            .map(|v| {
                json!({
                    "id": v.id,
                    "requirement_id": v.requirement_id,
                    "type": v.violation_type,
                    "severity": format!("{:?}", v.severity),
                    "location": {
                        "file": v.location.file,
                        "line": v.location.line,
                        "column": v.location.column,
                        "entity": v.location.entity,
                    },
                    "description": v.description,
                    "impact": v.impact,
                    "remediation": {
                        "steps": v.remediation.steps,
                        "effort": v.remediation.effort_estimate,
                        "auto_fixable": v.remediation.auto_fixable,
                    },
                })
            })
            .collect();

        let warnings: Vec<_> = result
            .warnings
            .iter()
            .map(|w| {
                json!({
                    "message": w.message,
                    "severity": format!("{:?}", w.severity),
                    "location": w.location.as_ref().map(|l| {
                        json!({
                            "file": l.file,
                            "line": l.line,
                            "column": l.column,
                            "entity": l.entity,
                        })
                    }),
                })
            })
            .collect();

        json!({
            "status": if result.passed { "passed" } else { "failed" },
            "timestamp": result.timestamp.to_rfc3339(),
            "duration_ms": result.duration_ms,
            "violations": violations,
            "warnings": warnings,
            "summary": {
                "total_violations": result.violations.len(),
                "total_warnings": result.warnings.len(),
            }
        })
    }

    /// Group violations by various criteria
    pub fn group_violations(violations: &[ComplianceViolation]) -> GroupedViolations {
        let mut by_requirement: std::collections::HashMap<String, Vec<ComplianceViolation>> =
            std::collections::HashMap::new();
        let mut by_severity: std::collections::HashMap<String, Vec<ComplianceViolation>> =
            std::collections::HashMap::new();
        let mut by_location: std::collections::HashMap<String, Vec<ComplianceViolation>> =
            std::collections::HashMap::new();
        let mut by_type: std::collections::HashMap<String, Vec<ComplianceViolation>> =
            std::collections::HashMap::new();

        for violation in violations {
            by_requirement
                .entry(violation.requirement_id.clone())
                .or_insert_with(Vec::new)
                .push(violation.clone());

            by_severity
                .entry(format!("{:?}", violation.severity))
                .or_insert_with(Vec::new)
                .push(violation.clone());

            by_location
                .entry(violation.location.file.clone())
                .or_insert_with(Vec::new)
                .push(violation.clone());

            by_type
                .entry(violation.violation_type.clone())
                .or_insert_with(Vec::new)
                .push(violation.clone());
        }

        GroupedViolations {
            by_requirement,
            by_severity,
            by_location,
            by_type,
        }
    }

    // Private helper methods

    fn format_warning(warning: &ComplianceWarning) -> String {
        let location = warning
            .location
            .as_ref()
            .map(|l| {
                format!(
                    "{}:{}:{}",
                    l.file,
                    l.line.unwrap_or(0),
                    l.column.unwrap_or(0)
                )
            })
            .unwrap_or_else(|| "unknown".to_string());

        format!(
            "⚠ [{:?}] {} ({})\n",
            warning.severity, warning.message, location
        )
    }

    fn format_steps(steps: &[String]) -> String {
        steps
            .iter()
            .enumerate()
            .map(|(i, step)| format!("║ {}. {}\n", i + 1, step))
            .collect::<String>()
    }

    fn format_examples(examples: &[CodeExample]) -> String {
        examples
            .iter()
            .map(|ex| {
                format!(
                    "║ [{}]\n║ {}\n",
                    ex.language,
                    Self::indent_text(&ex.code, 2)
                )
            })
            .collect::<String>()
    }

    fn indent_text(text: &str, spaces: usize) -> String {
        let indent = " ".repeat(spaces);
        text.lines()
            .map(|line| format!("{}{}", indent, line))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn calculate_metrics(result: &ValidationResult) -> ComplianceMetrics {
        let mut critical = 0;
        let mut high = 0;
        let mut medium = 0;
        let mut low = 0;

        for violation in &result.violations {
            match violation.severity {
                ComplianceSeverity::Critical => critical += 1,
                ComplianceSeverity::High => high += 1,
                ComplianceSeverity::Medium => medium += 1,
                ComplianceSeverity::Low => low += 1,
                ComplianceSeverity::Info => {}
            }
        }

        let total_violations = result.violations.len();
        let compliance_rate = if total_violations == 0 { 100.0 } else { 0.0 };
        let violation_rate = (total_violations as f64 / 1000.0) * 1000.0;

        ComplianceMetrics {
            total_violations,
            critical,
            high,
            medium,
            low,
            compliance_rate,
            violation_rate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_format_violation() {
        let violation = ComplianceViolation {
            id: "viol-001".to_string(),
            requirement_id: "req-001".to_string(),
            violation_type: "missing_auth".to_string(),
            severity: ComplianceSeverity::Critical,
            location: ViolationLocation {
                file: "src/api.rs".to_string(),
                line: Some(42),
                column: Some(5),
                entity: Some("get_users".to_string()),
            },
            description: "Missing authentication".to_string(),
            evidence: "fn get_users() {}".to_string(),
            impact: "Unauthorized access".to_string(),
            remediation: RemediationGuide {
                steps: vec!["Add auth guard".to_string()],
                examples: vec![CodeExample {
                    language: "rust".to_string(),
                    code: "#[get(\"/users\")]\nfn get_users() {}".to_string(),
                }],
                effort_estimate: "10 minutes".to_string(),
                auto_fixable: true,
            },
            detected_at: Utc::now(),
        };

        let formatted = ComplianceViolationReporter::format_violation(&violation);
        assert!(formatted.contains("COMPLIANCE VIOLATION"));
        assert!(formatted.contains("viol-001"));
        assert!(formatted.contains("Critical"));
    }

    #[test]
    fn test_format_summary() {
        let result = ValidationResult {
            violations: vec![],
            warnings: vec![],
            passed: true,
            timestamp: Utc::now(),
            duration_ms: 100,
        };

        let summary = ComplianceViolationReporter::format_summary(&result);
        assert!(summary.contains("COMPLIANCE SUMMARY"));
        assert!(summary.contains("100.0%"));
    }

    #[test]
    fn test_format_json() {
        let result = ValidationResult {
            violations: vec![],
            warnings: vec![],
            passed: true,
            timestamp: Utc::now(),
            duration_ms: 100,
        };

        let json = ComplianceViolationReporter::format_json(&result);
        assert_eq!(json["status"], "passed");
        assert_eq!(json["duration_ms"], 100);
    }
}
