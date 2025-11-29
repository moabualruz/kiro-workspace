# CI/CD Pipeline Guide

## Overview

The M6 CI/CD pipeline establishes comprehensive standards and automation to ensure code quality, security, and consistency across all builds. The pipeline implements a multi-layered approach with early failure detection, multi-platform builds, comprehensive testing, and structure validation.

## Pipeline Architecture

The CI/CD pipeline follows a layered execution model with early failure detection:

```
GitHub Actions Trigger (push/PR to main/develop)
    ↓
[1] Quality Checks Job (ubuntu-latest only)
    ├─ Format Check (rustfmt)
    ├─ Linting (clippy)
    ├─ Compilation Check (cargo check)
    └─ Security Audit (cargo audit)
    ↓
[2] Build and Test Job (multi-platform: Linux, macOS, Windows)
    ├─ Build Release Binary
    ├─ Run All Tests
    └─ Upload Artifacts
    ↓
[3] Quality Checks Job (separate workflow)
    ├─ Format Check
    ├─ Linting
    ├─ Compilation
    └─ Security Audit
    ↓
[4] Test Automation Job (separate workflow)
    ├─ Unit Tests
    ├─ Integration Tests
    ├─ Property-Based Tests
    ├─ Doc Tests
    └─ Benchmarks
    ↓
[5] Structure Validation Job (separate workflow)
    └─ Module Hierarchy & Import Validation
    ↓
Build Success/Failure Report
```

## Workflow Files

### 1. `.github/workflows/ci.yml` - Main CI Pipeline

**Purpose**: Primary CI pipeline that runs on every push and pull request.

**Triggers**:
- Push to `main` or `develop` branches
- Pull requests to `main` or `develop` branches
- Manual trigger via `workflow_dispatch`

**Jobs**:

#### Quality Checks Job
- **Runs on**: `ubuntu-latest`
- **Timeout**: 30 minutes
- **Steps**:
  1. Checkout code
  2. Install Rust toolchain (stable)
  3. Configure caching (registry, git, build artifacts)
  4. Run `cargo fmt --all -- --check` (format validation)
  5. Run `cargo clippy --all-targets --all-features -- -D warnings` (linting)
  6. Run `cargo check --all-targets --all-features` (compilation)
  7. Run `cargo audit` (security audit)

#### Build and Test Job
- **Runs on**: Matrix of `[ubuntu-latest, macos-latest, windows-latest]`
- **Timeout**: 60 minutes
- **Depends on**: Quality Checks job
- **Steps**:
  1. Checkout code
  2. Display environment info
  3. Install Rust toolchain
  4. Verify Rust installation
  5. Configure caching
  6. Build release binary
  7. Run all tests
  8. Upload artifacts (30-day retention)

### 2. `.github/workflows/quality-checks.yml` - Dedicated Quality Checks

**Purpose**: Dedicated workflow for quality checks with PR commenting.

**Triggers**:
- Pull requests to `main` or `develop`
- Push to `main`

**Features**:
- Runs all quality checks (format, lint, compile, audit)
- Comments on PRs with results
- Continues on error for audit (non-blocking)

### 3. `.github/workflows/test-automation.yml` - Comprehensive Test Execution

**Purpose**: Comprehensive test automation with coverage reporting.

**Jobs**:

#### Unit Tests
- Command: `cargo test --lib --all-features`
- Coverage: Measured with `cargo-tarpaulin`
- Uploads to Codecov

#### Integration Tests
- Command: `cargo test --test '*' --all-features`
- Coverage: Measured separately
- Uploads to Codecov

#### Property-Based Tests
- Command: `cargo test --lib property_tests -- --nocapture`
- Iterations: Minimum 100 per property (via `PROPTEST_CASES=1000`)
- Verifies correctness properties hold across many inputs

#### Benchmarks
- Command: `cargo bench --no-run` (compile only)
- Compares against baseline
- Reports warnings if metrics exceed baseline by >10%
- Non-blocking (exit code 0)

#### Test Results Aggregation
- Aggregates all test results
- Generates test report
- Comments on PRs with summary
- Fails if any test job failed

### 4. `.github/workflows/structure-validation.yml` - Structure Validation

**Purpose**: Validates workspace structure and consistency.

**Validations**:
- Module hierarchy validation
- Test file location validation
- Documentation verification
- Circular import detection

**Failure Mode**: Non-blocking warnings (exit code 0)

## Caching Strategy

The pipeline implements aggressive caching to achieve 30%+ performance improvement on subsequent runs.

### Cache Targets

1. **Cargo Registry** (`~/.cargo/registry`)
   - Stores downloaded dependencies
   - Key: `${{ runner.os }}-cargo-registry-${{ hashFiles('**/Cargo.lock') }}`
   - Invalidates when `Cargo.lock` changes

2. **Cargo Git Dependencies** (`~/.cargo/git`)
   - Stores git-based dependencies
   - Key: `${{ runner.os }}-cargo-git-${{ hashFiles('**/Cargo.lock') }}`
   - Invalidates when `Cargo.lock` changes

3. **Build Artifacts** (`target/`)
   - Stores compiled artifacts
   - Key: `${{ runner.os }}-cargo-build-target-${{ hashFiles('**/Cargo.lock') }}`
   - Invalidates when `Cargo.lock` changes

### Performance Targets

- **First Run**: Baseline (no cache)
- **Subsequent Runs**: 30%+ faster than first run
- **Measurement**: Total workflow duration

### Cache Invalidation

Caches are automatically invalidated when:
- `Cargo.lock` changes (dependency updates)
- Runner OS changes (different platform)
- Rust version changes (toolchain update)

## Quality Checks

### 1. Format Check (rustfmt)

**Command**: `cargo fmt --all -- --check`

**Purpose**: Ensures code follows Rust formatting standards.

**Configuration**: `rustfmt.toml` in project root

**Failure Behavior**: Blocks merge

**Remediation**: Run `cargo fmt --all` to auto-fix

### 2. Linting (clippy)

**Command**: `cargo clippy --all-targets --all-features -- -D warnings`

**Purpose**: Detects code quality issues and potential bugs.

**Configuration**: `clippy.toml` in project root

**Failure Behavior**: Blocks merge (all warnings treated as errors)

**Remediation**: Run `cargo clippy --fix` to auto-fix, or manually address warnings

### 3. Compilation Check

**Command**: `cargo check --all-targets --all-features`

**Purpose**: Verifies code compiles without errors.

**Failure Behavior**: Blocks merge

**Remediation**: Fix compilation errors reported by cargo

### 4. Security Audit

**Command**: `cargo audit`

**Purpose**: Detects known security vulnerabilities in dependencies.

**Configuration**: `.cargo/audit.toml` (optional)

**Failure Behavior**: Blocks merge if high-severity vulnerabilities found

**Remediation**: Update vulnerable dependencies or suppress with justification

## Test Execution

### 1. Unit Tests

**Command**: `cargo test --lib --all-features`

**Purpose**: Tests individual functions and modules.

**Coverage Goal**: 80%+ for business logic

**Failure Behavior**: Blocks merge if any test fails

**Timeout**: 5 minutes per platform

### 2. Integration Tests

**Command**: `cargo test --test '*' --all-features`

**Purpose**: Tests component interactions and workflows.

**Coverage Goal**: 60%+ for integration points

**Failure Behavior**: Blocks merge if any test fails

**Timeout**: 10 minutes per platform

### 3. Property-Based Tests

**Command**: `cargo test --lib property_tests -- --nocapture`

**Environment**: `PROPTEST_CASES=1000`

**Purpose**: Verifies correctness properties hold across many generated inputs.

**Minimum Iterations**: 100 per property

**Failure Behavior**: Blocks merge if any property fails

**Timeout**: 15 minutes per platform

**Seed Tracking**: Captures seed values for reproducibility

### 4. Doc Tests

**Command**: `cargo test --doc`

**Purpose**: Validates documentation examples are correct.

**Failure Behavior**: Blocks merge if any doc test fails

### 5. Benchmarks

**Command**: `cargo bench --no-run` (compile only)

**Purpose**: Tracks performance metrics and detects regressions.

**Baseline Comparison**: Compares against main branch baseline

**Failure Behavior**: Non-blocking warnings if metrics exceed baseline by >10%

**Artifacts**: Stored for historical tracking

## Structure Validation

### 1. Module Hierarchy Validation

**Purpose**: Verifies module organization matches design.

**Checks**:
- `src/lib.rs` re-exports all public modules
- Module organization matches design
- No orphaned files in `src/`

**Failure Behavior**: Non-blocking warnings

### 2. Test File Location Validation

**Purpose**: Ensures tests are properly organized.

**Checks**:
- Unit tests co-located with source (`#[cfg(test)]`)
- Integration tests in `tests/` directory
- Test naming convention: `*_test.rs` or `*_tests.rs`

**Failure Behavior**: Non-blocking warnings

### 3. Documentation Verification

**Purpose**: Ensures public APIs are documented.

**Checks**:
- All public items have doc comments
- Doc comments include examples
- No broken doc links

**Failure Behavior**: Non-blocking warnings

### 4. Circular Import Detection

**Purpose**: Detects circular dependencies between modules.

**Checks**:
- No circular import chains
- Suggests refactoring approaches

**Failure Behavior**: Non-blocking warnings

## Multi-Platform Support

The pipeline validates code on three platforms:

### Linux (ubuntu-latest)
- Primary development platform
- Runs all checks and tests
- Fastest execution

### macOS (macos-latest)
- Compatibility verification
- Catches macOS-specific issues
- Slower execution than Linux

### Windows (windows-latest)
- Cross-platform support
- Catches Windows-specific issues
- Slowest execution

### Platform-Specific Considerations

- **Path separators**: Handled by Rust automatically
- **Line endings**: Handled by Rust automatically
- **Toolchain**: Stable Rust on all platforms
- **Dependencies**: Same versions across platforms

## Exit Codes

### Success (Exit Code 0)
- All quality checks pass
- All tests pass
- Structure validation passes (warnings only)
- Benchmarks within acceptable range

### Failure (Exit Code 1)
- Quality check fails (format, lint, compile, audit)
- Any test fails
- Compilation error
- High-severity security vulnerability

## Troubleshooting

### Common Issues

#### Format Check Fails
**Error**: `error: code is not formatted`

**Solution**: Run `cargo fmt --all` to auto-fix formatting

#### Linting Fails
**Error**: `error: warning: ...` (warnings treated as errors)

**Solution**: Run `cargo clippy --fix` to auto-fix, or manually address warnings

#### Compilation Fails
**Error**: `error[E...]` (compilation error)

**Solution**: Fix the compilation error reported by cargo

#### Security Audit Fails
**Error**: `error: X vulnerabilities found`

**Solution**: Update vulnerable dependencies or suppress with justification

#### Tests Fail
**Error**: `test result: FAILED`

**Solution**: Run `cargo test` locally to debug, fix the failing test

#### Property Tests Fail
**Error**: `thread 'prop_...' panicked`

**Solution**: Check the failing example provided by proptest, fix the property or code

#### Benchmarks Regress
**Warning**: `Benchmark X exceeded baseline by Y%`

**Solution**: Investigate performance regression, optimize code if needed

### Running Checks Locally

Before pushing, run these commands locally to catch issues early:

```bash
# Format check
cargo fmt --all -- --check

# Linting
cargo clippy --all-targets --all-features -- -D warnings

# Compilation
cargo check --all-targets --all-features

# Security audit
cargo audit

# Unit tests
cargo test --lib --all-features

# Integration tests
cargo test --test '*' --all-features

# Property-based tests
cargo test --lib property_tests -- --nocapture

# Doc tests
cargo test --doc

# Benchmarks
cargo bench --no-run
```

### Debugging Failed Workflows

1. **Check workflow logs**: Click on the failed workflow run in GitHub Actions
2. **Review error messages**: Look for specific error details
3. **Run locally**: Reproduce the issue locally using the same commands
4. **Check environment**: Verify Rust version and dependencies match
5. **Review recent changes**: Check if recent commits introduced the issue

## Performance Metrics

### Caching Performance

**Baseline (First Run)**:
- Quality checks: ~5-10 minutes
- Build and test: ~15-20 minutes per platform
- Total: ~35-50 minutes

**Cached (Subsequent Runs)**:
- Quality checks: ~3-5 minutes (30% faster)
- Build and test: ~10-15 minutes per platform (30% faster)
- Total: ~25-35 minutes (30% faster)

### Test Execution Times

- Unit tests: ~2-3 minutes
- Integration tests: ~3-5 minutes
- Property-based tests: ~5-10 minutes (1000 iterations)
- Doc tests: ~1-2 minutes
- Benchmarks: ~5-10 minutes (compile only)

## Best Practices

1. **Run checks locally before pushing**: Catch issues early
2. **Keep dependencies up-to-date**: Run `cargo update` regularly
3. **Monitor benchmark trends**: Track performance over time
4. **Review structure validation warnings**: Address gradually
5. **Document property tests**: Explain what each property validates
6. **Use meaningful commit messages**: Help with debugging

## Related Documentation

- [Rust Code Quality Guide](../../best-practices/code-quality/)
- [Testing Best Practices](../../best-practices/testing/)
- [Architecture Standards](../../.kiro/steering/architecture-standards.md)
- [Quality Standards](../../.kiro/steering/quality-standards.md)
- [Specification Process](../../.kiro/steering/specification-process.md)
