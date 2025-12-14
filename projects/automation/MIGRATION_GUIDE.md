# Milestone 1 Migration Guide

## Overview

This guide explains how to work with the new directory structure and import patterns after Milestone 1 restructuring. It covers the new filesystem organization, test structure, configuration locations, and common development tasks.

## Quick Start

### 1. Understand the New Structure

The project is now organized as follows:

```
automation/
├── src/                    # Production code only (no tests)
├── tests/                  # All test code (organized by module)
├── config/                 # Configuration files (centralized)
├── scripts/                # Build scripts (organized)
├── legacy/                 # Deprecated code (preserved)
└── logs/                   # Build artifacts (organized)
```

**Key Change**: Tests are no longer embedded in `src/` files. They're now in `tests/` directory.

### 2. Update Your Imports

Use the re-export pattern for simpler imports:

**Before**:
```rust
use workspace_tools::infrastructure::generation::template::Template;
use workspace_tools::infrastructure::standards::validator::StandardsValidator;
```

**After**:
```rust
use workspace_tools::generation::Template;
use workspace_tools::standards::StandardsValidator;
// or
use workspace_tools::prelude::*;
```

### 3. Run Tests

Tests are now in `tests/` directory:

```bash
# Run all tests
cargo test --all

# Run specific test module
cargo test --test '*standards*'

# Run with output
cargo test --all -- --nocapture
```

## Directory Structure Guide

### Source Code (`src/`)

**Purpose**: Production code only

**Organization**:
- `src/cli/` - CLI layer (user interface)
- `src/commands/` - Command implementations
- `src/core/` - Domain models and business logic
- `src/infrastructure/` - Cross-cutting concerns
- `src/utils/` - Shared utilities
- `src/deprecated/` - Legacy code (preserved)

**Key Rule**: No test code in `src/`. All tests moved to `tests/`.

**Example**:
```
src/
├── cli/
│   ├── mod.rs              # CLI module root
│   ├── parser.rs           # CLI parser
│   ├── router.rs           # Command routing
│   └── interactive/        # Interactive CLI
├── commands/
│   ├── mod.rs
│   ├── build.rs
│   ├── generate.rs
│   └── dataset_builder/
├── core/
│   ├── mod.rs
│   ├── entity.rs
│   ├── project.rs
│   └── workspace.rs
├── infrastructure/
│   ├── mod.rs
│   ├── generation/         # Code generation
│   ├── standards/          # Standards enforcement
│   ├── governance/         # Governance & compliance
│   └── ... (other modules)
└── utils/
    ├── mod.rs
    ├── fs.rs
    └── exec.rs
```

### Test Code (`tests/`)

**Purpose**: All test code (organized by module)

**Organization**: Mirrors `src/` structure

**Types**:
- Integration tests: `*_test.rs`, `*_tests.rs`, `*_integration_test.rs`
- Property-based tests: `*_property_tests.rs`
- Unit tests: `*_unit_tests.rs`
- Fixtures: `tests/fixtures/`
- Examples: `tests/examples/`

**Example**:
```
tests/
├── cli/                    # Tests for src/cli/
│   ├── parser_test.rs
│   ├── router_test.rs
│   └── interactive/
├── commands/               # Tests for src/commands/
│   ├── build_test.rs
│   └── generate_test.rs
├── core/                   # Tests for src/core/
│   ├── entity_test.rs
│   └── project_test.rs
├── infrastructure/         # Tests for src/infrastructure/
│   ├── generation/
│   ├── standards/
│   └── governance/
├── fixtures/               # Shared test data
│   ├── test-config.yaml
│   └── test-data.json
└── examples/               # Example tests
    └── snapshot_example.rs
```

### Configuration (`config/`)

**Purpose**: Centralized configuration files

**Files**:
- `config/clippy.toml` - Linting rules
- `config/rust-toolchain.toml` - Rust version
- `config/insta.yaml` - Snapshot testing configuration
- `config/.env.example` - Environment variables template

**Key Change**: Configuration files moved from root to `config/` directory.

**Example**:
```bash
# Before
cat clippy.toml

# After
cat config/clippy.toml
```

### Build Scripts (`scripts/`)

**Purpose**: Build automation and scripts

**Organization**:
- `scripts/build/` - Build automation scripts
- `scripts/legacy/` - Deprecated scripts

**Key Change**: Scripts organized in `scripts/` directory.

### Deprecated Code (`legacy/`)

**Purpose**: Preserved obsolete code

**Organization**:
- `legacy/deprecated/` - Deprecated code from `src/deprecated/`
- `legacy/deprecated/DEPRECATION.md` - Deprecation documentation
- `legacy/deprecated/INVENTORY.md` - Inventory of deprecated items
- `legacy/deprecated/MIGRATION.md` - Migration guide

**Key Rule**: Deprecated code preserved without modification.

### Build Artifacts (`logs/`)

**Purpose**: Build output and artifacts

**Files**:
- `logs/build-output.log` - Build output
- `logs/test-results.log` - Test results
- `logs/check-output.log` - Cargo check output

**Key Change**: Build artifacts organized in `logs/` directory.

## Import Patterns

### Re-Export Pattern

All modules use re-exports to simplify imports. This is documented in:
- `automation/REEXPORT_STRATEGY.md` - Comprehensive strategy
- `.kiro/steering/rust-module-organization.md` - Best practices

### Import Examples

#### Example 1: Generation Module

**Before**:
```rust
use workspace_tools::infrastructure::generation::template::Template;
use workspace_tools::infrastructure::generation::orchestrator::GenerationOrchestrator;
use workspace_tools::infrastructure::generation::error::GenerationError;
```

**After**:
```rust
// Option 1: Direct re-export
use workspace_tools::generation::{Template, GenerationOrchestrator, GenerationError};

// Option 2: With prelude
use workspace_tools::generation::prelude::*;

// Option 3: Root prelude
use workspace_tools::prelude::*;
```

#### Example 2: Standards Module

**Before**:
```rust
use workspace_tools::infrastructure::standards::validator::StandardsValidator;
use workspace_tools::infrastructure::standards::config::StandardsConfig;
use workspace_tools::infrastructure::standards::error::StandardsError;
```

**After**:
```rust
// Option 1: Direct re-export
use workspace_tools::standards::{StandardsValidator, StandardsConfig, StandardsError};

// Option 2: With prelude
use workspace_tools::standards::prelude::*;
```

#### Example 3: Core Module

**Before**:
```rust
use workspace_tools::core::entity::Entity;
use workspace_tools::core::project::Project;
use workspace_tools::core::workspace::Workspace;
```

**After**:
```rust
// Option 1: Direct re-export
use workspace_tools::core::{Entity, Project, Workspace};

// Option 2: With prelude
use workspace_tools::core::prelude::*;
```

### Re-Export Hierarchy

**Level 1: Leaf Modules** (Single files)
- No re-exports needed
- Example: `src/infrastructure/generation/template.rs`

**Level 2: Parent Modules** (Multiple files)
- Re-export key types from submodules
- Example: `src/infrastructure/generation/mod.rs`
  ```rust
  pub mod template;
  pub mod orchestrator;
  pub mod error;
  
  pub use template::Template;
  pub use orchestrator::GenerationOrchestrator;
  pub use error::{GenerationError, GenerationResult};
  
  pub mod prelude {
      pub use super::{Template, GenerationOrchestrator, GenerationError, GenerationResult};
  }
  ```

**Level 3: Top-Level Modules** (Multiple submodules)
- Re-export key types from all submodules
- Example: `src/infrastructure/mod.rs`
  ```rust
  pub mod generation;
  pub mod standards;
  pub mod governance;
  
  pub use generation::{Template, GenerationOrchestrator};
  pub use standards::StandardsValidator;
  pub use governance::GovernanceEngine;
  
  pub mod prelude {
      pub use super::{Template, GenerationOrchestrator, StandardsValidator, GovernanceEngine};
  }
  ```

**Level 4: Root Library** (lib.rs)
- Re-export most commonly used types
- Example: `src/lib.rs`
  ```rust
  pub mod core;
  pub mod cli;
  pub mod commands;
  pub mod infrastructure;
  pub mod utils;
  
  pub use core::{Project, Workspace};
  pub use infrastructure::{Template, StandardsValidator};
  pub use cli::CliApp;
  
  pub mod prelude {
      pub use super::{Project, Workspace, Template, StandardsValidator, CliApp};
  }
  ```

## Test Organization

### Test File Naming

**Convention**:
- Integration tests: `*_test.rs`, `*_tests.rs`, `*_integration_test.rs`
- Property-based tests: `*_property_tests.rs`
- Unit tests: `*_unit_tests.rs`

**Example**:
```
tests/
├── cli/
│   ├── parser_test.rs              # Integration test
│   ├── parser_property_tests.rs    # Property-based test
│   └── parser_unit_tests.rs        # Unit test
├── standards/
│   ├── validator_test.rs
│   ├── validator_property_tests.rs
│   └── validator_unit_tests.rs
```

### Test Directory Structure

**Rule**: Mirror `src/` structure in `tests/`

**Example**:
```
src/infrastructure/generation/
├── mod.rs
├── template.rs
├── orchestrator.rs
└── error.rs

tests/generation/
├── template_test.rs
├── orchestrator_test.rs
└── error_test.rs
```

### Running Tests

```bash
# Run all tests
cargo test --all

# Run specific module tests
cargo test --test '*generation*'

# Run specific test file
cargo test --test 'generation/template_test'

# Run with output
cargo test --all -- --nocapture

# Run with specific number of threads
cargo test --all -- --test-threads=1

# Run only unit tests
cargo test --lib

# Run only integration tests
cargo test --test '*'
```

### Test Imports

**Pattern**: Import from `src/` normally

```rust
// tests/generation/template_test.rs
use workspace_tools::generation::Template;
use workspace_tools::generation::prelude::*;

#[test]
fn test_template_creation() {
    let template = Template::new();
    assert!(template.is_valid());
}
```

## Configuration Files

### Clippy Configuration

**Location**: `config/clippy.toml`

**Purpose**: Linting rules

**Example**:
```toml
[lints.clippy]
all = "deny"
pedantic = "warn"
```

### Rust Toolchain

**Location**: `config/rust-toolchain.toml`

**Purpose**: Rust version specification

**Example**:
```toml
[toolchain]
channel = "stable"
```

### Snapshot Testing

**Location**: `config/insta.yaml`

**Purpose**: Snapshot testing configuration

**Example**:
```yaml
snapshot_suffix: ""
```

### Environment Variables

**Location**: `config/.env.example`

**Purpose**: Environment variables template

**Example**:
```bash
DATABASE_URL=postgresql://localhost/automation
LOG_LEVEL=info
```

## Common Development Tasks

### Adding New Production Code

**Steps**:
1. Create file in `src/<module>/`
2. Add to module's `mod.rs`
3. Add re-export if public type
4. Update parent module re-exports if needed

**Example**:
```bash
# Create new file
touch src/infrastructure/generation/new_feature.rs

# Add to mod.rs
echo "pub mod new_feature;" >> src/infrastructure/generation/mod.rs

# Add re-export
echo "pub use new_feature::NewFeature;" >> src/infrastructure/generation/mod.rs
```

### Adding New Tests

**Steps**:
1. Create file in `tests/<module>/`
2. Use naming convention (`*_test.rs`, `*_property_tests.rs`, etc.)
3. Import from `src/` normally
4. Write tests

**Example**:
```bash
# Create new test file
touch tests/generation/new_feature_test.rs

# Add test code
cat > tests/generation/new_feature_test.rs << 'EOF'
use workspace_tools::generation::NewFeature;

#[test]
fn test_new_feature() {
    let feature = NewFeature::new();
    assert!(feature.is_valid());
}
EOF
```

### Moving Files

**Steps**:
1. Move file to new location
2. Update module declarations
3. Update re-exports
4. Verify imports still work

**Example**:
```bash
# Move file
mv src/infrastructure/old_module/feature.rs src/infrastructure/new_module/feature.rs

# Update old module's mod.rs
# Remove: pub mod feature;
# Remove: pub use feature::Feature;

# Update new module's mod.rs
# Add: pub mod feature;
# Add: pub use feature::Feature;

# Verify
cargo check
```

### Refactoring Imports

**Steps**:
1. Identify old import paths
2. Update to use re-exports
3. Run `cargo check` to verify
4. Run `cargo clippy` to check for issues

**Example**:
```bash
# Before
use workspace_tools::infrastructure::generation::template::Template;

# After
use workspace_tools::generation::Template;

# Verify
cargo check
cargo clippy
```

### Running Build Commands

```bash
# Check compilation
cargo check --all-targets

# Build release binary
cargo build --release

# Run linter
cargo clippy --all-targets --all-features -- -D warnings

# Run tests
cargo test --all

# Generate documentation
cargo doc --no-deps --open
```

## Troubleshooting

### Import Errors

**Problem**: `use of undeclared crate or module`

**Solution**:
1. Check if type is re-exported in module's `mod.rs`
2. Check if module is re-exported in parent's `mod.rs`
3. Use full path if re-export not available
4. Add re-export if needed

**Example**:
```rust
// Error: use of undeclared crate or module `generation`
use workspace_tools::generation::Template;

// Solution: Check if generation is re-exported in infrastructure/mod.rs
// If not, add: pub use generation::Template;
```

### Test Not Found

**Problem**: `test not found`

**Solution**:
1. Check test file is in `tests/` directory
2. Check test function has `#[test]` attribute
3. Check test file name matches pattern
4. Run `cargo test --all` to list all tests

**Example**:
```bash
# List all tests
cargo test --all -- --list

# Run specific test
cargo test --test 'generation/template_test' -- --exact
```

### Compilation Errors

**Problem**: `error[E0432]: unresolved import`

**Solution**:
1. Run `cargo check` to see full error
2. Check import path is correct
3. Check type is public
4. Check re-exports are in place
5. Run `cargo build` to rebuild

**Example**:
```bash
# Check for errors
cargo check --all-targets

# Build to see full error
cargo build

# Fix imports based on error message
```

### Binary Size Issues

**Problem**: Binary size increased unexpectedly

**Solution**:
1. Check if test code is in `src/` (should be in `tests/`)
2. Check if debug symbols are included (use `--release`)
3. Run `cargo build --release` to verify
4. Compare with baseline size

**Example**:
```bash
# Build release binary
cargo build --release

# Check size
ls -lh target/release/automation

# Compare with baseline (should be ~3.5 MB)
```

## Best Practices

### 1. Keep `src/` Production-Only

**Rule**: No test code in `src/` directory

**Why**: Keeps binary size small, improves compilation speed

**Example**:
```rust
// ❌ Wrong: Test code in src/
#[cfg(test)]
mod tests {
    #[test]
    fn test_something() { }
}

// ✅ Correct: Test code in tests/
// tests/module_test.rs
#[test]
fn test_something() { }
```

### 2. Use Re-Export Pattern

**Rule**: Re-export public types in `mod.rs`

**Why**: Simplifies imports, enables easier refactoring

**Example**:
```rust
// ✅ Correct: Re-export in mod.rs
pub mod template;
pub mod orchestrator;
pub use template::Template;
pub use orchestrator::GenerationOrchestrator;

// Usage: use workspace_tools::generation::Template;
```

### 3. Mirror Test Structure

**Rule**: Test directory structure mirrors `src/` structure

**Why**: Easier to find tests, consistent organization

**Example**:
```
src/infrastructure/generation/
├── template.rs
├── orchestrator.rs

tests/generation/
├── template_test.rs
├── orchestrator_test.rs
```

### 4. Use Prelude for Convenience

**Rule**: Create prelude modules for commonly used types

**Why**: Enables `use module::prelude::*;` for convenience

**Example**:
```rust
// src/generation/mod.rs
pub mod prelude {
    pub use super::{Template, GenerationOrchestrator, GenerationError};
}

// Usage: use workspace_tools::generation::prelude::*;
```

### 5. Document Configuration

**Rule**: Document all configuration files

**Why**: Helps developers understand configuration options

**Example**:
```bash
# config/.env.example
# Database configuration
DATABASE_URL=postgresql://localhost/automation

# Logging configuration
LOG_LEVEL=info
```

## Related Documentation

- [DIRECTORY_STRUCTURE.md](./DIRECTORY_STRUCTURE.md) - Final directory structure
- [RESTRUCTURING_SUMMARY.md](./RESTRUCTURING_SUMMARY.md) - Summary of changes
- [REEXPORT_STRATEGY.md](./REEXPORT_STRATEGY.md) - Re-export strategy details
- [.kiro/steering/rust-module-organization.md](../.kiro/steering/rust-module-organization.md) - Best practices
- [ARCHITECTURE.md](./ARCHITECTURE.md) - Architecture documentation
- [MODULES.md](./MODULES.md) - Module documentation

## Summary

The new structure provides:

✅ **Cleaner Code**: No embedded tests in `src/`
✅ **Simpler Imports**: Re-export pattern simplifies paths
✅ **Better Organization**: Clear directory structure
✅ **Easier Maintenance**: Consistent patterns and conventions
✅ **Smaller Binary**: Test code not included in release builds

Follow this guide to work effectively with the new structure!
