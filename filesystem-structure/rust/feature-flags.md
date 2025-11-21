# Feature Flags and Conditional Compilation

## Overview

Feature flags in Rust allow you to conditionally compile code based on features defined in Cargo.toml. This enables optional functionality, platform-specific code, and reduced binary sizes. Proper organization of feature flags keeps code maintainable and prevents feature interaction bugs.

## Defining Features

### Basic Feature Definition

```toml
# Cargo.toml
[package]
name = "my-project"
version = "0.1.0"

[features]
default = ["logging"]
logging = []
metrics = []
database = ["sqlx"]
cli = ["clap"]
web = ["axum"]

[dependencies]
# Always included
serde = { version = "1.0", features = ["derive"] }

# Optional dependencies
sqlx = { version = "0.7", optional = true }
clap = { version = "4.4", optional = true, features = ["derive"] }
axum = { version = "0.7", optional = true }
tracing = { version = "0.1", optional = true }
```

### Feature Dependencies

```toml
[features]
# Feature that depends on other features
full = ["logging", "metrics", "database", "web"]

# Feature with optional dependency
database = ["sqlx"]

# Feature without dependencies
minimal = []
```

## Using Features in Code

### Conditional Modules

```rust
// src/lib.rs
pub mod core;

#[cfg(feature = "logging")]
pub mod logging;

#[cfg(feature = "metrics")]
pub mod metrics;

#[cfg(feature = "database")]
pub mod database;

#[cfg(feature = "web")]
pub mod web;
```

### Conditional Functions

```rust
// src/core/mod.rs
pub fn basic_operation() -> String {
    "Basic operation".to_string()
}

#[cfg(feature = "logging")]
pub fn logged_operation() -> String {
    tracing::info!("Performing logged operation");
    "Logged operation".to_string()
}

#[cfg(feature = "metrics")]
pub fn metered_operation() -> String {
    metrics::counter!("operations").increment(1);
    "Metered operation".to_string()
}
```

### Conditional Imports

```rust
// src/lib.rs
use serde::{Deserialize, Serialize};

#[cfg(feature = "database")]
use sqlx::FromRow;

#[derive(Serialize, Deserialize)]
#[cfg_attr(feature = "database", derive(FromRow))]
pub struct Item {
    pub id: String,
    pub name: String,
}
```

### Conditional Trait Implementations

```rust
// src/core/models.rs
pub struct Item {
    pub id: String,
    pub name: String,
}

#[cfg(feature = "database")]
impl sqlx::FromRow<'_, sqlx::sqlite::SqliteRow> for Item {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Result<Self, sqlx::Error> {
        use sqlx::Row;
        Ok(Item {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
        })
    }
}
```

## Feature Organization Patterns

### By Functionality

```toml
[features]
# Core features
default = ["core"]
core = []

# Optional functionality
logging = ["tracing", "tracing-subscriber"]
metrics = ["prometheus"]
database = ["sqlx"]
web = ["axum", "tokio"]

# Combinations
full = ["logging", "metrics", "database", "web"]
minimal = []
```

### By Platform

```toml
[features]
default = ["std"]
std = []
no_std = []

# Platform-specific
unix = []
windows = []
```

### By Dependency

```toml
[features]
default = []

# Each feature enables a specific dependency
serde-support = ["serde"]
tokio-runtime = ["tokio"]
async-std-runtime = ["async-std"]
```

## Directory Structure with Features

```
my-project/
├── src/
│   ├── lib.rs
│   ├── core/
│   │   ├── mod.rs
│   │   └── models.rs
│   ├── logging/
│   │   ├── mod.rs
│   │   └── setup.rs
│   ├── metrics/
│   │   ├── mod.rs
│   │   └── collectors.rs
│   ├── database/
│   │   ├── mod.rs
│   │   ├── models.rs
│   │   └── queries.rs
│   └── web/
│       ├── mod.rs
│       ├── handlers.rs
│       └── middleware.rs
└── Cargo.toml
```

## Feature-Gated Modules

### Logging Module

```rust
// src/logging/mod.rs
#[cfg(feature = "logging")]
pub mod setup {
    use tracing_subscriber;

    pub fn init() {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .init();
    }
}

#[cfg(not(feature = "logging"))]
pub mod setup {
    pub fn init() {
        // No-op implementation
    }
}
```

### Database Module

```rust
// src/database/mod.rs
#[cfg(feature = "database")]
pub mod queries {
    use sqlx::SqlitePool;

    pub async fn get_item(pool: &SqlitePool, id: &str) -> Result<Item> {
        sqlx::query_as::<_, Item>("SELECT * FROM items WHERE id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .map_err(Into::into)
    }
}

#[cfg(not(feature = "database"))]
pub mod queries {
    pub async fn get_item(_pool: &(), _id: &str) -> Result<Item> {
        Err("Database feature not enabled".into())
    }
}
```

### Web Module

```rust
// src/web/mod.rs
#[cfg(feature = "web")]
pub mod handlers {
    use axum::{extract::Path, Json};

    pub async fn get_item(Path(id): Path<String>) -> Json<Item> {
        // Handler implementation
    }
}

#[cfg(not(feature = "web"))]
pub mod handlers {
    // Stub implementations
}
```

## Building with Features

### Build with Specific Features

```bash
# Build with logging only
cargo build --features logging

# Build with multiple features
cargo build --features "logging,metrics"

# Build with all features
cargo build --all-features

# Build with no default features
cargo build --no-default-features

# Build with specific features and no defaults
cargo build --no-default-features --features "logging,database"
```

### Testing with Features

```bash
# Test with all features
cargo test --all-features

# Test with specific features
cargo test --features "logging,metrics"

# Test with no default features
cargo test --no-default-features

# Test specific feature combination
cargo test --no-default-features --features "database"
```

## Feature Interaction Testing

### Testing Feature Combinations

```rust
// tests/feature_tests.rs
#[test]
#[cfg(all(feature = "logging", feature = "metrics"))]
fn test_logging_and_metrics_together() {
    // Test code for combined features
}

#[test]
#[cfg(feature = "logging")]
#[cfg(not(feature = "metrics"))]
fn test_logging_without_metrics() {
    // Test code for logging only
}

#[test]
#[cfg(not(any(feature = "logging", feature = "metrics")))]
fn test_minimal_build() {
    // Test code for minimal build
}
```

## Platform-Specific Code

### Unix-Specific Features

```rust
// src/platform/mod.rs
#[cfg(unix)]
pub mod unix {
    use std::os::unix::fs::PermissionsExt;

    pub fn set_permissions(path: &str, mode: u32) -> std::io::Result<()> {
        let perms = std::fs::Permissions::from_mode(mode);
        std::fs::set_permissions(path, perms)
    }
}

#[cfg(not(unix))]
pub mod unix {
    pub fn set_permissions(_path: &str, _mode: u32) -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "Unix permissions not supported on this platform",
        ))
    }
}
```

### Windows-Specific Features

```rust
// src/platform/mod.rs
#[cfg(windows)]
pub mod windows {
    pub fn get_app_data_dir() -> std::path::PathBuf {
        std::path::PathBuf::from(
            std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string())
        )
    }
}

#[cfg(not(windows))]
pub mod windows {
    pub fn get_app_data_dir() -> std::path::PathBuf {
        std::path::PathBuf::from(".")
    }
}
```

## Feature Documentation

### In Cargo.toml

```toml
[package]
name = "my-project"
version = "0.1.0"
description = "A project with optional features"

[features]
# Logging support with tracing
logging = ["tracing", "tracing-subscriber"]

# Metrics collection with Prometheus
metrics = ["prometheus"]

# Database support with SQLx
database = ["sqlx"]

# Web server with Axum
web = ["axum", "tokio"]

# All features enabled
full = ["logging", "metrics", "database", "web"]

# Minimal build with no optional features
minimal = []
```

### In README

```markdown
## Features

- `logging` - Structured logging with tracing (enabled by default)
- `metrics` - Prometheus metrics collection
- `database` - SQLx database support
- `web` - Axum web server
- `full` - All features enabled

### Building with Features

```bash
# Default features
cargo build

# All features
cargo build --all-features

# Specific features
cargo build --features "logging,metrics"

# No default features
cargo build --no-default-features
```
```

## Best Practices

### 1. Feature Naming
- Use descriptive names
- Use lowercase with hyphens
- Group related features
- Document each feature

### 2. Default Features
- Include commonly used features
- Keep defaults minimal
- Allow users to customize
- Document why features are default

### 3. Feature Dependencies
- Minimize feature interdependencies
- Make features composable
- Avoid feature conflicts
- Test feature combinations

### 4. Conditional Code
- Use #[cfg(...)] for compile-time conditions
- Provide fallback implementations
- Keep conditional code minimal
- Document why code is conditional

### 5. Testing
- Test each feature independently
- Test feature combinations
- Test with no default features
- Test with all features

## Common Pitfalls

### ❌ Feature Conflicts
```toml
# Bad: Conflicting features
[features]
async-std-runtime = ["async-std"]
tokio-runtime = ["tokio"]
default = ["async-std-runtime", "tokio-runtime"]
```

**Problem**: Can't enable both at once

**Solution**: Make features mutually exclusive or provide a way to choose

### ❌ Unused Features
```toml
# Bad: Feature defined but never used
[features]
experimental = []
```

**Solution**: Remove unused features or implement them

### ❌ Feature Creep
```toml
# Bad: Too many features
[features]
feature1 = []
feature2 = []
feature3 = []
# ... 20 more features
```

**Problem**: Hard to test all combinations

**Solution**: Group related features

## Related Documentation

- **Best Practices**: [best-practices/rust/modular-design.md](../../best-practices/rust/modular-design.md)
- **Build Configuration**: [operations/rust/build-configuration.md](../../operations/rust/build-configuration.md)
- **Testing**: [testing/rust/README.md](../../testing/rust/README.md)

