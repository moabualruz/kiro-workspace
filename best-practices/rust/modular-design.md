# Modular Design and Architecture in Rust

## Overview

Modular design in Rust involves organizing code into logical units with clear boundaries, managing dependencies effectively, and applying architectural principles like dependency inversion and clean architecture. Rust's module system, trait-based design, and workspace support enable building large, maintainable systems. This guide covers module organization, dependency management, clean architecture, and refactoring strategies.

## Key Concepts

- **Module**: A namespace for organizing code
- **Visibility**: Public vs private access control
- **Trait**: Interface for abstraction and polymorphism
- **Dependency Inversion**: Depend on abstractions, not concrete implementations
- **Clean Architecture**: Layered design with clear boundaries
- **Workspace**: Multi-crate project organization
- **Feature Flags**: Conditional compilation for optional functionality
- **Circular Dependency**: When modules depend on each other (problematic)

## Module Organization

### Module Hierarchy

Organize modules hierarchically by responsibility:

```rust
// src/lib.rs
pub mod domain {
    pub mod entities;
    pub mod services;
    pub mod repositories;
}

pub mod application {
    pub mod use_cases;
    pub mod dto;
}

pub mod infrastructure {
    pub mod persistence;
    pub mod external_services;
}

pub mod interfaces {
    pub mod api;
    pub mod cli;
}
```

### Visibility Rules

```rust
// ✅ Public interface
pub mod domain {
    pub struct User {
        pub id: u64,
        pub name: String,
    }
    
    pub trait UserRepository {
        fn find_by_id(&self, id: u64) -> Option<User>;
    }
}

// ✅ Private implementation
mod infrastructure {
    use crate::domain::{User, UserRepository};
    
    pub struct SqlUserRepository;
    
    impl UserRepository for SqlUserRepository {
        fn find_by_id(&self, id: u64) -> Option<User> {
            // Implementation
            None
        }
    }
}
```

### Internal vs External Modules

```rust
// ✅ Public module - part of public API
pub mod models {
    pub struct User {
        pub id: u64,
        pub name: String,
    }
}

// ✅ Private module - internal implementation
mod internal {
    pub fn validate_email(email: &str) -> bool {
        email.contains('@')
    }
}

// ✅ Re-export for convenience
pub use models::User;
```

### Module File Organization

```
src/
├── lib.rs                    # Root module
├── domain/
│   ├── mod.rs              # Module definition
│   ├── entities.rs         # Domain entities
│   ├── services.rs         # Domain services
│   └── repositories.rs     # Repository interfaces
├── application/
│   ├── mod.rs
│   ├── use_cases.rs        # Application services
│   └── dto.rs              # Data transfer objects
├── infrastructure/
│   ├── mod.rs
│   ├── persistence.rs      # Database implementations
│   └── external_services.rs
└── interfaces/
    ├── mod.rs
    ├── api.rs              # REST API
    └── cli.rs              # CLI interface
```

## Dependency Inversion

### Trait-Based Abstraction

```rust
// ✅ Depend on trait, not concrete type
pub trait UserRepository {
    fn find_by_id(&self, id: u64) -> Option<User>;
    fn save(&self, user: &User) -> Result<(), String>;
}

pub struct UserService {
    repository: Box<dyn UserRepository>,
}

impl UserService {
    pub fn new(repository: Box<dyn UserRepository>) -> Self {
        Self { repository }
    }
    
    pub fn get_user(&self, id: u64) -> Option<User> {
        self.repository.find_by_id(id)
    }
}

// ❌ Concrete dependency (tightly coupled)
pub struct UserServiceBad {
    repository: SqlUserRepository,
}
```

### Injecting Dependencies

```rust
// ✅ Constructor injection
pub struct UserService {
    repository: Box<dyn UserRepository>,
    logger: Box<dyn Logger>,
}

impl UserService {
    pub fn new(
        repository: Box<dyn UserRepository>,
        logger: Box<dyn Logger>,
    ) -> Self {
        Self { repository, logger }
    }
}

// Usage
let repository = Box::new(SqlUserRepository::new());
let logger = Box::new(ConsoleLogger::new());
let service = UserService::new(repository, logger);
```

### Trait Objects vs Generics

```rust
// ✅ Trait objects - dynamic dispatch, flexible
pub struct UserService {
    repository: Box<dyn UserRepository>,
}

// ✅ Generics - static dispatch, zero-cost
pub struct UserService<R: UserRepository> {
    repository: R,
}

// Use generics for performance-critical code
// Use trait objects for flexibility and plugin systems
```

## Clean Architecture

### Layered Design

```rust
// Domain Layer - Business logic (no dependencies on other layers)
pub mod domain {
    pub struct User {
        pub id: u64,
        pub name: String,
        pub email: String,
    }
    
    pub trait UserRepository {
        fn find_by_id(&self, id: u64) -> Option<User>;
    }
}

// Application Layer - Use cases (depends on domain)
pub mod application {
    use crate::domain::{User, UserRepository};
    
    pub struct GetUserUseCase {
        repository: Box<dyn UserRepository>,
    }
    
    impl GetUserUseCase {
        pub fn execute(&self, id: u64) -> Option<User> {
            self.repository.find_by_id(id)
        }
    }
}

// Infrastructure Layer - Implementations (depends on domain)
pub mod infrastructure {
    use crate::domain::{User, UserRepository};
    
    pub struct SqlUserRepository;
    
    impl UserRepository for SqlUserRepository {
        fn find_by_id(&self, id: u64) -> Option<User> {
            // Database query
            None
        }
    }
}

// Interface Layer - API/CLI (depends on application)
pub mod interfaces {
    use crate::application::GetUserUseCase;
    
    pub fn handle_get_user(use_case: &GetUserUseCase, id: u64) {
        match use_case.execute(id) {
            Some(user) => println!("User: {}", user.name),
            None => println!("User not found"),
        }
    }
}
```

### Dependency Flow

```
Interfaces (API, CLI)
    ↓ depends on
Application (Use Cases)
    ↓ depends on
Domain (Business Logic)
    ↓ depends on
Infrastructure (Implementations)

✅ Correct: Interfaces → Application → Domain ← Infrastructure
❌ Wrong: Domain → Application (Domain should not depend on Application)
```

## Workspace Organization

### Multi-Crate Workspace

```toml
# Cargo.toml (workspace root)
[workspace]
members = [
    "domain",
    "application",
    "infrastructure",
    "api",
    "cli",
]

[workspace.dependencies]
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1.0", features = ["full"] }
```

### Crate Structure

```
my-project/
├── Cargo.toml              # Workspace root
├── domain/
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
├── application/
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
├── infrastructure/
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs
├── api/
│   ├── Cargo.toml
│   └── src/
│       └── main.rs
└── cli/
    ├── Cargo.toml
    └── src/
        └── main.rs
```

### Workspace Dependencies

```toml
# domain/Cargo.toml
[package]
name = "domain"

[dependencies]
serde = { workspace = true }

# application/Cargo.toml
[package]
name = "application"

[dependencies]
domain = { path = "../domain", version = "0" }
serde = { workspace = true }

# api/Cargo.toml
[package]
name = "api"

[dependencies]
domain = { path = "../domain", version = "0" }
application = { path = "../application", version = "0" }
infrastructure = { path = "../infrastructure", version = "0" }
tokio = { workspace = true }
```

## Feature Flags

### Conditional Compilation

```toml
# Cargo.toml
[features]
default = ["database"]
database = ["sqlx"]
cache = ["redis"]
full = ["database", "cache"]

[dependencies]
sqlx = { version = "0.7", optional = true }
redis = { version = "0.24", optional = true }
```

### Using Feature Flags

```rust
// src/lib.rs
#[cfg(feature = "database")]
pub mod database {
    pub struct SqlUserRepository;
}

#[cfg(feature = "cache")]
pub mod cache {
    pub struct CachedUserRepository;
}

pub fn create_repository() -> Box<dyn UserRepository> {
    #[cfg(feature = "cache")]
    {
        Box::new(cache::CachedUserRepository::new())
    }
    
    #[cfg(all(feature = "database", not(feature = "cache")))]
    {
        Box::new(database::SqlUserRepository::new())
    }
}
```

## Managing Dependencies

### Dependency Graph

```rust
// ✅ Good - clear dependencies
// domain (no dependencies)
// application (depends on domain)
// infrastructure (depends on domain)
// api (depends on application, infrastructure)

// ❌ Bad - circular dependencies
// domain (depends on application)
// application (depends on domain)
```

### Avoiding Circular Dependencies

```rust
// ❌ Circular dependency
// domain/lib.rs
pub use crate::application::UserService;

// application/lib.rs
pub use crate::domain::User;

// ✅ Solution: Extract shared types
// shared/lib.rs
pub struct User { ... }

// domain/lib.rs
pub use crate::shared::User;

// application/lib.rs
pub use crate::shared::User;
```

### Optional Dependencies

```toml
# Cargo.toml
[dependencies]
serde = { version = "1.0", optional = true }
tokio = { version = "1.0", optional = true }

[features]
serialization = ["serde"]
async-runtime = ["tokio"]
```

## Refactoring Strategies

### Extracting Modules

```rust
// ❌ Before: Everything in one file
// src/lib.rs
pub struct User { ... }
pub struct UserService { ... }
pub struct UserRepository { ... }
pub struct UserController { ... }

// ✅ After: Organized into modules
// src/lib.rs
pub mod domain;
pub mod application;
pub mod infrastructure;
pub mod interfaces;

// src/domain/mod.rs
pub struct User { ... }
pub trait UserRepository { ... }

// src/application/mod.rs
pub struct UserService { ... }

// src/infrastructure/mod.rs
pub struct SqlUserRepository { ... }

// src/interfaces/mod.rs
pub struct UserController { ... }
```

### Facade Pattern for Complex Subsystems

```rust
// ✅ Facade simplifies complex subsystem
pub mod complex_subsystem {
    pub struct ComponentA { ... }
    pub struct ComponentB { ... }
    pub struct ComponentC { ... }
    
    // Facade
    pub struct Facade {
        a: ComponentA,
        b: ComponentB,
        c: ComponentC,
    }
    
    impl Facade {
        pub fn new() -> Self {
            Self {
                a: ComponentA::new(),
                b: ComponentB::new(),
                c: ComponentC::new(),
            }
        }
        
        pub fn do_something(&self) {
            self.a.step1();
            self.b.step2();
            self.c.step3();
        }
    }
}

// Usage
let facade = complex_subsystem::Facade::new();
facade.do_something();
```

### Adapter Pattern for Integration

```rust
// ✅ Adapter bridges incompatible interfaces
pub trait OldInterface {
    fn old_method(&self) -> String;
}

pub trait NewInterface {
    fn new_method(&self) -> String;
}

pub struct Adapter {
    old: Box<dyn OldInterface>,
}

impl NewInterface for Adapter {
    fn new_method(&self) -> String {
        self.old.old_method()
    }
}
```

## Modular Design Checklist

- [ ] Clear module hierarchy by responsibility
- [ ] Public API well-defined
- [ ] Private implementation details hidden
- [ ] Dependencies flow in one direction
- [ ] No circular dependencies
- [ ] Trait-based abstractions for flexibility
- [ ] Dependency injection for testability
- [ ] Clean architecture layers
- [ ] Workspace for multi-crate projects
- [ ] Feature flags for optional functionality
- [ ] Minimal external dependencies
- [ ] Clear separation of concerns
- [ ] Facade pattern for complex subsystems
- [ ] Adapter pattern for integration
- [ ] Documentation for public API

## Common Pitfalls

- ❌ **God Modules**: Modules doing too much
- ❌ **Circular Dependencies**: Modules depending on each other
- ❌ **Leaky Abstractions**: Implementation details exposed
- ❌ **Tight Coupling**: Direct dependencies on concrete types
- ❌ **Too Many Layers**: Over-engineering simple systems
- ❌ **Unclear Boundaries**: Modules with unclear responsibilities
- ❌ **Missing Abstractions**: Concrete types everywhere
- ❌ **Ignored Feature Flags**: Unused conditional compilation

## Related Topics

- [Trait-Based Design](./trait-based-design.md) - Polymorphism and abstraction
- [Error Handling](./error-handling.md) - Error boundaries
- [Testing Strategies](../testing/rust/property-based-testing.md) - Testing modular code
- [Performance Optimization](./performance-optimization.md) - Architectural performance

