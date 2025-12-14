# Re-Export Quick Reference

## Quick Start

### Step 1: Identify Public Types
```bash
grep -r "^pub struct\|^pub enum\|^pub trait" src/infrastructure/generation/
```

### Step 2: Add Module Declarations
In `src/infrastructure/generation/mod.rs`:
```rust
pub mod boilerplate;
pub mod cache;
pub mod error;
pub mod orchestrator;
pub mod renderer;
pub mod template;
```

### Step 3: Add Re-Exports
```rust
pub use boilerplate::{Boilerplate, BoilerplateFile};
pub use cache::GenerationCache;
pub use error::{GenerationError, GenerationResult};
pub use orchestrator::GenerationOrchestrator;
pub use renderer::TemplateRenderer;
pub use template::{Template, TemplateContext};
```

### Step 4: Create Prelude
```rust
pub mod prelude {
    pub use super::{
        Boilerplate, BoilerplateFile, GenerationCache, GenerationError, GenerationResult,
        GenerationOrchestrator, TemplateRenderer, Template, TemplateContext,
    };
}
```

### Step 5: Verify
```bash
cargo check --all-targets
cargo clippy --all-targets --all-features -- -D warnings
```

## Common Patterns

### Pattern 1: Single Main Type
```rust
pub mod engine;
pub use engine::BuildEngine;

pub mod prelude {
    pub use super::BuildEngine;
}
```

### Pattern 2: Error Types
```rust
pub mod error;
pub use error::{GenerationError, GenerationResult};

pub mod prelude {
    pub use super::{GenerationError, GenerationResult};
}
```

### Pattern 3: Multiple Related Types
```rust
pub mod template;
pub use template::{Template, TemplateContext, TemplateMetadata};

pub mod prelude {
    pub use super::{Template, TemplateContext, TemplateMetadata};
}
```

## Import Patterns

### Before
```rust
use workspace_tools::infrastructure::generation::template::Template;
use workspace_tools::infrastructure::generation::orchestrator::GenerationOrchestrator;
```

### After (Option 1)
```rust
use workspace_tools::generation::{Template, GenerationOrchestrator};
```

### After (Option 2)
```rust
use workspace_tools::infrastructure::generation::{Template, GenerationOrchestrator};
```

### After (Option 3 - Prelude)
```rust
use workspace_tools::prelude::*;
```

## Verification Commands

```bash
# Check compilation
cargo check --all-targets

# Check for clippy warnings
cargo clippy --all-targets --all-features -- -D warnings

# Run tests
cargo test --all

# Build release
cargo build --release

# Generate documentation
cargo doc --no-deps --open
```

## Common Issues

### Issue 1: Unused Re-Export
Remove or add to prelude:
```rust
pub mod prelude {
    pub use super::UnusedType;
}
```

### Issue 2: Circular Dependency
Move shared types to common module

### Issue 3: Private Type Re-Export
Make type public in its module:
```rust
pub struct Template { /* ... */ }
```

### Issue 4: Deep Nesting Still Used
Update imports to use re-exported paths

## Module Re-Export Template

```rust
//! Module documentation

pub mod submodule1;
pub mod submodule2;
pub mod error;

pub use submodule1::Type1;
pub use submodule2::Type2;
pub use error::{Error, Result};

pub mod prelude {
    pub use super::{Type1, Type2, Error, Result};
}
```

## Execution Order

1. Core module re-exports
2. CLI module re-exports
3. Infrastructure submodule re-exports
4. Infrastructure module re-exports
5. Utils and Commands module re-exports
6. Root library re-exports
7. Fix all imports in source files
8. Verify and test

## Tips

1. Start with leaf modules
2. Work bottom-up
3. Test frequently with `cargo check`
4. Keep prelude focused
5. Avoid over-exporting
6. Use consistent naming
7. Group related types
8. Document changes
