# Domain Layer - Dependency Rules

## Overview

The Domain Layer is the foundation of the layered architecture. It contains core business logic and domain knowledge with NO external dependencies.

## Dependency Rules for Domain Layer

### Rule 1: No Upward Dependencies

**Statement**: The domain layer SHALL NOT import from `infrastructure`, `application`, or `interface` layers.

**Rationale**: The domain layer must be independent of technical concerns and presentation logic. This ensures business logic can be tested and understood without external dependencies.

**Enforcement**: Rust's module visibility system prevents these imports at compile time.

**Verification**:
```bash
# This will fail to compile:
use crate::infrastructure::repositories::UserRepositoryImpl;  // ❌ ERROR
use crate::application::handlers::CreateUserHandler;         // ❌ ERROR
use crate::interface::cli::CliCommand;                        // ❌ ERROR
```

### Rule 2: Only Standard Library and Core Dependencies

**Statement**: The domain layer SHALL only depend on the standard library and core types (e.g., `serde` for serialization).

**Rationale**: Minimizing external dependencies keeps the domain layer stable and reduces coupling.

**Allowed Dependencies**:
- `std` - Standard library
- `serde` - Serialization (if needed)
- `chrono` - Date/time types
- `uuid` - Unique identifiers

**Disallowed Dependencies**:
- Database drivers (sqlx, diesel, etc.)
- HTTP clients (reqwest, etc.)
- CLI frameworks (clap, etc.)
- Any infrastructure-specific crates

### Rule 3: Module Visibility

**Statement**: All public types in the domain layer SHALL be `pub` (not `pub(crate)`).

**Rationale**: Domain types are the foundation for all other layers. They must be accessible to infrastructure, application, and interface layers.

**Implementation**:
```rust
// src/domain/entities/user.rs
pub struct User { ... }  // ✓ Correct - public to all layers

pub(crate) struct InternalHelper { ... }  // ✓ Correct - internal only

// src/domain/mod.rs
pub use entities::User;  // ✓ Correct - re-export for simplified imports
```

## Verification Checklist

- [ ] No imports from `infrastructure` layer
- [ ] No imports from `application` layer
- [ ] No imports from `interface` layer
- [ ] Only standard library and core dependencies
- [ ] All public types are `pub` (not `pub(crate)`)
- [ ] Module re-exports are implemented
- [ ] `cargo build` succeeds
- [ ] `cargo check` passes

## How Violations Are Detected

### Compile-Time Detection

Rust's compiler automatically detects violations:

```rust
// src/domain/entities/user.rs
use crate::infrastructure::repositories::UserRepositoryImpl;

// Compiler error:
// error[E0433]: cannot find module `infrastructure` in this scope
//   --> src/domain/entities/user.rs:1:5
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
