# CLI Design Patterns and Architecture

## Overview

This guide covers architectural patterns for building command-line applications in Rust. CLI applications require careful design to balance usability, extensibility, and maintainability. This document explores command dispatch patterns, subcommand hierarchies, state management, and real-world architectural approaches.

## Key Concepts

- **Command Dispatch**: Routing user input to appropriate handlers
- **Subcommand Hierarchy**: Organizing commands into logical groups
- **State Management**: Managing application state across command execution
- **Error Propagation**: Handling and reporting errors to users
- **Exit Codes**: Communicating success/failure to calling processes

## Trait-Based Command Dispatch

The most extensible approach uses traits to define command behavior:

```rust
// Define a command trait
pub trait Command {
    fn execute(&self) -> Result<()>;
}

// Implement for each command
pub struct CreateCommand {
    pub name: String,
    pub description: Option<String>,
}

impl Command for CreateCommand {
    fn execute(&self) -> Result<()> {
        println!("Creating: {}", self.name);
        if let Some(desc) = &self.description {
            println!("Description: {}", desc);
        }
        Ok(())
    }
}

pub struct ListCommand;

impl Command for ListCommand {
    fn execute(&self) -> Result<()> {
        println!("Listing all items");
        Ok(())
    }
}

// Dispatch based on enum
pub enum Commands {
    Create(CreateCommand),
    List(ListCommand),
}

impl Commands {
    pub fn execute(self) -> Result<()> {
        match self {
            Commands::Create(cmd) => cmd.execute(),
            Commands::List(cmd) => cmd.execute(),
        }
    }
}
```

**Benefits**:
- Easy to add new commands
- Each command is independent
- Testable in isolation
- Clear separation of concerns

**When to Use**:
- Complex CLIs with many commands
- Commands with different logic
- Need for extensibility

## Enum-Based Command Routing

For simpler CLIs, enum-based routing is more straightforward:

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "myapp")]
#[command(about = "A CLI tool", long_about = None)]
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
    
    /// List all resources
    List {
        #[arg(short, long)]
        format: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Create { name, description } => {
            println!("Creating: {}", name);
            if let Some(desc) = description {
                println!("Description: {}", desc);
            }
        }
        Commands::List { format } => {
            println!("Listing items");
            if let Some(fmt) = format {
                println!("Format: {}", fmt);
            }
        }
    }
    
    Ok(())
}
```

**Benefits**:
- Simple and straightforward
- Type-safe argument parsing
- Automatic help generation
- Less boilerplate

**When to Use**:
- Simple CLIs with few commands
- Commands with similar structure
- Quick prototyping

## Subcommand Hierarchies

For complex CLIs, organize commands into hierarchies:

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
    Migrate,
    
    /// Backup database
    Backup {
        #[arg(short, long)]
        output: String,
    },
}

#[derive(Subcommand)]
enum UserCommands {
    /// Create a new user
    Create {
        #[arg(short, long)]
        username: String,
        
        #[arg(short, long)]
        email: String,
    },
    
    /// Delete a user
    Delete {
        #[arg(short, long)]
        username: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Db(cmd) => handle_db(cmd)?,
        Commands::User(cmd) => handle_user(cmd)?,
    }
    
    Ok(())
}

fn handle_db(cmd: DbCommands) -> Result<()> {
    match cmd {
        DbCommands::Init => println!("Initializing database"),
        DbCommands::Migrate => println!("Running migrations"),
        DbCommands::Backup { output } => println!("Backing up to {}", output),
    }
    Ok(())
}

fn handle_user(cmd: UserCommands) -> Result<()> {
    match cmd {
        UserCommands::Create { username, email } => {
            println!("Creating user: {} ({})", username, email);
        }
        UserCommands::Delete { username } => {
            println!("Deleting user: {}", username);
        }
    }
    Ok(())
}
```

**Benefits**:
- Logical organization
- Scalable to many commands
- Clear command structure
- Easier to document

**When to Use**:
- CLIs with 10+ commands
- Commands with logical groupings
- Complex applications

## State Management

For CLIs that need to maintain state across commands:

```rust
pub struct AppState {
    config: Config,
    cache: Cache,
}

impl AppState {
    pub fn new(config_path: &str) -> Result<Self> {
        let config = Config::load(config_path)?;
        let cache = Cache::new();
        Ok(AppState { config, cache })
    }
    
    pub fn execute_command(&mut self, cmd: Commands) -> Result<()> {
        match cmd {
            Commands::Create { name } => {
                self.cache.add(name.clone());
                println!("Created: {}", name);
            }
            Commands::List => {
                for item in self.cache.items() {
                    println!("- {}", item);
                }
            }
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut state = AppState::new("config.toml")?;
    state.execute_command(cli.command)?;
    Ok(())
}
```

**Benefits**:
- Shared state across commands
- Configuration management
- Caching and optimization
- Stateful workflows

**When to Use**:
- Multi-step workflows
- Configuration-dependent behavior
- Caching requirements

## Error Handling in CLIs

Proper error handling is critical for user experience:

```rust
use anyhow::{Context, Result};

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        
        // Print error chain for debugging
        let mut source = e.source();
        while let Some(err) = source {
            eprintln!("Caused by: {}", err);
            source = err.source();
        }
        
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Create { name } => {
            create_resource(&name)
                .context("Failed to create resource")?;
        }
        Commands::List => {
            list_resources()
                .context("Failed to list resources")?;
        }
    }
    
    Ok(())
}

fn create_resource(name: &str) -> Result<()> {
    if name.is_empty() {
        anyhow::bail!("Resource name cannot be empty");
    }
    
    // Implementation
    Ok(())
}

fn list_resources() -> Result<()> {
    // Implementation
    Ok(())
}
```

**Best Practices**:
- Use `Result<T>` for fallible operations
- Add context with `.context()`
- Print error chains for debugging
- Use appropriate exit codes
- Avoid panics in production code

## Common Pitfalls

### ❌ Mixing Command Logic with Parsing

```rust
// Wrong: Command logic in main
fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Create { name } => {
            // Complex logic here
            let resource = Resource::new(&name);
            resource.validate()?;
            resource.save()?;
            println!("Created: {}", name);
        }
    }
}
```

### ✅ Separate Concerns

```rust
// Right: Separate command logic
fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Create { name } => create_command(&name)?,
    }
    Ok(())
}

fn create_command(name: &str) -> Result<()> {
    let resource = Resource::new(name)
        .context("Failed to create resource")?;
    resource.validate()
        .context("Resource validation failed")?;
    resource.save()
        .context("Failed to save resource")?;
    println!("Created: {}", name);
    Ok(())
}
```

### ❌ Ignoring Errors

```rust
// Wrong: Silently ignoring errors
fn main() {
    let cli = Cli::parse();
    let _ = execute_command(cli.command);
}
```

### ✅ Propagate Errors

```rust
// Right: Propagate errors to main
fn main() -> Result<()> {
    let cli = Cli::parse();
    execute_command(cli.command)?;
    Ok(())
}
```

## Related Topics

- [CLI Argument Parsing](./cli-argument-parsing.md) - Clap v4 patterns
- [CLI Output Formatting](./cli-output-formatting.md) - Colors and formatting
- [CLI Error Messages](./cli-error-messages.md) - User-friendly errors
- [CLI Interactive](./cli-interactive.md) - Interactive prompts
- [CLI Configuration](./cli-configuration.md) - Configuration management
- [Error Handling](./error-handling.md) - General error patterns

