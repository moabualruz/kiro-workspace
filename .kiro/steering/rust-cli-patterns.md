---
inclusion: always
---

# Rust CLI Patterns and Best Practices

## Overview

This steering document provides guidance on building command-line applications in Rust. It covers CLI design patterns, argument parsing with clap v4, configuration management, output formatting, and error handling specific to CLI applications.

## Key Principles

1. **User-Friendly**: CLIs should be intuitive and provide helpful error messages
2. **Composable**: Commands should work well with pipes and other CLI tools
3. **Consistent**: Command structure and output format should be predictable
4. **Efficient**: CLIs should start quickly and use minimal resources
5. **Discoverable**: Help text and documentation should be comprehensive

## When to Apply

Apply these patterns when:

- Building new CLI applications
- Designing command hierarchies
- Implementing configuration management
- Formatting CLI output
- Handling user input and errors

## CLI Design Patterns

### Command Hierarchy

Use subcommands for complex CLIs:

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "myapp")]
#[command(about = "A powerful CLI tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new resource
    Create {
        #[arg(short, long)]
        name: String,
    },
    
    /// List all resources
    List {
        #[arg(short, long)]
        format: Option<String>,
    },
    
    /// Delete a resource
    Delete {
        #[arg(value_name = "ID")]
        id: String,
    },
}
```

### Argument Validation

Validate arguments early:

```rust
use clap::Parser;

#[derive(Parser)]
struct Args {
    /// Port number (1-65535)
    #[arg(short, long, value_parser = clap::value_parser!(u16).range(1..))]
    port: u16,
    
    /// Output format
    #[arg(short, long, value_parser = ["json", "yaml", "text"])]
    format: String,
    
    /// Number of retries
    #[arg(short, long, default_value = "3")]
    retries: u32,
}
```

### Shell Completion

Generate shell completions:

```rust
use clap_complete::{generate, Generator};
use clap_complete::shells::Bash;

fn print_completions<G: Generator>(gen: G, cmd: &mut clap::Command) {
    generate(gen, cmd, cmd.get_name().to_string(), &mut std::io::stdout());
}

// In main:
if let Some(generator) = args.generate {
    let mut cmd = Cli::command();
    eprintln!("Generating completion file for {:?}...", generator);
    print_completions(generator, &mut cmd);
    return Ok(());
}
```

## Configuration Management

### Configuration File Handling

Support multiple configuration sources:

```rust
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub pool_size: u32,
}

impl Config {
    pub fn load(path: &PathBuf) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config = toml::from_str(&content)?;
        Ok(config)
    }
    
    pub fn from_env() -> Self {
        Self {
            server: ServerConfig {
                host: std::env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
                port: std::env::var("SERVER_PORT")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(8080),
            },
            database: DatabaseConfig {
                url: std::env::var("DATABASE_URL").unwrap_or_default(),
                pool_size: std::env::var("DATABASE_POOL_SIZE")
                    .ok()
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(10),
            },
        }
    }
}
```

### Configuration Precedence

Implement proper precedence:

```rust
// 1. Defaults
let mut config = Config::default();

// 2. Config file
if let Ok(file_config) = Config::load(&config_path) {
    config.merge(file_config);
}

// 3. Environment variables
config.merge(Config::from_env());

// 4. Command-line arguments (highest priority)
if let Some(port) = args.port {
    config.server.port = port;
}
```

## Output Formatting

### Structured Output

Support multiple output formats:

```rust
use serde::Serialize;

#[derive(Serialize)]
struct User {
    id: u32,
    name: String,
    email: String,
}

fn print_output(users: &[User], format: &str) -> anyhow::Result<()> {
    match format {
        "json" => {
            println!("{}", serde_json::to_string_pretty(users)?);
        }
        "yaml" => {
            println!("{}", serde_yaml::to_string(users)?);
        }
        "text" => {
            for user in users {
                println!("{}: {} ({})", user.id, user.name, user.email);
            }
        }
        _ => anyhow::bail!("Unknown format: {}", format),
    }
    Ok(())
}
```

### Colored Output

Use colors for better readability:

```rust
use colored::*;

fn print_status(status: &str, message: &str) {
    match status {
        "success" => println!("{} {}", "✓".green(), message),
        "error" => println!("{} {}", "✗".red(), message),
        "warning" => println!("{} {}", "⚠".yellow(), message),
        "info" => println!("{} {}", "ℹ".blue(), message),
        _ => println!("{}", message),
    }
}
```

### Progress Indicators

Show progress for long operations:

```rust
use indicatif::{ProgressBar, ProgressStyle};

fn process_items(items: Vec<String>) -> anyhow::Result<()> {
    let pb = ProgressBar::new(items.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")?
            .progress_chars("#>-"),
    );

    for item in items {
        // Process item
        pb.inc(1);
    }

    pb.finish_with_message("Done!");
    Ok(())
}
```

## Error Handling

### User-Friendly Error Messages

Provide context and suggestions:

```rust
use anyhow::{Context, Result};

fn load_config(path: &str) -> Result<Config> {
    let content = std::fs::read_to_string(path)
        .context(format!("Failed to read config file at '{}'", path))?;
    
    toml::from_str(&content)
        .context("Failed to parse config file. Check TOML syntax.")?
        .validate()
        .context("Invalid configuration. See documentation for required fields.")?;
    
    Ok(config)
}

// In main:
if let Err(e) = run() {
    eprintln!("Error: {}", e);
    for cause in e.chain().skip(1) {
        eprintln!("  Caused by: {}", cause);
    }
    std::process::exit(1);
}
```

### Exit Codes

Use meaningful exit codes:

```rust
fn main() {
    match run() {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            eprintln!("Error: {}", e);
            
            // Use specific exit codes
            let code = match e.kind() {
                ErrorKind::NotFound => 2,
                ErrorKind::InvalidInput => 3,
                ErrorKind::PermissionDenied => 4,
                _ => 1,
            };
            
            std::process::exit(code);
        }
    }
}
```

## Interactive CLIs

### User Input

Handle interactive input:

```rust
use dialoguer::{Input, Select, Confirm};

fn interactive_setup() -> anyhow::Result<Config> {
    let name: String = Input::new()
        .with_prompt("Project name")
        .interact_text()?;
    
    let items = vec!["development", "staging", "production"];
    let selection = Select::new()
        .with_prompt("Select environment")
        .items(&items)
        .interact()?;
    
    let confirm = Confirm::new()
        .with_prompt("Create project?")
        .interact()?;
    
    if confirm {
        Ok(Config { name, environment: items[selection].to_string() })
    } else {
        anyhow::bail!("Setup cancelled")
    }
}
```

### REPL Interface

Build interactive shells:

```rust
use rustyline::DefaultEditor;

fn repl() -> anyhow::Result<()> {
    let mut rl = DefaultEditor::new()?;
    
    loop {
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                rl.add_history_entry(line.as_str())?;
                match process_command(&line) {
                    Ok(output) => println!("{}", output),
                    Err(e) => eprintln!("Error: {}", e),
                }
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("Interrupted");
                break;
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                println!("Exiting");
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

## Performance Optimization

### Startup Time

Minimize startup overhead:

- Use `cargo-strip` to reduce binary size
- Enable LTO in release builds
- Use `cargo-bloat` to identify large dependencies
- Consider using `cargo-flamegraph` for profiling

### Memory Usage

Optimize memory:

- Stream large files instead of loading into memory
- Use iterators instead of collecting into vectors
- Profile with `valgrind` or `heaptrack`

## Testing CLI Applications

### Testing Commands

Test CLI behavior:

```rust
#[cfg(test)]
mod tests {
    use assert_cmd::Command;
    use predicates::prelude::*;

    #[test]
    fn test_help_command() {
        let mut cmd = Command::cargo_bin("myapp").unwrap();
        cmd.arg("--help")
            .assert().success()
            .stdout(predicate::str::contains("Usage:"));
    }

    #[test]
    fn test_invalid_argument() {
        let mut cmd = Command::cargo_bin("myapp").unwrap();
        cmd.arg("--invalid")
            .assert().failure()
            .stderr(predicate::str::contains("error"));
    }
}
```

## Related Resources

- **Best Practices**: [best-practices/rust/cli-design.md](../best-practices/rust/cli-design.md)
- **CLI Argument Parsing**: [best-practices/rust/cli-argument-parsing.md](../best-practices/rust/cli-argument-parsing.md)
- **CLI Output Formatting**: [best-practices/rust/cli-output-formatting.md](../best-practices/rust/cli-output-formatting.md)
- **CLI Error Messages**: [best-practices/rust/cli-error-messages.md](../best-practices/rust/cli-error-messages.md)
- **CLI Interactive**: [best-practices/rust/cli-interactive.md](../best-practices/rust/cli-interactive.md)
- **CLI Configuration**: [best-practices/rust/cli-configuration.md](../best-practices/rust/cli-configuration.md)
- **Clap Documentation**: <https://docs.rs/clap/latest/clap/>
- **CLI Checklist**: [checklists/rust-cli-checklist.md](../checklists/rust-cli-checklist.md)

## Quick Reference

| Aspect | Tool/Pattern | Example |
|--------|--------------|---------|
| Argument Parsing | clap v4 derive | `#[derive(Parser)]` |
| Subcommands | clap Subcommand | `#[command(subcommand)]` |
| Shell Completion | clap_complete | `clap_complete::generate` |
| Configuration | serde + toml | `toml::from_str` |
| Colored Output | colored crate | `"text".green()` |
| Progress | indicatif | `ProgressBar::new` |
| Interactive Input | dialoguer | `Input::new().interact_text()` |
| Error Handling | anyhow | `context("message")?` |
| Testing | assert_cmd | `Command::cargo_bin` |
