# Rust Testing Strategies

Comprehensive guide to testing in Rust, covering unit tests, integration tests, property-based testing, snapshot testing, and async testing patterns.

## Overview

This guide provides practical testing strategies for Rust applications, with emphasis on CLI tools and production-quality code. Testing in Rust is powerful due to the language's type system and ownership model, which catch many bugs at compile time. This guide focuses on runtime testing strategies that complement Rust's compile-time guarantees.

## Testing Pyramid

The testing pyramid recommends the following distribution:

- **Unit Tests (70%)**: Fast, isolated tests of individual components
- **Integration Tests (20%)**: Tests of component interactions
- **End-to-End Tests (10%)**: Full system tests of critical paths

## Quick Navigation

### Core Testing Patterns

- [Unit Testing](./unit-testing.md) - Test organization, fixtures, and assertion patterns
- [Integration Testing](./integration-testing.md) - Integration test structure and ephemeral resources
- [Async Testing](./async-testing.md) - Testing async code with tokio
- [Test Fixtures](./test-fixtures.md) - Reusable test data and setup

### Advanced Testing

- [Property-Based Testing](./property-based-testing.md) - proptest and quickcheck with generators
- [Snapshot Testing](./snapshot-testing.md) - insta and snapbox for output verification
- [Dependency Isolation](./dependency-isolation.md) - Testing without mocks
- [CLI Testing](./cli-testing.md) - Testing command-line applications

### Organization and Best Practices

- [Test Organization](./test-organization.md) - Directory structure and naming conventions

## Key Concepts

### Test Attributes

- `#[test]` - Mark a function as a unit test
- `#[tokio::test]` - Mark an async function as a test
- `#[ignore]` - Skip a test
- `#[should_panic]` - Test that code panics
- `#[cfg(test)]` - Conditional compilation for tests

### Running Tests

```bash
# Run all tests
cargo test

# Run tests matching a pattern
cargo test test_name

# Run a specific test
cargo test --lib module::test_name

# Run integration tests
cargo test --test integration_test_name

# Run with output
cargo test -- --nocapture

# Run single-threaded
cargo test -- --test-threads=1

# Run with backtrace
RUST_BACKTRACE=1 cargo test
```

### Test Organization

Tests can be organized in two ways:

1. **Unit Tests**: In the same file as the code being tested, in a `#[cfg(test)]` module
2. **Integration Tests**: In the `tests/` directory at the crate root

## Testing Best Practices

### 1. Test One Thing Per Test

Each test should verify a single behavior or property. This makes tests easier to understand and maintain.

```rust
#[test]
fn test_user_creation() {
    let user = User::new("John", "john@example.com");
    assert_eq!(user.name, "John");
}

#[test]
fn test_user_email_validation() {
    let result = User::new("John", "invalid-email");
    assert!(result.is_err());
}
```

### 2. Use Descriptive Test Names

Test names should clearly describe what is being tested and what the expected behavior is.

```rust
// Good
#[test]
fn test_parse_valid_json_returns_object() { }

// Bad
#[test]
fn test_parse() { }
```

### 3. Follow the AAA Pattern

Arrange, Act, Assert - organize tests into three clear sections:

```rust
#[test]
fn test_user_creation() {
    // Arrange
    let name = "John";
    let email = "john@example.com";
    
    // Act
    let user = User::new(name, email);
    
    // Assert
    assert_eq!(user.name, name);
    assert_eq!(user.email, email);
}
```

### 4. Test Both Success and Failure Cases

Test the happy path and error conditions:

```rust
#[test]
fn test_valid_input() {
    let result = parse_number("42");
    assert_eq!(result, Ok(42));
}

#[test]
fn test_invalid_input() {
    let result = parse_number("not a number");
    assert!(result.is_err());
}
```

### 5. Keep Tests Independent

Tests should not depend on each other or share state. Each test should be runnable in any order.

```rust
// Good - each test is independent
#[test]
fn test_add() {
    assert_eq!(2 + 2, 4);
}

#[test]
fn test_subtract() {
    assert_eq!(4 - 2, 2);
}

// Bad - tests depend on shared state
static mut COUNTER: i32 = 0;

#[test]
fn test_increment() {
    unsafe { COUNTER += 1; }
}

#[test]
fn test_counter_value() {
    unsafe { assert_eq!(COUNTER, 1); }
}
```

## Common Testing Patterns

### Testing Error Handling

```rust
#[test]
fn test_error_handling() {
    let result = risky_operation();
    assert!(result.is_err());
    
    match result {
        Err(e) => assert_eq!(e.kind(), ErrorKind::NotFound),
        Ok(_) => panic!("Expected error"),
    }
}
```

### Testing with Fixtures

```rust
fn setup() -> TestContext {
    TestContext {
        db: create_test_db(),
        config: create_test_config(),
    }
}

#[test]
fn test_with_fixture() {
    let ctx = setup();
    // Use ctx in test
}
```

### Testing Async Code

```rust
#[tokio::test]
async fn test_async_operation() {
    let result = async_operation().await;
    assert_eq!(result, expected_value);
}
```

## Testing Tools and Crates

### Assertion Libraries

- `assert_matches` - Pattern matching assertions
- `pretty_assertions` - Colored diff output for assertions
- `approx` - Approximate floating-point comparisons

### Testing Utilities

- `tempfile` - Temporary files and directories
- `mockall` - Mock generation (when mocks are needed)
- `proptest` - Property-based testing
- `insta` - Snapshot testing
- `assert_cmd` - CLI testing

### Async Testing

- `tokio::test` - Async test runtime
- `tokio-test` - Utilities for testing async code

## Related Documentation

- [Unit Testing](./unit-testing.md) - Detailed unit testing guide
- [Integration Testing](./integration-testing.md) - Integration testing patterns
- [Property-Based Testing](./property-based-testing.md) - Advanced testing with properties
- [Async Testing](./async-testing.md) - Testing async code
- [CLI Testing](./cli-testing.md) - Testing command-line applications
- [Test Organization](./test-organization.md) - Project structure for tests

## Next Steps

1. Start with [Unit Testing](./unit-testing.md) for basic testing patterns
2. Learn [Integration Testing](./integration-testing.md) for component interactions
3. Explore [Property-Based Testing](./property-based-testing.md) for advanced testing
4. Review [CLI Testing](./cli-testing.md) for command-line applications
5. Check [Test Organization](./test-organization.md) for project structure

