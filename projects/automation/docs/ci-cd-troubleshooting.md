# CI/CD Troubleshooting Guide

## Overview

This guide helps you troubleshoot common CI/CD failures and resolve issues quickly.

## Common CI Failures

### 1. Formatting Check Failed

**Error Message**:
```
error: code formatting check failed
```

**Cause**: Code doesn't match rustfmt standards

**Solution**:

```bash
cd automation
cargo fmt
git add .
git commit -m "Format code"
git push
```

**Prevention**: Run `cargo fmt` before pushing

**Local Check**:
```bash
cargo fmt --check
```

### 2. Linting Check Failed

**Error Message**:
```
error: clippy warnings detected
```

**Cause**: Code violates clippy linting rules

**Solution**:

1. Review the clippy output
2. Fix the underlying issue:
   ```bash
   cd automation
   cargo clippy -- -D warnings
   ```
3. Address each warning

**Common Clippy Warnings**:

| Warning | Fix |
|---------|-----|
| `too_many_arguments` | Refactor function to take fewer arguments |
| `cognitive_complexity` | Break function into smaller functions |
| `needless_borrow` | Remove unnecessary `&` |
| `clone_on_copy` | Use copy instead of clone |

**Suppressing Warnings**:

Only suppress when necessary with justification:

```rust
#[allow(clippy::too_many_arguments)]
// JUSTIFICATION: This function is part of the public API and requires all parameters
fn public_api_function(a: i32, b: i32, c: i32, d: i32, e: i32) {
    // Implementation
}
```

**Local Check**:
```bash
cargo clippy -- -D warnings
```

### 3. Compilation Failed

**Error Message**:
```
error: failed to compile
```

**Cause**: Code has compilation errors

**Solution**:

1. Review the error message
2. Fix the compilation error:
   ```bash
   cd automation
   cargo check --all-targets
   ```
3. Address each error

**Common Compilation Errors**:

| Error | Fix |
|-------|-----|
| `cannot find type` | Import the type or define it |
| `mismatched types` | Ensure types match |
| `borrow checker error` | Fix ownership/borrowing issues |
| `missing trait bound` | Add required trait bound |

**Local Check**:
```bash
cargo check --all-targets
```

### 4. Security Audit Failed

**Error Message**:
```
error: security vulnerabilities detected
```

**Cause**: Dependencies have known vulnerabilities

**Solution**:

1. Review the vulnerability report:
   ```bash
   cd automation
   cargo audit
   ```
2. Update vulnerable dependencies:
   ```bash
   cargo update
   ```
3. If update not available, consider alternatives

**Checking Specific Crate**:
```bash
cargo audit --deny warnings
```

**Local Check**:
```bash
cargo audit
```

### 5. Tests Failed

**Error Message**:
```
error: test failed
```

**Cause**: One or more tests failed

**Solution**:

1. Review the test output
2. Reproduce locally:
   ```bash
   cd automation
   cargo test --all
   ```
3. Fix the failing test or code

**Running Specific Test**:
```bash
cargo test test_name
```

**Running with Output**:
```bash
cargo test --all -- --nocapture
```

**Debugging Flaky Tests**:
```bash
# Run test multiple times
for i in {1..10}; do cargo test test_name || break; done
```

**Local Check**:
```bash
cargo test --all
```

### 6. Structure Validation Failed

**Error Message**:
```
error: structure validation failed
```

**Cause**: Project structure doesn't meet standards

**Solution**:

1. Review the validation output:
   ```bash
   bash automation/scripts/validate-structure.sh
   ```
2. Fix the structure issues:
   - Create missing directories
   - Move files to correct locations
   - Add missing documentation

**Common Structure Issues**:

| Issue | Fix |
|-------|-----|
| Missing `docs/` directory | `mkdir -p automation/docs` |
| Test files in `src/` | Move to `tests/` or use `#[cfg(test)]` |
| Missing `README.md` | Create `README.md` at project root |
| Missing doc comments | Add `///` comments to public items |

**Local Check**:
```bash
bash automation/scripts/validate-structure.sh
```

## Debugging CI Failures

### 1. Run Checks Locally

Before pushing, run all checks locally:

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

# Tests
cargo test --all

# Structure validation
bash ../scripts/validate-structure.sh
```

### 2. Check CI Logs

If a check passes locally but fails in CI:

1. Review the CI logs in GitHub Actions
2. Look for environment-specific issues
3. Check for platform-specific problems (Linux vs macOS vs Windows)

### 3. Reproduce CI Environment Locally

To reproduce the CI environment:

```bash
# Use same Rust version as CI
rustup install 1.75.0
rustup default 1.75.0

# Run checks
cd automation
cargo fmt --check
cargo clippy -- -D warnings
cargo check --all-targets
cargo audit
cargo test --all
```

### 4. Check Dependencies

If tests fail due to dependency issues:

```bash
# Update dependencies
cargo update

# Clean build
cargo clean
cargo build

# Run tests
cargo test --all
```

## Performance Issues

### Build Takes Too Long

**Symptoms**: Build times exceed 120 seconds

**Solutions**:

1. **Check for long-running tests**:
   ```bash
   cargo test --all -- --test-threads=1 --nocapture
   ```

2. **Profile the build**:
   ```bash
   cargo build --timings
   ```

3. **Optimize dependencies**:
   - Remove unused dependencies
   - Use lighter alternatives
   - Enable LTO in release builds

### Cache Not Working

**Symptoms**: Build times don't improve on subsequent runs

**Solutions**:

1. **Check cache key**:
   - Verify `Cargo.lock` hasn't changed
   - Check GitHub Actions cache settings

2. **Clear cache**:
   - Go to GitHub Actions settings
   - Clear the cache
   - Re-run the workflow

3. **Verify cache paths**:
   - Check that cache paths match the workflow

## Platform-Specific Issues

### Linux Issues

**Common Problems**:
- Missing system dependencies
- File permission issues
- Path separator issues

**Solutions**:
```bash
# Install system dependencies
sudo apt-get install build-essential

# Fix file permissions
chmod +x automation/scripts/validate-structure.sh
```

### macOS Issues

**Common Problems**:
- Xcode command line tools not installed
- Different behavior for some commands

**Solutions**:
```bash
# Install Xcode command line tools
xcode-select --install
```

### Windows Issues

**Common Problems**:
- Path separator differences
- Line ending differences (CRLF vs LF)
- Missing build tools

**Solutions**:
```bash
# Configure git to handle line endings
git config core.autocrlf true

# Install build tools
# Download from https://visualstudio.microsoft.com/downloads/
```

## Flaky Tests

### Identifying Flaky Tests

```bash
# Run test multiple times
for i in {1..10}; do
  echo "Run $i"
  cargo test test_name || break
done
```

### Fixing Flaky Tests

1. **Timing issues**: Add explicit waits or use `std::thread::sleep`
2. **Randomness**: Use deterministic test data
3. **External dependencies**: Mock external services
4. **Concurrency**: Use proper synchronization primitives

### Quarantining Flaky Tests

If a test is flaky and needs to be fixed later:

```rust
#[test]
#[ignore = "QUARANTINE: Timing issue - Fix by 2025-02-15"]
fn test_flaky() {
    // Test code
}
```

## Getting Help

### Check Documentation

- [GitHub Actions Setup](./ci-cd-github-actions-setup.md)
- [Quality Standards](./ci-cd-quality-standards.md)
- [Test Execution](./ci-cd-test-execution.md)
- [Structure Validation](./ci-cd-structure-validation.md)

### Common Commands

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt --check

# Run linter
cargo clippy -- -D warnings

# Check compilation
cargo check --all-targets

# Run security audit
cargo audit

# Run all tests
cargo test --all

# Run specific test
cargo test test_name

# Run with output
cargo test --all -- --nocapture

# Validate structure
bash automation/scripts/validate-structure.sh

# Clean build
cargo clean
cargo build
```

### Useful Environment Variables

```bash
# Verbose output
RUST_BACKTRACE=1 cargo test

# Specific number of test threads
RUST_TEST_THREADS=1 cargo test

# Proptest configuration
PROPTEST_CASES=1000 cargo test prop_

# Proptest seed for reproducibility
PROPTEST_RNG_SEED=12345 cargo test prop_
```

## Reporting Issues

If you encounter a CI issue that you can't resolve:

1. **Document the issue**:
   - Error message
   - Steps to reproduce
   - Environment (OS, Rust version)

2. **Create an issue** on GitHub with:
   - Title: Clear description of the problem
   - Description: Detailed explanation
   - Logs: CI logs or local reproduction

3. **Include relevant information**:
   - Rust version: `rustc --version`
   - Cargo version: `cargo --version`
   - OS: `uname -a` (Linux/macOS) or `systeminfo` (Windows)

## Related Documentation

- [GitHub Actions Setup](./ci-cd-github-actions-setup.md)
- [Quality Standards](./ci-cd-quality-standards.md)
- [Test Execution](./ci-cd-test-execution.md)
- [Structure Validation](./ci-cd-structure-validation.md)
