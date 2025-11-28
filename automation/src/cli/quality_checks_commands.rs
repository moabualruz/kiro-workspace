//! Quality Checks CLI Commands
//!
//! Provides CLI interface for running quality checks (formatting, linting, compilation, security).
//! Supports individual check selection, multiple output formats, and detailed reporting.

use clap::Subcommand;
use crate::infrastructure::quality_checks::{
    QualityCheckOrchestrator, DefaultQualityCheckOrchestrator, ErrorReporter,
};
use crate::infrastructure::quality_checks::reporter::DefaultErrorReporter;
use crate::infrastructure::quality_checks::types::{CheckType, CheckResult, QualityCheckResult, CheckStatus, Severity};
use anyhow::Result;

/// Quality checks subcommands
#[derive(Subcommand, Debug)]
pub enum QualityChecksCommands {
    /// Run all quality checks
    Run {
        /// Specific check to run (formatting, linting, compilation, security)
        /// If not specified, runs all checks
        #[arg(long, value_parser = ["formatting", "linting", "compilation", "security"])]
        check: Option<String>,

        /// Enable verbose output with detailed information
        #[arg(short, long)]
        verbose: bool,

        /// Output format (text, json)
        #[arg(long, value_parser = ["text", "json"], default_value = "text")]
        format: String,
    },

    /// Run formatting check only
    Format {
        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,

        /// Output format (text, json)
        #[arg(long, value_parser = ["text", "json"], default_value = "text")]
        format: String,
    },

    /// Run linting check only
    Lint {
        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,

        /// Output format (text, json)
        #[arg(long, value_parser = ["text", "json"], default_value = "text")]
        format: String,
    },

    /// Run compilation check only
    Compile {
        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,

        /// Output format (text, json)
        #[arg(long, value_parser = ["text", "json"], default_value = "text")]
        format: String,
    },

    /// Run security audit only
    Audit {
        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,

        /// Output format (text, json)
        #[arg(long, value_parser = ["text", "json"], default_value = "text")]
        format: String,
    },
}

/// Handler for quality checks commands
pub struct QualityChecksCommandHandler;

impl QualityChecksCommandHandler {
    /// Create a new quality checks command handler
    pub fn new() -> Self {
        Self
    }

    /// Handle quality checks commands
    pub async fn handle(&self, command: QualityChecksCommands) -> Result<()> {
        match command {
            QualityChecksCommands::Run { check, verbose, format } => {
                self.handle_run(check, verbose, &format).await
            }
            QualityChecksCommands::Format { verbose, format } => {
                self.handle_format(verbose, &format).await
            }
            QualityChecksCommands::Lint { verbose, format } => {
                self.handle_lint(verbose, &format).await
            }
            QualityChecksCommands::Compile { verbose, format } => {
                self.handle_compile(verbose, &format).await
            }
            QualityChecksCommands::Audit { verbose, format } => {
                self.handle_audit(verbose, &format).await
            }
        }
    }

    /// Handle run all checks command
    async fn handle_run(&self, check: Option<String>, verbose: bool, format: &str) -> Result<()> {
        let orchestrator = DefaultQualityCheckOrchestrator::new();
        let reporter = DefaultErrorReporter::new();

        if let Some(check_type) = check {
            // Run specific check
            self.run_specific_check(&orchestrator, &reporter, &check_type, verbose, format)
                .await
        } else {
            // Run all checks
            let result = orchestrator.run_all_checks().await?;

            // Format and output results
            let output = match format {
                "json" => reporter.format_json(&result),
                _ => {
                    if verbose {
                        reporter.format_console(&result)
                    } else {
                        reporter.format_text(&result)
                    }
                }
            };

            println!("{}", output);

            // Exit with appropriate code
            if result.overall_status.is_success() {
                Ok(())
            } else {
                std::process::exit(1);
            }
        }
    }

    /// Handle format check command
    async fn handle_format(&self, verbose: bool, format: &str) -> Result<()> {
        let orchestrator = DefaultQualityCheckOrchestrator::new();
        let reporter = DefaultErrorReporter::new();

        let result = orchestrator
            .run_check(CheckType::Formatting)
            .await?;

        let output = match format {
            "json" => {
                let full_result = QualityCheckResult::new(
                    result.clone(),
                    CheckResult::new(CheckType::Linting)
                        .passed(std::time::Duration::ZERO),
                    CheckResult::new(CheckType::Compilation)
                        .passed(std::time::Duration::ZERO),
                    CheckResult::new(CheckType::Security)
                        .passed(std::time::Duration::ZERO),
                );
                reporter.format_json(&full_result)
            }
            _ => {
                if verbose {
                    format_check_console(&result)
                } else {
                    format_check_text(&result)
                }
            }
        };

        println!("{}", output);

        if result.is_success() {
            Ok(())
        } else {
            std::process::exit(1);
        }
    }

    /// Handle lint check command
    async fn handle_lint(&self, verbose: bool, format: &str) -> Result<()> {
        let orchestrator = DefaultQualityCheckOrchestrator::new();
        let reporter = DefaultErrorReporter::new();

        let result = orchestrator
            .run_check(CheckType::Linting)
            .await?;

        let output = match format {
            "json" => {
                let full_result = QualityCheckResult::new(
                    CheckResult::new(CheckType::Formatting)
                        .passed(std::time::Duration::ZERO),
                    result.clone(),
                    CheckResult::new(CheckType::Compilation)
                        .passed(std::time::Duration::ZERO),
                    CheckResult::new(CheckType::Security)
                        .passed(std::time::Duration::ZERO),
                );
                reporter.format_json(&full_result)
            }
            _ => {
                if verbose {
                    format_check_console(&result)
                } else {
                    format_check_text(&result)
                }
            }
        };

        println!("{}", output);

        if result.is_success() {
            Ok(())
        } else {
            std::process::exit(1);
        }
    }

    /// Handle compile check command
    async fn handle_compile(&self, verbose: bool, format: &str) -> Result<()> {
        let orchestrator = DefaultQualityCheckOrchestrator::new();
        let reporter = DefaultErrorReporter::new();

        let result = orchestrator
            .run_check(CheckType::Compilation)
            .await?;

        let output = match format {
            "json" => {
                let full_result = QualityCheckResult::new(
                    CheckResult::new(CheckType::Formatting)
                        .passed(std::time::Duration::ZERO),
                    CheckResult::new(CheckType::Linting)
                        .passed(std::time::Duration::ZERO),
                    result.clone(),
                    CheckResult::new(CheckType::Security)
                        .passed(std::time::Duration::ZERO),
                );
                reporter.format_json(&full_result)
            }
            _ => {
                if verbose {
                    format_check_console(&result)
                } else {
                    format_check_text(&result)
                }
            }
        };

        println!("{}", output);

        if result.is_success() {
            Ok(())
        } else {
            std::process::exit(1);
        }
    }

    /// Handle audit check command
    async fn handle_audit(&self, verbose: bool, format: &str) -> Result<()> {
        let orchestrator = DefaultQualityCheckOrchestrator::new();
        let reporter = DefaultErrorReporter::new();

        let result = orchestrator
            .run_check(CheckType::Security)
            .await?;

        let output = match format {
            "json" => {
                let full_result = QualityCheckResult::new(
                    CheckResult::new(CheckType::Formatting)
                        .passed(std::time::Duration::ZERO),
                    CheckResult::new(CheckType::Linting)
                        .passed(std::time::Duration::ZERO),
                    CheckResult::new(CheckType::Compilation)
                        .passed(std::time::Duration::ZERO),
                    result.clone(),
                );
                reporter.format_json(&full_result)
            }
            _ => {
                if verbose {
                    format_check_console(&result)
                } else {
                    format_check_text(&result)
                }
            }
        };

        println!("{}", output);

        if result.is_success() {
            Ok(())
        } else {
            std::process::exit(1);
        }
    }

    /// Run a specific check
    async fn run_specific_check(
        &self,
        orchestrator: &DefaultQualityCheckOrchestrator,
        reporter: &DefaultErrorReporter,
        check_type: &str,
        verbose: bool,
        format: &str,
    ) -> Result<()> {
        let check = match check_type {
            "formatting" => CheckType::Formatting,
            "linting" => CheckType::Linting,
            "compilation" => CheckType::Compilation,
            "security" => CheckType::Security,
            _ => {
                eprintln!("Invalid check type: {}. Use: formatting, linting, compilation, security", check_type);
                std::process::exit(2);
            }
        };

        let result = orchestrator.run_check(check).await?;

        let output = match format {
            "json" => {
                let full_result = QualityCheckResult::new(
                    if check == CheckType::Formatting {
                        result.clone()
                    } else {
                        CheckResult::new(CheckType::Formatting)
                            .passed(std::time::Duration::ZERO)
                    },
                    if check == CheckType::Linting {
                        result.clone()
                    } else {
                        CheckResult::new(CheckType::Linting)
                            .passed(std::time::Duration::ZERO)
                    },
                    if check == CheckType::Compilation {
                        result.clone()
                    } else {
                        CheckResult::new(CheckType::Compilation)
                            .passed(std::time::Duration::ZERO)
                    },
                    if check == CheckType::Security {
                        result.clone()
                    } else {
                        CheckResult::new(CheckType::Security)
                            .passed(std::time::Duration::ZERO)
                    },
                );
                reporter.format_json(&full_result)
            }
            _ => {
                if verbose {
                    format_check_console(&result)
                } else {
                    format_check_text(&result)
                }
            }
        };

        println!("{}", output);

        if result.is_success() {
            Ok(())
        } else {
            std::process::exit(1);
        }
    }
}

impl Default for QualityChecksCommandHandler {
    fn default() -> Self {
        Self::new()
    }
}

/// Format a single check result as text
fn format_check_text(check: &CheckResult) -> String {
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
fn format_check_console(check: &CheckResult) -> String {
    let status_str = match check.status {
        CheckStatus::Passed => "✓ PASSED",
        CheckStatus::Failed => "✗ FAILED",
        CheckStatus::Skipped => "⊘ SKIPPED",
    };

    let mut output = String::new();
    output.push_str(&format!(
        "{}: {} ({:.2}s)\n",
        check.check_type, status_str, check.execution_time.as_secs_f64()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handler_creation() {
        let handler = QualityChecksCommandHandler::new();
        assert_eq!(std::mem::size_of_val(&handler), 0);
    }

    #[test]
    fn test_default_handler() {
        let handler = QualityChecksCommandHandler::default();
        assert_eq!(std::mem::size_of_val(&handler), 0);
    }

    #[test]
    fn test_format_check_text_with_no_violations() {
        let check = CheckResult::new(CheckType::Formatting)
            .passed(std::time::Duration::from_secs(1));

        let output = format_check_text(&check);
        assert!(output.contains("Formatting"));
        assert!(output.contains("Passed"));
        assert!(output.contains("No violations"));
    }

    #[test]
    fn test_format_check_text_with_violations() {
        let violation = crate::infrastructure::quality_checks::Violation::new(
            std::path::PathBuf::from("src/main.rs"),
            Severity::Error,
            "File not formatted",
        )
        .with_line(42)
        .with_suggestion("Run rustfmt to fix");

        let check = CheckResult::new(CheckType::Formatting)
            .failed(vec![violation], std::time::Duration::from_secs(1));

        let output = format_check_text(&check);
        assert!(output.contains("Formatting"));
        assert!(output.contains("Failed"));
        assert!(output.contains("src/main.rs"));
        assert!(output.contains("42"));
        assert!(output.contains("File not formatted"));
        assert!(output.contains("Run rustfmt to fix"));
    }

    #[test]
    fn test_format_check_console_with_no_violations() {
        let check = CheckResult::new(CheckType::Linting)
            .passed(std::time::Duration::from_secs(2));

        let output = format_check_console(&check);
        assert!(output.contains("Linting"));
        assert!(output.contains("✓ PASSED"));
        assert!(output.contains("No violations"));
    }

    #[test]
    fn test_format_check_console_with_violations() {
        let violation = crate::infrastructure::quality_checks::Violation::new(
            std::path::PathBuf::from("src/lib.rs"),
            Severity::Warning,
            "Unnecessary clone",
        )
        .with_line(15)
        .with_column(10)
        .with_suggestion("Remove unnecessary clone");

        let check = CheckResult::new(CheckType::Linting)
            .failed(vec![violation], std::time::Duration::from_secs(2));

        let output = format_check_console(&check);
        assert!(output.contains("Linting"));
        assert!(output.contains("✗ FAILED"));
        assert!(output.contains("src/lib.rs"));
        assert!(output.contains("15:10"));
        assert!(output.contains("Unnecessary clone"));
        assert!(output.contains("⚠"));
    }

    #[test]
    fn test_format_check_text_with_multiple_violations() {
        let violations = vec![
            crate::infrastructure::quality_checks::Violation::new(
                std::path::PathBuf::from("src/main.rs"),
                Severity::Error,
                "Error 1",
            )
            .with_line(10),
            crate::infrastructure::quality_checks::Violation::new(
                std::path::PathBuf::from("src/lib.rs"),
                Severity::Warning,
                "Warning 1",
            )
            .with_line(20),
        ];

        let check = CheckResult::new(CheckType::Compilation)
            .failed(violations, std::time::Duration::from_secs(3));

        let output = format_check_text(&check);
        assert!(output.contains("Compilation"));
        assert!(output.contains("src/main.rs"));
        assert!(output.contains("src/lib.rs"));
        assert!(output.contains("Error 1"));
        assert!(output.contains("Warning 1"));
    }

    #[test]
    fn test_format_check_console_with_error_severity() {
        let violation = crate::infrastructure::quality_checks::Violation::new(
            std::path::PathBuf::from("Cargo.lock"),
            Severity::Error,
            "Vulnerability detected",
        )
        .with_suggestion("Update dependency");

        let check = CheckResult::new(CheckType::Security)
            .failed(vec![violation], std::time::Duration::from_secs(1));

        let output = format_check_console(&check);
        assert!(output.contains("Security"));
        assert!(output.contains("✗ FAILED"));
        assert!(output.contains("Vulnerability detected"));
        assert!(output.contains("✗")); // Error marker
    }

    #[test]
    fn test_format_check_console_with_info_severity() {
        let violation = crate::infrastructure::quality_checks::Violation::new(
            std::path::PathBuf::from("src/main.rs"),
            Severity::Info,
            "Info message",
        );

        let check = CheckResult::new(CheckType::Formatting)
            .failed(vec![violation], std::time::Duration::from_secs(1));

        let output = format_check_console(&check);
        assert!(output.contains("Info message"));
        assert!(output.contains("ℹ")); // Info marker
    }

    #[test]
    fn test_format_check_text_execution_time() {
        let check = CheckResult::new(CheckType::Linting)
            .passed(std::time::Duration::from_secs_f64(1.5));

        let output = format_check_text(&check);
        assert!(output.contains("1.50s"));
    }

    #[test]
    fn test_format_check_console_execution_time() {
        let check = CheckResult::new(CheckType::Compilation)
            .passed(std::time::Duration::from_secs_f64(2.75));

        let output = format_check_console(&check);
        assert!(output.contains("2.75s"));
    }
}
