# Rust (Cargo) Test Framework Guide

**⚠️ AI Agent Use Only**: This guide is designed for AI agents implementing test quarantine and filtering mechanisms.

## Overview

This guide documents how to implement test skipping, filtering, and quarantine mechanisms for Rust projects using Cargo's built-in test framework.

## Test Skipping Mechanisms

### 1. Built-in `#[ignore]` Attribute

The simplest way to skip a test without modifying test logic:

```rust
#[test]
#[ignore]
fn test_expensive_operation() {
    // This test is skipped by default
}
```

**Pros**:
- Built into Rust, no dependencies
- Clear intent in code
- Easy to understand

**Cons**:
- Requires modifying test file
- Not suitable for quarantine (we want to avoid file modifications)
- Permanent unless manually removed

**Use Case**: Not recommended for quarantine system (violates "don't modify test files" rule)

### 2. Environment Variable Filtering

Skip tests based on environment variables without modifying test files:

```rust
// In test setup or test harness
#[cfg(test)]
mod tests {
    use std::env;

    fn should_skip_test(test_name: &str) -> bool {
        if let Ok(skip_tests) = env::var("QUARANTINE_SKIP_TESTS") {
            skip_tests.split(',').any(|t| t.trim() == test_name)
        } else {
            false
        }
    }

    #[test]
    fn test_example() {
        if should_skip_test("test_example") {
            return; // Skip this test
        }
        // Test logic here
    }
}
```

**Pros**:
- No test file modifications
- Dynamic at runtime
- Can skip multiple tests with single env var

**Cons**:
- Requires test harness setup
- Adds boilerplate to each test
- Not ideal for large test suites

**Use Case**: Small test suites or specific tests

### 3. Custom Test Harness (Recommended for Quarantine)

Create a custom test harness that filters tests based on the quarantine registry:

```rust
// tests/quarantine_harness.rs
use std::env;
use std::fs;
use std::path::Path;

fn load_quarantine_registry() -> Vec<String> {
    let registry_path = ".kiro/test-quarantine-registry.yaml";
    
    if !Path::new(registry_path).exists() {
        return Vec::new();
    }
    
    match fs::read_to_string(registry_path) {
        Ok(content) => {
            // Parse YAML and extract test locations
            // This is a simplified example
            content
                .lines()
                .filter(|line| line.contains("test_location:"))
                .filter_map(|line| {
                    line.split("test_location: \"")
                        .nth(1)
                        .and_then(|s| s.split('"').next())
                        .map(|s| s.to_string())
                })
                .collect()
        }
        Err(_) => Vec::new(),
    }
}

fn is_test_quarantined(test_name: &str) -> bool {
    let quarantined = load_quarantine_registry();
    quarantined.iter().any(|q| q.contains(test_name))
}

#[test]
fn test_example() {
    if is_test_quarantined("test_example") {
        return; // Skip quarantined test
    }
    // Test logic here
}
```

**Pros**:
- No test file modifications
- Reads from quarantine registry directly
- Centralized control
- Scales to large test suites

**Cons**:
- Requires YAML parsing
- More complex setup
- Needs registry file to exist

**Use Case**: Recommended for quarantine system

### 4. Conditional Compilation

Skip tests based on feature flags:

```rust
#[test]
#[cfg(not(feature = "skip_slow_tests"))]
fn test_slow_operation() {
    // This test is skipped when skip_slow_tests feature is enabled
}
```

**Pros**:
- Compile-time filtering
- No runtime overhead
- Clear intent

**Cons**:
- Requires recompilation
- Not dynamic
- Not suitable for quarantine

**Use Case**: Feature-based test organization

## Differentiating Assertion Failures vs Structural Errors

### Assertion Failure

Test reaches assertions but condition fails:

```
thread 'test_user_creation' panicked at 'assertion failed: `(left == right)`
  left: `"Jane"`,
 right: `"John"'
```

**Indicators**:
- Test output shows `assertion failed`
- Test reached the assertion line
- Values are shown in comparison
- Stack trace shows assertion location

**Action**: Fix the code or test logic

### Structural Error

Test fails before reaching assertions:

```
error[E0433]: cannot find function `create_user` in this scope
   --> src/tests.rs:10:5
    |
10  |     let user = create_user("john@example.com");
    |               ^^^^^^^^^^^ not found in this scope
```

**Indicators**:
- Compilation error or import error
- Test doesn't execute
- Error in test setup/teardown
- Missing dependency or mock
- Timeout or panic in test infrastructure

**Common Structural Errors**:

1. **API Change**:
   ```
   error[E0308]: mismatched types
   expected `String`, found `&str`
   ```

2. **Missing Mock**:
   ```
   thread 'test_with_db' panicked at 'Database connection failed'
   ```

3. **Timeout**:
   ```
   thread 'test_async_operation' panicked at 'test timed out after 30s'
   ```

4. **Race Condition**:
   ```
   thread 'test_concurrent' panicked at 'assertion failed: state == expected'
   (intermittent failures)
   ```

## Test Filtering in Cargo

### Run Specific Tests

```bash
# Run tests matching a pattern
cargo test test_user_creation

# Run tests in a specific module
cargo test --lib infrastructure::generation

# Run a single test
cargo test --lib infrastructure::generation::tests::test_template_rendering -- --exact
```

### Run with Ignored Tests

```bash
# Run only ignored tests
cargo test -- --ignored

# Run all tests including ignored
cargo test -- --include-ignored
```

### Filter by Test Name Pattern

```bash
# Run tests matching pattern
cargo test user

# Run tests NOT matching pattern
cargo test -- --skip user
```

### Run with Custom Environment

```bash
# Skip tests based on environment variable
QUARANTINE_SKIP_TESTS="test_user_creation,test_order_processing" cargo test

# Run full test suite including quarantined
INCLUDE_QUARANTINED=1 cargo test
```

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      
      # Default test run (skip quarantined tests)
      - name: Run tests (skip quarantined)
        run: |
          # Load quarantine registry and set env var
          if [ -f .kiro/test-quarantine-registry.yaml ]; then
            SKIP_TESTS=$(grep "test_location:" .kiro/test-quarantine-registry.yaml | \
              sed 's/.*test_location: "\(.*\)".*/\1/' | tr '\n' ',')
            export QUARANTINE_SKIP_TESTS="$SKIP_TESTS"
          fi
          cargo test
      
      # Full test run (include quarantined tests)
      - name: Run full test suite (include quarantined)
        if: github.ref == 'refs/heads/main'
        run: cargo test -- --include-ignored
```

### Local Test Execution

```bash
# Default run (skip quarantined)
cargo test

# Full run (include quarantined)
cargo test -- --include-ignored

# Run with verbose output
cargo test -- --nocapture

# Run with specific number of threads
cargo test -- --test-threads=1
```

## Test Organization Best Practices

### Module-Based Organization

```rust
// src/lib.rs
pub mod user;
pub mod order;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_library_integration() {
        // Integration tests
    }
}

// src/user.rs
pub struct User { /* ... */ }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_creation() {
        // Unit tests
    }
}
```

### Integration Tests

```rust
// tests/integration_test.rs
use workspace_tools::user::User;

#[test]
fn test_user_workflow() {
    // Integration test
}
```

### Test Fixtures

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> TestContext {
        // Setup test fixtures
    }

    fn teardown(ctx: TestContext) {
        // Cleanup
    }

    #[test]
    fn test_with_fixtures() {
        let ctx = setup();
        // Test logic
        teardown(ctx);
    }
}
```

## Handling Async Tests

### Tokio Runtime

```rust
#[tokio::test]
async fn test_async_operation() {
    let result = async_function().await;
    assert_eq!(result, expected);
}
```

### Timeout Handling

```rust
#[tokio::test]
async fn test_with_timeout() {
    let result = tokio::time::timeout(
        Duration::from_secs(5),
        async_operation()
    ).await;
    
    assert!(result.is_ok());
}
```

### Quarantining Async Tests

```rust
#[tokio::test]
async fn test_async_operation() {
    if is_test_quarantined("test_async_operation") {
        return; // Skip quarantined test
    }
    
    let result = async_function().await;
    assert_eq!(result, expected);
}
```

## Debugging Test Failures

### Verbose Output

```bash
# Show println! output
cargo test -- --nocapture

# Show test names as they run
cargo test -- --nocapture --test-threads=1
```

### Backtrace

```bash
# Show full backtrace
RUST_BACKTRACE=1 cargo test

# Show full backtrace with more details
RUST_BACKTRACE=full cargo test
```

### Logging

```rust
#[test]
fn test_with_logging() {
    env_logger::builder().is_test(true).try_init().ok();
    
    log::info!("Test starting");
    // Test logic
    log::info!("Test complete");
}
```

## Common Issues and Solutions

### Issue: Test Hangs

**Cause**: Deadlock or infinite loop in test

**Solution**:
```bash
# Run with timeout
timeout 30 cargo test test_name

# Run with single thread to isolate
cargo test test_name -- --test-threads=1
```

### Issue: Flaky Tests

**Cause**: Race condition or timing dependency

**Solution**:
```rust
#[test]
fn test_flaky() {
    // Add synchronization
    let barrier = Arc::new(Barrier::new(2));
    
    // Or increase timeout
    std::thread::sleep(Duration::from_millis(100));
}
```

### Issue: Test Pollution

**Cause**: Tests affecting each other through shared state

**Solution**:
```rust
#[test]
fn test_isolated() {
    // Use thread-local storage
    thread_local! {
        static STATE: RefCell<State> = RefCell::new(State::new());
    }
    
    // Or use separate processes
    // Or reset state in setup/teardown
}
```

## Quick Reference

| Task | Command |
|------|---------|
| Run all tests | `cargo test` |
| Run specific test | `cargo test test_name -- --exact` |
| Run with ignored | `cargo test -- --include-ignored` |
| Run single-threaded | `cargo test -- --test-threads=1` |
| Show output | `cargo test -- --nocapture` |
| Run with backtrace | `RUST_BACKTRACE=1 cargo test` |
| Skip tests by pattern | `cargo test -- --skip pattern` |
| Run integration tests | `cargo test --test '*'` |
