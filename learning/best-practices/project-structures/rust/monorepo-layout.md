# Monorepo Layout

## Overview

A monorepo (monolithic repository) contains multiple related projects in a single repository. Rust workspaces provide excellent support for monorepos, allowing you to manage multiple crates with shared dependencies and coordinated versioning. This layout is ideal for microservices, plugin systems, and multi-platform applications.

## When to Use

- Multiple related services or applications
- Shared libraries across projects
- Coordinated releases and versioning
- Shared infrastructure and utilities
- Team size: 5+ developers
- Complex systems with clear domain boundaries

## Monorepo Structure

```
my-monorepo/
├── Cargo.toml                    # Workspace root
├── Cargo.lock
├── README.md
├── CONTRIBUTING.md
│
├── crates/
│   ├── core/                     # Shared core library
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── domain/
│   │   │   ├── repository/
│   │   │   └── errors.rs
│   │   └── tests/
│   │
│   ├── api/                      # REST API service
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── handlers/
│   │   │   ├── middleware/
│   │   │   └── config.rs
│   │   └── tests/
│   │
│   ├── worker/                   # Background worker service
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── jobs/
│   │   │   └── config.rs
│   │   └── tests/
│   │
│   ├── cli/                      # CLI tool
│   │   ├── Cargo.toml
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── commands/
│   │   │   └── config.rs
│   │   └── tests/
│   │
│   └── utils/                    # Shared utilities
│       ├── Cargo.toml
│       ├── src/
│       │   ├── lib.rs
│       │   ├── logging.rs
│       │   ├── errors.rs
│       │   └── macros.rs
│       └── tests/
│
├── services/                     # Service-specific code
│   ├── api-service/
│   ├── worker-service/
│   └── cli-service/
│
├── shared/                       # Shared resources
│   ├── migrations/
│   ├── fixtures/
│   ├── schemas/
│   └── config/
│
├── docs/
│   ├── architecture.md
│   ├── api.md
│   ├── deployment.md
│   └── contributing.md
│
├── scripts/
│   ├── build.sh
│   ├── test.sh
│   ├── deploy.sh
│   └── lint.sh
│
└── .github/
    └── workflows/
        ├── ci.yml
        ├── release.yml
        └── deploy.yml
```

## Workspace Configuration

### Root Cargo.toml

```toml
[workspace]
members = [
    "crates/core",
    "crates/api",
    "crates/worker",
    "crates/cli",
    "crates/utils",
]
resolver = "2"

[workspace.package]
version = "0.1.0"
edition = "2021"
authors = ["Your Team <team@example.com>"]
license = "MIT"
repository = "https://github.com/yourorg/my-monorepo"

[workspace.dependencies]
# Core dependencies
tokio = { version = "1.35", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
serde_yaml = "0.9"

# Logging and observability
tracing = "0.1"
tracing-subscriber = "0.3"

# Error handling
anyhow = "1.0"
thiserror = "1.0"

# CLI
clap = { version = "4.4", features = ["derive"] }

# Web
axum = "0.7"
tower = "0.4"

# Database
sqlx = { version = "0.7", features = ["runtime-tokio-native-tls", "sqlite"] }

# Testing
tempfile = "3.8"
mockall = "0.12"

[profile.release]
opt-level = 3
lto = true
codegen-units = 1

[profile.dev]
opt-level = 0
```

## Individual Crate Configuration

### Core Library (crates/core/Cargo.toml)

```toml
[package]
name = "my-core"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
anyhow = { workspace = true }
tokio = { workspace = true }
sqlx = { workspace = true }

[dev-dependencies]
tempfile = { workspace = true }
mockall = { workspace = true }
```

### API Service (crates/api/Cargo.toml)

```toml
[package]
name = "my-api"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
my-core = { path = "../core", version = "0" }
my-utils = { path = "../utils", version = "0" }
axum = { workspace = true }
tokio = { workspace = true, features = ["full"] }
serde = { workspace = true }
serde_json = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }
tower = { workspace = true }

[[bin]]
name = "my-api"
path = "src/main.rs"
```

### Worker Service (crates/worker/Cargo.toml)

```toml
[package]
name = "my-worker"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
my-core = { path = "../core", version = "0" }
my-utils = { path = "../utils", version = "0" }
tokio = { workspace = true, features = ["full"] }
serde = { workspace = true }
serde_json = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }

[[bin]]
name = "my-worker"
path = "src/main.rs"
```

### CLI Tool (crates/cli/Cargo.toml)

```toml
[package]
name = "my-cli"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true
repository.workspace = true

[dependencies]
my-core = { path = "../core", version = "0" }
my-utils = { path = "../utils", version = "0" }
clap = { workspace = true, features = ["derive"] }
tokio = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }

[[bin]]
name = "my-cli"
path = "src/main.rs"
```

## Crate Responsibilities

### my-core
- **Purpose**: Shared business logic and domain models
- **Exports**: Domain types, services, repositories
- **Dependencies**: Minimal, only essential libraries
- **Used by**: All other crates

### my-api
- **Purpose**: REST API server
- **Exports**: Binary only
- **Dependencies**: my-core, my-utils, axum
- **Responsibility**: HTTP handlers, middleware, routing

### my-worker
- **Purpose**: Background job processing
- **Exports**: Binary only
- **Dependencies**: my-core, my-utils, tokio
- **Responsibility**: Job execution, scheduling, error handling

### my-cli
- **Purpose**: Command-line interface
- **Exports**: Binary only
- **Dependencies**: my-core, my-utils, clap
- **Responsibility**: Argument parsing, command dispatch, output formatting

### my-utils
- **Purpose**: Shared utilities and infrastructure
- **Exports**: Logging, error handling, macros
- **Dependencies**: Minimal
- **Responsibility**: Cross-cutting concerns

## Dependency Graph

```
my-cli ──┐
         ├──> my-core
my-api ──┤    ├──> (minimal dependencies)
         │    │
my-worker┤    └──> sqlx, tokio, serde
         │
         └──> my-utils
              ├──> tracing
              └──> (minimal dependencies)
```

## Building and Testing

### Build All Crates

```bash
cargo build --release
```

### Build Specific Crate

```bash
cargo build -p my-api --release
cargo build -p my-worker --release
cargo build -p my-cli --release
```

### Run Specific Binary

```bash
cargo run -p my-api
cargo run -p my-worker
cargo run -p my-cli -- --help
```

### Test All Crates

```bash
cargo test
```

### Test Specific Crate

```bash
cargo test -p my-core
cargo test -p my-api
```

### Check All Crates

```bash
cargo check
cargo clippy
cargo fmt
```

## Shared Resources

### Migrations

```
shared/migrations/
├── 001_initial_schema.sql
├── 002_add_users_table.sql
└── 003_add_indexes.sql
```

### Configuration

```
shared/config/
├── development.toml
├── staging.toml
└── production.toml
```

### Fixtures

```
shared/fixtures/
├── sample_data.json
├── test_users.csv
└── test_items.yaml
```

## CI/CD Integration

### GitHub Actions Workflow

```yaml
# .github/workflows/ci.yml
name: CI

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      
      - name: Check formatting
        run: cargo fmt -- --check
      
      - name: Run clippy
        run: cargo clippy -- -D warnings
      
      - name: Run tests
        run: cargo test --all
      
      - name: Build release
        run: cargo build --release --all

  build-docker:
    runs-on: ubuntu-latest
    needs: test
    steps:
      - uses: actions/checkout@v3
      
      - name: Build API image
        run: docker build -f crates/api/Dockerfile -t my-api:latest .
      
      - name: Build Worker image
        run: docker build -f crates/worker/Dockerfile -t my-worker:latest .
```

## Deployment

### Docker Compose

```yaml
# docker-compose.yml
version: '3.8'

services:
  api:
    build:
      context: .
      dockerfile: crates/api/Dockerfile
    ports:
      - "8080:8080"
    environment:
      DATABASE_URL: sqlite://data.db
      LOG_LEVEL: info
    depends_on:
      - db

  worker:
    build:
      context: .
      dockerfile: crates/worker/Dockerfile
    environment:
      DATABASE_URL: sqlite://data.db
      LOG_LEVEL: info
    depends_on:
      - db

  db:
    image: sqlite:latest
    volumes:
      - ./data:/data
```

## Best Practices

### 1. Clear Crate Boundaries
- Each crate has a single responsibility
- Minimize inter-crate dependencies
- Use public API carefully
- Document crate purpose

### 2. Dependency Management
- Use workspace.dependencies for consistency
- Minimize external dependencies
- Keep core library lightweight
- Document why each dependency is needed

### 3. Shared Code
- Put shared code in core or utils
- Avoid duplication across crates
- Use workspace dependencies
- Keep shared code stable

### 4. Version Management
- Use workspace.package for consistency
- Coordinate releases
- Document breaking changes
- Plan for evolution

### 5. Testing
- Test each crate independently
- Test cross-crate integration
- Use shared fixtures
- Maintain test coverage

## Common Pitfalls

### ❌ Circular Dependencies
```
my-api ──> my-core
my-core ──> my-api  # Circular!
```

**Solution**: Identify shared code, move to separate crate

### ❌ Too Many Crates
```
crates/
├── api/
├── worker/
├── cli/
├── core/
├── utils/
├── models/
├── services/
├── handlers/
└── middleware/
```

**Problem**: Overhead outweighs benefits

**Solution**: Group related functionality

### ❌ Inconsistent Versions
```toml
# crates/api/Cargo.toml
tokio = "1.35"

# crates/worker/Cargo.toml
tokio = "1.34"
```

**Solution**: Use workspace.dependencies

### ❌ Tight Coupling
```rust
// Bad: Direct dependency on implementation
pub fn process(api: &MyApi) { }

// Good: Depend on trait
pub fn process(api: &dyn ApiTrait) { }
```

**Solution**: Use trait-based abstraction

## Scaling Considerations

### When to Split into Multiple Repositories

- Different release cycles
- Different teams owning services
- Different technology stacks
- Different deployment strategies
- Performance concerns with monorepo

### Tools for Large Monorepos

- **cargo-workspaces**: Manage workspace releases
- **cargo-deny**: Audit dependencies
- **cargo-tree**: Visualize dependency graph
- **cargo-watch**: Watch for changes

## Related Documentation

- **Best Practices**: [best-practices/rust/modular-design.md](../../best-practices/rust/modular-design.md)
- **Architecture**: [architecture-patterns/rust/modular-composition.md](../../architecture-patterns/rust/modular-composition.md)
- **Testing**: [testing/rust/integration-testing.md](../../testing/rust/integration-testing.md)
- **Operations**: [operations/rust/build-configuration.md](../../operations/rust/build-configuration.md)
- **Large Projects**: [large-project-layout.md](./large-project-layout.md)

