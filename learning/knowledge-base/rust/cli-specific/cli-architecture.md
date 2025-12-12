# CLI Architecture

## Overview

This document covers architectural patterns for building command-line applications in Rust.

## Key Concepts

- **Command Dispatch**: Routing commands to handlers
- **Configuration**: Managing CLI configuration
- **Error Handling**: User-friendly error messages
- **Output Formatting**: Structured and human-readable output
- **Subcommands**: Organizing commands hierarchically

## CLI Application Structure

### Basic Structure

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "MyApp")]
#[command(about = "A CLI application")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new item
    Create { name: String },
    /// List all items
    List,
    /// Delete an item
    Delete { id: u32 },
}

fn main() {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Create { name } => {
            println!("Creating: {}", name);
        }
        Commands::List => {
            println!("Listing items");
        }
        Commands::Delete { id } => {
            println!("Deleting: {}", id);
        }
    }
}
```

## Command Dispatch

### Trait-Based Dispatch

Use traits for command dispatch:

```rust
trait Command {
    fn execute(&self) -> Result<(), String>;
}

struct CreateCommand {
    name: String,
}

impl Command for CreateCommand {
    fn execute(&self) -> Result<(), String> {
        println!("Creating: {}", self.name);
        Ok(())
    }
}

struct ListCommand;

impl Command for ListCommand {
    fn execute(&self) -> Result<(), String> {
        println!("Listing items");
        Ok(())
    }
}
```

## Configuration Management

### Loading Configuration

```rust
use std::fs;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Config {
    host: String,
    port: u16,
    debug: bool,
}

impl Config {
    fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config = toml::from_str(&content)?;
        Ok(config)
    }
}
```

## Error Handling

### User-Friendly Errors

```rust
use std::fmt;

#[derive(Debug)]
enum CliError {
    FileNotFound(String),
    InvalidInput(String),
    ProcessingError(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CliError::FileNotFound(path) => {
                write!(f, "Error: File not found: {}", path)
            }
            CliError::InvalidInput(msg) => {
                write!(f, "Error: Invalid input: {}", msg)
            }
            CliError::ProcessingError(msg) => {
                write!(f, "Error: {}", msg)
            }
        }
    }
}

impl std::error::Error for CliError {}
```

## Best Practices

1. **Use clap for argument parsing** - It's the standard
2. **Organize commands hierarchically** - Use subcommands
3. **Provide helpful error messages** - Users should understand what went wrong
4. **Support configuration files** - Allow users to configure behavior
5. **Document commands** - Use help text and examples
6. **Test CLI behavior** - Test commands and error cases

## Related Topics

- [Command Dispatch](./command-dispatch.md) - Routing commands
- [Configuration Management](./configuration-management.md) - Managing config
- [Shell Integration](./shell-integration.md) - Shell completion and integration
