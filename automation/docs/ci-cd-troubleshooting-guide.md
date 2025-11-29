# CI/CD Troubleshooting Guide

## Quick Reference

| Issue | Cause | Solution |
|-------|-------|----------|
| Format check fails | Code not formatted | `cargo fmt --all` |
| Linting fails | Code quality issues | `cargo clippy --fix` or fix manually |
| Compilation fails | Type/syntax errors | Fix errors reported by cargo |
| Security audit fails | Vulnerable dependencies | Update dependencies or suppress |
| Tests fail | Logic errors | Run `cargo test` locally to debug |
| Property tests fail | Property violation | Check failing example, fix code |
| Benchmarks regress | Performance degradation | Investigate and optimize |
| Caching not working | Cache invalidation | Check `Cargo.lock` changes |
| Multi-platform fails | Platform-specific issue | Test on specific platform |

## Detailed Troubleshooting

### Format Check Failures

#### Error Message
```
error: code is not formatted
```

#### Root Causes
- Code doesn't match Rust formatting standards
- `rustfmt.toml` configuration changed
- Rust version updated

#### Solutions

**Option 1: Auto-fix (Recommended)**
```bash
cargo fmt --all
git add .
git commit -m "Format code"
git push
```

**Option 2: Check without fixing**
```bash
cargo fmt --all -- --check
```

**Option 3: Format specific file**
```bash
cargo fmt -- src/main.rs
```

#### Prevention
- Run `cargo fmt --all` before committing
- Enable format-on-save in your editor
- Use pre-commit hooks to auto-format

### Linting Failures

#### Error Message
```
error: warning: ... (warnings treated as errors)
```

#### Root Causes
- Code has clippy warnings
- New clippy rules in updated Rust version
- `clippy.toml` configuration changed

#### Solutions

**Option 1: Auto-fix (Recommended)**
```bash
cargo clippy --fix --all-targets --all-features
git add .
git commit -m "Fix clippy warnings"
git push
```

**Option 2: Review warnings**
```bash
cargo clippy --all-targets --all-features
```

**Option 3: Suppress specific warning**
```rust
#[allow(clippy::specific_warning)]
fn my_function() {
    // code
}
```

#### Common Warnings

| Warning | Meaning | Fix |
|---------|---------|-----|
| `unused_variables` | Variable declared but not used | Remove or prefix with `_` |
| `dead_code` | Code never called | Remove or add `#[allow(dead_code)]` |
| `needless_borrow` | Unnecessary borrow | Remove `&` |
| `clone_on_copy` | Cloning copyable type | Use copy instead of clone |
| `match_like_matches_macro` | Use `matches!` macro | Replace with `matches!` |

#### Prevention
- Run `cargo clippy` before committing
- Review clippy suggestions regularly
- Keep Rust toolchain updated

### Compilation Failures

#### Error Message
```
error[E0425]: cannot find value `x` in this scope
error[E0308]: mismatched types
```

#### Root Causes
- Syntax errors
- Type mismatches
- Missing imports
- Undefined variables

#### Solutions

**Step 1: Read error message carefully**
```bash
cargo check --all-features
```

**Step 2: Identify the issue**
- Line number and column
- Error code (E0425, E0308, etc.)
- Suggested fix

**Step 3: Fix the issue**
- Add missing import
- Fix type mismatch
- Define missing variable

**Step 4: Verify fix**
```bash
cargo check --all-features
```

#### Common Errors

| Error | Cause | Fix |
|-------|-------|-----|
| E0425 | Undefined variable | Define variable or add import |
| E0308 | Type mismatch | Convert type or fix assignment |
| E0382 | Borrow checker error | Review ownership/borrowing |
| E0433 | Unresolved import | Add dependency or fix path |
| E0599 | Method not found | Check type or add trait import |

#### Prevention
- Use IDE with Rust analyzer for real-time checking
- Run `cargo check` frequently
- Review compiler suggestions

### Security Audit Failures

#### Error Message
```
error: X vulnerabilities found
```

#### Root Causes
- Dependency has known vulnerability
- Outdated dependency version
- Transitive dependency vulnerability

#### Solutions

**Option 1: Update dependency (Recommended)**
```bash
cargo update package_name
cargo audit
```

**Option 2: Update all dependencies**
```bash
cargo update
cargo audit
```

**Option 3: Suppress vulnerability (Temporary)**
```bash
# Create .cargo/audit.toml
[advisories]
ignore = ["RUSTSEC-2024-XXXXX"]
```

**Option 4: Remove dependency**
```bash
cargo remove package_name
```

#### Checking Vulnerabilities

```bash
# Check for vulnerabilities
cargo audit

# Check with detailed output
cargo audit --detailed

# Check specific package
cargo audit --package package_name
```

#### Prevention
- Run `cargo audit` regularly
- Keep dependencies updated
- Monitor security advisories
- Use `cargo-deny` for policy enforcement

### Test Failures

#### Error Message
```
test result: FAILED
thread 'test_name' panicked at 'assertion failed: ...'
```

#### Root Causes
- Logic error in code
- Test assertion incorrect
- Test setup incomplete
- External dependency issue

#### Solutions

**Step 1: Run tests locally**
```bash
cargo test --lib --all-features
```

**Step 2: Run specific test**
```bash
cargo test test_name -- --nocapture
```

**Step 3: Debug test**
```bash
# Run with backtrace
RUST_BACKTRACE=1 cargo test test_name -- --nocapture

# Run with logging
RUST_LOG=debug cargo test test_name -- --nocapture
```

**Step 4: Fix the issue**
- Review test assertion
- Check test setup
- Verify code logic
- Add debug output

#### Common Test Issues

| Issue | Cause | Fix |
|-------|-------|-----|
| Assertion fails | Expected != actual | Fix code or assertion |
| Panic | Unwrap on None/Err | Handle error properly |
| Timeout | Test takes too long | Optimize or increase timeout |
| Flaky test | Non-deterministic behavior | Add synchronization or fix race condition |
| Setup fails | Test environment issue | Fix setup or mock dependencies |

#### Prevention
- Write tests as you write code
- Run tests frequently
- Use descriptive assertion messages
- Mock external dependencies

### Property-Based Test Failures

#### Error Message
```
thread 'prop_test_name' panicked at 'assertion failed: ...'
[shrinking] Found failing example: ...
```

#### Root Causes
- Property doesn't hold for all inputs
- Edge case not handled
- Incorrect property definition
- Generator produces invalid inputs

#### Solutions

**Step 1: Understand the failing example**
```
[shrinking] Found failing example: Input { ... }
```

**Step 2: Reproduce locally**
```bash
cargo test prop_test_name -- --nocapture
```

**Step 3: Debug the failing case**
```rust
#[test]
fn debug_failing_case() {
    let input = Input { /* failing example */ };
    let result = function_under_test(input);
    assert!(result.is_ok());
}
```

**Step 4: Fix the issue**
- Handle edge case in code
- Adjust property definition
- Improve input generator
- Add validation

#### Common Property Issues

| Issue | Cause | Fix |
|-------|-------|-----|
| Property too strict | Property doesn't hold | Relax property or fix code |
| Generator invalid | Generator produces bad inputs | Constrain generator |
| Edge case missed | Didn't consider all cases | Add edge case handling |
| Flaky property | Non-deterministic behavior | Add synchronization |

#### Prevention
- Start with simple properties
- Test edge cases explicitly
- Use constrained generators
- Document property assumptions

### Benchmark Regressions

#### Warning Message
```
Benchmark X exceeded baseline by Y%
```

#### Root Causes
- Code optimization removed
- Algorithm changed
- Dependencies updated
- System load increased

#### Solutions

**Step 1: Identify regression**
```bash
cargo bench --bench benchmark_name
```

**Step 2: Compare with baseline**
```bash
# View baseline
cat target/criterion/baseline.json

# Compare current vs baseline
cargo bench --bench benchmark_name -- --verbose
```

**Step 3: Investigate cause**
- Review recent commits
- Check dependency updates
- Profile code with `cargo flamegraph`
- Measure on clean system

**Step 4: Fix regression**
- Optimize hot paths
- Revert problematic change
- Update baseline if acceptable

#### Profiling Tools

```bash
# Install flamegraph
cargo install flamegraph

# Generate flamegraph
cargo flamegraph --bench benchmark_name

# View results
open flamegraph.svg
```

#### Prevention
- Monitor benchmarks regularly
- Profile before optimizing
- Review performance-critical code
- Keep baseline updated

### Caching Issues

#### Problem: Cache not working
- Builds not faster on second run
- Cache size growing too large

#### Root Causes
- `Cargo.lock` changed (invalidates cache)
- Cache evicted (GitHub limit)
- Different runner OS
- Rust version changed

#### Solutions

**Check cache status**
```bash
# View cache size
du -sh ~/.cargo/registry ~/.cargo/git target/

# Check cache key
echo "${{ runner.os }}-cargo-${{ hashFiles('**/Cargo.lock') }}"
```

**Optimize cache**
```bash
# Clean cargo cache
cargo clean

# Remove old dependencies
cargo update

# Rebuild
cargo build
```

**Verify caching**
- First run: ~20 minutes
- Second run: ~14 minutes (30% faster)
- If not faster, check cache key

#### Prevention
- Monitor cache performance
- Keep `Cargo.lock` stable
- Update dependencies regularly
- Use consistent runner OS

### Multi-Platform Failures

#### Problem: Fails on macOS or Windows but not Linux

#### Root Causes
- Path separator differences
- Line ending differences
- Platform-specific code
- Dependency not available on platform

#### Solutions

**Step 1: Identify platform**
```bash
# Check OS
uname -s  # macOS/Linux
ver       # Windows
```

**Step 2: Test on platform**
- Use GitHub Actions to test
- Use Docker for Linux testing
- Use VM for macOS/Windows testing

**Step 3: Fix platform-specific issue**
```rust
#[cfg(target_os = "windows")]
fn platform_specific() {
    // Windows-specific code
}

#[cfg(target_os = "macos")]
fn platform_specific() {
    // macOS-specific code
}

#[cfg(target_os = "linux")]
fn platform_specific() {
    // Linux-specific code
}
```

**Step 4: Verify fix**
- Test on all platforms
- Use CI to validate

#### Common Platform Issues

| Issue | Cause | Fix |
|-------|-------|-----|
| Path separator | `\` vs `/` | Use `std::path::Path` |
| Line endings | `\r\n` vs `\n` | Use `\n` consistently |
| Dependency unavailable | Not compiled for platform | Use feature flags |
| Timing issues | Different CPU speed | Increase timeout |
| File permissions | Different permission model | Use platform-specific code |

#### Prevention
- Test on all platforms regularly
- Use cross-platform libraries
- Avoid platform-specific code
- Use CI for multi-platform testing

## Workflow Debugging

### Enable Debug Logging

**In workflow file**:
```yaml
- name: Run tests with debug logging
  run: cargo test --lib
  env:
    RUST_LOG: debug
    RUST_BACKTRACE: full
```

### View Workflow Logs

1. Go to GitHub Actions
2. Click on failed workflow run
3. Click on failed job
4. Expand step to see logs
5. Search for error message

### Re-run Failed Workflow

1. Go to GitHub Actions
2. Click on failed workflow run
3. Click "Re-run failed jobs"
4. Wait for workflow to complete

### Debug Locally

```bash
# Simulate CI environment
docker run --rm -it rust:latest bash

# Inside container
cd /workspace
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo check --all-features
cargo audit
cargo test --lib
cargo test --test '*'
```

## Performance Optimization

### Faster Builds

```bash
# Use incremental compilation
export CARGO_INCREMENTAL=1

# Use parallel compilation
export CARGO_BUILD_JOBS=4

# Use mold linker (Linux)
export RUSTFLAGS="-C link-arg=-fuse-ld=mold"
```

### Faster Tests

```bash
# Run tests in parallel
cargo test --lib -- --test-threads=4

# Skip doc tests
cargo test --lib --test '*'

# Run specific test
cargo test test_name
```

### Faster Benchmarks

```bash
# Compile only (don't run)
cargo bench --no-run

# Run specific benchmark
cargo bench benchmark_name
```

## Getting Help

### Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [Cargo Book](https://doc.rust-lang.org/cargo/)
- [Clippy Lints](https://rust-lang.github.io/rust-clippy/)
- [Error Codes](https://doc.rust-lang.org/error-index.html)

### Community

- [Rust Forum](https://users.rust-lang.org/)
- [Rust Discord](https://discord.gg/rust-lang)
- [Stack Overflow](https://stackoverflow.com/questions/tagged/rust)

### Internal Resources

- [Architecture Standards](../../.kiro/steering/architecture-standards.md)
- [Quality Standards](../../.kiro/steering/quality-standards.md)
- [Rust Code Quality](../../.kiro/steering/rust-code-quality.md)
- [Testing Best Practices](../../best-practices/testing/)
