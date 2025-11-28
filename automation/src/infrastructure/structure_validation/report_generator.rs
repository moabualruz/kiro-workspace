//! Report generation for validation results

use crate::infrastructure::structure_validation::report::{ValidationReport, ValidationStatus};
use serde_json::json;

/// Report output format
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    /// Human-readable console output
    Console,
    /// Machine-readable JSON output
    Json,
    /// GitHub Actions annotations
    GitHub,
}

/// Report generator for validation results
pub struct ReportGenerator;

impl ReportGenerator {
    /// Generate a report in the specified format
    pub fn generate(report: &ValidationReport, format: ReportFormat) -> String {
        match format {
            ReportFormat::Console => Self::generate_console(report),
            ReportFormat::Json => Self::generate_json(report),
            ReportFormat::GitHub => Self::generate_github(report),
        }
    }

    /// Generate a console-friendly report
    fn generate_console(report: &ValidationReport) -> String {
        let mut output = String::new();

        output.push_str("Structure Validation Report\n");
        output.push_str("===========================\n\n");

        for result in &report.results {
            output.push_str(&format!("{}: {}\n", result.validator, result.status));

            if !result.violations.is_empty() {
                for violation in &result.violations {
                    output.push_str(&format!(
                        "  [{}] {}: {}\n",
                        violation.severity, violation.violation_type, violation.message
                    ));

                    if let Some(location) = &violation.location {
                        output.push_str(&format!("      Location: {}\n", location));
                    }

                    if let Some(suggestion) = &violation.suggestion {
                        output.push_str(&format!("      Suggestion: {}\n", suggestion));
                    }
                }
            } else {
                output.push_str("  ✓ No violations found\n");
            }

            output.push('\n');
        }

        output.push_str(&format!("Overall Status: {}\n", report.overall_status));
        output.push_str(&format!(
            "Total Violations: {} (Errors: {}, Warnings: {})\n",
            report.violation_count(),
            report.error_count(),
            report.warning_count()
        ));
        output.push_str(&format!("Duration: {}ms\n", report.total_duration_ms));

        output
    }

    /// Generate a JSON report
    fn generate_json(report: &ValidationReport) -> String {
        let results: Vec<_> = report
            .results
            .iter()
            .map(|r| {
                json!({
                    "validator": r.validator,
                    "status": r.status.to_string(),
                    "violations": r.violations.iter().map(|v| {
                        json!({
                            "type": v.violation_type,
                            "severity": v.severity.to_string(),
                            "message": v.message,
                            "location": v.location,
                            "suggestion": v.suggestion,
                        })
                    }).collect::<Vec<_>>(),
                    "duration_ms": r.duration_ms,
                })
            })
            .collect();

        let json_report = json!({
            "results": results,
            "overall_status": report.overall_status.to_string(),
            "total_violations": report.violation_count(),
            "error_count": report.error_count(),
            "warning_count": report.warning_count(),
            "total_duration_ms": report.total_duration_ms,
        });

        serde_json::to_string_pretty(&json_report).unwrap_or_else(|_| "{}".to_string())
    }

    /// Generate GitHub Actions annotations
    fn generate_github(report: &ValidationReport) -> String {
        let mut output = String::new();

        for result in &report.results {
            for violation in &result.violations {
                let level = match violation.severity {
                    crate::infrastructure::structure_validation::report::ViolationSeverity::Warning => {
                        "warning"
                    }
                    crate::infrastructure::structure_validation::report::ViolationSeverity::Error => {
                        "error"
                    }
                };

                let location = violation
                    .location
                    .as_deref()
                    .unwrap_or("unknown location");

                output.push_str(&format!(
                    "::{} file={},title={}::{}\n",
                    level, location, result.validator, violation.message
                ));
            }
        }

        if output.is_empty() {
            output.push_str("::notice title=Validation::All validations passed successfully\n");
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::structure_validation::report::{
        Violation, ViolationSeverity, ValidationResult,
    };

    #[test]
    fn test_console_report_generation() {
        let mut report = ValidationReport::new();
        let mut result = ValidationResult::new("test_validator");
        result.add_violation(
            Violation::new("error", ViolationSeverity::Error, "Test error")
                .with_location("./test.rs"),
        );
        report.add_result(result);

        let output = ReportGenerator::generate(&report, ReportFormat::Console);
        assert!(output.contains("Structure Validation Report"));
        assert!(output.contains("test_validator"));
        assert!(output.contains("Test error"));
    }

    #[test]
    fn test_json_report_generation() {
        let report = ValidationReport::new();
        let output = ReportGenerator::generate(&report, ReportFormat::Json);
        assert!(output.contains("results"));
    }
}
