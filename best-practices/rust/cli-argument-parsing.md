# CLI Argument Parsing with Clap v4

## Overview

Clap v4 is the modern standard for command-line argument parsing in Rust. This guide covers the derive macro approach, which is recommended for new projects. The derive macros provide a declarative, type-safe way to define CLI interfaces with automatic help generation and validation.

## Key Concepts

- **Derive Macros**: Declarative syntax for defining CLI structures
- **Argument Types**: Type-safe parsing of different argument kinds
- **Subcommands**: Organizing commands hierarchically
- **Value Parsing**: Custom parsing and validation
- **Shell Completion**: Generating completions for bash, zsh, fish, powershell

## Basic Argument Parsing

The simplest CLI with a few arguments:

```rust
use clap::Parser;

#[derive(Parser)]
#[command(name = "myapp")]
#[command(about = "A simple CLI tool", long_about = None)]
struct Args {
    /// Name of the resource
    #[arg(short, long)]
    name: String,
    
    /// Optional description
    #[arg(short, long)]
    description: Option<String>,
    
    /// Number of items
    #[arg(short, long, default_value = "1")]
    count: u32,
    
    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() {
    let args = Args::parse();
    
    println!("Name: {}", args.name);
    if let Some(desc) = args.description {
        println!("Description: {}", desc);
    }
    println!("Count: {}", args.count);
    if args.verbose {
        println!("Verbose mode enabled");
    }
}
```

**Generated Help**:
```
A simple CLI tool

Usage: myapp --name <NAME> [OPTIONS]

Options:
  -n, --name <NAME>             Name of the resource
  -d, --description <DESC>      Optional description
  -c, --count <COUNT>           Number of items [default: 1]
  -v, --verbose                 Enable verbose output
  -h, --help                    Print help
```

## Type-Safe Argument Parsing

Use strong types for arguments instead of strings:

```rust
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
struct Args {
    /// Input file path
    #[arg(short, long, value_name = "FILE")]
    input: PathBuf,
    
    /// Output file path
    #[arg(short, long, value_name = "FILE")]
    output: PathBuf,
    
    /// Number of threads
    #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..=16))]
    threads: u32,
    
    /// Log level
    #[arg(short, long, value_parser = ["debug", "info", "warn", "error"])]
    log_level: String,
}

fn main() {
    let args = Args::parse();
    
    // args.input and args.output are PathBuf, not String
    println!("Input: {}", args.input.display());
    println!("Output: {}", args.output.display());
    println!("Threads: {}", args.threads);
    println!("Log level: {}", args.log_level);
}
```

**Benefits**:
- Type safety at compile time
- Automatic validation
- Clear intent in code
- Better error messages

## Custom Value Parsing

For complex types, implement custom parsing:

```rust
use clap::Parser;
use std::str::FromStr;

#[derive(Debug, Clone)]
struct Port(u16);

impl FromStr for Port {
    type Err = String;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let port: u16 = s.parse()
            .map_err(|_| format!("'{}' is not a valid port", s))?;
        
        if port == 0 {
            return Err("Port cannot be 0".to_string());
        }
        
        Ok(Port(port))
    }
}

#[derive(Parser)]
struct Args {
    /// Server port
    #[arg(short, long, value_parser = clap::value_parser!(Port))]
    port: Port,
}

fn main() {
    let args = Args::parse();
    println!("Port: {}", args.port.0);
}
```

## Subcommands

Organize commands hierarchically:

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "myapp")]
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
        
        #[arg(short, long)]
        description: Option<String>,
    },
    
    /// Delete a resource
    Delete {
        #[arg(short, long)]
        id: u32,
    },
    
    /// List all resources
    List {
        #[arg(short, long)]
        format: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Create { name, description } => {
            println!("Creating: {}", name);
            if let Some(desc) = description {
                println!("Description: {}", desc);
            }
        }
        Commands::Delete { id } => {
            println!("Deleting resource {}", id);
        }
        Commands::List { format } => {
            println!("Listing resources");
            if let Some(fmt) = format {
                println!("Format: {}", fmt);
            }
        }
    }
}
```

## Nested Subcommands

For complex CLIs with multiple levels:

```rust
#[derive(Subcommand)]
enum Commands {
    /// Database operations
    #[command(subcommand)]
    Db(DbCommands),
    
    /// User management
    #[command(subcommand)]
    User(UserCommands),
}

#[derive(Subcommand)]
enum DbCommands {
    /// Initialize database
    Init,
    
    /// Run migrations
    Migrate {
        #[arg(short, long)]
        version: Option<u32>,
    },
}

#[derive(Subcommand)]
enum UserCommands {
    /// Create a new user
    Create {
        #[arg(short, long)]
        username: String,
    },
    
    /// Delete a user
    Delete {
        #[arg(short, long)]
        username: String,
    },
}

fn main() {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Db(DbCommands::Init) => println!("Initializing database"),
        Commands::Db(DbCommands::Migrate { version }) => {
            println!("Running migrations");
            if let Some(v) = version {
                println!("To version: {}", v);
            }
        }
        Commands::User(UserCommands::Create { username }) => {
            println!("Creating user: {}", username);
        }
        Commands::User(UserCommands::Delete { username }) => {
            println!("Deleting user: {}", username);
        }
    }
}
```

## Environment Variables

Integrate environment variables with arguments:

```rust
#[derive(Parser)]
struct Args {
    /// API key (or API_KEY env var)
    #[arg(short, long, env = "API_KEY")]
    api_key: String,
    
    /// Server URL (or SERVER_URL env var, default: localhost)
    #[arg(short, long, env = "SERVER_URL", default_value = "http://localhost:8080")]
    server: String,
    
    /// Debug mode (or DEBUG env var)
    #[arg(short, long, env = "DEBUG")]
    debug: bool,
}

fn main() {
    let args = Args::parse();
    println!("API Key: {}", args.api_key);
    println!("Server: {}", args.server);
    println!("Debug: {}", args.debug);
}
```

**Priority Order**:
1. Command-line argument (highest)
2. Environment variable
3. Default value (lowest)

## Value Enums

For arguments with fixed choices:

```rust
use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, ValueEnum)]
enum Format {
    Json,
    Yaml,
    Toml,
    Csv,
}

#[derive(Parser)]
struct Args {
    /// Output format
    #[arg(short, long, value_enum)]
    format: Format,
}

fn main() {
    let args = Args::parse();
    match args.format {
        Format::Json => println!("JSON format"),
        Format::Yaml => println!("YAML format"),
        Format::Toml => println!("TOML format"),
        Format::Csv => println!("CSV format"),
    }
}
```

## Argument Groups

Group related arguments:

```rust
use clap::{Args, Parser};

#[derive(Args)]
#[command(next_help_heading = "Database Options")]
struct DatabaseArgs {
    /// Database host
    #[arg(long)]
    db_host: String,
    
    /// Database port
    #[arg(long)]
    db_port: u16,
    
    /// Database name
    #[arg(long)]
    db_name: String,
}

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    database: DatabaseArgs,
    
    /// Application name
    #[arg(short, long)]
    app_name: String,
}

fn main() {
    let cli = Cli::parse();
    println!("App: {}", cli.app_name);
    println!("DB: {}:{}/{}", cli.database.db_host, cli.database.db_port, cli.database.db_name);
}
```

## Shell Completion Generation

Generate completions at build time:

```rust
// In build.rs
use clap::CommandFactory;
use clap_complete::{generate_to, shells};
use std::env;

fn main() {
    let outdir = env::var("OUT_DIR").unwrap();
    let mut cmd = myapp::Cli::command();
    
    generate_to(shells::Bash, &mut cmd, "myapp", &outdir).unwrap();
    generate_to(shells::Zsh, &mut cmd, "myapp", &outdir).unwrap();
    generate_to(shells::Fish, &mut cmd, "myapp", &outdir).unwrap();
}
```

Then install completions:

```bash
# Bash
sudo cp target/release/build/myapp-*/out/myapp.bash /etc/bash_completion.d/

# Zsh
sudo cp target/release/build/myapp-*/out/_myapp /usr/share/zsh/site-functions/

# Fish
cp target/release/build/myapp-*/out/myapp.fish ~/.config/fish/completions/
```

## Common Pitfalls

### ❌ Using Strings for Everything

```rust
// Wrong: No type safety
#[derive(Parser)]
struct Args {
    port: String,
    threads: String,
}
```

### ✅ Use Strong Types

```rust
// Right: Type-safe
#[derive(Parser)]
struct Args {
    #[arg(value_parser = clap::value_parser!(u16))]
    port: u16,
    
    #[arg(value_parser = clap::value_parser!(u32))]
    threads: u32,
}
```

### ❌ No Validation

```rust
// Wrong: No validation
#[derive(Parser)]
struct Args {
    count: u32,
}
```

### ✅ Add Validation

```rust
// Right: Validate ranges
#[derive(Parser)]
struct Args {
    #[arg(value_parser = clap::value_parser!(u32).range(1..=100))]
    count: u32,
}
```

## Related Topics

- [CLI Design](./cli-design.md) - Architecture patterns
- [CLI Output Formatting](./cli-output-formatting.md) - Colors and formatting
- [CLI Error Messages](./cli-error-messages.md) - User-friendly errors
- [CLI Interactive](./cli-interactive.md) - Interactive prompts
- [CLI Configuration](./cli-configuration.md) - Configuration management

