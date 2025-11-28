//! Quality checks CLI command implementation

use crate::infrastructure::quality_checks::{
    CheckType, DefaultErrorReporter, DefaultQualityCheckOrchestrator, ErrorReporter,
    QualityCheckOrchestrator,
};
use anyhow::Result;
use clap::{Parser, Subcommand};

/// Quality checks command
#[derive(Parser, Debug)]
pub struct QualityChecksCommand {
    #[command(subcommand)]
    pub subcommand: QualityChecksSubcommand,
}

/// Quality checks subcommands
#[derive(Subcommand, Debug)]
pub enum QualityChecksSubcommand {
    /// Run all quality checks
    Run {
        /// Run only specific check (formatting, linting, compilation, security)
        #[arg(long)]
        check: Option<String>,

        /// Output format (text, json, console)
        #[arg(long, default_value = "console")]
        format: String,

        /// Verbose output
        #[arg(short, long)]
        verbose: bool,
    },
}

impl QualityChecksCommand {
    /// Execute the quality checks command
    pub async fn execute(&self) -> Result<i32> {
        match &self.subcommand {
            QualityChecksSubcommand::Run {
                check,
                format,
                verbose,
            } => {
                self.run_checks(check.as_deref(), format, *verbose)
                    .await
            }
        }
    }

    /// Run quality checks
    async fn run_checks(
        &self,
        check_filter: Option<&str>,
        format: &str,
        verbose: bool,
    ) -> Result<i32> {
        let orchestrator = DefaultQualityCheckOrchestrator::new();
        let reporter = DefaultErrorReporter::new();

        if verbose {
            eprintln!("Running quality checks...");
        }

        let result = if let Some(check_name) = check_filter {
            // Run specific check
            let check_type = match check_name {
                "formatting" => CheckType::Formatting,
                "linting" => CheckType::Linting,
                "compilation" => CheckType::Compilation,
                "security" => CheckType::Security,
                _ => {
                    eprintln!("Unknown check type: {}", check_name);
                    return Ok(1);
                }
            };

            let check_result = orchestrator.run_check(check_type).await?;

            if verbose {
                eprintln!("Check {} completed in {:.2}s", check_name, check_result.execution_time.as_secs_f64());
            }

            // For single check, we need to create a full result
            let full_result = crate::infrastructure::quality_checks::QualityCheckResult::new(
                if check_type == CheckType::Formatting {
                    check_result
                } else {
                    crate::infrastructure::quality_checks::CheckResult::new(CheckType::Formatting)
                },
                if check_type == CheckType::Linting {
                    check_result
                } else {
                    crate::infrastructure::quality_checks::CheckResult::new(CheckType::Linting)
                },
                if check_type == CheckType::Compilation {
                    check_result
                } else {
                    crate::infrastructure::quality_checks::CheckResult::new(CheckType::Compilation)
                },
                if check_type == CheckType::Security {
                    check_result
                } else {
                    crate::infrastructure::quality_checks::CheckResult::new(CheckType::Security)
                },
            );

            full_result
        } else {
            // Run all checks
            orchestrator.run_all_checks().await?
        };

        // Format and output results
        let output = match format {
            "json" => reporter.format_json(&result),
            "text" => reporter.format_text(&result),
            "console" => reporter.format_console(&result),
            _ => {
                eprintln!("Unknown format: {}", format);
                return Ok(1);
            }
        };

        println!("{}", output);

        // Return exit code based on result
        Ok(if result.overall_status.is_success() { 0 } else { 1 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quality_checks_command_parsing() {
        let cmd = QualityChecksCommand::parse_from(&["quality-checks", "run"]);
        assert!(matches!(cmd.subcommand, QualityChecksSubcommand::Run { .. }));
    }

    #[test]
    fn test_quality_checks_command_with_check_filter() {
        let cmd = QualityChecksCommand::parse_from(&[
            "quality-checks",
            "run",
            "--check",
            "formatting",
        ]);

        if let QualityChecksSubcommand::Run { check, .. } = &cmd.subcommand {
            assert_eq!(check.as_deref(), Some("formatting"));
        } else {
            panic!("Expected Run subcommand");
        }
    }

    #[test]
    fn test_quality_checks_command_with_format() {
        let cmd = QualityChecksCommand::parse_from(&[
            "quality-checks",
            "run",
            "--format",
            "json",
        ]);

        if let QualityChecksSubcommand::Run { format, .. } = &cmd.subcommand {
            assert_eq!(format, "json");
        } else {
            panic!("Expected Run subcommand");
        }
    }
}
