# CI/CD Quality Standards and Enforcement

## Overview

This document describes the quality standards enforced by the CI/CD pipeline and how they are validated.

## Quality Standards

### 1. Code Formatting

**Standard**: All code must conform to Rust formatting standards as defined by `rustfmt`.

**Configuration File**: `automation/rustfmt.toml`

**Key Settings**:
- **max_width**: 100 characters per line
- **tab_spaces**: 4 spaces for indentation
- **edition**: 2021
- **newline_style**: Unix (LF)
- **reorder_imports**: true
- **format_code_in_doc_comments**: true

**Enforcement**:
```bash
cargo fmt --check
```

**How to Fix**:
```bash
cd automation
cargo fmt
```

**Rationale**: Consistent formatting improves code readability and reduces diff noise in version control.

### 2. Linting

**Standard**: All code must pass clippy linting with all warnings treated as errors.

**Configuration File**: `automation/config/clippy.toml`

**Key Settings**:
- **cognitive-complexity-threshold**: 30 (functions with higher complexity trigger warnings)
- **too-many-arguments-threshold**: 8 (functions with more arguments trigger warnings)
- **doc-valid-idents**: Custom identifiers for documentation (WST, CLI, API, etc.)

**Enforcement**:
```bash
cargo clippy -- -D warnings
```

**How to Fix**:
1. Review clippy suggestions
2. Fix the underlying issue
3. If suppression is necessary, use `#[allow(...)]` with justification:

```rust
#[allow(clippy::too_many_arguments)]
// JUSTIFICATION: This function requires all parameters for the API contract
fn my_function(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i32, h: i32, i: i32) {
    // ...
}
```

**Rationale**: Clippy catches common mistakes and suggests idiomatic Rust patterns.

### 3. Compilation

**Standard**: All code must compile successfully with no errors or warnings.

**Enforcement**:
```bash
cargo check --all-targets
cargo build --release
```

**Targets Checked**:
- Library (`lib.rs`)
- Binaries (`src/bin/`)
- Tests (`tests/`)
- Examples (`examples/`)
- Benchmarks (`benches/`)

**How to Fix**:
1. Review compilation errors
2. Fix the underlying issue
3. Ensure all dependencies are correctly specified in `Cargo.toml`

**Rationale**: Compilation checks catch type errors and other issues early in the development process.

### 4. Security Audit

**Standard**: All dependencies must be free of known security vulnerabilities.

**Enforcement**:
```bash
cargo audit
```

**How to Fix**:
1. Review the vulnerability report
2. Update vulnerable dependencies:
   ```bash
   cargo update
   ```
3. If an update is not available, consider alternatives or file an issue with the maintainer

**Rationale**: Security audits prevent shipping code with known vulnerabilities.

## Enforcement in CI/CD

### Build Pipeline

The CI/CD pipeline enforces these standards in the following order:

1. **Formatting Check** (`cargo fmt --check`)
   - Fails if any files need formatting
   - Run time: ~5 seconds

2. **Linting** (`cargo clippy -- -D warnings`)
   - Fails if any clippy warnings are found
   - Run time: ~30-60 seconds

3. **Compilation** (`cargo check --all-targets`)
   - Fails if code doesn't compile
   - Run time: ~30-60 seconds

4. **Security Audit** (`cargo audit`)
   - Fails if vulnerabilities are found
   - Run time: ~5-10 seconds

5. **Tests** (`cargo test --all`)
   - Fails if any tests fail
   - Run time: ~60-120 seconds

6. **Structure Validation** (`validate-structure.sh`)
   - Fails if structure doesn't meet standards
   - Run time: ~5 seconds

### Failure Handling

If any quality check fails:

1. The CI pipeline stops and reports the failure
2. The pull request is marked as failing
3. The developer must fix the issue and push again
4. The CI pipeline re-runs automatically

## Local Development

### Running Checks Locally

Before pushing, run these commands to catch issues early:

```bash
cd automation

# Format check
cargo fmt --check

# Linting
cargo clippy -- -D warnings

# Compilation
cargo check --all-targets

# Security audit
cargo audit

# All tests
cargo test --all

# Structure validation
bash ../scripts/validate-structure.sh
```

### Pre-commit Hook

To automatically run checks before committing, create `.git/hooks/pre-commit`:

```bash
#!/bin/bash
cd automation
cargo fmt --check || exit 1
cargo clippy -- -D warnings || exit 1
cargo check --all-targets || exit 1
cargo audit || exit 1
```

Make it executable:
```bash
chmod +x .git/hooks/pre-commit
```

## Suppressing Warnings

### When to Suppress

Only suppress warnings when:
1. The warning is a false positive
2. The code is intentionally violating the rule for a good reason
3. The suppression is documented with a clear justification

### How to Suppress

Use `#[allow(...)]` with a comment explaining why:

```rust
#[allow(clippy::too_many_arguments)]
// JUSTIFICATION: This function is part of the public API and requires all parameters
fn public_api_function(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i32, h: i32, i: i32) {
    // ...
}
```

### Clippy Lint Groups

Common clippy lint groups:
- `clippy::all` - All clippy lints
- `clippy::correctness` - Correctness lints
- `clippy::performance` - Performance lints
- `clippy::style` - Style lints
- `clippy::complexity` - Complexity lints
- `clippy::perf` - Performance lints

## Metrics and Reporting

### Build Report

The CI pipeline generates a build report with:
- Build time
- Compilation time by crate
- Artifact sizes
- Cache hit rates

**Location**: `automation/logs/build-*.json`

### Quality Metrics

Track these metrics over time:
- Number of clippy warnings
- Build time
- Test pass rate
- Security vulnerabilities

## Related Documentation

- [GitHub Actions Setup](./ci-cd-github-actions-setup.md)
- [Test Execution](./ci-cd-test-execution.md)
- [Structure Validation](./ci-cd-structure-validation.md)
- [Troubleshooting](./ci-cd-troubleshooting.md)
