# Layered Architecture - Dependency Rules and Enforcement

## Overview

This document defines the architectural layers and enforces compile-time dependency boundaries through Rust's module visibility system.

## Four-Layer Architecture

```
┌─────────────────────────────────────────────────────────┐
│ Presentation Layer (Interface)                          │
│ - CLI command parsing and execution                     │
│ - Response formatting and output                        │
│ - User interaction orchestration                        │
│ - Error presentation to users                           │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Application Layer                                       │
│ - Use case orchestration                                │
│ - Command/Query handling                                │
│ - Transaction boundaries                                │
│ - Application-level validation                          │
│ - Command bus and event bus coordination                │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Infrastructure Layer                                    │
│ - Repository implementations                            │
│ - External service adapters                             │
│ - Data persistence (database, file system)              │
│ - Caching and performance optimization                  │
│ - Configuration management                              │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Domain Layer                                            │
│ - Core business logic and rules                         │
│ - Domain entities and aggregates                        │
│ - Value objects and domain events                       │
│ - Repository trait definitions                          │
│ - No external dependencies                              │
└─────────────────────────────────────────────────────────┘
```

## Dependency Rules

### Rule 1: Unidirectional Dependencies

**Statement**: Dependencies MUST flow only downward. No layer may depend on layers above it.

**Enforcement**: Rust's module visibility system prevents upward dependencies at compile time.

**Verification**:
- Domain layer: No `use` statements referencing `infrastructure`, `application`, or `interface`
- Infrastructure layer: No `use` statements referencing `application` or `interface`
- Application layer: No `use` statements referencing `interface`
- Interface layer: May depend on `application`, `domain`, and `infrastructure` (through application)

### Rule 2: Single Layer Classification

**Statement**: Each module SHALL belong to exactly one architectural layer.

**Enforcement**: Module organization in separate directories with clear boundaries.

**Verification**:
- Each module is located in exactly one layer directory
- No module contains logic from multiple layers
- Module responsibilities are clearly documented

### Rule 3: Module Visibility

**Statement**: Each layer controls what is exported to higher layers through re-exports.

**Enforcement**: Using Rust's `pub` and `pub(crate)` visibility modifiers.

**Verification**:
- Domain layer: All types are `pub` (no external dependencies to hide)
- Infrastructure layer: Repository implementations are `pub`, internal details are `pub(crate)`
- Application layer: Handlers and services are `pub`, internal state is `pub(crate)`
- Interface layer: CLI commands are `pub`, internal parsing is `pub(crate)`

## Layer Responsibilities

### Domain Layer (`src/domain/`)

**Responsibility**: Encapsulate core business logic and domain knowledge.

**Allowed Dependencies**:
- Standard library only
- No external crates (except for core types like `serde` for serialization)

**Modules**:
- `entities/` - Domain entities with identity
- `value_objects/` - Immutable value objects
- `aggregates/` - Aggregate roots
- `events/` - Domain events
- `services/` - Domain services
- `repositories/` - Repository trait definitions (interfaces only)

**Visibility Rules**:
```rust
// src/domain/mod.rs
pub mod entities;
pub mod value_objects;
pub mod aggregates;
pub mod events;
pub mod services;
pub mod repositories;

// Re-export public types
pub use entities::*;
pub use value_objects::*;
pub use aggregates::*;
pub use events::*;
pub use services::*;
pub use repositories::*;
```

### Infrastructure Layer (`src/infrastructure/`)

**Responsibility**: Implement technical concerns and external integrations.

**Allowed Dependencies**:
- Domain layer (for trait implementations)
- External crates (database drivers, HTTP clients, etc.)
- Standard library

**Modules**:
- `repositories/` - Repository implementations
- `persistence/` - Database and persistence
- `adapters/` - External service adapters
- `cache/` - Caching implementations
- `config/` - Configuration management

**Visibility Rules**:
```rust
// src/infrastructure/mod.rs
pub mod repositories;
pub mod persistence;
pub mod adapters;
pub mod cache;
pub mod config;

// Re-export public types
pub use repositories::prelude::*;
pub use persistence::prelude::*;
pub use adapters::prelude::*;
pub use cache::prelude::*;
pub use config::prelude::*;
```

**Constraint**: Infrastructure modules SHALL NOT import from `application` or `interface` layers.

### Application Layer (`src/application/`)

**Responsibility**: Orchestrate business processes and coordinate between layers.

**Allowed Dependencies**:
- Domain layer (for business logic)
- Infrastructure layer (for repository implementations)
- External crates (for async/await, error handling)
- Standard library

**Modules**:
- `commands/` - Command types
- `queries/` - Query types
- `handlers/` - Command and query handlers
- `dtos/` - Data transfer objects
- `services/` - Application services
- `command_bus.rs` - Command dispatcher
- `event_bus.rs` - Event dispatcher

**Visibility Rules**:
```rust
// src/application/mod.rs
pub mod commands;
pub mod queries;
pub mod handlers;
pub mod dtos;
pub mod services;
pub mod command_bus;
pub mod event_bus;

pub use command_bus::CommandBus;
pub use event_bus::EventBus;
```

**Constraint**: Application modules SHALL NOT import from `interface` layer.

### Interface Layer (`src/interface/`)

**Responsibility**: Handle user interaction and external communication.

**Allowed Dependencies**:
- Application layer (for use case orchestration)
- Domain layer (for domain types and events)
- Infrastructure layer (only through application layer)
- External crates (CLI frameworks, formatting)
- Standard library

**Modules**:
- `cli/` - Command-line interface
- `error_handler/` - Error conversion
- `event_listeners/` - Event listeners
- `integration/` - Dependency injection

**Visibility Rules**:
```rust
// src/interface/mod.rs
pub mod cli;
pub mod error_handler;
pub mod event_listeners;
pub mod integration;

pub use cli::CliCommand;
pub use error_handler::ErrorHandler;
pub use event_listeners::EventListener;
pub use integration::ApplicationContext;
```

## Compile-Time Verification

### How Rust Enforces Dependencies

Rust's module system automatically enforces these rules at compile time:

1. **Private by Default**: All items are private unless marked `pub`
2. **Module Hierarchy**: Modules form a tree; parent modules can't access private items in child modules
3. **Visibility Modifiers**: `pub`, `pub(crate)`, `pub(super)` control access
4. **Compiler Errors**: Any violation results in a compile-time error

### Example Violations

**Violation 1: Domain importing from Infrastructure**

```rust
// src/domain/entities/user.rs
use crate::infrastructure::repositories::UserRepositoryImpl;  // ❌ ERROR

// Compiler error:
// error[E0433]: cannot find module `infrastructure` in this scope
```

**Violation 2: Infrastructure importing from Application**

```rust
// src/infrastructure/repositories/user_repository_impl.rs
use crate::application::handlers::CreateUserHandler;  // ❌ ERROR

// Compiler error:
// error[E0433]: cannot find module `application` in this scope
```

**Violation 3: Application importing from Interface**

```rust
// src/application/handlers/create_user_handler.rs
use crate::interface::cli::CliCommand;  // ❌ ERROR

// Compiler error:
// error[E0433]: cannot find module `interface` in this scope
```

## Verification Checklist

- [ ] Domain layer has no imports from `infrastructure`, `application`, or `interface`
- [ ] Infrastructure layer has no imports from `application` or `interface`
- [ ] Application layer has no imports from `interface`
- [ ] Interface layer imports only from `application` and `domain`
- [ ] All modules are classified into exactly one layer
- [ ] Module re-exports are implemented for all layers
- [ ] `cargo build` succeeds with no errors
- [ ] `cargo check` passes
- [ ] No compiler warnings related to visibility or module access

## Documentation Rules

### Module Documentation

Every public module MUST include:

1. **Module-level documentation** describing its purpose
2. **Architecture section** explaining its role in the layer
3. **Examples** showing how to use the module
4. **Dependency rules** if applicable

**Example**:

```rust
//! User domain entities and value objects.
//!
//! This module contains the core domain logic for user management,
//! including the User entity, UserId value object, and related types.
//!
//! # Architecture
//!
//! This module is part of the Domain Layer and contains:
//! - User entity with identity and lifecycle
//! - UserId value object for type-safe user identification
//! - UserStatus enum for user state management
//!
//! # Examples
//!
//! ```ignore
//! use crate::domain::entities::{User, UserId, Email};
//!
//! let user = User::create(
//!     UserId::new("user-123"),
//!     Email::new("user@example.com".to_string())?,
//!     "John Doe".to_string(),
//! )?;
//! ```
//!
//! # Dependency Rules
//!
//! This module has no external dependencies and is part of the Domain Layer.
//! It SHALL NOT import from Infrastructure, Application, or Interface layers.
```

### Type Documentation

Every public type MUST include:

1. **Type-level documentation** describing its purpose
2. **Fields documentation** for struct fields
3. **Examples** showing how to use the type
4. **Invariants** that must be maintained

**Example**:

```rust
/// A user in the system with identity and lifecycle.
///
/// The User entity represents a person using the system. It maintains
/// invariants about user state and publishes domain events when
/// significant changes occur.
///
/// # Invariants
///
/// - A user always has a valid email address
/// - A user's name is never empty
/// - A user's status is one of: Active, Inactive, Suspended
///
/// # Examples
///
/// ```ignore
/// use crate::domain::entities::{User, UserId, Email};
///
/// let user = User::create(
///     UserId::new("user-123"),
///     Email::new("user@example.com".to_string())?,
///     "John Doe".to_string(),
/// )?;
///
/// assert_eq!(user.email().as_str(), "user@example.com");
/// ```
#[derive(Clone, Debug)]
pub struct User {
    /// Unique identifier for this user
    id: UserId,
    /// Email address (must be valid)
    email: Email,
    /// User's display name (must be non-empty)
    name: String,
    /// Current status of the user
    status: UserStatus,
    /// Timestamp when user was created
    created_at: DateTime<Utc>,
    /// Uncommitted domain events
    events: Vec<Box<dyn DomainEvent>>,
}
```

## Dependency Enforcement Commands

### Check for Violations

```bash
# Build and check for any dependency violations
cargo build

# Run clippy to check for additional issues
cargo clippy --all-targets

# Check specific layer for violations
cargo check --lib
```

### Verify Module Structure

```bash
# List all modules and their visibility
cargo doc --no-deps --open

# Check module tree
cargo tree --depth 1
```

## Related Documentation

- [Rust Module Organization](../../.kiro/steering/rust-module-organization.md)
- [Architecture Standards](../../.kiro/steering/architecture-standards.md)
- [Quality Standards](../../.kiro/steering/quality-standards.md)
