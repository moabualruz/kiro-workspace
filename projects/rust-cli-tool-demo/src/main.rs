//! Full-Featured CLI Tool Demo
//!
//! This demonstrates best practices for building CLI applications in Rust.

use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CliError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::Error),
    #[error("Invalid input: {0}")]
    InvalidInput(String),
}

/// A full-featured CLI tool demonstrating best practices
#[derive(Parser)]
#[command(name = "cli-demo")]
#[command(about = "A demonstration of Rust CLI best practices", long_about = None)]
#[command(version = "0.1.0")]
#[command(author = "Rust CLI Guide")]
struct Cli {
    /// Enable verbose output
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Output format
    #[arg(short, long, global = true, default_value = "text")]
    format: OutputFormat,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Clone, Copy)]
enum OutputFormat {
    Text,
    Json,
}

impl std::str::FromStr for OutputFormat {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "text" => Ok(OutputFormat::Text),
            "json" => Ok(OutputFormat::Json),
            _ => Err(format!("Unknown format: {}", s)),
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Process text files
    Process {
        /// Input file path
        #[arg(value_name = "FILE")]
        input: PathBuf,

        /// Output file path (optional)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Operation to perform
        #[arg(short, long, default_value = "uppercase")]
        operation: String,
    },

    /// Analyze data
    Analyze {
        /// Data to analyze
        #[arg(value_name = "DATA")]
        data: String,

        /// Analysis type
        #[arg(short, long, default_value = "stats")]
        analysis_type: String,
    },

    /// Configuration management
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Show current configuration
    Show,

    /// Set a configuration value
    Set {
        /// Configuration key
        key: String,

        /// Configuration value
        value: String,
    },

    /// Reset configuration to defaults
    Reset,
}

#[derive(Debug, Serialize, Deserialize)]
struct ProcessResult {
    input_file: String,
    operation: String,
    lines_processed: usize,
    success: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct AnalysisResult {
    data: String,
    analysis_type: String,
    word_count: usize,
    char_count: usize,
    line_count: usize,
}

fn main() -> Result<(), CliError> {
    let cli = Cli::parse();

    if cli.verbose {
        eprintln!("Verbose mode enabled");
    }

    match cli.command {
        Commands::Process {
            input,
            output,
            operation,
        } => {
            handle_process(&input, output, &operation, cli.verbose, cli.format)?;
        }
        Commands::Analyze {
            data,
            analysis_type,
        } => {
            handle_analyze(&data, &analysis_type, cli.verbose, cli.format)?;
        }
        Commands::Config { action } => {
            handle_config(action, cli.verbose, cli.format)?;
        }
    }

    Ok(())
}

fn handle_process(
    input: &PathBuf,
    output: Option<PathBuf>,
    operation: &str,
    verbose: bool,
    format: OutputFormat,
) -> Result<(), CliError> {
    if verbose {
        eprintln!("Processing file: {:?}", input);
    }

    let content = fs::read_to_string(input)?;
    let lines: Vec<&str> = content.lines().collect();

    let processed = match operation {
        "uppercase" => lines.iter().map(|l| l.to_uppercase()).collect::<Vec<_>>(),
        "lowercase" => lines.iter().map(|l| l.to_lowercase()).collect::<Vec<_>>(),
        "reverse" => lines
            .iter()
            .map(|l| l.chars().rev().collect::<String>())
            .collect::<Vec<_>>(),
        _ => return Err(CliError::InvalidInput(format!("Unknown operation: {}", operation))),
    };

    let result = ProcessResult {
        input_file: input.to_string_lossy().to_string(),
        operation: operation.to_string(),
        lines_processed: processed.len(),
        success: true,
    };

    if let Some(output_path) = output {
        let output_content = processed.join("\n");
        fs::write(&output_path, output_content)?;
        if verbose {
            eprintln!("Output written to: {:?}", output_path);
        }
    }

    output_result(&result, format)?;
    Ok(())
}

fn handle_analyze(
    data: &str,
    analysis_type: &str,
    verbose: bool,
    format: OutputFormat,
) -> Result<(), CliError> {
    if verbose {
        eprintln!("Analyzing data with type: {}", analysis_type);
    }

    if analysis_type != "stats" {
        return Err(CliError::InvalidInput(format!(
            "Unknown analysis type: {}",
            analysis_type
        )));
    }

    let result = AnalysisResult {
        data: data.to_string(),
        analysis_type: analysis_type.to_string(),
        word_count: data.split_whitespace().count(),
        char_count: data.len(),
        line_count: data.lines().count(),
    };

    output_result(&result, format)?;
    Ok(())
}

fn handle_config(
    action: ConfigAction,
    verbose: bool,
    format: OutputFormat,
) -> Result<(), CliError> {
    match action {
        ConfigAction::Show => {
            if verbose {
                eprintln!("Showing configuration");
            }
            let config = serde_json::json!({
                "version": "0.1.0",
                "debug": false,
                "output_format": "text"
            });
            output_result(&config, format)?;
        }
        ConfigAction::Set { key, value } => {
            if verbose {
                eprintln!("Setting {} = {}", key, value);
            }
            println!("Configuration updated: {} = {}", key, value);
        }
        ConfigAction::Reset => {
            if verbose {
                eprintln!("Resetting configuration");
            }
            println!("Configuration reset to defaults");
        }
    }
    Ok(())
}

fn output_result<T: Serialize + std::fmt::Debug>(result: &T, format: OutputFormat) -> Result<(), CliError> {
    match format {
        OutputFormat::Text => {
            println!("{:#?}", result);
        }
        OutputFormat::Json => {
            let json = serde_json::to_string_pretty(result)?;
            println!("{}", json);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_format_parsing() {
        let text: OutputFormat = "text".parse().unwrap();
        assert!(matches!(text, OutputFormat::Text));

        let json: OutputFormat = "json".parse().unwrap();
        assert!(matches!(json, OutputFormat::Json));
    }

    #[test]
    fn test_invalid_format() {
        let result: Result<OutputFormat, _> = "invalid".parse();
        assert!(result.is_err());
    }
}
