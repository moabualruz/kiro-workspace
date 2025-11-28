# CI/CD Structure Validation Rules

## Overview

This document describes the project structure validation rules enforced by the CI/CD pipeline.

## Validation Script

**Location**: `automation/scripts/validate-structure.sh`

**Execution**: Runs automatically in CI pipeline

**Manual Execution**:
```bash
bash automation/scripts/validate-structure.sh
```

## Workspace Structure Requirements

### Required Directories

The following directories must exist in the automation project:

| Directory | Purpose | Required |
|-----------|---------|----------|
| `src/` | Source code | Yes |
| `tests/` | Integration tests | Yes |
| `benches/` | Benchmarks | Yes |
| `docs/` | Documentation | Yes |
| `config/` | Configuration files | Yes |

### Directory Structure

```
automation/
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── application/
│   ├── cli/
│   ├── commands/
│   ├── core/
│   ├── domain/
│   ├── infrastructure/
│   ├── interface/
│   └── utils/
├── tests/
│   ├── integration_tests.rs
│   ├── cli/
│   ├── core/
│   └── ...
├── benches/
│   ├── lib.rs
│   ├── cli_benchmarks.rs
│   ├── core_benchmarks.rs
│   └── infrastructure_benchmarks.rs
├── docs/
│   ├── api-reference.md
│   ├── ci-cd-github-actions-setup.md
│   ├── ci-cd-quality-standards.md
│   ├── ci-cd-test-execution.md
│   ├── ci-cd-structure-validation.md
│   └── ci-cd-troubleshooting.md
├── config/
│   ├── clippy.toml
│   ├── insta.yaml
│   └── rust-toolchain.toml
├── Cargo.toml
├── Cargo.lock
├── rustfmt.toml
└── README.md
```

## Test File Location Rules

### Unit Tests

**Location**: `src/` directory with `#[cfg(test)]` modules

**Example**:
```rust
// src/my_module.rs
pub fn my_function() {
    // Implementation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_my_function() {
        assert_eq!(my_function(), expected_value);
    }
}
```

**Rules**:
- ✓ Test modules in `src/` with `#[cfg(test)]`
- ✗ Standalone test files in `src/` (e.g., `src/my_test.rs`)
- ✓ Integration tests in `tests/` directory

### Integration Tests

**Location**: `tests/` directory

**Example**:
```rust
// tests/integration_test.rs
#[test]
fn test_end_to_end() {
    // Test complete workflow
}
```

**Rules**:
- ✓ Test files in `tests/` directory
- ✓ Each file is compiled as a separate crate
- ✓ Can test public API only

### Benchmarks

**Location**: `benches/` directory

**Example**:
```rust
// benches/my_benchmarks.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_my_function(c: &mut Criterion) {
    c.bench_function("my_function", |b| {
        b.iter(|| my_function(black_box(42)))
    });
}

criterion_group!(benches, bench_my_function);
criterion_main!(benches);
```

**Rules**:
- ✓ Benchmark files in `benches/` directory
- ✓ Use Criterion.rs framework
- ✓ Each file is compiled as a separate binary

## Documentation Requirements

### Required Files

| File | Location | Purpose |
|------|----------|---------|
| `README.md` | Project root | Project overview |
| `CONTRIBUTING.md` | Project root | Contribution guidelines |
| `LICENSE.md` | Project root | License information |

### Documentation Directory

**Location**: `automation/docs/`

**Required Files**:
- `api-reference.md` - API documentation
- `ci-cd-github-actions-setup.md` - CI/CD setup guide
- `ci-cd-quality-standards.md` - Quality standards
- `ci-cd-test-execution.md` - Test execution guide
- `ci-cd-structure-validation.md` - Structure validation rules
- `ci-cd-troubleshooting.md` - Troubleshooting guide

### Doc Comments

**Requirement**: Public API items should have doc comments

**Example**:
```rust
/// Adds two numbers together.
///
/// # Arguments
///
/// * `a` - First number
/// * `b` - Second number
///
/// # Returns
///
/// The sum of `a` and `b`
///
/// # Example
///
/// ```
/// assert_eq!(add(2, 2), 4);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

**Rules**:
- ✓ Doc comments on public functions
- ✓ Doc comments on public types
- ✓ Doc comments on public modules
- ✓ Include examples where helpful
- ✗ Doc comments on private items (optional)

## Import Path Conventions

### Module Re-exports

**Purpose**: Simplify public API by re-exporting types

**Example**:
```rust
// src/lib.rs
pub use crate::domain::User;
pub use crate::application::UserService;

// Allows: use my_crate::User;
// Instead of: use my_crate::domain::User;
```

**Rules**:
- ✓ Re-export public types in `lib.rs`
- ✓ Re-export from module `mod.rs` files
- ✓ Use `pub use` for public re-exports
- ✗ Create circular dependencies

### Circular Dependencies

**Requirement**: No circular dependencies between modules

**Example of circular dependency** (❌ Don't do this):
```rust
// src/a.rs
use crate::b::B;

// src/b.rs
use crate::a::A;  // Circular!
```

**How to fix**:
1. Extract common types to a separate module
2. Use trait-based design to break the cycle
3. Reorganize module hierarchy

### Import Organization

**Order**:
1. Standard library imports
2. External crate imports
3. Internal crate imports

**Example**:
```rust
use std::collections::HashMap;
use std::fs;

use serde::{Deserialize, Serialize};
use tokio::task;

use crate::domain::User;
use crate::infrastructure::Database;
```

## Configuration Files

### rustfmt.toml

**Location**: `automation/rustfmt.toml`

**Purpose**: Configure code formatting rules

**Key Settings**:
- `max_width`: 100 characters
- `tab_spaces`: 4 spaces
- `edition`: 2021

### clippy.toml

**Location**: `automation/config/clippy.toml`

**Purpose**: Configure linting rules

**Key Settings**:
- `cognitive-complexity-threshold`: 30
- `too-many-arguments-threshold`: 8
- `doc-valid-idents`: Custom identifiers

### Cargo.toml

**Location**: `automation/Cargo.toml`

**Purpose**: Project metadata and dependencies

**Required Sections**:
- `[package]` - Project metadata
- `[dependencies]` - Runtime dependencies
- `[dev-dependencies]` - Development dependencies
- `[[bin]]` - Binary targets (if applicable)

## Validation Checks

### Workspace Structure Check

Verifies that all required directories exist:
- ✓ `src/` directory exists
- ✓ `tests/` directory exists
- ✓ `benches/` directory exists
- ✓ `docs/` directory exists
- ✓ `config/` directory exists

### Test File Location Check

Verifies that test files are in correct locations:
- ✓ No test files in `src/` (except `#[cfg(test)]` modules)
- ✓ Integration tests in `tests/` directory
- ✓ Benchmarks in `benches/` directory

### Documentation Check

Verifies that documentation files exist:
- ✓ `README.md` at project root
- ✓ `CONTRIBUTING.md` at project root
- ✓ `docs/` directory with documentation files
- ✓ Doc comments in source code

### Configuration Check

Verifies that configuration files exist:
- ✓ `rustfmt.toml` exists
- ✓ `clippy.toml` exists
- ✓ `Cargo.toml` exists
- ✓ `Cargo.lock` exists

## Fixing Structure Violations

### Missing Directory

If a required directory is missing:

```bash
mkdir -p automation/docs
```

### Missing Documentation File

If a documentation file is missing:

```bash
touch automation/docs/ci-cd-structure-validation.md
```

### Test Files in Wrong Location

If test files are in `src/`:

1. Move integration tests to `tests/`
2. Convert unit tests to `#[cfg(test)]` modules
3. Move benchmarks to `benches/`

### Missing Doc Comments

Add doc comments to public items:

```rust
/// Description of what this function does.
///
/// # Arguments
///
/// * `arg1` - Description of arg1
///
/// # Returns
///
/// Description of return value
pub fn my_function(arg1: i32) -> i32 {
    // Implementation
}
```

## Related Documentation

- [GitHub Actions Setup](./ci-cd-github-actions-setup.md)
- [Quality Standards](./ci-cd-quality-standards.md)
- [Test Execution](./ci-cd-test-execution.md)
- [Troubleshooting](./ci-cd-troubleshooting.md)
