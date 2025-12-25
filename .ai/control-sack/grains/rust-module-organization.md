---
inclusion: fileMatch
fileMatchPattern: ['**/src/**/*.rs', '**/src/lib.rs', '**/src/main.rs']
---

# Rust Module Organization

**Purpose**: Organizing Rust modules, using re-exports to create clean public APIs, and maintaining clear separation between public and internal code.

## Core Principles

Re-export public types in `mod.rs` (clean API surface, decouple from internal structure). Simplified imports (consumers never know internal structure). Centralized API definition (all exports in `mod.rs`). Transparent refactoring (moving files doesn't break imports). Explicit public vs internal (re-exported = public contract).

## Patterns

| Pattern | When to Use | Structure | Example |
|---------|------------|-----------|---------|
| **Leaf Module** | 1-2 related items, no submodules | Single `.rs` file | `src/utils.rs` with `pub struct Config` |
| **Parent Module** | 3+ related items or submodules | `mod.rs` + submodules | `src/generation/mod.rs` re-exports from `templates.rs`, `builder.rs` |
| **Prelude Pattern** | 5+ commonly-imported types | `prelude.rs` in parent | `src/generation/prelude.rs` for convenience imports |
| **Error Types** | Fallible operations | Error module + re-export | `pub use error::{Error, Result};` in `mod.rs` |
| **DI Module** | Multi-crate workspaces with DI | `src/di.rs` with `inventory::submit!` | See [Rust DI Factory Pattern](./rust-di-factory-pattern.md) |

## Decision Criteria

**Create Submodule When**: 3+ related types/functions, has own submodules, distinct domain/concern, will grow over time

**Create Leaf Module When**: 1-2 related items, no submodules needed, simple focused responsibility, unlikely to grow

**Never**: Deeply nested modules (max 3-4 levels), mix leaf/submodules without clear organization, unclear responsibility

**Always Re-Export**: Public types/traits, public functions (module API), error types, commonly-used types from submodules

**Never Re-Export**: Private/internal types, implementation details, types from external crates

**Use Prelude When**: 5+ commonly-imported types, consumers import multiple types, reduces import boilerplate

**Create Error Module When**: Fallible operations (`Result`), multiple error types/variants, error types part of public API

**Create DI Module When**: Crate provides services for dependency injection, multi-crate workspace with central DI container, using `inventory` crate for link-time discovery

## Common Patterns

**Parent Module with Submodules**:

```rust
// src/generation/mod.rs
pub use self::template::Template;
pub use self::builder::Builder;
pub use self::error::{Error, Result};

mod template; mod builder; mod error;
```

**Error Module**:

```rust
// src/generation/error.rs
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Template not found: {0}")]
    NotFound(String),
}
pub type Result<T> = std::result::Result<T, Error>;

// src/generation/mod.rs
pub use self::error::{Error, Result};
```

**DI Module** (for multi-crate workspaces):

```rust
// src/di.rs - Factory-return pattern for DI registration
use std::sync::Arc;
use common::di::{ServiceEntry, ServiceFactory};
use crate::MyService;

inventory::submit! {
    ServiceFactory::new("my-crate", create_services)
}

fn create_services() -> Vec<ServiceEntry> {
    vec![
        ServiceEntry::new::<MyService>(Arc::new(MyService::new())),
    ]
}

// src/lib.rs
pub mod di;  // Export DI module
```

See [Rust DI Factory Pattern](./rust-di-factory-pattern.md) for complete pattern.

## Common Pitfalls

| Pitfall | Problem | Solution |
|---------|---------|----------|
| **Missing re-exports** | Consumers know internal structure; refactoring breaks | Re-export all public types in `mod.rs` |
| **Over-exporting** | Exposes internals; unclear API | Only re-export public contract types |
| **Deeply nested modules** | Hard to navigate | Max 3-4 levels; use parent modules |
| **Mixed concerns** | Unclear responsibility | Single, clear responsibility per module |
| **Generic error types** | Can't distinguish error cases | Explicit error types with `thiserror` |
| **No prelude** | Verbose imports | Create prelude for 5+ commonly-imported types |

## Implementation Checklist

- [ ] All public types re-exported in `mod.rs`
- [ ] `mod.rs` clearly shows public API surface
- [ ] No circular dependencies between modules
- [ ] Error types defined in error module and re-exported
- [ ] Module has single, clear responsibility
- [ ] Imports clean, don't expose internal structure
- [ ] Prelude used for 5+ commonly-imported types
- [ ] No deeply nested modules (max 3-4 levels)
- [ ] Documentation comments on public types/functions
- [ ] No private types accidentally exposed
- [ ] DI module present if crate provides services (for multi-crate workspaces)
- [ ] DI module uses factory-return pattern (not direct container registration)

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "module", "mod.rs", "re-export", "pub use", "API surface", "prelude", "module organization"

**Module Organization Enforcement**:

- Require re-exports in mod.rs for public APIs
- Validate single responsibility per module
- Ensure clean import patterns
- Recommend prelude for common imports

## Conditional Loading

**Always Load When**: Organizing Rust modules, designing public APIs, refactoring module structure

**Load When Needed** (trigger keywords in parentheses):

- **Rust Quality** (rust, clippy, API design): [rust-code-quality.md](./rust-code-quality.md)
- **Architecture** (architecture, API design): [architecture-standards.md](./architecture-standards.md)
- **Memory Safety** (ownership, borrowing): [rust-memory-safety.md](./rust-memory-safety.md)
- **Quality** (testing, maintainability): [quality-standards.md](./quality-standards.md)

## See Also

**Best Practices**: [Module Organization Guide](../../learning/knowledge-base/rust/module-organization.md) | [Rust Code Quality](./rust-code-quality.md) | [Architecture Standards](./architecture-standards.md) | [Rust Memory Safety](./rust-memory-safety.md) | [Quality Standards](./quality-standards.md)
