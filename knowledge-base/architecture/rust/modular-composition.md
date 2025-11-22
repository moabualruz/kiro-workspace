# Modular Composition and Layered Architectures

## Overview

Modular composition is the practice of organizing code into cohesive, loosely-coupled modules. Layered architecture is a specific approach to modular composition that organizes code into horizontal layers (domain, application, infrastructure, interface). Rust's module system and workspace support make it well-suited for building modular systems.

## Key Concepts

- **Module**: A namespace for organizing code, with visibility controls
- **Crate**: A compilation unit (library or binary)
- **Workspace**: A collection of related crates sharing dependencies
- **Layer**: A horizontal slice of the architecture (domain, application, infrastructure, interface)
- **Cohesion**: How closely related code within a module is
- **Coupling**: How dependent modules are on each other
- **Visibility**: Control over what code is accessible from outside a module

## Layered Architecture

### The Four Layers

**Domain Layer** (Core Business Logic)
- Contains entities, value objects, aggregates
- No dependencies on external frameworks
- Represents the business domain
- Testable without infrastructure

```rust
// src/domain/mod.rs
pub mod user;
pub mod order;
pub mod errors;

pub use user::{User, UserId};
pub use order::{Order, OrderId};
pub use errors::DomainError;
```

**Application Layer** (Use Cases)
- Orchestrates domain logic
- Implements use cases/commands
- Manages transactions
- Depends on domain layer

```rust
// src/application/mod.rs
pub mod create_user;
pub mod confirm_order;
pub mod errors;

pub use create_user::CreateUserUseCase;
pub use confirm_order::ConfirmOrderUseCase;

pub struct CreateUserUseCase<R: UserRepository> {
    repository: R,
}

impl<R: UserRepository> CreateUserUseCase<R> {
    pub async fn execute(&self, cmd: CreateUserCommand) -> Result<User, ApplicationError> {
        let user = User::new(UserId::generate(), cmd.email, cmd.name);
        self.repository.save(&user).await?;
        Ok(user)
    }
}
```

**Infrastructure Layer** (External Services)
- Implements repository traits
- Database access
- External API clients
- Logging and monitoring
- Depends on domain and application layers

```rust
// src/infrastructure/mod.rs
pub mod persistence;
pub mod external_services;
pub mod logging;

pub mod persistence {
    use crate::domain::UserRepository;
    
    pub struct PostgresUserRepository {
        pool: PgPool,
    }
    
    impl UserRepository for PostgresUserRepository {
        async fn find_by_id(&self, id: UserId) -> Result<User> {
            // Database query
        }
    }
}
```

**Interface Layer** (External Interactions)
- API endpoints
- CLI commands
- Event handlers
- Depends on all other layers

```rust
// src/interface/mod.rs
pub mod http;
pub mod cli;

pub mod http {
    use crate::application::CreateUserUseCase;
    
    pub async fn create_user(
        State(use_case): State<CreateUserUseCase>,
        Json(cmd): Json<CreateUserCommand>,
    ) -> Result<Json<User>> {
        let user = use_case.execute(cmd).await?;
        Ok(Json(user))
    }
}
```

### Dependency Direction

Dependencies should flow inward (Interface → Application → Domain):

```
┌─────────────────────────────────────┐
│         Interface Layer             │
│  (HTTP, CLI, Event Handlers)        │
└──────────────┬──────────────────────┘
               │ depends on
┌──────────────▼──────────────────────┐
│      Application Layer              │
│  (Use Cases, Commands, Queries)     │
└──────────────┬──────────────────────┘
               │ depends on
┌──────────────▼──────────────────────┐
│        Domain Layer                 │
│  (Entities, Value Objects, Rules)   │
└─────────────────────────────────────┘

Infrastructure implements domain traits
and is used by application and interface
```

## Module Organization

### By Feature (Recommended)

Organize modules by feature/domain, not by layer:

```
src/
├── domain/
│   ├── user/
│   │   ├── mod.rs
│   │   ├── entity.rs
│   │   ├── value_objects.rs
│   │   └── errors.rs
│   ├── order/
│   │   ├── mod.rs
│   │   ├── entity.rs
│   │   ├── value_objects.rs
│   │   └── errors.rs
│   └── mod.rs
├── application/
│   ├── user/
│   │   ├── create_user.rs
│   │   ├── update_user.rs
│   │   └── mod.rs
│   ├── order/
│   │   ├── create_order.rs
│   │   ├── confirm_order.rs
│   │   └── mod.rs
│   └── mod.rs
├── infrastructure/
│   ├── persistence/
│   │   ├── user_repository.rs
│   │   ├── order_repository.rs
│   │   └── mod.rs
│   └── mod.rs
├── interface/
│   ├── http/
│   │   ├── user_routes.rs
│   │   ├── order_routes.rs
│   │   └── mod.rs
│   └── mod.rs
└── main.rs
```

### Visibility Control

Use Rust's visibility rules to enforce layer boundaries:

```rust
// src/domain/user/mod.rs
pub struct User { /* ... */ }
pub struct UserId(u64);

// Private to module - not exposed
struct UserValidator;

// src/domain/mod.rs
pub mod user;
pub use user::{User, UserId};

// src/application/mod.rs
use crate::domain::{User, UserId};  // ✓ Can access public items

// src/application/user/create_user.rs
use crate::domain::user::UserValidator;  // ❌ Cannot access private items
```

### Workspace Organization

For larger projects, use workspaces to separate concerns:

```
Cargo.toml (workspace root)
├── domain/
│   ├── Cargo.toml
│   └── src/
│       ├── user.rs
│       ├── order.rs
│       └── lib.rs
├── application/
│   ├── Cargo.toml
│   └── src/
│       ├── user_use_cases.rs
│       ├── order_use_cases.rs
│       └── lib.rs
├── infrastructure/
│   ├── Cargo.toml
│   └── src/
│       ├── persistence.rs
│       ├── external_services.rs
│       └── lib.rs
└── api/
    ├── Cargo.toml
    └── src/
        ├── http.rs
        ├── cli.rs
        └── main.rs
```

Workspace Cargo.toml:

```toml
[workspace]
members = ["domain", "application", "infrastructure", "api"]
resolver = "2"

[workspace.dependencies]
tokio = { version = "1.0", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
```

## Composition Patterns

### Constructor Injection

Pass dependencies to constructors:

```rust
pub struct OrderService<R: OrderRepository, N: NotificationService> {
    repository: R,
    notifier: N,
}

impl<R: OrderRepository, N: NotificationService> OrderService<R, N> {
    pub fn new(repository: R, notifier: N) -> Self {
        OrderService { repository, notifier }
    }

    pub async fn confirm_order(&self, order_id: OrderId) -> Result<()> {
        let mut order = self.repository.find_by_id(order_id).await?;
        order.confirm()?;
        self.repository.save(&order).await?;
        self.notifier.send_confirmation(&order).await?;
        Ok(())
    }
}
```

### Builder Pattern

For complex object construction:

```rust
pub struct ApplicationBuilder {
    db_url: String,
    cache_enabled: bool,
    log_level: LogLevel,
}

impl ApplicationBuilder {
    pub fn new(db_url: String) -> Self {
        ApplicationBuilder {
            db_url,
            cache_enabled: false,
            log_level: LogLevel::Info,
        }
    }

    pub fn with_cache(mut self) -> Self {
        self.cache_enabled = true;
        self
    }

    pub fn with_log_level(mut self, level: LogLevel) -> Self {
        self.log_level = level;
        self
    }

    pub async fn build(self) -> Result<Application> {
        let pool = PgPoolOptions::new()
            .connect(&self.db_url)
            .await?;
        
        let user_repo = PostgresUserRepository::new(pool.clone());
        let order_repo = PostgresOrderRepository::new(pool);
        
        Ok(Application {
            user_repo: Box::new(user_repo),
            order_repo: Box::new(order_repo),
        })
    }
}

// Usage
let app = ApplicationBuilder::new("postgres://localhost/mydb".to_string())
    .with_cache()
    .with_log_level(LogLevel::Debug)
    .build()
    .await?;
```

### Feature Flags

Use feature flags for optional functionality:

```toml
# Cargo.toml
[features]
default = ["postgres"]
postgres = ["sqlx"]
sqlite = ["rusqlite"]
redis-cache = ["redis"]
```

```rust
// src/infrastructure/persistence/mod.rs
#[cfg(feature = "postgres")]
pub mod postgres;

#[cfg(feature = "sqlite")]
pub mod sqlite;

#[cfg(feature = "postgres")]
pub use postgres::PostgresUserRepository as DefaultUserRepository;

#[cfg(feature = "sqlite")]
pub use sqlite::SqliteUserRepository as DefaultUserRepository;
```

## Refactoring Strategies

### Extracting Modules

When a module becomes too large, extract related functionality:

```rust
// Before: src/user/mod.rs is 500+ lines
pub struct User { /* ... */ }
pub struct UserValidator { /* ... */ }
pub struct UserRepository { /* ... */ }

// After: Split into submodules
// src/user/mod.rs
pub mod entity;
pub mod validator;
pub mod repository;

pub use entity::User;
pub use validator::UserValidator;
pub use repository::UserRepository;
```

### Managing Circular Dependencies

Avoid circular dependencies by introducing abstraction layers:

```rust
// ❌ Circular dependency
// user depends on order, order depends on user

// ✓ Solution: Use domain events
// user publishes UserCreated event
// order subscribes to UserCreated event
// No direct dependency

pub enum DomainEvent {
    UserCreated { user_id: UserId },
    OrderCreated { order_id: OrderId },
}

pub trait EventBus {
    fn publish(&self, event: DomainEvent);
    fn subscribe(&self, handler: Box<dyn EventHandler>);
}
```

## Best Practices

1. **Organize by Feature**: Group related code together, not by layer
2. **Keep Layers Thin**: Each layer should have a clear, focused responsibility
3. **Enforce Boundaries**: Use visibility rules to prevent layer violations
4. **Use Traits for Abstraction**: Define traits at layer boundaries
5. **Minimize Coupling**: Depend on abstractions, not concrete implementations
6. **Document Module Responsibilities**: Add module-level documentation
7. **Use Workspaces for Large Projects**: Separate concerns into different crates
8. **Test Each Layer**: Unit test domain logic, integration test across layers

## Common Pitfalls

- **Over-Layering**: Don't create unnecessary layers for simple projects
- **Circular Dependencies**: Carefully manage dependencies between modules
- **Leaky Abstractions**: Don't expose implementation details at layer boundaries
- **God Modules**: Keep modules focused; extract when they become too large
- **Tight Coupling**: Avoid direct dependencies between distant layers

## Related Topics

- [Dependency Inversion](./dependency-inversion.md) - Using traits for abstraction
- [Domain-Driven Design](./domain-driven-design.md) - Organizing by domain concepts
- [Command Bus](./command-bus.md) - Orchestrating use cases

