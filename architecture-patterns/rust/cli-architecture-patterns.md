# CLI Architecture Patterns

## Overview

CLI applications have unique architectural requirements compared to web services. This guide covers patterns specific to building robust, user-friendly command-line tools in Rust, including command dispatch, configuration management, error handling, and interactive patterns.

## Key Concepts

- **Command Dispatch**: Routing user input to appropriate handlers
- **Subcommand Hierarchy**: Organizing commands into logical groups
- **Configuration Management**: Loading and managing application configuration
- **Error Handling**: Providing user-friendly error messages
- **Interactive Patterns**: Building interactive CLI experiences
- **Exit Codes**: Communicating success/failure to the shell

## Command Dispatch Patterns

### Enum-Based Dispatch

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "myapp")]
#[command(about = "A CLI application", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new user
    CreateUser {
        #[arg(short, long)]
        email: String,
        #[arg(short, long)]
        name: String,
    },
    /// List all users
    ListUsers {
        #[arg(short, long, default_value = "10")]
        limit: u32,
    },
    /// Delete a user
    DeleteUser {
        #[arg(short, long)]
        id: u64,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::CreateUser { email, name } => {
            create_user(&email, &name).await?;
        }
        Commands::ListUsers { limit } => {
            list_users(limit).await?;
        }
        Commands::DeleteUser { id } => {
            delete_user(id).await?;
        }
    }

    Ok(())
}
```

### Trait-Based Dispatch

```rust
pub trait Command: Send + Sync {
    async fn execute(&self) -> Result<()>;
}

pub struct CreateUserCommand {
    pub email: String,
    pub name: String,
}

impl Command for CreateUserCommand {
    async fn execute(&self) -> Result<()> {
        println!("Creating user: {} ({})", self.name, self.email);
        Ok(())
    }
}

pub struct ListUsersCommand {
    pub limit: u32,
}

impl Command for ListUsersCommand {
    async fn execute(&self) -> Result<()> {
        println!("Listing {} users", self.limit);
        Ok(())
    }
}

pub struct CommandDispatcher;

impl CommandDispatcher {
    pub async fn dispatch(cmd: Box<dyn Command>) -> Result<()> {
        cmd.execute().await
    }
}
```

## Configuration Management

### Configuration File Loading

```rust
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub database: DatabaseConfig,
    pub server: ServerConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub pool_size: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub format: String,
}

impl Config {
    pub fn from_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config = toml::from_str(&content)?;
        Ok(config)
    }

    pub fn from_env() -> Result<Self> {
        Ok(Config {
            database: DatabaseConfig {
                url: std::env::var("DATABASE_URL")?,
                pool_size: std::env::var("DB_POOL_SIZE")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(10),
            },
            server: ServerConfig {
                host: std::env::var("SERVER_HOST").unwrap_or_else(|_| "localhost".to_string()),
                port: std::env::var("SERVER_PORT")
                    .ok()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(8080),
            },
            logging: LoggingConfig {
                level: std::env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string()),
                format: std::env::var("LOG_FORMAT").unwrap_or_else(|_| "json".to_string()),
            },
        })
    }

    pub fn merge(file_config: Self, env_config: Self) -> Self {
        // Environment variables override file config
        Config {
            database: DatabaseConfig {
                url: if std::env::var("DATABASE_URL").is_ok() {
                    env_config.database.url
                } else {
                    file_config.database.url
                },
                pool_size: if std::env::var("DB_POOL_SIZE").is_ok() {
                    env_config.database.pool_size
                } else {
                    file_config.database.pool_size
                },
            },
            server: env_config.server,
            logging: env_config.logging,
        }
    }
}
```

### Configuration Builder

```rust
pub struct ConfigBuilder {
    config_file: Option<String>,
    database_url: Option<String>,
    log_level: Option<String>,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        ConfigBuilder {
            config_file: None,
            database_url: None,
            log_level: None,
        }
    }

    pub fn with_config_file(mut self, path: String) -> Self {
        self.config_file = Some(path);
        self
    }

    pub fn with_database_url(mut self, url: String) -> Self {
        self.database_url = Some(url);
        self
    }

    pub fn with_log_level(mut self, level: String) -> Self {
        self.log_level = Some(level);
        self
    }

    pub fn build(self) -> Result<Config> {
        let mut config = if let Some(path) = self.config_file {
            Config::from_file(Path::new(&path))?
        } else {
            Config::default()
        };

        if let Some(url) = self.database_url {
            config.database.url = url;
        }

        if let Some(level) = self.log_level {
            config.logging.level = level;
        }

        Ok(config)
    }
}
```

## Error Handling for CLI

### User-Friendly Error Messages

```rust
use std::fmt;

#[derive(Debug)]
pub enum CliError {
    ConfigNotFound(String),
    InvalidConfig(String),
    DatabaseError(String),
    ValidationError(String),
    IoError(std::io::Error),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::ConfigNotFound(path) => {
                write!(f, "Configuration file not found: {}", path)
            }
            CliError::InvalidConfig(msg) => {
                write!(f, "Invalid configuration: {}", msg)
            }
            CliError::DatabaseError(msg) => {
                write!(f, "Database error: {}", msg)
            }
            CliError::ValidationError(msg) => {
                write!(f, "Validation error: {}", msg)
            }
            CliError::IoError(e) => {
                write!(f, "IO error: {}", e)
            }
        }
    }
}

impl std::error::Error for CliError {}

pub fn handle_error(error: CliError) -> ! {
    eprintln!("Error: {}", error);
    std::process::exit(1);
}

pub fn handle_result<T>(result: Result<T, CliError>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => handle_error(error),
    }
}
```

### Exit Codes

```rust
pub enum ExitCode {
    Success = 0,
    GeneralError = 1,
    MisusedCommand = 2,
    ConfigError = 3,
    DatabaseError = 4,
    ValidationError = 5,
}

impl From<ExitCode> for i32 {
    fn from(code: ExitCode) -> Self {
        code as i32
    }
}

#[tokio::main]
async fn main() {
    let result = run().await;
    
    let exit_code = match result {
        Ok(_) => ExitCode::Success,
        Err(CliError::ConfigNotFound(_)) => ExitCode::ConfigError,
        Err(CliError::DatabaseError(_)) => ExitCode::DatabaseError,
        Err(CliError::ValidationError(_)) => ExitCode::ValidationError,
        Err(_) => ExitCode::GeneralError,
    };

    std::process::exit(exit_code.into());
}
```

## Interactive CLI Patterns

### Interactive Prompts

```rust
use dialoguer::{Input, Select, Confirm};

pub async fn interactive_create_user() -> Result<()> {
    let email: String = Input::new()
        .with_prompt("Email")
        .validate_with(|input: &String| {
            if input.contains('@') {
                Ok(())
            } else {
                Err("Invalid email")
            }
        })
        .interact_text()?;

    let name: String = Input::new()
        .with_prompt("Name")
        .interact_text()?;

    let role = Select::new()
        .with_prompt("Role")
        .items(&["Admin", "User", "Guest"])
        .interact()?;

    let confirm = Confirm::new()
        .with_prompt("Create user?")
        .interact()?;

    if confirm {
        create_user(&email, &name, role).await?;
        println!("User created successfully!");
    }

    Ok(())
}
```

### Progress Indicators

```rust
use indicatif::{ProgressBar, ProgressStyle};

pub async fn process_items_with_progress(items: Vec<Item>) -> Result<()> {
    let pb = ProgressBar::new(items.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")?
            .progress_chars("#>-")
    );

    for item in items {
        process_item(&item).await?;
        pb.inc(1);
    }

    pb.finish_with_message("Done!");
    Ok(())
}
```

### REPL Pattern

```rust
use rustyline::DefaultEditor;

pub async fn repl() -> Result<()> {
    let mut rl = DefaultEditor::new()?;
    
    loop {
        let readline = rl.readline(">> ");
        
        match readline {
            Ok(line) => {
                rl.add_history_entry(&line)?;
                
                match line.trim() {
                    "exit" | "quit" => break,
                    "help" => print_help(),
                    cmd => {
                        if let Err(e) = execute_command(cmd).await {
                            eprintln!("Error: {}", e);
                        }
                    }
                }
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("^C");
                break;
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                println!("^D");
                break;
            }
            Err(err) => {
                eprintln!("Error: {:?}", err);
                break;
            }
        }
    }

    Ok(())
}
```

## Signal Handling

### Graceful Shutdown

```rust
use tokio::signal;

pub async fn run_with_shutdown() -> Result<()> {
    let shutdown = signal::ctrl_c();
    
    tokio::select! {
        _ = shutdown => {
            println!("Shutting down...");
            cleanup().await?;
        }
        result = main_loop() => {
            result?;
        }
    }

    Ok(())
}

pub async fn main_loop() -> Result<()> {
    loop {
        // Main application logic
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
}

async fn cleanup() -> Result<()> {
    println!("Cleaning up resources...");
    Ok(())
}
```

## Output Formatting

### Colored Output

```rust
use colored::*;

pub fn print_success(msg: &str) {
    println!("{}", msg.green());
}

pub fn print_error(msg: &str) {
    eprintln!("{}", msg.red());
}

pub fn print_warning(msg: &str) {
    eprintln!("{}", msg.yellow());
}

pub fn print_info(msg: &str) {
    println!("{}", msg.cyan());
}
```

### Structured Output

```rust
use serde_json::json;

pub fn output_json<T: serde::Serialize>(data: &T) -> Result<()> {
    let json = serde_json::to_string_pretty(data)?;
    println!("{}", json);
    Ok(())
}

pub fn output_table(headers: &[&str], rows: Vec<Vec<String>>) {
    println!("{}", headers.join("\t"));
    for row in rows {
        println!("{}", row.join("\t"));
    }
}
```

## Best Practices

1. **Clear Command Structure**: Use subcommands to organize functionality
2. **Helpful Error Messages**: Provide context and suggestions for errors
3. **Configuration Flexibility**: Support config files, environment variables, and CLI flags
4. **Interactive When Appropriate**: Use interactive prompts for complex operations
5. **Progress Feedback**: Show progress for long-running operations
6. **Graceful Shutdown**: Handle signals for clean shutdown
7. **Exit Codes**: Use meaningful exit codes for scripting
8. **Documentation**: Provide clear help text for all commands

## Common Pitfalls

- **Unclear Error Messages**: Don't just print error codes; explain what went wrong
- **No Configuration Support**: Always support configuration files and environment variables
- **Blocking Operations**: Use async/await for I/O-bound operations
- **No Signal Handling**: Always handle Ctrl+C gracefully
- **Poor Output Formatting**: Make output easy to read and parse

## Related Topics

- [CLI Argument Parsing](../best-practices/cli-argument-parsing.md) - Clap v4 patterns
- [CLI Output Formatting](../best-practices/cli-output-formatting.md) - Output formatting
- [CLI Error Messages](../best-practices/cli-error-messages.md) - Error handling
- [CLI Configuration](../best-practices/cli-configuration.md) - Configuration management

