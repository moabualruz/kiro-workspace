# Application Layer - Dependency Rules

## Overview

The Application Layer orchestrates business processes and coordinates between the Domain and Infrastructure layers. It SHALL NOT depend on the Interface layer.

## Dependency Rules for Application Layer

### Rule 1: No Upward Dependencies

**Statement**: The application layer SHALL NOT import from the `interface` layer.

**Rationale**: The application layer should be independent of how it's invoked (CLI, REST API, etc.). This allows the same application logic to be used by different interfaces.

**Enforcement**: Rust's module visibility system prevents these imports at compile time.

**Verification**:
```bash
# This will fail to compile:
use crate::interface::cli::CliCommand;  // ❌ ERROR
```

### Rule 2: Downward Dependencies Only

**Statement**: The application layer MAY depend on the `domain` and `infrastructure` layers.

**Rationale**: Application orchestrates domain logic and uses infrastructure services.

**Allowed Dependencies**:
- `crate::domain` - Domain layer types and traits
- `crate::infrastructure` - Infrastructure services and implementations
- External crates (async runtime, error handling, etc.)
- Standard library

**Implementation**:
```rust
// src/application/handlers/create_user_handler.rs
use crate::domain::entities::User;                    // ✓ Correct - uses domain types
use crate::domain::repositories::UserRepository;      // ✓ Correct - uses domain traits
use crate::infrastructure::repositories::UserRepositoryImpl;  // ✓ Correct - uses infrastructure

pub struct CreateUserHandler {
    user_repository: Arc<dyn UserRepository>,
}

impl CreateUserHandler {
    pub fn handle(&self, command: CreateUserCommand) -> Result<User> {
        let user = User::create(...)?;
        self.user_repository.save(&user)?;
        Ok(user)
    }
}
```

### Rule 3: Dependency Injection

**Statement**: All external dependencies SHALL be injected through constructor parameters or trait objects.

**Rationale**: Dependency injection enables testing and loose coupling between components.

**Implementation**:
```rust
// ✓ Correct - dependencies injected through constructor
pub struct CreateUserHandler {
    user_repository: Arc<dyn UserRepository>,
    event_bus: Arc<EventBus>,
}

impl CreateUserHandler {
    pub fn new(
        user_repository: Arc<dyn UserRepository>,
        event_bus: Arc<EventBus>,
    ) -> Self {
        Self {
            user_repository,
            event_bus,
        }
    }
}

// ❌ Incorrect - direct instantiation
pub struct BadHandler;

impl BadHandler {
    pub fn handle(&self) -> Result<()> {
        let repo = UserRepositoryImpl::new();  // ❌ Direct instantiation
        Ok(())
    }
}
```

### Rule 4: Module Visibility

**Statement**: Public APIs SHALL be `pub`, internal implementation details SHALL be `pub(crate)`.

**Rationale**: Application provides services to higher layers through public APIs. Internal coordination should be hidden.

**Implementation**:
```rust
// src/application/handlers/create_user_handler.rs
pub struct CreateUserHandler { ... }  // ✓ Correct - public API

impl CreateUserHandler {
    pub fn new(...) -> Self { ... }  // ✓ Correct - public constructor
    pub fn handle(&self, command: CreateUserCommand) -> Result<User> { ... }  // ✓ Correct - public handler
    
    fn validate_command(&self, command: &CreateUserCommand) -> Result<()> { ... }  // ✓ Correct - private helper
}

pub(crate) struct InternalCoordinator { ... }  // ✓ Correct - internal only
```

### Rule 5: Command/Query Pattern

**Statement**: Application SHALL use command and query patterns for use cases.

**Rationale**: Commands and queries provide a clear contract for what operations are supported.

**Implementation**:
```rust
// src/application/commands/create_user_command.rs
pub struct CreateUserCommand {
    pub user_id: UserId,
    pub email: Email,
    pub name: String,
}

// src/application/handlers/create_user_handler.rs
pub struct CreateUserHandler { ... }

impl CreateUserHandler {
    pub fn handle(&self, command: CreateUserCommand) -> Result<User> {
        // Orchestrate domain logic
        let user = User::create(command.user_id, command.email, command.name)?;
        
        // Use infrastructure services
        self.user_repository.save(&user)?;
        
        // Publish domain events
        for event in user.take_events() {
            self.event_bus.publish(&event)?;
        }
        
        Ok(user)
    }
}
```

## Verification Checklist

- [ ] No imports from `interface` layer
- [ ] Imports from `domain` and `infrastructure` layers are correct
- [ ] All external dependencies are injected
- [ ] Public APIs are `pub`
- [ ] Internal details are `pub(crate)`
- [ ] Command/query patterns are used
- [ ] `cargo build` succeeds
- [ ] `cargo check` passes

## How Violations Are Detected

### Compile-Time Detection

Rust's compiler automatically detects violations:

```rust
// src/application/handlers/create_user_handler.rs
use crate::interface::cli::CliCommand;

// Compiler error:
// error[E0433]: cannot find module `interface` in this scope
//   --> src/application/handlers/create_user_handler.rs:1:5
//    |
// 1  | use crate::interface::cli::CliCommand;
//    |     ^^^^^^^^^^^^^^ not found in this scope
```

### Runtime Verification

```bash
# Check for violations
cargo check

# Build and verify
cargo build

# Run tests
cargo test --lib
```

## Related Documentation

- [ARCHITECTURE.md](../ARCHITECTURE.md) - Overall architecture and dependency rules
- [Rust Module Organization](../../../.kiro/steering/rust-module-organization.md)
- [Architecture Standards](../../../.kiro/steering/architecture-standards.md)
