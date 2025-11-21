# Small Project Layout

## Overview

Small Rust projects typically consist of a single crate with a flat or minimally nested module structure. This layout is ideal for CLI tools, simple libraries, and prototypes where the codebase is small enough to fit comfortably in one crate.

## When to Use

- Single CLI tool or library
- Fewer than 5,000 lines of code
- Team size: 1-3 developers
- Simple, focused functionality
- Rapid prototyping

## Basic Structure

```
my-cli/
├── Cargo.toml
├── Cargo.lock
├── src/
│   ├── main.rs              # Entry point (for binary)
│   ├── lib.rs               # Library root (if library)
│   ├── cli/
│   │   ├── mod.rs           # CLI module
│   │   ├── args.rs          # Argument parsing
│   │   └── commands.rs      # Command implementations
│   ├── config/
│   │   ├── mod.rs           # Configuration module
│   │   └── parser.rs        # Config file parsing
│   ├── utils/
│   │   ├── mod.rs           # Utilities module
│   │   ├── logging.rs       # Logging setup
│   │   └── errors.rs        # Error types
│   └── domain/
│       ├── mod.rs           # Domain module
│       ├── models.rs        # Data models
│       └── services.rs      # Business logic
├── tests/
│   ├── integration_tests.rs # Integration tests
│   └── common/
│       └── mod.rs           # Shared test utilities
├── examples/
│   └── basic_usage.rs       # Usage examples
├── README.md
├── LICENSE
└── .gitignore
```

## Module Organization

### src/main.rs (Binary Entry Point)

```rust
use my_cli::cli;
use my_cli::config;
use my_cli::utils;

fn main() {
    // Parse arguments
    let args = cli::parse_args();
    
    // Load configuration
    let config = config::load(&args.config_path)
        .expect("Failed to load configuration");
    
    // Initialize logging
    utils::logging::init(&config);
    
    // Execute command
    if let Err(e) = cli::execute(&args, &config) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
```

### src/lib.rs (Library Root)

```rust
pub mod cli;
pub mod config;
pub mod domain;
pub mod utils;

// Re-export commonly used types
pub use domain::{Model, Service};
pub use utils::errors::{Error, Result};
```

### src/cli/mod.rs (CLI Module)

```rust
pub mod args;
pub mod commands;

pub use args::parse_args;
pub use commands::execute;

pub struct Args {
    pub command: Command,
    pub config_path: String,
}

pub enum Command {
    Create { name: String },
    List,
    Delete { id: String },
}
```

### src/domain/mod.rs (Domain Module)

```rust
pub mod models;
pub mod services;

pub use models::{Item, ItemId};
pub use services::ItemService;
```

## Cargo.toml Configuration

```toml
[package]
name = "my-cli"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4.4", features = ["derive"] }
tokio = { version = "1.35", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tracing = "0.1"
tracing-subscriber = "0.3"
anyhow = "1.0"
thiserror = "1.0"

[dev-dependencies]
tempfile = "3.8"
mockall = "0.12"

[[bin]]
name = "my-cli"
path = "src/main.rs"

[lib]
name = "my_cli"
path = "src/lib.rs"
```

## Testing Organization

### Unit Tests (Co-located)

```rust
// src/domain/models.rs
pub struct Item {
    pub id: String,
    pub name: String,
}

impl Item {
    pub fn new(name: String) -> Result<Self> {
        if name.is_empty() {
            return Err(Error::InvalidName);
        }
        Ok(Item {
            id: uuid::Uuid::new_v4().to_string(),
            name,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_item_creation() {
        let item = Item::new("Test".to_string()).unwrap();
        assert_eq!(item.name, "Test");
    }

    #[test]
    fn test_empty_name_rejected() {
        let result = Item::new("".to_string());
        assert!(result.is_err());
    }
}
```

### Integration Tests (tests/ directory)

```rust
// tests/integration_tests.rs
use my_cli::cli;
use my_cli::config;

#[test]
fn test_cli_create_command() {
    let args = cli::Args {
        command: cli::Command::Create {
            name: "test-item".to_string(),
        },
        config_path: "test-config.toml".to_string(),
    };
    
    let config = config::Config::default();
    let result = cli::execute(&args, &config);
    assert!(result.is_ok());
}
```

### Test Utilities (tests/common/)

```rust
// tests/common/mod.rs
use my_cli::config;

pub fn create_test_config() -> config::Config {
    config::Config {
        debug: true,
        ..Default::default()
    }
}

pub fn setup_test_env() {
    // Initialize test environment
    let _ = tracing_subscriber::fmt()
        .with_test_writer()
        .try_init();
}
```

## Best Practices

### 1. Module Naming
- Use descriptive names that reflect content
- Singular for modules (e.g., `config`, not `configs`)
- Plural for collections (e.g., `models`, `services`)

### 2. Module Depth
- Keep module nesting to 2-3 levels maximum
- Avoid deeply nested structures
- Use flat organization when possible

### 3. Public API
- Minimize public surface area
- Use `pub use` for convenient re-exports
- Document public items with doc comments

### 4. Error Handling
- Define custom error types in `utils/errors.rs`
- Use `Result<T>` type alias for consistency
- Implement `std::error::Error` trait

### 5. Configuration
- Separate configuration from business logic
- Load configuration early in main.rs
- Pass configuration to functions that need it

## Common Pitfalls

### ❌ Flat Structure for Growing Projects
```rust
// Bad: Everything in src/
src/
├── main.rs
├── cli.rs
├── config.rs
├── models.rs
├── services.rs
├── utils.rs
└── errors.rs
```

**Problem**: Becomes unmaintainable as project grows

**Solution**: Organize into modules early

### ❌ Circular Dependencies
```rust
// Bad: models depends on services, services depends on models
// src/domain/models.rs
use crate::domain::services::Service;

// src/domain/services.rs
use crate::domain::models::Model;
```

**Problem**: Compilation errors, hard to test

**Solution**: Separate concerns, use dependency injection

### ❌ Mixing Concerns
```rust
// Bad: Business logic mixed with CLI
fn create_item(name: String) {
    println!("Creating item...");
    let item = Item::new(name)?;
    println!("Item created: {}", item.id);
}
```

**Problem**: Hard to test, reuse, and maintain

**Solution**: Separate business logic from presentation

## Scaling to Large Projects

When your project grows beyond 5,000 lines:

1. **Identify distinct domains**: Group related functionality
2. **Consider multi-crate structure**: Split into separate crates
3. **Establish clear boundaries**: Define module interfaces
4. **Review architecture**: Consider layered or hexagonal architecture

**See**: [large-project-layout.md](./large-project-layout.md)

## Examples from Rust Ecosystem

### ripgrep (Simple CLI)
```
ripgrep/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── search.rs
│   ├── printer.rs
│   └── config.rs
└── tests/
```

### clap (Library)
```
clap/
├── src/
│   ├── lib.rs
│   ├── builder/
│   ├── parser/
│   └── error/
└── tests/
```

## Related Documentation

- **Best Practices**: [best-practices/rust/modular-design.md](../../best-practices/rust/modular-design.md)
- **Testing**: [testing/rust/unit-testing.md](../../testing/rust/unit-testing.md)
- **Style Guide**: [style-guides/rust.md](../../style-guides/rust.md)
- **Large Projects**: [large-project-layout.md](./large-project-layout.md)

