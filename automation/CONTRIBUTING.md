# Contributing to Workspace Automation Tool

Thank you for your interest in contributing to the Workspace Automation Tool! This document provides guidelines specific to the automation tool implementation.

## Table of Contents

1. [Build Requirements](#build-requirements)
2. [Zero-Warning Policy](#zero-warning-policy)
3. [Lint Configuration](#lint-configuration)
4. [Build Performance](#build-performance)
5. [Development Workflow](#development-workflow)
6. [Testing Requirements](#testing-requirements)
7. [Code Quality Standards](#code-quality-standards)
8. [Pull Request Process](#pull-request-process)

## Build Requirements

### Prerequisites

Before contributing, ensure you have:

- **Rust 1.75.0** (pinned version via `rust-toolchain.toml`)
- **Cargo** (comes with Rust)
- **Git** for version control
- **Clippy** and **rustfmt** components

### Initial Setup

1. **Clone the repository**:

   ```bash
   git clone https://github.com/workspace/automation.git
   cd automation
   ```

2. **Verify Rust version**:

   ```bash
   rustc --version
   # Should show: rustc 1.75.0
   ```

3. **Install required components**:

   ```bash
   rustup component add rustfmt clippy rust-src
   ```

4. **Build the project**:

   ```bash
   cargo build
   ```

5. **Run tests**:

   ```bash
   cargo test
   ```

### Rust Toolchain

The project uses a pinned Rust version defined in `rust-toolchain.toml`:

```toml
[toolchain]
channel = "1.75.0"
components = ["rustfmt", "clippy", "rust-src"]
targets = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc", "x86_64-apple-darwin"]
profile = "minimal"
```

**Why pin the version?**

- Ensures reproducible builds across all contributors
- Prevents unexpected breakage from Rust updates
- Maintains consistent behavior in CI/CD
- Guarantees compatibility with all dependencies

**Do not modify** `rust-toolchain.toml` without team discussion and approval.

## Zero-Warning Policy

### Policy Overview

The project enforces a **strict zero-warning policy**:

- ✅ **0 warnings** from `cargo build`
- ✅ **0 warnings** from `cargo clippy`
- ❌ **Any warnings** will fail CI/CD builds

### Why Zero Warnings?

- **Professional Quality**: Maintains high code quality standards
- **Early Detection**: Catches potential bugs before they become issues
- **Clean Codebase**: Prevents warning accumulation over time
- **Best Practices**: Enforces Rust best practices and idioms

### Enforcement

Warnings are enforced at multiple levels:

1. **Workspace Level** (`Cargo.toml`):

   ```toml
   [workspace.lints.rust]
   warnings = "deny"
   unsafe_code = "forbid"
   unused_imports = "deny"
   unused_variables = "deny"
   dead_code = "deny"
   ```

2. **CI/CD Pipeline** (GitHub Actions):

   ```bash
   RUSTFLAGS="-D warnings" cargo build
   RUSTFLAGS="-D warnings" cargo clippy
   ```

3. **Pre-commit Checks** (recommended):

   ```bash
   cargo build
   cargo clippy
   ```

### Fixing Warnings

Before submitting a PR, ensure zero warnings:

```bash
# Check for warnings
cargo build
cargo clippy

# Auto-fix simple issues
cargo clippy --fix

# Format code
cargo fmt
```

**Common warning fixes:**

- **Unused variables**: Remove or prefix with `_`

  ```rust
  // ❌ Warning
  let value = 42;
  
  // ✅ Fixed
  let _value = 42;  // or remove if truly unused
  ```

- **Dead code**: Remove or add `#[allow(dead_code)]` if intentional

  ```rust
  // ❌ Warning
  fn unused_function() {}
  
  // ✅ Fixed (if needed for future)
  #[allow(dead_code)]
  fn unused_function() {}
  ```

- **Unused imports**: Remove the import

  ```rust
  // ❌ Warning
  use std::collections::HashMap;
  
  // ✅ Fixed (remove if not used)
  ```

### Allowed Exceptions

In rare cases, you may need to allow specific lints:

```rust
// Allow for specific item
#[allow(clippy::too_many_arguments)]
fn complex_function(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i32, h: i32) {
    // Implementation
}

// Allow for module
#![allow(clippy::module_name_repetitions)]
```

**Requirements for exceptions:**

- Must be justified in code comments
- Must be reviewed during PR
- Should be temporary when possible
- Must not be used to bypass legitimate warnings

## Lint Configuration

### Workspace Lints

Configured in `Cargo.toml`:

```toml
[workspace.lints.rust]
warnings = "deny"              # All warnings are errors
unsafe_code = "forbid"         # No unsafe code allowed
unused_imports = "deny"        # Remove unused imports
unused_variables = "deny"      # Remove unused variables
dead_code = "deny"            # Remove dead code

[workspace.lints.clippy]
all = "deny"                  # All clippy lints are errors
pedantic = "warn"             # Pedantic lints are warnings
nursery = "warn"              # Experimental lints are warnings
cargo = "warn"                # Cargo lints are warnings
```

### Clippy Configuration

Project-specific settings in `clippy.toml`:

```toml
# Cognitive complexity threshold
cognitive-complexity-threshold = 30

# Function argument threshold
too-many-arguments-threshold = 8

# Valid identifiers for doc comments
doc-valid-idents = ["WST", "CLI", "API", "JSON", "YAML", "TOML"]
```

### Adjusting Thresholds

If you need to adjust lint thresholds:

1. **Discuss with team** first
2. **Provide justification** for the change
3. **Update `clippy.toml`** with new values
4. **Document the change** in PR description
5. **Get approval** from maintainers

**Example justification:**

```
Increasing cognitive-complexity-threshold from 30 to 35 for the
workflow execution engine, as the state machine logic inherently
requires complex branching that cannot be simplified further without
sacrificing readability.
```

### Running Lints

```bash
# Run all lints
cargo clippy --all-targets --all-features

# Run with auto-fix
cargo clippy --fix

# Run specific lint
cargo clippy -- -W clippy::pedantic

# Check specific file
cargo clippy --package automation --bin wst
```

## Build Performance

### Performance Targets

- **Build time**: < 120 seconds (enforced in CI)
- **Incremental rebuild**: < 30 seconds
- **Test execution**: < 60 seconds
- **Clippy check**: < 45 seconds

### Maintaining Performance

**Do:**

- ✅ Use incremental compilation (enabled by default)
- ✅ Minimize dependencies
- ✅ Use `default-features = false` when possible
- ✅ Profile slow builds: `cargo build --timings`
- ✅ Cache dependencies in CI

**Don't:**

- ❌ Add heavy dependencies without justification
- ❌ Disable incremental compilation
- ❌ Add unnecessary features to dependencies
- ❌ Ignore build time increases

### Build Optimization

The project uses optimized build settings in `.cargo/config.toml`:

```toml
[build]
incremental = true
pipelining = true

[profile.dev.package."*"]
opt-level = 2
debug = false
```

**Key optimizations:**

- **Incremental compilation**: Faster rebuilds
- **Pipelining**: Parallel compilation stages
- **Optimized dependencies**: Faster dev builds (opt-level = 2)

### Checking Build Performance

Before submitting a PR:

```bash
# Clean build
cargo clean
cargo build --timings

# Check build time
cargo build 2>&1 | grep "Finished"

# Generate timing report
open target/cargo-timings/cargo-timing.html
```

If your changes increase build time by > 10%, provide justification in PR.

### Dependency Management

When adding dependencies:

1. **Justify the need**: Why is this dependency necessary?
2. **Check alternatives**: Are there lighter alternatives?
3. **Minimize features**: Use `default-features = false`
4. **Check build impact**: Measure build time before/after
5. **Document in PR**: Explain dependency choice

**Example:**

```toml
# ✅ Good: Minimal features
serde = { version = "1.0", default-features = false, features = ["derive"] }

# ❌ Bad: All features
serde = "1.0"
```

## Development Workflow

### Before Starting Work

1. **Create an issue** (for significant changes)
2. **Discuss approach** with maintainers
3. **Create a branch**: `git checkout -b feature/your-feature`
4. **Ensure clean build**: `cargo build && cargo test`

### During Development

1. **Write code** following Rust best practices
2. **Add tests** for new functionality
3. **Run tests frequently**: `cargo test`
4. **Check for warnings**: `cargo clippy`
5. **Format code**: `cargo fmt`
6. **Commit regularly** with clear messages

### Before Submitting PR

**Required checks:**

```bash
# 1. Format code
cargo fmt

# 2. Check for warnings
cargo build
cargo clippy

# 3. Run all tests
cargo test

# 4. Check build time
cargo clean
cargo build --timings

# 5. Verify reproducibility (optional but recommended)
cargo clean
cargo build
# Build again and compare artifacts
```

**Checklist:**

- [ ] Code formatted with `cargo fmt`
- [ ] Zero warnings from `cargo build`
- [ ] Zero warnings from `cargo clippy`
- [ ] All tests pass
- [ ] New tests added for new functionality
- [ ] Documentation updated
- [ ] Build time < 120 seconds
- [ ] No unnecessary dependencies added

### Commit Messages

Use clear, descriptive commit messages:

```bash
# ✅ Good
git commit -m "Add build metrics collection system

- Implement MetricsCollector struct
- Add JSON storage for build reports
- Include tests for metrics accuracy
- Refs #123"

# ❌ Bad
git commit -m "fix stuff"
```

**Format:**

```
<type>: <subject>

<body>

<footer>
```

**Types:**

- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation
- `style`: Formatting
- `refactor`: Code restructuring
- `test`: Adding tests
- `chore`: Maintenance

## Testing Requirements

### Test Coverage

- **Target**: 80%+ code coverage
- **Minimum**: 70% for new code
- **Critical paths**: 100% coverage

### Test Types

1. **Unit Tests**: Test individual functions/modules

   ```rust
   #[cfg(test)]
   mod tests {
       use super::*;

       #[test]
       fn test_function_name() {
           // Arrange
           let input = 42;
           
           // Act
           let result = function_under_test(input);
           
           // Assert
           assert_eq!(result, expected);
       }
   }
   ```

2. **Integration Tests**: Test component interactions

   ```rust
   // tests/integration_test.rs
   #[test]
   fn test_full_workflow() {
       // Test complete workflow
   }
   ```

3. **Snapshot Tests**: Test output consistency

   ```rust
   #[test]
   fn test_report_generation() {
       let report = generate_report();
       insta::assert_json_snapshot!(report);
   }
   ```

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run with output
cargo test -- --nocapture

# Run integration tests only
cargo test --test integration_test

# Run with coverage
cargo tarpaulin --out Html
```

### Test Guidelines

**Do:**

- ✅ Test happy path and error cases
- ✅ Test edge cases and boundary conditions
- ✅ Use descriptive test names
- ✅ Keep tests focused and isolated
- ✅ Use fixtures for complex test data

**Don't:**

- ❌ Test implementation details
- ❌ Write flaky tests
- ❌ Skip tests without justification
- ❌ Use real external services in tests
- ❌ Leave commented-out tests

## Code Quality Standards

### Rust Best Practices

1. **Use the type system**:

   ```rust
   // ✅ Good: Type-safe
   enum BuildStatus {
       Success,
       Failed(String),
       Warning(Vec<String>),
   }
   
   // ❌ Bad: Stringly-typed
   fn get_status() -> String
   ```

2. **Handle errors properly**:

   ```rust
   // ✅ Good: Proper error handling
   fn read_config() -> Result<Config, ConfigError> {
       let content = fs::read_to_string("config.toml")
           .map_err(ConfigError::IoError)?;
       toml::from_str(&content)
           .map_err(ConfigError::ParseError)
   }
   
   // ❌ Bad: Panic on error
   fn read_config() -> Config {
       let content = fs::read_to_string("config.toml").unwrap();
       toml::from_str(&content).unwrap()
   }
   ```

3. **Write clear documentation**:

   ```rust
   /// Builds the project with quality checks.
   ///
   /// # Arguments
   ///
   /// * `config` - Build configuration
   /// * `lint_config` - Lint configuration
   ///
   /// # Returns
   ///
   /// Returns `Ok(BuildResult)` on success, or `Err(BuildError)` if:
   /// - Compilation fails
   /// - Warnings are detected
   /// - Build time exceeds threshold
   ///
   /// # Examples
   ///
   /// ```
   /// let config = BuildConfig::default();
   /// let lint_config = LintConfig::load()?;
   /// let result = build(&config, &lint_config)?;
   /// ```
   pub fn build(config: &BuildConfig, lint_config: &LintConfig) -> Result<BuildResult, BuildError>
   ```

4. **Keep functions focused**:

   ```rust
   // ✅ Good: Single responsibility
   fn parse_warnings(stderr: &[u8]) -> Result<Vec<Warning>> {
       // Parse warnings only
   }
   
   fn categorize_warnings(warnings: Vec<Warning>) -> HashMap<Category, Vec<Warning>> {
       // Categorize warnings only
   }
   
   // ❌ Bad: Multiple responsibilities
   fn parse_and_categorize_warnings(stderr: &[u8]) -> Result<HashMap<Category, Vec<Warning>>> {
       // Too much in one function
   }
   ```

### Code Organization

```
src/
├── lib.rs              # Library root
├── main.rs             # Binary entry point
├── build/              # Build system module
│   ├── mod.rs         # Module root
│   ├── executor.rs    # Build execution
│   ├── metrics.rs     # Metrics collection
│   ├── report.rs      # Report generation
│   └── storage.rs     # Metrics storage
├── commands/           # CLI commands
│   ├── mod.rs
│   ├── build.rs
│   └── test.rs
└── utils/              # Utility functions
    ├── mod.rs
    └── fs.rs
```

### Documentation Standards

**Module documentation**:

```rust
//! Build system module.
//!
//! This module provides functionality for building the project with
//! quality checks, metrics collection, and report generation.
//!
//! # Examples
//!
//! ```
//! use automation::build::BuildExecutor;
//!
//! let executor = BuildExecutor::new(config, lint_config);
//! let result = executor.build().await?;
//! ```
```

**Function documentation**:

- Include description
- Document all parameters
- Document return value
- Document errors
- Include examples
- Add safety notes for unsafe code

## Pull Request Process

### Creating a PR

1. **Push your branch**:

   ```bash
   git push origin feature/your-feature
   ```

2. **Create PR on GitHub**

3. **Fill out PR template**:
   - Description of changes
   - Motivation and context
   - Testing performed
   - Checklist completion
   - Breaking changes (if any)

4. **Link related issues**:

   ```
   Closes #123
   Refs #456
   ```

5. **Request reviewers**

### PR Requirements

**Must have:**

- [ ] Clear description
- [ ] Zero warnings
- [ ] All tests pass
- [ ] New tests for new functionality
- [ ] Documentation updated
- [ ] Build time < 120 seconds
- [ ] No merge conflicts

**Should have:**

- [ ] Code coverage maintained/improved
- [ ] Performance impact documented
- [ ] Breaking changes documented
- [ ] Migration guide (if needed)

### Review Process

1. **Automated checks** run (CI/CD)
2. **Code review** by maintainers
3. **Address feedback** and push updates
4. **Final approval** from maintainer
5. **Merge** to main branch

### After Merge

- PR is merged to main
- CI/CD runs full test suite
- Changes are deployed
- Issue is closed
- You're credited in release notes

## Questions?

If you have questions:

1. Check this document
2. Check [Build Baseline Documentation](docs/build-baseline.md)
3. Check [FAQ](FAQ.md)
4. Ask in GitHub Discussions
5. Contact maintainers

---

**Last Updated:** November 18, 2025  
**Version:** 1.0  
**Maintained By:** Workspace Automation Team

Thank you for contributing to the Workspace Automation Tool!
