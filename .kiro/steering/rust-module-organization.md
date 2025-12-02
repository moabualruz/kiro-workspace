---
inclusion: fileMatch
fileMatchPattern: ['**/src/**/*.rs', '**/src/lib.rs', '**/src/main.rs']
---

# Rust Module Organization Steering

**Purpose**: High-level guidance for organizing Rust modules, using re-exports to create clean public APIs, and maintaining clear separation between public and internal code. For comprehensive details, see [Module Organization Guide](../../knowledge-base/rust/module-organization.md).

---

## Core Principles

1. **Re-Export Public Types**: Every module's `mod.rs` must re-export all public types from submodules. This creates a clean public API surface and decouples consumers from internal file structure. Re-exports are the contract between module and consumers.

2. **Simplified Imports**: Enable clean, predictable imports like `use crate::generation::Template` instead of `use crate::generation::templates::Template`. Consumers should never need to know internal module structure.

3. **Centralized API Definition**: Define all public exports in one place per module (the `mod.rs` file). This makes the public API explicit, discoverable, and easy to audit. Anyone reading `mod.rs` sees the complete public contract.

4. **Transparent Refactoring**: Moving implementation files doesn't break consumer imports if re-exports are maintained. Internal reorganization is completely transparent to consumers. This enables safe refactoring without breaking changes.

5. **Explicit Public vs Internal**: Anything not re-exported is internal; anything re-exported is part of the public contract. This clarity prevents accidental API leakage and makes maintenance easier.

---

## Quick Reference

| Pattern | When to Use | Structure | Example |
|---------|------------|-----------|---------|
| **Leaf Module** | 1-2 related items, no submodules | Single `.rs` file | `src/utils.rs` with `pub struct Config` |
| **Parent Module** | 3+ related items or items with submodules | `mod.rs` + submodules | `src/generation/mod.rs` re-exports from `templates.rs`, `builder.rs` |
| **Prelude Pattern** | Modules with 5+ commonly-imported types | `prelude.rs` in parent module | `src/generation/prelude.rs` for convenience imports |
| **Error Types** | Every module with fallible operations | Error module + re-export | `pub use error::{Error, Result};` in `mod.rs` |

---

## Decision Criteria

### When to Create a Submodule vs Leaf Module

✅ **Create submodule (directory with `mod.rs`)**:

- Module has 3+ related types or functions
- Module has its own submodules
- Module represents a distinct domain or concern
- Module will grow over time

✅ **Create leaf module (single `.rs` file)**:

- Module has 1-2 related items
- No submodules needed
- Simple, focused responsibility
- Unlikely to grow significantly

❌ **Never**:

- Create deeply nested modules (max 3-4 levels deep)
- Mix leaf modules and submodules at same level without clear organization
- Create modules with unclear responsibility or mixed concerns

### When to Use Re-Exports

✅ **Always re-export**:

- Public types and traits
- Public functions that are part of the module's API
- Error types (always re-export from error module)
- Commonly-used types from submodules

✅ **Consider re-exporting**:

- Frequently-imported types (reduces import verbosity)
- Types that form a logical unit
- Types that are part of the public contract

❌ **Never re-export**:

- Private/internal types (they shouldn't be public)
- Implementation details (only re-export the public interface)
- Types from external crates (let consumers import directly)

### When to Use Prelude Pattern

✅ **Use prelude**:

- Module has 5+ commonly-imported types
- Consumers typically import multiple types from the module
- Reduces import boilerplate for common use cases

✅ **Prelude contents**:

- Most commonly-used types and traits
- Convenience re-exports from submodules
- Typically excludes error types (import separately)

❌ **Don't use prelude**:

- For modules with fewer than 5 types
- For rarely-imported types
- As a dumping ground for everything public

### When to Create Error Modules

✅ **Create error module**:

- Module has fallible operations (returns `Result`)
- Multiple error types or variants
- Error types are part of the public API

✅ **Error module structure**:

- Define error types in `error.rs` or `errors.rs`
- Re-export in parent `mod.rs`: `pub use error::{Error, Result};`
- Use `thiserror` crate for error definitions
- Include context in error messages

❌ **Don't**:

- Use generic `String` errors in public APIs
- Define error types inline in functions
- Mix error types across modules

---

## Common Patterns

### Pattern: Parent Module with Submodules

```rust
// src/generation/mod.rs
pub use self::template::Template;
pub use self::builder::Builder;
pub use self::error::{Error, Result};

mod template;
mod builder;
mod error;

// Consumers import cleanly:
// use crate::generation::{Template, Builder};
```

### Pattern: Prelude for Convenience

```rust
// src/generation/prelude.rs
pub use crate::generation::{Template, Builder, Generator};
pub use crate::generation::error::Result;

// Consumers can do:
// use crate::generation::prelude::*;
```

### Pattern: Error Module

```rust
// src/generation/error.rs
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Template not found: {0}")]
    NotFound(String),
    
    #[error("Invalid template: {0}")]
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, Error>;

// src/generation/mod.rs
pub use self::error::{Error, Result};
```

### Pattern: Leaf Module

```rust
// src/utils.rs
pub struct Config {
    pub name: String,
}

pub fn validate_name(name: &str) -> bool {
    !name.is_empty()
}

// src/lib.rs
pub use crate::utils::{Config, validate_name};
```

---

## Common Pitfalls to Avoid

| Pitfall | Problem | Solution |
|---------|---------|----------|
| **Missing re-exports** | Consumers must know internal structure; refactoring breaks imports | Re-export all public types in `mod.rs` |
| **Over-exporting** | Exposes internal details; makes public API unclear | Only re-export types that are part of the public contract |
| **Deeply nested modules** | Hard to navigate; unclear organization | Keep max 3-4 levels deep; use parent modules to group related items |
| **Mixed concerns** | Module has unclear responsibility; hard to maintain | Each module should have single, clear responsibility |
| **Generic error types** | Consumers can't distinguish error cases | Use explicit error types with `thiserror` crate |
| **No prelude** | Verbose imports for modules with many types | Create prelude for modules with 5+ commonly-imported types |
| **Inconsistent organization** | Different modules organized differently; confusing | Follow consistent patterns across all modules |

---

## Implementation Checklist

Before committing module organization changes:

- [ ] All public types are re-exported in `mod.rs`
- [ ] `mod.rs` clearly shows the public API surface
- [ ] No circular dependencies between modules
- [ ] Error types are defined in error module and re-exported
- [ ] Module has single, clear responsibility
- [ ] Imports are clean and don't expose internal structure
- [ ] Prelude is used for modules with 5+ commonly-imported types
- [ ] No deeply nested modules (max 3-4 levels)
- [ ] Documentation comments on public types and functions
- [ ] No private types accidentally exposed in public API

---

## See Also

- **Module Organization Guide**: [knowledge-base/rust/module-organization.md](../../knowledge-base/rust/module-organization.md) - Comprehensive patterns and examples
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) - Code quality standards and linting
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Project structure and module boundaries
- **Rust Memory Safety**: [.kiro/steering/rust-memory-safety.md](./rust-memory-safety.md) - Memory safety and ownership patterns
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - General quality and testing standards

---

**For detailed guidance, examples, implementation details, and best practices, see the [Module Organization Guide](../../knowledge-base/rust/module-organization.md).**
