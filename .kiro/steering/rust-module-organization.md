# Rust Module Organization and Re-Export Patterns

## Overview

This steering document establishes workspace-wide standards for organizing Rust modules and using re-exports to create clean, maintainable public APIs. These patterns ensure consistent module structure, simplified imports, and easier refactoring across all Rust projects.

## Core Principle

**Every module's `mod.rs` should re-export all public types from its submodules, allowing simplified imports and creating a clear public API.**

## Key Benefits

1. **Simplified Imports**: `use workspace_tools::generation::Template` instead of `use workspace_tools::infrastructure::generation::template::Template`
2. **Centralized API**: All public exports defined in one place per module
3. **Easier Refactoring**: Moving files doesn't break imports if re-exports are maintained
4. **Clear Public API**: Explicit about what's public vs internal
5. **Better IDE Support**: Cleaner autocomplete suggestions
6. **Reduced Import Churn**: Changing internal structure doesn't affect consumers

## Module Organization Hierarchy

### Standard Structure

```
crate/
├── core/
│   ├── mod.rs (re-exports)
│   ├── entity.rs
│   ├── error.rs
│   └── service.rs
├── infrastructure/
│   ├── mod.rs (re-exports)
│   ├── generation/
│   │   ├── mod.rs (re-exports)
│   │   ├── template.rs
│   │   ├── renderer.rs
│   │   └── error.rs
│   ├── storage/
│   │   ├── mod.rs (re-exports)
│   │   ├── repository.rs
│   │   └── error.rs
│   └── ...
├── lib.rs (root re-exports)
└── main.rs (if binary)
```

## Implementation Patterns

### Pattern 1: Leaf Module (Single File)

A leaf module is a single `.rs` file with no submodules.

```rust
// src/core/entity.rs
pub struct User {
    pub id: String,
    pub name: String,
}

pub struct Project {
    pub id: String,
    pub name: String,
}
```

### Pattern 2: Parent Module (Multiple Files)

A parent module has multiple files and re-exports their public types.

```rust
// src/core/mod.rs
pub mod entity;
pub mod error;
pub mod service;

// Re-export commonly used types
pub use entity::{User, Project};
pub use error::{CoreError, CoreResult};
pub use service::CoreService;

// Prelude for convenience imports
pub mod prelude {
    pub use super::{User, Project, CoreError, CoreResult, CoreService};
}
```

**Usage**:
```rust
// Instead of:
use workspace_tools::core::entity::User;
use workspace_tools::core::error::CoreError;

// Use:
use workspace_tools::core::{User, CoreError};

// Or with prelude:
use workspace_tools::core::prelude::*;
```

### Pattern 3: Nested Modules

Nested modules follow the same pattern at each level.

```rust
// src/infrastructure/generation/mod.rs
pub mod template;
pub mod renderer;
pub mod orchestrator;
pub mod error;

// Re-export key types
pub use template::Template;
pub use renderer::TemplateRenderer;
pub use orchestrator::GenerationOrchestrator;
pub use error::{GenerationError, GenerationResult};

pub mod prelude {
    pub use super::{Template, TemplateRenderer, GenerationOrchestrator, GenerationError, GenerationResult};
}
```

```rust
// src/infrastructure/mod.rs
pub mod generation;
pub mod storage;
pub mod governance;
pub mod standards;
// ... other submodules

// Re-export key types from submodules
pub use generation::{Template, TemplateRenderer, GenerationOrchestrator};
pub use storage::StorageEngine;
pub use governance::GovernanceEngine;
pub use standards::StandardsValidator;

pub mod prelude {
    pub use super::{
        Template, TemplateRenderer, GenerationOrchestrator,
        StorageEngine, GovernanceEngine, StandardsValidator,
    };
}
```

### Pattern 4: Root Library Re-Exports

The root `lib.rs` re-exports the most commonly used types.

```rust
// src/lib.rs
pub mod core;
pub mod infrastructure;
pub mod cli;
pub mod utils;

// Re-export commonly used types
pub use core::{User, Project, CoreService};
pub use infrastructure::{Template, StorageEngine, GovernanceEngine};
pub use cli::CliApp;

// Prelude for convenience
pub mod prelude {
    pub use super::{
        User, Project, CoreService,
        Template, StorageEngine, GovernanceEngine,
        CliApp,
    };
}
```

## Import Patterns

### Before Re-Export (Deep Nesting)

```rust
use workspace_tools::infrastructure::generation::template::Template;
use workspace_tools::infrastructure::generation::renderer::TemplateRenderer;
use workspace_tools::infrastructure::generation::orchestrator::GenerationOrchestrator;
use workspace_tools::infrastructure::generation::error::GenerationError;
use workspace_tools::infrastructure::storage::repository::Repository;
use workspace_tools::infrastructure::governance::engine::GovernanceEngine;
```

### After Re-Export (Simplified)

```rust
// Option 1: Direct re-export
use workspace_tools::generation::{Template, TemplateRenderer, GenerationOrchestrator, GenerationError};
use workspace_tools::storage::Repository;
use workspace_tools::governance::GovernanceEngine;

// Option 2: With prelude
use workspace_tools::prelude::*;

// Option 3: Mixed approach
use workspace_tools::generation::prelude::*;
use workspace_tools::storage::Repository;
```

## When to Re-Export

### Always Re-Export

- ✅ Public types that are part of the module's API
- ✅ Commonly used error types
- ✅ Main service/handler types
- ✅ Trait definitions
- ✅ Enum types used by consumers

### Don't Re-Export

- ❌ Internal implementation details
- ❌ Private types (marked `pub(crate)`)
- ❌ Types only used within the module
- ❌ Temporary/experimental types
- ❌ Types from external crates (let consumers import directly)

## Prelude Pattern

The prelude pattern provides a convenient way to import all commonly used types at once.

### Creating a Prelude

```rust
// src/generation/mod.rs
pub mod prelude {
    pub use super::{
        Template,
        TemplateRenderer,
        GenerationOrchestrator,
        GenerationError,
        GenerationResult,
    };
}
```

### Using a Prelude

```rust
// In test files or examples
use workspace_tools::generation::prelude::*;

// Now all types are available without qualification
let template = Template::new();
let renderer = TemplateRenderer::new();
```

## Maintenance Guidelines

### When Adding New Types

1. Add the type to the appropriate module file
2. Add to the module's `mod.rs` re-exports
3. Add to the module's `prelude` if commonly used
4. Update parent module re-exports if top-level
5. Run `cargo check` to verify

### When Removing Types

1. Remove from the module file
2. Remove from re-exports
3. Update prelude
4. Check for breaking changes
5. Document deprecation if needed

### When Moving Files

1. Create new file in new location
2. Add re-exports in new location
3. Keep old re-export pointing to new location (for compatibility)
4. Deprecate old path if needed
5. Update all imports gradually

### When Refactoring

1. Keep re-exports stable
2. Avoid breaking public API
3. Use deprecation warnings for changes
4. Document migration path
5. Provide examples of new imports

## Example: Complete Module Refactoring

### Before

```
src/
├── generation/
│   ├── template.rs
│   ├── renderer.rs
│   └── error.rs
```

### After (with re-exports)

```
src/
├── generation/
│   ├── mod.rs (NEW - re-exports)
│   ├── template.rs
│   ├── renderer.rs
│   └── error.rs
```

### Implementation

```rust
// src/generation/mod.rs (NEW)
pub mod template;
pub mod renderer;
pub mod error;

pub use template::Template;
pub use renderer::TemplateRenderer;
pub use error::{GenerationError, GenerationResult};

pub mod prelude {
    pub use super::{Template, TemplateRenderer, GenerationError, GenerationResult};
}
```

### Impact on Imports

```rust
// Old way (still works if re-export is maintained)
use workspace_tools::generation::template::Template;

// New way (preferred)
use workspace_tools::generation::Template;

// With prelude
use workspace_tools::generation::prelude::*;
```

## Testing with Re-Exports

### Unit Tests

Keep unit tests in the same file as the implementation:

```rust
// src/generation/template.rs
pub struct Template { /* ... */ }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_creation() {
        let template = Template::new();
        assert!(template.is_valid());
    }
}
```

### Integration Tests

Use re-exported paths in integration tests:

```rust
// tests/generation_integration_tests.rs
use workspace_tools::generation::{Template, TemplateRenderer};

#[test]
fn test_template_rendering() {
    let template = Template::new();
    let renderer = TemplateRenderer::new();
    let result = renderer.render(&template);
    assert!(result.is_ok());
}
```

## Verification Steps

### 1. Check Compilation

```bash
cargo check --all-targets
```

### 2. Run Clippy

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

### 3. Run Tests

```bash
cargo test --all-features
```

### 4. Generate Documentation

```bash
cargo doc --no-deps --open
```

### 5. Verify Public API

```bash
cargo doc --no-deps 2>&1 | grep "warning:"
```

## Common Patterns

### Pattern: Error Types

```rust
// src/generation/error.rs
#[derive(Debug)]
pub enum GenerationError {
    TemplateNotFound(String),
    RenderFailed(String),
}

pub type GenerationResult<T> = Result<T, GenerationError>;
```

```rust
// src/generation/mod.rs
pub mod error;
pub use error::{GenerationError, GenerationResult};
```

### Pattern: Trait Definitions

```rust
// src/generation/traits.rs
pub trait Renderer {
    fn render(&self, template: &Template) -> Result<String>;
}
```

```rust
// src/generation/mod.rs
pub mod traits;
pub use traits::Renderer;
```

### Pattern: Builder Pattern

```rust
// src/generation/builder.rs
pub struct TemplateBuilder { /* ... */ }

impl TemplateBuilder {
    pub fn new() -> Self { /* ... */ }
    pub fn build(self) -> Result<Template> { /* ... */ }
}
```

```rust
// src/generation/mod.rs
pub mod builder;
pub use builder::TemplateBuilder;
```

## Anti-Patterns to Avoid

### ❌ Re-exporting Everything

```rust
// DON'T do this
pub use super::*;  // Re-exports everything, including private items
```

### ❌ Circular Re-exports

```rust
// DON'T do this
// src/a/mod.rs
pub use super::b::*;

// src/b/mod.rs
pub use super::a::*;  // Circular!
```

### ❌ Re-exporting External Crates

```rust
// DON'T do this
pub use serde::*;  // Let consumers import serde directly
```

### ❌ Overly Deep Re-exports

```rust
// DON'T do this
pub use super::super::super::module::Type;  // Too many levels
```

## Related Documentation

- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)
- **Rust CLI Patterns**: [.kiro/steering/rust-cli-patterns.md](./rust-cli-patterns.md)
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Automation Project Strategy**: [automation/REEXPORT_STRATEGY.md](../automation/REEXPORT_STRATEGY.md)

## Quick Reference

| Scenario | Pattern | Example |
|----------|---------|---------|
| Single file module | No re-export needed | `pub struct User { ... }` |
| Multiple files | Re-export in `mod.rs` | `pub use entity::User;` |
| Nested modules | Re-export at each level | `pub use generation::Template;` |
| Convenience imports | Create prelude | `pub mod prelude { pub use super::*; }` |
| Error types | Always re-export | `pub use error::{Error, Result};` |
| Traits | Always re-export | `pub use traits::Renderer;` |
| Internal types | Don't re-export | `pub(crate) struct Internal { ... }` |

## Summary

Re-exports create a clean, maintainable public API for Rust modules. By following these patterns:

- Imports are simplified and more readable
- Internal structure can change without breaking consumers
- Public API is explicit and well-defined
- Refactoring becomes safer and easier
- IDE support improves with cleaner namespaces

Apply these patterns consistently across all Rust projects in the workspace.
