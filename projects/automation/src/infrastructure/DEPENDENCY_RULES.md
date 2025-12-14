# Infrastructure Layer - Dependency Rules

## Overview

The Infrastructure Layer implements technical concerns and external integrations. It depends on the Domain Layer but SHALL NOT depend on the Application or Interface layers.

## Dependency Rules for Infrastructure Layer

### Rule 1: No Upward Dependencies

**Statement**: The infrastructure layer SHALL NOT import from `application` or `interface` layers.

**Rationale**: Infrastructure implementations should be independent of how they're used. This allows the same infrastructure to be used by different application layers or interfaces.

**Enforcement**: Rust's module visibility system prevents these imports at compile time.

**Verification**:
```bash
# This will fail to compile:
use crate::application::handlers::CreateUserHandler;  // ❌ ERROR
use crate::interface::cli::CliCommand;                // ❌ ERROR
```

### Rule 2: Downward Dependencies Only

**Statement**: The infrastructure layer MAY depend on the `domain` layer.

**Rationale**: Infrastructure implements domain repository interfaces and uses domain types.

**Allowed Dependencies**:
- `crate::domain` - Domain layer types and traits
- External crates (database drivers, HTTP clients, etc.)
- Standard library

**Implementation**:
```rust
// src/infrastructure/repositories/user_repository_impl.rs
use crate::domain::repositories::UserRepository;  // ✓ Correct - depends on domain
use crate::domain::entities::User;                // ✓ Correct - uses domain types

pub struct UserRepositoryImpl { ... }

impl UserRepository for UserRepositoryImpl { ... }  // ✓ Correct - implements domain trait
```

### Rule 3: Module Visibility

**Statement**: Public APIs SHALL be `pub`, internal implementation details SHALL be `pub(crate)`.

**Rationale**: Infrastructure provides services to higher layers through public APIs. Internal implementation details should be hidden.

**Implementation**:
```rust
// src/infrastructure/repositories/user_repository_impl.rs
pub struct UserRepositoryImpl { ... }  // ✓ Correct - public API

impl UserRepositoryImpl {
    pub fn new(db: Arc<Database>) -> Self { ... }  // ✓ Correct - public constructor
    
    fn internal_helper(&self) { ... }  // ✓ Correct - private helper
}

pub(crate) struct InternalCache { ... }  // ✓ Correct - internal only
```

### Rule 4: Repository Pattern

**Statement**: Infrastructure SHALL implement domain repository interfaces, not define new ones.

**Rationale**: Repository interfaces are defined in the domain layer. Infrastructure provides concrete implementations.

**Implementation**:
```rust
// src/domain/repositories/user_repository.rs (Domain Layer)
pub trait UserRepository: Send + Sync {
    fn find_by_id(&self, id: &UserId) -> Result<User>;
    fn save(&mut self, user: &User) -> Result<()>;
}

// src/infrastructure/repositories/user_repository_impl.rs (Infrastructure Layer)
pub struct UserRepositoryImpl { ... }

impl UserRepository for UserRepositoryImpl {
    fn find_by_id(&self, id: &UserId) -> Result<User> {
        // Database implementation
    }
    
    fn save(&mut self, user: &User) -> Result<()> {
        // Database implementation
    }
}
```

## Verification Checklist

- [ ] No imports from `application` layer
- [ ] No imports from `interface` layer
- [ ] Imports from `domain` layer are correct
- [ ] Repository implementations implement domain traits
- [ ] Public APIs are `pub`
- [ ] Internal details are `pub(crate)`
- [ ] `cargo build` succeeds
- [ ] `cargo check` passes

## How Violations Are Detected

### Compile-Time Detection

Rust's compiler automatically detects violations:

```rust
// src/infrastructure/repositories/user_repository_impl.rs
use crate::application::handlers::CreateUserHandler;

// Compiler error:
// error[E0433]: cannot find module `application` in this scope
//   --> src/infrastructure/repositories/user_repository_impl.rs:1:5
//    |
// 1  | use crate::application::handlers::CreateUserHandler;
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
