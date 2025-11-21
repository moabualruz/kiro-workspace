# Command Dispatch

## Overview

Command dispatch is the mechanism for routing CLI commands to their handlers. This document explains different dispatch strategies.

## Key Concepts

- **Command Routing**: Directing commands to handlers
- **Subcommands**: Hierarchical command organization
- **Trait-Based Dispatch**: Using traits for polymorphism
- **Match-Based Dispatch**: Using match expressions

## Match-Based Dispatch

### Simple Dispatch

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Create { name: String },
    List,
    Delete { id: u32 },
}

fn main() {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Create { name } => create(&name),
        Commands::List => list(),
        Commands::Delete { id } => delete(id),
    }
}

fn create(name: &str) {
    println!("Creating: {}", name);
}

fn list() {
    println!("Listing items");
}

fn delete(id: u32) {
    println!("Deleting: {}", id);
}
```

## Trait-Based Dispatch

### Command Trait

```rust
trait Command {
    fn execute(&self) -> Result<(), Box<dyn std::error::Error>>;
}

struct CreateCommand {
    name: String,
}

impl Command for CreateCommand {
    fn execute(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("Creating: {}", self.name);
        Ok(())
    }
}

fn dispatch(cmd: Box<dyn Command>) -> Result<(), Box<dyn std::error::Error>> {
    cmd.execute()
}
```

## Nested Subcommands

### Hierarchical Commands

```rust
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    User {
        #[command(subcommand)]
        command: UserCommands,
    },
    Post {
        #[command(subcommand)]
        command: PostCommands,
    },
}

#[derive(Subcommand)]
enum UserCommands {
    Create { name: String },
    List,
    Delete { id: u32 },
}

#[derive(Subcommand)]
enum PostCommands {
    Create { title: String },
    List,
    Delete { id: u32 },
}
```

## Best Practices

1. **Use clap for parsing** - It handles dispatch automatically
2. **Keep handlers simple** - Separate concerns
3. **Use Result for errors** - Propagate errors properly
4. **Document commands** - Provide help text
5. **Test dispatch** - Test all command paths

## Related Topics

- [CLI Architecture](./cli-architecture.md) - Overall CLI design
- [Configuration Management](./configuration-management.md) - Managing config
- [Shell Integration](./shell-integration.md) - Shell completion
