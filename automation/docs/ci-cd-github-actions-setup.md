# GitHub Actions CI/CD Setup Guide

## Overview

This guide explains the GitHub Actions workflow configuration for the automation project. The CI/CD pipeline enforces code quality standards, runs tests, and validates project structure on every push and pull request.

## Workflow Files

### Primary Workflow: build-baseline.yml

**Location**: `.github/workflows/build-baseline.yml`

**Purpose**: Main CI pipeline that runs on every push and pull request

**Triggers**:
- Push to `main` or `develop` branches
- Pull requests to `main` or `develop` branches

## Workflow Structure

### 1. Checkout Code

```yaml
- name: Checkout code
  uses: actions/checkout@v3
```

Checks out the repository code for the workflow to process.

### 2. Install Rust Toolchain

```yaml
- name: Install Rust 1.75.0
  uses: actions-rs/toolchain@v1
  with:
    profile: minimal
    toolchain: 1.75.0
    override: true
    components: rustfmt, clippy
```

Installs the Rust toolchain with required components:
- **rustfmt**: Code formatter
- **clippy**: Linter for catching common mistakes

### 3. Caching Strategy

The workflow uses three levels of caching to improve build performance:

#### Cargo Registry Cache

```yaml
- name: Cache cargo registry
  uses: actions/cache@v3
  with:
    path: ~/.cargo/registry
    key: ${{ runner.os }}-cargo-registry-${{ hashFiles('**/Cargo.lock') }}
    restore-keys: |
      ${{ runner.os }}-cargo-registry-
```

Caches the cargo registry to avoid re-downloading dependencies.

#### Cargo Index Cache

```yaml
- name: Cache cargo index
  uses: actions/cache@v3
  with:
    path: ~/.cargo/git
    key: ${{ runner.os }}-cargo-index-${{ hashFiles('**/Cargo.lock') }}
    restore-keys: |
      ${{ runner.os }}-cargo-index-
```

Caches the cargo git index for faster dependency resolution.

#### Target Directory Cache

```yaml
- name: Cache target directory
  uses: actions/cache@v3
  with:
    path: automation/target
    key: ${{ runner.os }}-target-${{ hashFiles('automation/Cargo.lock') }}
    restore-keys: |
      ${{ runner.os }}-target-
```

Caches compiled artifacts to avoid recompiling unchanged code.

### 4. Quality Checks

#### Build with Zero Warnings

```yaml
- name: Build with zero warnings
  run: |
    cd automation
    RUSTFLAGS="-D warnings" cargo build --timings
```

Builds the project with all warnings treated as errors.

#### Clippy Linting

```yaml
- name: Run clippy with zero warnings
  run: |
    cd automation
    RUSTFLAGS="-D warnings" cargo clippy --all-targets --all-features
```

Runs clippy linter on all targets with warnings treated as errors.

#### Security Audit

```yaml
- name: Run security audit
  run: |
    cd automation
    cargo audit
```

Scans dependencies for known security vulnerabilities.

#### Structure Validation

```yaml
- name: Validate project structure
  run: |
    bash automation/scripts/validate-structure.sh
```

Validates workspace structure, test file locations, and documentation presence.

### 5. Build Report Generation

```yaml
- name: Generate build report
  run: |
    cd automation
    cargo run --bin wst -- build --report
```

Generates a detailed build report with timing information.

### 6. Build Time Threshold Check

```yaml
- name: Check build time threshold
  run: |
    cd automation
    cargo run --bin wst -- build --check-threshold 120
```

Verifies that build time doesn't exceed 120 seconds.

## Multi-Platform Support

The workflow can be extended to support multiple platforms using a matrix strategy:

```yaml
strategy:
  matrix:
    os: [ubuntu-latest, macos-latest, windows-latest]
    rust: [stable]
```

This would run the entire workflow on Linux, macOS, and Windows.

## Environment Variables

### CARGO_TERM_COLOR

```yaml
env:
  CARGO_TERM_COLOR: always
```

Enables colored output from cargo commands for better readability.

## Performance Optimization

### Caching Impact

The caching strategy significantly improves CI performance:

- **First run**: ~5-10 minutes (full build)
- **Subsequent runs**: ~2-3 minutes (with cache)
- **Cache hit rate**: ~80-90% for unchanged dependencies

### Parallel Execution

Cargo automatically parallelizes compilation across available CPU cores. The workflow runs on GitHub-hosted runners with:
- **Linux**: 2 CPU cores
- **macOS**: 3 CPU cores
- **Windows**: 2 CPU cores

## Customization

### Adding New Steps

To add a new quality check step:

```yaml
- name: Your Check Name
  run: |
    cd automation
    your-command-here
  env:
    CARGO_TERM_COLOR: always
```

### Modifying Triggers

To change when the workflow runs, modify the `on` section:

```yaml
on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main, develop ]
  schedule:
    - cron: '0 0 * * *'  # Daily at midnight
```

### Adjusting Rust Version

To use a different Rust version:

```yaml
- name: Install Rust
  uses: actions-rs/toolchain@v1
  with:
    toolchain: 1.76.0  # Change version here
```

## Troubleshooting

### Cache Not Working

If the cache isn't being used:

1. Check that `Cargo.lock` hasn't changed
2. Verify the cache key matches the current environment
3. Clear the cache in GitHub Actions settings if needed

### Build Timeout

If the build times out:

1. Check for long-running tests
2. Consider splitting tests into separate jobs
3. Increase the timeout in GitHub Actions settings

### Dependency Issues

If dependencies fail to download:

1. Check network connectivity
2. Verify dependency versions in `Cargo.toml`
3. Run `cargo update` locally and commit `Cargo.lock`

## Related Documentation

- [Quality Standards](./ci-cd-quality-standards.md)
- [Test Execution](./ci-cd-test-execution.md)
- [Structure Validation](./ci-cd-structure-validation.md)
- [Troubleshooting](./ci-cd-troubleshooting.md)
