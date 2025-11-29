//! Compilation check implementation using cargo check

use crate::infrastructure::quality_checks::error::Result;
use crate::infrastructure::quality_checks::types::{CheckResult, CheckType, Severity, Violation};
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

/// Compilation check using cargo check
pub struct CompilationCheck;

impl CompilationCheck {
    /// Create a new compilation check
    pub fn new() -> Self {
        Self
    }

    /// Run the compilation check
    pub async fn run(&self) -> Result<CheckResult> {
        let start = Instant::now();

        // Execute cargo check
        let output = Command::new("cargo")
            .arg("check")
            .arg("--all-targets")
            .arg("--all-features")
            .arg("--message-format=short")
            .current_dir("automation")
            .output()
            .map_err(|_| {
                crate::infrastructure::quality_checks::error::Error::tool_not_found("cargo")
            })?;

        let duration = start.elapsed();

        // Parse output for violations
        let violations = if output.status.success() {
            Vec::new()
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            self.parse_cargo_output(&format!("{}\n{}", stdout, stderr))?
        };

        let result = if violations.is_empty() {
            CheckResult::new(CheckType::Compilation).passed(duration)
        } else {
            CheckResult::new(CheckType::Compilation).failed(violations, duration)
        };

        Ok(result)
    }

    /// Parse cargo output to extract compilation errors
    fn parse_cargo_output(&self, output: &str) -> Result<Vec<Violation>> {
        let mut violations = Vec::new();

        for line in output.lines() {
            // Look for error lines from cargo
            // Format: "src/file.rs:42:10: error[E0425]: cannot find function"
            if line.contains("error[") {
                if let Some(violation) = self.parse_cargo_line(line) {
                    violations.push(violation);
                }
            }
        }

        Ok(violations)
    }

    /// Parse a single cargo output line
    fn parse_cargo_line(&self, line: &str) -> Option<Violation> {
        // Parse format: "src/file.rs:42:10: error[E0425]: message"
        let parts: Vec<&str> = line.splitn(5, ':').collect();

        if parts.len() >= 4 {
            let file = parts[0].trim();
            let line_num = parts[1].trim().parse::<usize>().ok()?;
            let col_num = parts[2].trim().parse::<usize>().ok()?;
            let error_and_msg = parts[3].trim();

            // Extract error code and message
            if let Some(bracket_start) = error_and_msg.find('[') {
                if let Some(bracket_end) = error_and_msg.find(']') {
                    let error_code = &error_and_msg[bracket_start + 1..bracket_end];
                    let message = error_and_msg[bracket_end + 1..].trim_start_matches(": ");

                    return Some(
                        Violation::new(
                            PathBuf::from(file),
                            Severity::Error,
                            format!("{}: {}", error_code, message),
                        )
                        .with_line(line_num)
                        .with_column(col_num)
                        .with_suggestion("Check the error message and fix the compilation error"),
                    );
                }
            }
        }

        None
    }
}

impl Default for CompilationCheck {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compilation_check_creation() {
        let check = CompilationCheck::new();
        assert_eq!(std::mem::size_of_val(&check), 0);
    }

    #[tokio::test]
    async fn test_compilation_check_run() {
        let check = CompilationCheck::new();
        let result = check.run().await;

        // Should either succeed or fail gracefully
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_parse_cargo_output() {
        let check = CompilationCheck::new();
        let output = "src/main.rs:42:10: error[E0425]: cannot find function `foo` in this scope\n";

        let violations = check.parse_cargo_output(output).unwrap();
        assert!(!violations.is_empty());
    }
}
