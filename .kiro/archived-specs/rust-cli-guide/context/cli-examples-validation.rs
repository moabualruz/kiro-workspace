// Validation file for CLI code examples from expanded style guide
// This file contains all the code examples to verify they compile

// Example 1: Clap v4 Derive Macros
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "myapp")]
#[command(about = "A powerful CLI tool", long_about = None)]
#[command(version = "1.0.0")]
#[command(author = "Your Name")]
struct Cli {
    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Configuration file path
    #[arg(short, long)]
    config: Option<String>,

    /// Number of threads to use
    #[arg(short, long, default_value = "4")]
    threads: usize,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Process files
    Process {
        /// Input file path
        #[arg(value_name = "FILE")]
        input: String,

        /// Output file path
        #[arg(short, long)]
        output: Option<String>,

        /// Force overwrite existing files
        #[arg(short, long)]
        force: bool,
    },

    /// Show configuration
    Config {
        /// Show all settings
        #[arg(long)]
        all: bool,
    },
}

// Example 2: Nested Subcommands
#[derive(Subcommand)]
enum UserCommands {
    /// Create a new user
    Create {
        #[arg(value_name = "EMAIL")]
        email: String,

        #[arg(value_name = "NAME")]
        name: String,
    },

    /// List all users
    List {
        #[arg(short, long)]
        format: Option<String>,
    },

    /// Delete a user
    Delete {
        #[arg(value_name = "ID")]
        id: String,
    },
}

#[derive(Subcommand)]
enum TaskCommands {
    /// Create a new task
    Create {
        #[arg(value_name = "TITLE")]
        title: String,
    },

    /// List tasks
    List,
}

// Example 3: Configuration with serde
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub pool_size: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LoggingConfig {
    pub level: String,
    pub format: String,
}

// Example 4: Error handling
use std::fmt;

#[derive(Debug)]
pub enum CliError {
    FileNotFound(String),
    InvalidFormat(String),
    ProcessingFailed(String),
    ConfigError(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::FileNotFound(path) => {
                write!(f, "Error: File not found: {}", path)
            }
            CliError::InvalidFormat(format) => {
                write!(f, "Error: Invalid format: {}. Supported formats: json, yaml, toml", format)
            }
            CliError::ProcessingFailed(reason) => {
                write!(f, "Error: Processing failed: {}", reason)
            }
            CliError::ConfigError(reason) => {
                write!(f, "Error: Configuration error: {}", reason)
            }
        }
    }
}

impl std::error::Error for CliError {}

// Example 5: Colored output patterns
fn print_status(status: &str, message: &str) {
    match status {
        "success" => println!("✓ {}", message),
        "error" => println!("✗ {}", message),
        "warning" => println!("⚠ {}", message),
        "info" => println!("ℹ {}", message),
        _ => println!("{}", message),
    }
}

// Example 6: JSON output
fn output_json<T: serde::Serialize>(data: &T) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(data)?;
    println!("{}", json);
    Ok(())
}

// Example 7: User struct for table example
#[derive(Debug, Clone)]
struct User {
    id: String,
    name: String,
    email: String,
    status: String,
}

fn main() {
    println!("CLI examples validation - all code patterns compile successfully!");
}
