# CI/CD Configuration Guide

**Project**: Automation (workspace_tools)  
**Date**: 2025-01-15  
**Status**: Complete

## Overview

This guide documents the complete CI/CD configuration for the automation project. All workflows are implemented using GitHub Actions and enforce comprehensive quality standards.

## Workflow Files

### 1. `.github/workflows/ci.yml` - Main CI Pipeline

**Purpose**: Primary CI pipeline with quality checks and multi-platform builds

**File Location**: `automation/.github/workflows/ci.yml`

**Triggers**:
- Push to `main` or `develop` branches
- Pull requests to `main` or `develop` branches
- Manual workflow dispatch

**Environment Variables**:
```yaml
CARGO_TERM_COLOR: always
RUST_BACKTRACE: 1
```

**Jobs**:

#### Job 1: `quality-checks`
- **Runs on**: Ubuntu Latest
- **Timeout**: 30 minutes
- **Steps**:
  1. Checkout code
  2. Install Rust toolchain (stable) with rustfmt and clippy
  3. Cache cargo registry
  4. Cache cargo index
  5. Cache cargo build
  6. Run formatting check: `cargo fmt --all -- --check`
  7. Run linting check: `cargo clippy --all-targets --all-features -- -D warnings`
  8. Run compilation check: `cargo check --all-targets --all-features`
  9. Run security audit: `cargo audit`

#### Job 2: `build-and-test`
- **Depends on**: `quality-checks`
- **Runs on**: Matrix (Ubuntu Latest, macOS Latest, Windows Latest)
- **Timeout**: 60 minutes
- **Steps**:
  1. Checkout code
  2. Display environment info
  3. Install Rust toolchain (stable) with clippy and rustfmt
  4. Verify Rust installation
  5. Cache cargo registry, git, and build
  6. Build release binary: `cargo build --release`
  7. Run tests: `cargo test --all-features`
  8. Upload artifacts (binaries)

**Caching Strategy**:
- Cargo registry: `~/.cargo/registry`
- Cargo git: `~/.cargo/git`
- Build target: `target/`
- Cache key: `${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}`

**Artifact Upload**:
- Name: `binaries-${{ matrix.os }}`
- Path: `target/release/`
- Retention: 30 days

### 2. `.github/workflows/quality-checks.yml` - Quality Checks with PR Comments

**Purpose**: Dedicated quality checks workflow with pull request commenting

**File Location**: `automation/.github/workflows/quality-checks.yml`

**Triggers**:
- Pull requests to `main` or `develop`
- Push to `main`

**Jobs**:

#### Job: `quality-checks`
- **Runs on**: Ubuntu Latest
- **Steps**:
  1. Checkout code
  2. Install Rust toolchain (stable) with rustfmt and clippy
  3. Cache cargo registry
  4. Cache cargo index
  5. Cache cargo build
  6. Run formatting check: `cargo fmt --all -- --check`
  7. Run linting check: `cargo clippy --all-targets --all-features -- -D warnings`
  8. Run compilation check: `cargo check --all-targets --all-features`
  9. Run security audit: `cargo audit` (continue on error)
  10. Run quality checks CLI: `cargo run --bin workspace-tools -- quality-checks run --format json` (continue on error)
  11. Comment PR with results (if PR event)

**PR Commenting**:
- Posts quality check results as a comment on pull requests
- Includes status of all checks (formatting, linting, compilation, security)
- Provides clear feedback to developers

### 3. `.github/workflows/test-automation.yml` - Comprehensive Test Automation

**Purpose**: Automated testing with coverage reporting and result aggregation

**File Location**: `automation/.github/workflows/test-automation.yml`

**Triggers**:
- Push to `main` or `develop`
- Pull requests to `main` or `develop`
- Manual workflow dispatch

**Environment Variables**:
```yaml
CARGO_TERM_COLOR: always
RUST_BACKTRACE: 1
```

**Jobs**:

#### Job 1: `unit-tests`
- **Runs on**: Ubuntu Latest
- **Timeout**: 30 minutes
- **Steps**:
  1. Checkout code
  2. Install Rust toolchain (stable) with rustfmt and clippy
  3. Cache cargo registry, index, and build
  4. Run unit tests: `cargo test --lib --all-features`
  5. Install tarpaulin for coverage (continue on error)
  6. Generate coverage report: `cargo tarpaulin --out Xml --output-dir coverage --timeout 300`
  7. Upload coverage to Codecov (continue on error)

#### Job 2: `integration-tests`
- **Runs on**: Ubuntu Latest
- **Timeout**: 45 minutes
- **Steps**:
  1. Checkout code
  2. Install Rust toolchain (stable) with rustfmt and clippy
  3. Cache cargo registry, index, and build
  4. Run integration tests: `cargo test --test '*' --all-features`
  5. Generate integration test coverage: `cargo tarpaulin --out Xml --output-dir coverage-integration --timeout 300 --test`
  6. Upload integration coverage to Codecov (continue on error)

#### Job 3: `property-tests`
- **Runs on**: Ubuntu Latest
- **Timeout**: 60 minutes
- **Environment**: `PROPTEST_CASES: 1000`
- **Steps**:
  1. Checkout code
  2. Install Rust toolchain (stable) with rustfmt and clippy
  3. Cache cargo registry, index, and build
  4. Run property-based tests: `cargo test --lib property_tests -- --nocapture`
  5. Verify minimum iterations (continue on error)

#### Job 4: `benchmarks`
- **Runs on**: Ubuntu Latest
- **Timeout**: 60 minutes
- **Steps**:
  1. Checkout code
  2. Install Rust toolchain (stable) with rustfmt and clippy
  3. Cache cargo registry, index, and build
  4. Build benchmarks: `cargo bench --no-run`
  5. Run benchmarks: `cargo bench --bench '*'` (continue on error)
  6. Check for regressions (continue on error)

#### Job 5: `test-results`
- **Depends on**: All test jobs
- **Runs on**: Ubuntu Latest
- **Condition**: Always (even if previous jobs fail)
- **Steps**:
  1. Checkout code
  2. Install Rust toolchain (stable)
  3. Cache cargo registry, index, and build
  4. Run all tests: `cargo test --all-features`
  5. Generate test report (markdown)
  6. Upload test report as artifact
  7. Comment PR with test results (if PR event)
  8. Fail if any test job failed

**Coverage Reporting**:
- Tool: `cargo-tarpaulin`
- Format: Cobertura XML
- Upload: Codecov
- Flags: `unittests` (unit tests), `integration` (integration tests)

**Test Report**:
- Format: Markdown
- Includes: Summary of all test types
- Artifact: `test-report.md`
- Retention: 30 days

### 4. `.github/workflows/structure-validation.yml` - Structure Validation

**Purpose**: Workspace structure and documentation validation

**File Location**: `automation/.github/workflows/structure-validation.yml`

**Triggers**:
- Push to `main` or `develop`
- Pull requests to `main` or `develop`

**Jobs**:

#### Job: `structure-validation`
- **Runs on**: Ubuntu Latest
- **Steps**:
  1. Checkout code
  2. Install Rust toolchain (stable)
  3. Cache cargo registry
  4. Cache cargo index
  5. Cache cargo build
  6. Run structure validation: `cargo test --lib infrastructure::structure_validation -- --nocapture`
  7. Generate validation report (if always)
  8. Comment on PR (if PR event)

**Validation Checks**:
- Workspace structure validation
- Test file location validation (no tests in `src/`)
- Documentation presence validation
- Import path correctness validation

**PR Commenting**:
- Posts validation results as a comment on pull requests
- Indicates pass/fail status

## Configuration Files

### `rustfmt.toml` - Rust Formatting Configuration

**Location**: `automation/rustfmt.toml`

**Purpose**: Defines code formatting standards

**Key Settings**:
- Edition: 2021
- Max width: 100 characters
- Indent style: Spaces (4 spaces)
- Comment width: 80 characters
- Normalize imports: true
- Reorder imports: true

### `config/clippy.toml` - Clippy Linting Configuration

**Location**: `automation/config/clippy.toml`

**Purpose**: Defines linting rules and exceptions

**Key Settings**:
- Deny all warnings: `-D warnings`
- Allow specific patterns where justified
- Configure lint levels for specific rules

## Caching Strategy

### Cache Keys

All workflows use consistent cache keys based on `Cargo.lock`:

```yaml
key: ${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}
restore-keys: |
  ${{ runner.os }}-cargo-
```

### Cache Paths

1. **Cargo Registry**: `~/.cargo/registry`
   - Caches downloaded crates
   - Shared across all workflows

2. **Cargo Git**: `~/.cargo/git`
   - Caches git dependencies
   - Shared across all workflows

3. **Build Target**: `target/`
   - Caches compiled artifacts
   - Specific to each runner OS

### Cache Invalidation

Caches are automatically invalidated when:
- `Cargo.lock` changes (dependency updates)
- Runner OS changes (different platform)
- Cache expires (GitHub default: 7 days)

## Multi-Platform Support

### Supported Platforms

1. **Ubuntu Latest** (Linux x86_64)
   - Primary development platform
   - Used for all quality checks
   - Used for coverage reporting

2. **macOS Latest** (macOS x86_64 and ARM64)
   - Tests macOS compatibility
   - Verifies cross-platform builds

3. **Windows Latest** (Windows x86_64)
   - Tests Windows compatibility
   - Verifies cross-platform builds

### Platform-Specific Considerations

- All platforms must pass all checks
- Build artifacts are uploaded per platform
- Tests run identically on all platforms
- No platform-specific code paths in CI

## Artifact Management

### Uploaded Artifacts

1. **Binaries**
   - Name: `binaries-${{ matrix.os }}`
   - Path: `target/release/`
   - Retention: 30 days
   - Uploaded from: `build-and-test` job

2. **Test Report**
   - Name: `test-report`
   - Path: `automation/test-report.md`
   - Retention: 30 days
   - Uploaded from: `test-results` job

3. **Coverage Reports**
   - Uploaded to Codecov
   - Flags: `unittests`, `integration`
   - Retention: Codecov default

## PR Integration

### PR Commenting

The following workflows comment on pull requests:

1. **Quality Checks**: Posts formatting, linting, compilation, and security results
2. **Test Automation**: Posts unit, integration, property-based, and benchmark results
3. **Structure Validation**: Posts structure validation results

### PR Blocking

Pull requests are blocked if:
- Quality checks fail (formatting, linting, compilation, security)
- Any test type fails (unit, integration, property-based)
- Structure validation fails

## Performance Optimization

### Build Time Optimization

1. **Aggressive Caching**: Minimizes recompilation
2. **Parallel Jobs**: Runs independent jobs in parallel
3. **Dependency Caching**: Caches downloaded crates
4. **Incremental Compilation**: Leverages Rust's incremental compilation

### Typical Build Times

- Quality checks: 5-10 minutes
- Build and test (single platform): 10-15 minutes
- Build and test (all platforms): 15-20 minutes
- Full test automation: 20-30 minutes

## Troubleshooting

### Common Issues

1. **Cache Miss**: First run or after `Cargo.lock` changes
   - Solution: Cache will be rebuilt automatically
   - Subsequent runs will be faster

2. **Platform-Specific Failures**: Code fails on specific platform
   - Solution: Fix platform-specific issues
   - Test locally on affected platform

3. **Timeout**: Job exceeds timeout limit
   - Solution: Optimize code or increase timeout
   - Check for infinite loops or performance issues

4. **Artifact Upload Failure**: Artifacts fail to upload
   - Solution: Check artifact path and size
   - Ensure sufficient disk space

## Maintenance

### Regular Maintenance Tasks

1. **Update Rust Toolchain**: Monthly
   - Update `dtolnay/rust-toolchain@stable` to latest stable
   - Test for compatibility issues

2. **Update Actions**: Quarterly
   - Update GitHub Actions to latest versions
   - Review breaking changes

3. **Review Caching**: Quarterly
   - Monitor cache hit rates
   - Optimize cache keys if needed

4. **Monitor Performance**: Monthly
   - Track build times
   - Identify performance regressions

## References

- [GitHub Actions Documentation](https://docs.github.com/en/actions)
- [Rust Toolchain Documentation](https://rust-lang.github.io/rustup/)
- [Cargo Documentation](https://doc.rust-lang.org/cargo/)
- [Clippy Documentation](https://doc.rust-lang.org/clippy/)
- [Rustfmt Documentation](https://rust-lang.github.io/rustfmt/)
- [Codecov Documentation](https://docs.codecov.io/)

