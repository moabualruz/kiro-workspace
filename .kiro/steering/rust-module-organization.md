---
inclusion: fileMatch
fileMatchPattern: ['**/src/**/*.rs', '**/src/lib.rs', '**/src/main.rs']
---

# Rust Module Organization Steering

**Purpose**: Guidance for organizing Rust modules and using re-exports to create clean, maintainable public APIs. For comprehensive details, see [Module Organization Guide](../../knowledge-base/rust/module-organization.md).

---

## Core Principles

1. **Re-Export Public Types**: Every module's `mod.rs` must re-export all public types from submodules. This creates a clean public API and decouples consumers from internal structure.
2. **Simplified Imports**: Enable clean imports like `use crate::generation::Template` instead of `use crate::generation::templates::Template`. Consumers should never need to know internal file organization.
3. **Centralized API**: Define all public exports in one place per module. This makes the public API explicit and discoverable.
4. **Easier Refactoring**: Moving files doesn't break imports if re-exports are maintained. Internal reorganization is transparent to consumers.
5. **Clear Public API**: Explicit about what's public vs internal. Anything not re-exported is internal; anything re-exported is part of the public contract.

---

## Implementation Standards

| Pattern | Structure | When to Use | Example |
|---------|-----------|------------|---------|
| **Leaf Module** | Single `.rs` file, no submodules | 1-2 related items, no submodules needed | `src/utils.rs` with `pub struct Config` and `pub fn parse()` |
| **Parent Module** | Directory with `mod.rs` + submodules | 3+ related items or items with submodules | `src/generation/mod.rs` re-exports from `template.rs`, `engine.rs` |
| **Nested Modules** | Multi-level hierarchy with re-exports at each level | Complex domains with clear sub-domains | `src/standards/validation/mod.rs` re-exports from `rules.rs`, `engine.rs` |
| **Prelude Pattern** | `pub mod prelude { pub use super::*; }` | Modules with 5+ commonly-imported types | `src/generation/prelude.rs` for convenience imports |
| **Error Types** | Always re-export at module level | Every module with fallible operations | `pub use error::{Error, Result};` in `mod.rs` |

---

## Decision Guide for AI Assistants

### When to Create a Module vs. Leaf File

**Create a module** (directory with `mod.rs`) when:

- You have 3+ related items that belong together
- Items will have their own submodules
- You want to control the public API with re-exports
- The domain is complex enough to warrant organization

**Use a leaf file** when:

- You have 1-2 related items
- No submodules are needed
- Simple, self-contained functionality
- Grouping with other items would be artificial

**Example**:
```rust
// Leaf file: src/utils.rs
pub struct Config { ... }
pub fn parse_config() -> Result<Config> { ... }

// Module: src/generation/mod.rs
pub use template::Template;
pub use engine::Engine;
pub use error::{Error, Result};
```

### When to Use the Prelude Pattern

**Use prelude** when:

- Module has 5+ commonly-imported types
- Consumers will typically import multiple items
- Convenience is more important than explicitness

**Don't use prelude** when:

- Module has <5 items
- Items are rarely used together
- Explicitness is more important (e.g., error types)

**Implementation**:
```rust
// src/generation/prelude.rs
pub use super::{Template, Engine, Generator};

// Consumer code
use crate::generation::prelude::*;
```

### When to Re-Export vs. Keep Internal

**Always re-export** when:

- Type is part of the public API contract
- Consumers need to construct or use the type
- Type appears in public function signatures
- Error types (always re-export at module level)

**Keep internal** when:

- Type is only used internally within the module
- Type is an implementation detail
- Consumers don't need direct access
- Type is unstable or experimental

**Example**:
```rust
// src/generation/mod.rs
pub use template::Template;  // Part of public API
pub use engine::Engine;      // Part of public API
pub use error::{Error, Result};  // Always re-export errors

// engine.rs is private; consumers use Engine, not engine module
```

### When to Nest Modules

**Create nested modules** when:

- You have a clear sub-domain within a domain
- Sub-domain has 3+ related items
- Sub-domain is logically separate but related

**Keep flat** when:

- All items are equally important
- Nesting adds complexity without clarity
- Consumers don't think in terms of sub-domains

**Example**:
```rust
// Good: Clear sub-domains
src/standards/
  mod.rs (re-exports validation, enforcement)
  validation/
    mod.rs (re-exports rules, engine)
    rules.rs
    engine.rs
  enforcement/
    mod.rs (re-exports policy, auditor)
    policy.rs
    auditor.rs

// Avoid: Unnecessary nesting
src/standards/
  validation/
    rules/
      mod.rs (only one item)
```

---

## Common Patterns

### ✅ Good Patterns

**Clean re-export structure**:
```rust
// src/generation/mod.rs
pub use template::Template;
pub use engine::Engine;
pub use error::{Error, Result};

// Consumer: clean, simple import
use crate::generation::{Template, Engine};
```

**Prelude for convenience**:
```rust
// src/generation/prelude.rs
pub use super::{Template, Engine, Generator};

// Consumer: import everything at once
use crate::generation::prelude::*;
```

**Error re-export at every level**:
```rust
// src/generation/mod.rs
pub use error::{Error, Result};

// src/generation/validation/mod.rs
pub use super::error::{Error, Result};

// Consumer: consistent error access
use crate::generation::Error;
use crate::generation::validation::Error;  // Same type
```

**Nested module re-exports**:
```rust
// src/standards/mod.rs
pub use validation::{Validator, ValidationError};
pub use enforcement::{Enforcer, EnforcementError};

// src/standards/validation/mod.rs
pub use rules::Rule;
pub use engine::Engine;
pub use error::{Error, Result};

// Consumer: access nested items through parent
use crate::standards::validation::Rule;
```

### ❌ Anti-Patterns to Avoid

**Exposing internal structure**:
```rust
// Bad: Consumers know about internal files
use crate::generation::templates::Template;
use crate::generation::engines::Engine;

// Good: Internal structure is hidden
use crate::generation::{Template, Engine};
```

**Inconsistent re-exports**:
```rust
// Bad: Some items re-exported, some not
pub use template::Template;
pub use engine::Engine;
// error module not re-exported; consumers must use crate::generation::error::Error

// Good: Consistent re-exports
pub use template::Template;
pub use engine::Engine;
pub use error::{Error, Result};
```

**Over-nesting**:
```rust
// Bad: Too many levels
src/standards/validation/rules/engine/mod.rs

// Good: Reasonable nesting
src/standards/validation/mod.rs (re-exports rules, engine)
```

**Unused prelude**:
```rust
// Bad: Prelude with only 2 items
pub mod prelude {
    pub use super::Template;
}

// Good: Prelude with 5+ items
pub mod prelude {
    pub use super::{Template, Engine, Generator, Validator, Formatter};
}
```

---

## Integration with Other Steering

### With Quality Standards

- All public types must be documented with doc comments
- All public functions must have examples in doc comments
- Re-exports should be tested to ensure they work as expected
- Use `cargo doc --open` to verify public API is clear

### With Rust Code Quality

- Apply clippy lints to module organization
- Ensure no unused re-exports (clippy will warn)
- Keep module files focused; split if >300 lines
- Use `pub use` for re-exports, not `pub mod` for re-exporting modules

### With Architecture Standards

- Module organization should reflect domain structure
- Public API should be stable and well-defined
- Internal modules can be reorganized without breaking consumers
- Re-exports enable easier refactoring and evolution

---

## File Organization Checklist

When organizing a module, verify:

- [ ] Every public type is re-exported in `mod.rs`
- [ ] Error types are re-exported at module level
- [ ] Prelude exists if module has 5+ commonly-imported types
- [ ] No consumers need to know about internal file structure
- [ ] All public items are documented
- [ ] `cargo doc` produces clear, navigable documentation
- [ ] No unused re-exports (clippy clean)
- [ ] Nesting depth is reasonable (max 3 levels)

---

## See Also

- **Module Organization Guide**: [knowledge-base/rust/module-organization.md](../../knowledge-base/rust/module-organization.md)
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)
- **Rust CLI Patterns**: [.kiro/steering/rust-cli-patterns.md](./rust-cli-patterns.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the [Module Organization Guide](../../knowledge-base/rust/module-organization.md).**
