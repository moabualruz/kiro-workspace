# Large Project Layout

## Overview

Large Rust projects benefit from a multi-crate workspace structure that separates concerns into distinct crates. This layout supports team collaboration, independent testing, and clear module boundaries. It's ideal for complex applications, microservices, and large libraries.

## When to Use

- Complex applications with multiple concerns
- Team size: 4+ developers
- Codebase larger than 10,000 lines
- Multiple related binaries or libraries
- Need for independent versioning or deployment
- Clear separation of concerns

## Workspace Structure

```
my-project/
├── Cargo.toml                    # Workspace root
├── Cargo.lock
├── crates/
│   ├── my-cli/                   # Main CLI binary
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── cli/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── args.rs
│   │   │   │   └── commands.rs
│   │   │   └── config.rs
│   │   └── tests/
│   │
│   ├── my-core/                  # Core library
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── domain/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── models.rs
│   │   │   │   └── services.rs
│   │   │   ├── repository/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── memory.rs
│   │   │   │   └── database.rs
│   │   │   └── errors.rs
│   │   └── tests/
│   │
│   ├── my-api/                   # REST API
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── handlers/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── items.rs
│   │   │   │   └── users.rs
│   │   │   ├── middleware/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── auth.rs
│   │   │   │   └── logging.rs
│   │   │   └── config.rs
│   │   └── tests/
│   │
│   └── my-utils/                 # Shared utilities
│       ├── Cargo.toml
│       ├── src/
│       │   ├── lib.rs
│       │   ├── logging.rs
│       │   ├── errors.rs
│       │   └── macros.rs
│       └── tests/
│
├── shared/                        # Shared resources
│   ├── migrations/
│   ├── fixtures/
│   └── schemas/
│
├── docs/
│   ├── architecture.md
│   ├── api.md
│   └── deployment.md
│
├── README.md
├── LICENSE
└── .gitignore
```

## Workspace Cargo.toml

```toml
[workspace]
members = [
    "crates/my-cli",
    "crates/my-core",
    "crates/my-api",
    "crates/my-utils",
]
resolver = "2"

[workspace.package]
version = "0.1.0"
edition = "2021"
authors = ["Your Name <you@example.com>"]
license = "MIT"

[workspace.dependencies]
tokio = { version = "1.35", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tracing = "0.1"
tracing-subscriber = "0.3"
anyhow = "1.0"
thiserror = "1.0"
clap = { version = "4.4", features = ["derive"] }

[profile.release]
opt-level = 3
lto = true
codegen-units = 1
```

## Individual Crate Structure

### Core Library (my-core/Cargo.toml)

```toml
[package]
name = "my-core"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
anyhow = { workspace = true }
tokio = { workspace = true }

[dev-dependencies]
tempfile = "3.8"
mockall = "0.12"
```

### CLI Binary (my-cli/Cargo.toml)

```toml
[package]
name = "my-cli"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true

[dependencies]
my-core = { path = "../my-core", version = "0" }
my-utils = { path = "../my-utils", version = "0" }
clap = { workspace = true, features = ["derive"] }
tokio = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }

[[bin]]
name = "my-cli"
path = "src/main.rs"
```

### API Server (my-api/Cargo.toml)

```toml
[package]
name = "my-api"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true

[dependencies]
my-core = { path = "../my-core", version = "0" }
my-utils = { path = "../my-utils", version = "0" }
axum = "0.7"
tokio = { workspace = true, features = ["full"] }
serde = { workspace = true }
serde_json = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }

[[bin]]
name = "my-api"
path = "src/main.rs"
```

## Crate Responsibilities

### my-core
- **Purpose**: Core business logic and domain models
- **Exports**: Domain types, services, repositories
- **Dependencies**: Minimal, only essential libraries
- **No dependencies on**: CLI, API, or other crates

### my-cli
- **Purpose**: Command-line interface
- **Exports**: Binary only
- **Dependencies**: my-core, my-utils, clap
- **Responsibility**: Argument parsing, command dispatch, output formatting

### my-api
- **Purpose**: REST API server
- **Exports**: Binary only
- **Dependencies**: my-core, my-utils, axum
- **Responsibility**: HTTP handlers, middleware, routing

### my-utils
- **Purpose**: Shared utilities and infrastructure
- **Exports**: Logging, error handling, macros
- **Dependencies**: Minimal
- **Responsibility**: Cross-cutting concerns

## Module Organization Within Crates

### Domain Module (my-core/src/domain/)

```rust
// my-core/src/domain/mod.rs
pub mod models;
pub mod services;

pub use models::{Item, ItemId};
pub use services::ItemService;

// my-core/src/domain/models.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

// my-core/src/domain/services.rs
pub struct ItemService {
    repository: Arc<dyn ItemRepository>,
}

impl ItemService {
    pub async fn create(&self, name: String) -> Result<Item> {
        // Business logic
    }
}
```

### Repository Module (my-core/src/repository/)

```rust
// my-core/src/repository/mod.rs
pub mod memory;
pub mod database;

pub use memory::MemoryRepository;
pub use database::DatabaseRepository;

#[async_trait]
pub trait ItemRepository: Send + Sync {
    async fn create(&self, item: Item) -> Result<()>;
    async fn find(&self, id: ItemId) -> Result<Option<Item>>;
    async fn list(&self) -> Result<Vec<Item>>;
}
```

### Handlers Module (my-api/src/handlers/)

```rust
// my-api/src/handlers/mod.rs
pub mod items;
pub mod users;

// my-api/src/handlers/items.rs
use axum::{extract::Path, Json};
use my_core::ItemService;

pub async fn create_item(
    Json(payload): Json<CreateItemRequest>,
) -> Result<Json<ItemResponse>> {
    // Handler logic
}

pub async fn list_items() -> Result<Json<Vec<ItemResponse>>> {
    // Handler logic
}
```

## Testing Organization

### Unit Tests (Within Crates)

```rust
// my-core/src/domain/services.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_item() {
        let repo = Arc::new(MemoryRepository::new());
        let service = ItemService::new(repo);
        
        let item = service.create("Test".to_string()).await.unwrap();
        assert_eq!(item.name, "Test");
    }
}
```

### Integration Tests (tests/ Directory)

```rust
// my-core/tests/integration_tests.rs
use my_core::{ItemService, MemoryRepository};

#[tokio::test]
async fn test_item_lifecycle() {
    let repo = Arc::new(MemoryRepository::new());
    let service = ItemService::new(repo);
    
    // Create
    let item = service.create("Test".to_string()).await.unwrap();
    
    // Read
    let found = service.find(item.id).await.unwrap();
    assert_eq!(found.name, "Test");
}
```

### Cross-Crate Tests

```rust
// tests/integration_tests.rs (at workspace root)
use my_cli::cli;
use my_core::ItemService;

#[tokio::test]
async fn test_cli_with_core() {
    // Test CLI integration with core library
}
```

## Dependency Management

### Workspace Dependencies

```toml
# Cargo.toml (workspace root)
[workspace.dependencies]
tokio = { version = "1.35", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
```

### Using Workspace Dependencies

```toml
# crates/my-cli/Cargo.toml
[dependencies]
tokio = { workspace = true }
serde = { workspace = true }
```

### Benefits

- Single version source of truth
- Consistent versions across crates
- Easier to update dependencies
- Reduced duplication

## Building and Testing

### Build All Crates

```bash
cargo build --release
```

### Build Specific Crate

```bash
cargo build -p my-cli --release
```

### Run Tests

```bash
# All tests
cargo test

# Specific crate
cargo test -p my-core

# Specific test
cargo test -p my-core test_create_item
```

### Check Code

```bash
cargo check
cargo clippy
cargo fmt
```

## Best Practices

### 1. Clear Crate Boundaries
- Each crate has a single responsibility
- Minimize inter-crate dependencies
- Use public API carefully

### 2. Dependency Direction
- CLI depends on Core
- API depends on Core
- Core depends on nothing (except utilities)
- Utilities depend on nothing

### 3. Shared Code
- Put shared code in utils crate
- Avoid duplication across crates
- Use workspace dependencies

### 4. Version Management
- Use workspace.package for consistency
- Coordinate releases
- Document breaking changes

### 5. Documentation
- Document crate purpose in README
- Document public API with doc comments
- Provide examples in docs/

## Common Pitfalls

### ❌ Circular Dependencies
```rust
// Bad: my-cli depends on my-api, my-api depends on my-cli
```

**Solution**: Identify shared code, move to my-core

### ❌ Too Many Crates
```
crates/
├── my-cli/
├── my-api/
├── my-core/
├── my-utils/
├── my-models/
├── my-services/
├── my-handlers/
└── my-middleware/
```

**Problem**: Overhead outweighs benefits

**Solution**: Group related functionality in fewer crates

### ❌ Inconsistent Versions
```toml
# my-cli/Cargo.toml
tokio = "1.35"

# my-api/Cargo.toml
tokio = "1.34"
```

**Solution**: Use workspace.dependencies

## Scaling Further

For very large projects (100k+ lines):

1. **Multiple workspaces**: Separate repositories for different domains
2. **Monorepo tools**: Consider tools like cargo-workspaces
3. **Clear governance**: Document crate ownership and responsibilities
4. **API versioning**: Plan for stable APIs across crate versions

## Related Documentation

- **Best Practices**: [best-practices/rust/modular-design.md](../../best-practices/rust/modular-design.md)
- **Architecture**: [architecture-patterns/rust/modular-composition.md](../../architecture-patterns/rust/modular-composition.md)
- **Testing**: [testing/rust/integration-testing.md](../../testing/rust/integration-testing.md)
- **Small Projects**: [small-project-layout.md](./small-project-layout.md)

