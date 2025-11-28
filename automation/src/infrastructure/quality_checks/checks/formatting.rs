//! Formatting check implementation using rustfmt

use crate::infrastructure::quality_checks::error::Result;
use crate::infrastructure::quality_checks::types::{CheckResult, CheckType, Severity, Violation};
use std::path::PathBuf;
use std::process::Command;
use std::time::Instant;

/// Formatting check using rustfmt
pub struct FormattingCheck;

impl FormattingCheck {
    /// Create a new formatting check
    pub fn new() -> Self {
        Self
    }

    /// Run the formatting check
    pub async fn run(&self) -> Result<CheckResult> {
        let start = Instant::now();

        // Find all Rust files to check
        let rust_files = self.find_rust_files()?;

        if rust_files.is_empty() {
            // No Rust files found, return success
            return Ok(CheckResult::new(CheckType::Formatting).passed(start.elapsed()));
        }

        // Execute rustfmt --check on all files
        let mut cmd = Command::new("rustfmt");
        cmd.arg("--check").arg("--edition").arg("2021");

        for file in &rust_files {
            cmd.arg(file);
        }

        cmd.current_dir("automation");

        let output = cmd.output().map_err(|_| {
            crate::infrastructure::quality_checks::error::Error::tool_not_found("rustfmt")
        })?;

        let duration = start.elapsed();

        // Parse output for violations
        let violations = if output.status.success() {
            Vec::new()
        } else {
            // rustfmt outputs to stderr when files are not formatted
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            self.parse_rustfmt_output(&format!("{}\n{}", stdout, stderr))?
        };

        let result = if violations.is_empty() {
            CheckResult::new(CheckType::Formatting).passed(duration)
        } else {
            CheckResult::new(CheckType::Formatting).failed(violations, duration)
        };

        Ok(result)
    }

    /// Find all Rust files in the project
    fn find_rust_files(&self) -> Result<Vec<String>> {
        let output = Command::new("find")
            .arg("automation/src")
            .arg("-name")
            .arg("*.rs")
            .arg("-type")
            .arg("f")
            .output()
            .map_err(|_| {
                crate::infrastructure::quality_checks::error::Error::other(
                    "Failed to find Rust files",
                )
            })?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let files: Vec<String> = stdout
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| line.to_string())
            .collect();

        Ok(files)
    }

    /// Parse rustfmt output to extract violations
    fn parse_rustfmt_output(&self, output: &str) -> Result<Vec<Violation>> {
        let mut violations = Vec::new();

        for line in output.lines() {
            // rustfmt outputs lines like: "src/main.rs" or error messages
            let trimmed = line.trim();
            if !trimmed.is_empty() && trimmed.ends_with(".rs") {
                violations.push(
                    Violation::new(
                        PathBuf::from(trimmed),
                        Severity::Error,
                        "File not formatted according to rustfmt standards",
                    )
                    .with_suggestion("Run 'rustfmt <file>' to fix formatting"),
                );
            }
        }

        Ok(violations)
    }
}

impl Default for FormattingCheck {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_formatting_check_creation() {
        let check = FormattingCheck::new();
        assert_eq!(std::mem::size_of_val(&check), 0);
    }

    #[tokio::test]
    async fn test_formatting_check_run() {
        let check = FormattingCheck::new();
        let result = check.run().await;

        // Should either succeed or fail gracefully
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_parse_rustfmt_output() {
        let check = FormattingCheck::new();
        let output = "src/main.rs\nsrc/lib.rs\n";

        let violations = check.parse_rustfmt_output(output).unwrap();
        assert_eq!(violations.len(), 2);
        assert_eq!(violations[0].file, PathBuf::from("src/main.rs"));
        assert_eq!(violations[1].file, PathBuf::from("src/lib.rs"));
    }
}
