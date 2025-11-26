# Interface Layer - Dependency Rules

## Overview

The Interface Layer handles user interaction and external communication. It depends on the Application and Domain layers but SHALL NOT depend on the Infrastructure layer directly (only through the Application layer).

## Dependency Rules for Interface Layer

### Rule 1: Allowed Dependencies

**Statement**: The interface layer MAY depend on the `application` and `domain` layers.

**Rationale**: The interface layer invokes application use cases and works with domain types.

**Allowed Dependencies**:
- `crate::application` - Application services and handlers
- `crate::domain` - Domain types and events
- External crates (CLI frameworks, formatting, etc.)
- Standard library

**Implementation**:
```rust
// src/interface/cli/commands/create_user_command.rs
use crate::application::handlers::CreateUserHandler;  // ✓ Correct - uses application
use crate::domain::entities::User;                    // ✓ Correct - uses domain types

pub struct CreateUserCliCommand {
    handler: Arc<CreateUserHandler>,
}

impl CreateUserCliCommand {
    pub fn execute(&self, args: &[String]) -> Result<()> {
        // Parse CLI arguments
        let user_id = parse_user_id(&args[0])?;
        let email = parse_email(&args[1])?;
        let name = args[2].to_string();
        
        // Create application command
        let command = CreateUserCommand::new(user_id, email, name);
        
        // Invoke application handler
        let user = self.handler.handle(command)?;
        
        // Format and display result
        println!("User created: {}", user.id());
        Ok(())
    }
}
```

### Rule 2: No Direct Infrastructure Access

**Statement**: The interface layer SHALL NOT import from the `infrastructure` layer directly.

**Rationale**: Infrastructure is an implementation detail. The interface layer should access infrastructure services only through the application layer.

**Enforcement**: Rust's module visibility system prevents these imports at compile time.

**Verification**:
```bash
# This will fail to compile:
use crate::infrastructure::repositories::UserRepositoryImpl;  // ❌ ERROR
```

**Correct Pattern**:
```rust
// ✓ Correct - access infrastructure through application
use crate::application::handlers::CreateUserHandler;

// ❌ Incorrect - direct infrastructure access
use crate::infrastructure::repositories::UserRepositoryImpl;
```

### Rule 3: Module Visibility

**Statement**: Public APIs SHALL be `pub`, internal implementation details SHALL be `pub(crate)`.

**Rationale**: Interface provides entry points to the system through public APIs. Internal parsing and formatting should be hidden.

**Implementation**:
```rust
// src/interface/cli/commands/create_user_command.rs
pub struct CreateUserCliCommand { ... }  // ✓ Correct - public API

impl CreateUserCliCommand {
    pub fn execute(&self, args: &[String]) -> Result<()> { ... }  // ✓ Correct - public entry point
    
    fn parse_arguments(&self, args: &[String]) -> Result<ParsedArgs> { ... }  // ✓ Correct - private helper
}

pub(crate) struct InternalParser { ... }  // ✓ Correct - internal only
```

### Rule 4: Error Handling

**Statement**: The interface layer SHALL convert domain and application errors to user-friendly messages.

**Rationale**: Users should see clear, actionable error messages, not internal error types.

**Implementation**:
```rust
// src/interface/error_handler/error_handler.rs
pub struct ErrorHandler;

impl ErrorHandler {
    pub fn format_error(&self, error: ApplicationError) -> String {
        match error {
            ApplicationError::UserCreationFailed(e) => {
                format!("Failed to create user: {}", e)
            }
            ApplicationError::RepositoryError(e) => {
                format!("Database error: {}", e)
            }
            _ => "An unexpected error occurred".to_string(),
        }
    }
}

// Usage in CLI command
pub fn execute(&self, args: &[String]) -> Result<()> {
    match self.handler.handle(command) {
        Ok(user) => {
            println!("User created: {}", user.id());
            Ok(())
        }
        Err(e) => {
            let message = self.error_handler.format_error(e);
            eprintln!("{}", message);
            Err(e)
        }
    }
}
```

### Rule 5: Event Listeners

**Statement**: The interface layer MAY listen to domain events and trigger side effects.

**Rationale**: Domain events represent significant business occurrences that may require user notification or logging.

**Implementation**:
```rust
// src/interface/event_listeners/domain_event_listener.rs
pub struct DomainEventListener;

impl DomainEventListener {
    pub fn on_user_created(&self, event: &UserCreatedEvent) {
        println!("User created: {} ({})", event.user_id, event.email);
    }
    
    pub fn on_user_deleted(&self, event: &UserDeletedEvent) {
        println!("User deleted: {}", event.user_id);
    }
}
```

## Verification Checklist

- [ ] Imports from `application` layer are correct
- [ ] Imports from `domain` layer are correct
- [ ] No direct imports from `infrastructure` layer
- [ ] Public APIs are `pub`
- [ ] Internal details are `pub(crate)`
- [ ] Error handling converts to user-friendly messages
- [ ] Event listeners are implemented
- [ ] `cargo build` succeeds
- [ ] `cargo check` passes

## How Violations Are Detected

### Compile-Time Detection

Rust's compiler automatically detects violations:

```rust
// src/interface/cli/commands/create_user_command.rs
use crate::infrastructure::repositories::UserRepositoryImpl;

// Compiler error:
// error[E0433]: cannot find module `infrastructure` in this scope
//   --> src/interface/cli/commands/create_user_command.rs:1:5
//    |
// 1  | use crate::infrastructure::repositories::UserRepositoryImpl;
//    |     ^^^^^^^^^^^^^^^^^^^^^^ not found in this scope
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
