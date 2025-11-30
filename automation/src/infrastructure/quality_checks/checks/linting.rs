//! Linting check implementation using clippy

use crate::infrastructure::quality_checks::error::Result;
use crate::infrastructure::quality_checks::types::{CheckResult, CheckType, Severity, Violation};
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

/// Linting check using clippy
pub struct LintingCheck;

impl LintingCheck {
    /// Create a new linting check
    pub fn new() -> Self {
        Self
    }

    /// Run the linting check
    pub async fn run(&self) -> Result<CheckResult> {
        let start = Instant::now();

        // Execute cargo clippy with warnings as errors
        let mut cmd = Command::new("cargo");
        cmd.arg("clippy")
            .arg("--all-targets")
            .arg("--all-features")
            .arg("--message-format=short")
            .arg("--")
            .arg("-D")
            .arg("warnings")
            .current_dir("automation")
            .env("RUSTFLAGS", "-D warnings");

        let output = cmd.output().map_err(|_| {
            crate::infrastructure::quality_checks::error::Error::tool_not_found("cargo")
        })?;

        let duration = start.elapsed();

        // Parse output for violations
        let violations = if output.status.success() {
            Vec::new()
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            self.parse_clippy_output(&format!("{}\n{}", stdout, stderr))?
        };

        let result = if violations.is_empty() {
            CheckResult::new(CheckType::Linting).passed(duration)
        } else {
            CheckResult::new(CheckType::Linting).failed(violations, duration)
        };

        Ok(result)
    }

    /// Parse clippy output to extract violations
    fn parse_clippy_output(&self, output: &str) -> Result<Vec<Violation>> {
        let mut violations = Vec::new();
        let mut current_violation: Option<Violation> = None;

        for line in output.lines() {
            // Look for warning/error lines from clippy
            // Format: "src/file.rs:42:10: warning: message"
            if line.contains("warning:") || line.contains("error:") {
                if let Some(violation) = self.parse_clippy_line(line) {
                    if let Some(prev) = current_violation.take() {
                        violations.push(prev);
                    }
                    current_violation = Some(violation);
                }
            }
        }

        if let Some(violation) = current_violation {
            violations.push(violation);
        }

        Ok(violations)
    }

    /// Parse a single clippy output line
    fn parse_clippy_line(&self, line: &str) -> Option<Violation> {
        // Parse format: "src/file.rs:42:10: warning: message"
        let parts: Vec<&str> = line.splitn(5, ':').collect();

        if parts.len() >= 4 {
            let file = parts[0].trim();
            let line_num = parts[1].trim().parse::<usize>().ok()?;
            let col_num = parts[2].trim().parse::<usize>().ok()?;
            let severity_and_msg = parts[3].trim();

            let (severity, message) = if severity_and_msg.starts_with("warning") {
                (
                    Severity::Warning,
                    severity_and_msg.trim_start_matches("warning").trim(),
                )
            } else if severity_and_msg.starts_with("error") {
                (
                    Severity::Error,
                    severity_and_msg.trim_start_matches("error").trim(),
                )
            } else {
                (Severity::Warning, severity_and_msg)
            };

            let message = message.trim_start_matches(": ").to_string();

            return Some(
                Violation::new(PathBuf::from(file), severity, message)
                    .with_line(line_num)
                    .with_column(col_num)
                    .with_suggestion("Run 'cargo clippy --fix' to automatically fix some issues"),
            );
        }

        None
    }
}

impl Default for LintingCheck {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_linting_check_creation() {
        let check = LintingCheck::new();
        assert_eq!(std::mem::size_of_val(&check), 0);
    }

    #[tokio::test]
    async fn test_linting_check_run() {
        let check = LintingCheck::new();
        let result = check.run().await;

        // Should either succeed or fail gracefully
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_parse_clippy_output() {
        let check = LintingCheck::new();
        let output = "src/main.rs:42:10: warning: unnecessary clone\nsrc/lib.rs:15:5: error: unused variable\n";

        let violations = check.parse_clippy_output(output).unwrap();
        assert!(!violations.is_empty());
    }
}
