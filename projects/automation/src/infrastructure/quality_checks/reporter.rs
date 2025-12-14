//! Error reporting and formatting for quality checks

use crate::infrastructure::quality_checks::types::{CheckResult, QualityCheckResult, Severity};
use serde_json::json;
use std::fmt;

/// Trait for reporting quality check errors
pub trait ErrorReporter {
    /// Format results as JSON
    fn format_json(&self, result: &QualityCheckResult) -> String;

    /// Format results as human-readable text
    fn format_text(&self, result: &QualityCheckResult) -> String;

    /// Format results as colored console output
    fn format_console(&self, result: &QualityCheckResult) -> String;
}

/// Default error reporter implementation
pub struct DefaultErrorReporter;

impl DefaultErrorReporter {
    /// Create a new default error reporter
    pub fn new() -> Self {
        Self
    }

    /// Format a single check result as JSON
    fn format_check_json(&self, check: &CheckResult) -> serde_json::Value {
        json!({
            "check_type": check.check_type.to_string(),
            "status": check.status.to_string(),
            "violations": check.violations.iter().map(|v| {
                json!({
                    "file": v.file.to_string_lossy(),
                    "line": v.line,
                    "column": v.column,
                    "severity": v.severity.to_string(),
                    "message": v.message,
                    "suggestion": v.suggestion,
                })
            }).collect::<Vec<_>>(),
            "execution_time_ms": check.execution_time.as_millis(),
        })
    }

    /// Format a single check result as text
    fn format_check_text(&self, check: &CheckResult) -> String {
        let mut output = String::new();
        output.push_str(&format!(
            "{}: {} ({:.2}s)\n",
            check.check_type,
            check.status,
            check.execution_time.as_secs_f64()
        ));

        if check.violations.is_empty() {
            output.push_str("  ✓ No violations\n");
        } else {
            for violation in &check.violations {
                let location = if let Some(line) = violation.line {
                    if let Some(col) = violation.column {
                        format!("{}:{}:{}", violation.file.display(), line, col)
                    } else {
                        format!("{}:{}", violation.file.display(), line)
                    }
                } else {
                    violation.file.display().to_string()
                };

                output.push_str(&format!(
                    "  [{}] {}: {}\n",
                    violation.severity, location, violation.message
                ));

                if let Some(suggestion) = &violation.suggestion {
                    output.push_str(&format!("      → {}\n", suggestion));
                }
            }
        }

        output
    }

    /// Format a single check result as colored console output
    fn format_check_console(&self, check: &CheckResult) -> String {
        let status_str = match check.status {
            crate::infrastructure::quality_checks::types::CheckStatus::Passed => "✓ PASSED",
            crate::infrastructure::quality_checks::types::CheckStatus::Failed => "✗ FAILED",
            crate::infrastructure::quality_checks::types::CheckStatus::Skipped => "⊘ SKIPPED",
        };

        let mut output = String::new();
        output.push_str(&format!(
            "{}: {} ({:.2}s)\n",
            check.check_type,
            status_str,
            check.execution_time.as_secs_f64()
        ));

        if check.violations.is_empty() {
            output.push_str("  ✓ No violations\n");
        } else {
            for violation in &check.violations {
                let location = if let Some(line) = violation.line {
                    if let Some(col) = violation.column {
                        format!("{}:{}:{}", violation.file.display(), line, col)
                    } else {
                        format!("{}:{}", violation.file.display(), line)
                    }
                } else {
                    violation.file.display().to_string()
                };

                let severity_marker = match violation.severity {
                    Severity::Info => "ℹ",
                    Severity::Warning => "⚠",
                    Severity::Error => "✗",
                };

                output.push_str(&format!(
                    "  {} {}: {}\n",
                    severity_marker, location, violation.message
                ));

                if let Some(suggestion) = &violation.suggestion {
                    output.push_str(&format!("      → {}\n", suggestion));
                }
            }
        }

        output
    }
}

impl Default for DefaultErrorReporter {
    fn default() -> Self {
        Self::new()
    }
}

impl ErrorReporter for DefaultErrorReporter {
    fn format_json(&self, result: &QualityCheckResult) -> String {
        let json_result = json!({
            "overall_status": result.overall_status.to_string(),
            "checks": {
                "formatting": self.format_check_json(&result.formatting),
                "linting": self.format_check_json(&result.linting),
                "compilation": self.format_check_json(&result.compilation),
                "security": self.format_check_json(&result.security),
            },
            "total_violations": result.all_violations().len(),
        });

        serde_json::to_string_pretty(&json_result)
            .unwrap_or_else(|_| "Failed to serialize results to JSON".to_string())
    }

    fn format_text(&self, result: &QualityCheckResult) -> String {
        let mut output = String::new();
        output.push_str("Quality Check Results\n");
        output.push_str("====================\n\n");

        output.push_str(&self.format_check_text(&result.formatting));
        output.push('\n');
        output.push_str(&self.format_check_text(&result.linting));
        output.push('\n');
        output.push_str(&self.format_check_text(&result.compilation));
        output.push('\n');
        output.push_str(&self.format_check_text(&result.security));
        output.push('\n');

        output.push_str("Summary\n");
        output.push_str("-------\n");
        output.push_str(&format!("{}\n", result.overall_status));
        output.push_str(&format!(
            "Total violations: {}\n",
            result.all_violations().len()
        ));

        output
    }

    fn format_console(&self, result: &QualityCheckResult) -> String {
        let mut output = String::new();
        output.push_str("Quality Check Results\n");
        output.push_str("====================\n\n");

        output.push_str(&self.format_check_console(&result.formatting));
        output.push('\n');
        output.push_str(&self.format_check_console(&result.linting));
        output.push('\n');
        output.push_str(&self.format_check_console(&result.compilation));
        output.push('\n');
        output.push_str(&self.format_check_console(&result.security));
        output.push('\n');

        output.push_str("Summary\n");
        output.push_str("-------\n");
        output.push_str(&format!("{}\n", result.overall_status));
        output.push_str(&format!(
            "Total violations: {}\n",
            result.all_violations().len()
        ));

        output
    }
}

impl fmt::Display for DefaultErrorReporter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DefaultErrorReporter")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::quality_checks::types::{CheckResult, CheckStatus, CheckType};
    use std::time::Duration;

    #[test]
    fn test_reporter_creation() {
        let reporter = DefaultErrorReporter::new();
        assert_eq!(reporter.to_string(), "DefaultErrorReporter");
    }

    #[test]
    fn test_format_json() {
        let reporter = DefaultErrorReporter::new();
        let result = QualityCheckResult::new(
            CheckResult::new(CheckType::Formatting).passed(Duration::from_secs(1)),
            CheckResult::new(CheckType::Linting).passed(Duration::from_secs(1)),
            CheckResult::new(CheckType::Compilation).passed(Duration::from_secs(1)),
            CheckResult::new(CheckType::Security).passed(Duration::from_secs(1)),
        );

        let json = reporter.format_json(&result);
        assert!(json.contains("overall_status"));
        assert!(json.contains("checks"));
    }

    #[test]
    fn test_format_text() {
        let reporter = DefaultErrorReporter::new();
        let result = QualityCheckResult::new(
            CheckResult::new(CheckType::Formatting).passed(Duration::from_secs(1)),
            CheckResult::new(CheckType::Linting).passed(Duration::from_secs(1)),
            CheckResult::new(CheckType::Compilation).passed(Duration::from_secs(1)),
            CheckResult::new(CheckType::Security).passed(Duration::from_secs(1)),
        );

        let text = reporter.format_text(&result);
        assert!(text.contains("Quality Check Results"));
        assert!(text.contains("Summary"));
    }

    #[test]
    fn test_format_console() {
        let reporter = DefaultErrorReporter::new();
        let result = QualityCheckResult::new(
            CheckResult::new(CheckType::Formatting).passed(Duration::from_secs(1)),
            CheckResult::new(CheckType::Linting).passed(Duration::from_secs(1)),
            CheckResult::new(CheckType::Compilation).passed(Duration::from_secs(1)),
            CheckResult::new(CheckType::Security).passed(Duration::from_secs(1)),
        );

        let console = reporter.format_console(&result);
        assert!(console.contains("Quality Check Results"));
        assert!(console.contains("✓ PASSED"));
    }
}
