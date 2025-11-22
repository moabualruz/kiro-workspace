# CLI Project Layout

## Overview

Command-line applications have specific organizational needs that differ from libraries or web services. This guide covers filesystem structure patterns optimized for CLI tools, including command organization, configuration management, and output formatting.

## When to Use

- Building command-line tools
- Multiple subcommands or operations
- Configuration files and environment variables
- User-friendly output and error messages
- Interactive prompts or REPL-like interfaces

## Basic CLI Structure

```
my-cli/
├── Cargo.toml
├── src/
│   ├── main.rs                  # Entry point
│   ├── cli/
│   │   ├── mod.rs               # CLI module root
│   │   ├── args.rs              # Argument parsing
│   │   └── commands/
│   │       ├── mod.rs
│   │       ├── create.rs        # create command
│   │       ├── list.rs          # list command
│   │       ├── delete.rs        # delete command
│   │       └── update.rs        # update command
│   ├── config/
│   │   ├── mod.rs
│   │   ├── parser.rs            # Config file parsing
│   │   └── defaults.rs          # Default configuration
│   ├── output/
│   │   ├── mod.rs
│   │   ├── formatter.rs         # Output formatting
│   │   ├── colors.rs            # Color utilities
│   │   └── table.rs             # Table formatting
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── models.rs            # Data models
│   │   └── services.rs          # Business logic
│   └── utils/
│       ├── mod.rs
│       ├── errors.rs            # Error types
│       └── logging.rs           # Logging setup
├── tests/
│   ├── cli_tests.rs
│   ├── command_tests.rs
│   └── common/
│       └── mod.rs
├── examples/
│   └── basic_usage.rs
└── README.md
```

## Command Organization

### Command Module Structure

```rust
// src/cli/commands/mod.rs
pub mod create;
pub mod list;
pub mod delete;
pub mod update;

pub use create::CreateCommand;
pub use list::ListCommand;
pub use delete::DeleteCommand;
pub use update::UpdateCommand;

pub trait Command {
    async fn execute(&self) -> Result<()>;
}
```

### Individual Command Implementation

```rust
// src/cli/commands/create.rs
use crate::domain::ItemService;
use crate::output::Formatter;

pub struct CreateCommand {
    pub name: String,
    pub description: Option<String>,
    service: ItemService,
    formatter: Formatter,
}

impl CreateCommand {
    pub fn new(
        name: String,
        description: Option<String>,
        service: ItemService,
        formatter: Formatter,
    ) -> Self {
        CreateCommand {
            name,
            description,
            service,
            formatter,
        }
    }
}

impl Command for CreateCommand {
    async fn execute(&self) -> Result<()> {
        let item = self.service.create(&self.name, self.description.as_deref()).await?;
        self.formatter.print_item(&item);
        Ok(())
    }
}
```

### Command Dispatch

```rust
// src/cli/mod.rs
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "my-cli")]
#[command(about = "A CLI tool", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(global = true, short, long)]
    pub config: Option<String>,

    #[arg(global = true, short, long)]
    pub verbose: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a new item
    Create {
        #[arg(help = "Item name")]
        name: String,

        #[arg(short, long, help = "Item description")]
        description: Option<String>,
    },

    /// List all items
    List {
        #[arg(short, long, help = "Output format")]
        format: Option<String>,
    },

    /// Delete an item
    Delete {
        #[arg(help = "Item ID")]
        id: String,

        #[arg(short, long, help = "Force deletion")]
        force: bool,
    },

    /// Update an item
    Update {
        #[arg(help = "Item ID")]
        id: String,

        #[arg(short, long, help = "New name")]
        name: Option<String>,
    },
}
```

## Argument Parsing

### Clap v4 Derive Macros

```rust
// src/cli/args.rs
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "my-cli")]
#[command(version = "1.0")]
#[command(about = "A CLI tool", long_about = None)]
pub struct Args {
    /// Configuration file path
    #[arg(short, long, global = true)]
    pub config: Option<String>,

    /// Enable verbose output
    #[arg(short, long, global = true)]
    pub verbose: bool,

    /// Output format
    #[arg(short, long, global = true, value_enum)]
    pub format: Option<OutputFormat>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Create a new item
    Create(CreateArgs),

    /// List items
    List(ListArgs),

    /// Delete an item
    Delete(DeleteArgs),
}

#[derive(Parser)]
pub struct CreateArgs {
    /// Item name
    pub name: String,

    /// Item description
    #[arg(short, long)]
    pub description: Option<String>,

    /// Tags
    #[arg(short, long)]
    pub tags: Vec<String>,
}

#[derive(Parser)]
pub struct ListArgs {
    /// Filter by tag
    #[arg(short, long)]
    pub tag: Option<String>,

    /// Sort order
    #[arg(short, long, value_enum)]
    pub sort: Option<SortOrder>,
}

#[derive(Parser)]
pub struct DeleteArgs {
    /// Item ID
    pub id: String,

    /// Force deletion without confirmation
    #[arg(short, long)]
    pub force: bool,
}

#[derive(ValueEnum, Clone)]
pub enum OutputFormat {
    Json,
    Yaml,
    Table,
    Text,
}

#[derive(ValueEnum, Clone)]
pub enum SortOrder {
    Asc,
    Desc,
}
```

## Configuration Management

### Configuration Module

```rust
// src/config/mod.rs
pub mod parser;
pub mod defaults;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub log_level: String,
    pub output_format: String,
    pub theme: Theme,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub colors_enabled: bool,
    pub color_scheme: String,
}

impl Config {
    pub fn load(path: Option<&str>) -> Result<Self> {
        let config_path = path
            .map(PathBuf::from)
            .or_else(|| Self::default_config_path())
            .ok_or("No configuration file found")?;

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            toml::from_str(&content).map_err(Into::into)
        } else {
            Ok(Self::default())
        }
    }

    fn default_config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("my-cli").join("config.toml"))
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            database_url: "sqlite://data.db".to_string(),
            log_level: "info".to_string(),
            output_format: "table".to_string(),
            theme: Theme {
                colors_enabled: true,
                color_scheme: "auto".to_string(),
            },
        }
    }
}
```

### Configuration Parsing

```rust
// src/config/parser.rs
use super::Config;

pub fn parse_from_env() -> Config {
    let mut config = Config::default();

    if let Ok(db_url) = std::env::var("MY_CLI_DATABASE_URL") {
        config.database_url = db_url;
    }

    if let Ok(log_level) = std::env::var("MY_CLI_LOG_LEVEL") {
        config.log_level = log_level;
    }

    config
}

pub fn merge_configs(file_config: Config, env_config: Config) -> Config {
    Config {
        database_url: env_config.database_url.clone()
            .or(file_config.database_url.clone())
            .unwrap_or_default(),
        log_level: env_config.log_level.clone()
            .or(file_config.log_level.clone())
            .unwrap_or_default(),
        ..file_config
    }
}
```

## Output Formatting

### Output Module

```rust
// src/output/mod.rs
pub mod formatter;
pub mod colors;
pub mod table;

pub use formatter::Formatter;

use crate::domain::Item;

pub trait OutputFormatter {
    fn format_item(&self, item: &Item) -> String;
    fn format_items(&self, items: &[Item]) -> String;
}
```

### Formatter Implementation

```rust
// src/output/formatter.rs
use crate::domain::Item;
use crate::cli::args::OutputFormat;

pub struct Formatter {
    format: OutputFormat,
    colors_enabled: bool,
}

impl Formatter {
    pub fn new(format: OutputFormat, colors_enabled: bool) -> Self {
        Formatter {
            format,
            colors_enabled,
        }
    }

    pub fn print_item(&self, item: &Item) {
        match self.format {
            OutputFormat::Json => self.print_json(item),
            OutputFormat::Yaml => self.print_yaml(item),
            OutputFormat::Table => self.print_table(item),
            OutputFormat::Text => self.print_text(item),
        }
    }

    fn print_json(&self, item: &Item) {
        println!("{}", serde_json::to_string_pretty(item).unwrap());
    }

    fn print_yaml(&self, item: &Item) {
        println!("{}", serde_yaml::to_string(item).unwrap());
    }

    fn print_table(&self, item: &Item) {
        println!("ID: {}", item.id);
        println!("Name: {}", item.name);
    }

    fn print_text(&self, item: &Item) {
        println!("{} ({})", item.name, item.id);
    }
}
```

## Main Entry Point

### main.rs

```rust
// src/main.rs
use clap::Parser;
use my_cli::cli::{self, Commands};
use my_cli::config::Config;
use my_cli::domain::ItemService;
use my_cli::output::Formatter;
use my_cli::utils::logging;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::Args::parse();

    // Load configuration
    let mut config = Config::load(args.config.as_deref())?;
    if args.verbose {
        config.log_level = "debug".to_string();
    }

    // Initialize logging
    logging::init(&config)?;

    // Create service
    let service = ItemService::new(&config)?;

    // Create formatter
    let formatter = Formatter::new(
        args.format.unwrap_or(cli::OutputFormat::Table),
        config.theme.colors_enabled,
    );

    // Execute command
    match args.command {
        Commands::Create { name, description } => {
            let item = service.create(&name, description.as_deref()).await?;
            formatter.print_item(&item);
        }
        Commands::List { format } => {
            let items = service.list().await?;
            formatter.print_items(&items);
        }
        Commands::Delete { id, force } => {
            if !force {
                if !confirm_deletion(&id)? {
                    println!("Deletion cancelled");
                    return Ok(());
                }
            }
            service.delete(&id).await?;
            println!("Item deleted");
        }
    }

    Ok(())
}

fn confirm_deletion(id: &str) -> Result<bool, Box<dyn std::error::Error>> {
    use std::io::{self, Write};

    print!("Delete item {}? (y/n): ", id);
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    Ok(input.trim().to_lowercase() == "y")
}
```

## Testing CLI Applications

### Command Testing

```rust
// tests/command_tests.rs
use my_cli::cli::Commands;
use my_cli::domain::ItemService;
use my_cli::output::Formatter;

#[tokio::test]
async fn test_create_command() {
    let service = ItemService::new_memory();
    let formatter = Formatter::new(OutputFormat::Text, false);

    let item = service.create("Test", None).await.unwrap();
    assert_eq!(item.name, "Test");
}

#[tokio::test]
async fn test_list_command() {
    let service = ItemService::new_memory();

    service.create("Item 1", None).await.unwrap();
    service.create("Item 2", None).await.unwrap();

    let items = service.list().await.unwrap();
    assert_eq!(items.len(), 2);
}
```

### Integration Testing

```rust
// tests/cli_tests.rs
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("my-cli").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("A CLI tool"));
}

#[test]
fn test_cli_create() {
    let mut cmd = Command::cargo_bin("my-cli").unwrap();
    cmd.arg("create")
        .arg("test-item")
        .assert()
        .success();
}
```

## Best Practices

### 1. Command Organization
- One command per file
- Clear command names
- Consistent argument patterns
- Comprehensive help text

### 2. Configuration
- Support config files
- Support environment variables
- Provide sensible defaults
- Document all options

### 3. Output
- Support multiple formats (JSON, YAML, table, text)
- Use colors appropriately
- Provide progress indicators
- Clear error messages

### 4. Error Handling
- User-friendly error messages
- Appropriate exit codes
- Suggestions for fixes
- Verbose mode for debugging

### 5. Testing
- Test each command
- Test argument parsing
- Test output formatting
- Test error conditions

## Common Pitfalls

### ❌ Monolithic main.rs
```rust
// Bad: Everything in main.rs
#[tokio::main]
async fn main() {
    // 500 lines of code
}
```

**Solution**: Organize into modules

### ❌ Inconsistent Command Structure
```rust
// Bad: Commands have different interfaces
async fn create_command(args: CreateArgs) -> Result<()> { }
fn list_command(args: ListArgs) -> Result<()> { }
```

**Solution**: Use consistent trait-based interface

### ❌ Poor Error Messages
```rust
// Bad: Unhelpful error
Err("Error")

// Good: Helpful error
Err("Failed to create item: name cannot be empty")
```

## Related Documentation

- **Best Practices**: [best-practices/rust/cli-design.md](../../best-practices/rust/cli-design.md)
- **Argument Parsing**: [best-practices/rust/cli-argument-parsing.md](../../best-practices/rust/cli-argument-parsing.md)
- **Output Formatting**: [best-practices/rust/cli-output-formatting.md](../../best-practices/rust/cli-output-formatting.md)
- **Error Handling**: [best-practices/rust/cli-error-messages.md](../../best-practices/rust/cli-error-messages.md)
- **Testing**: [testing/rust/cli-testing.md](../../testing/rust/cli-testing.md)

