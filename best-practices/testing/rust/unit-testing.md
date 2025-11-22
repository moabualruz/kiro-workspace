# Unit Testing in Rust

Comprehensive guide to writing unit tests in Rust, covering test organization, fixtures, and assertion patterns.

## Overview

Unit tests verify individual components in isolation. In Rust, unit tests are typically co-located with the code they test, using the `#[test]` attribute and `#[cfg(test)]` conditional compilation.

## Test Organization

### Co-located Tests

The idiomatic Rust approach is to place unit tests in the same file as the code being tested:

```rust
// src/calculator.rs

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 2), 4);
    }

    #[test]
    fn test_subtract() {
        assert_eq!(subtract(4, 2), 2);
    }
}
```

### Test Module Structure

For larger modules, organize tests into logical groups:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    mod addition {
        use super::*;

        #[test]
        fn test_positive_numbers() {
            assert_eq!(add(2, 3), 5);
        }

        #[test]
        fn test_negative_numbers() {
            assert_eq!(add(-2, -3), -5);
        }
    }

    mod subtraction {
        use super::*;

        #[test]
        fn test_positive_numbers() {
            assert_eq!(subtract(5, 3), 2);
        }

        #[test]
        fn test_negative_numbers() {
            assert_eq!(subtract(-5, -3), 2);
        }
    }
}
```

## Assertion Patterns

### Basic Assertions

```rust
#[test]
fn test_assertions() {
    // Assert true
    assert!(true);
    
    // Assert equal
    assert_eq!(2 + 2, 4);
    
    // Assert not equal
    assert_ne!(2 + 2, 5);
    
    // Assert with message
    assert_eq!(2 + 2, 4, "Addition failed");
}
```

### Option and Result Assertions

```rust
#[test]
fn test_option_assertions() {
    let value = Some(42);
    assert!(value.is_some());
    assert_eq!(value, Some(42));
    
    let none: Option<i32> = None;
    assert!(none.is_none());
}

#[test]
fn test_result_assertions() {
    let result: Result<i32, String> = Ok(42);
    assert!(result.is_ok());
    assert_eq!(result, Ok(42));
    
    let error: Result<i32, String> = Err("error".to_string());
    assert!(error.is_err());
}
```

### Collection Assertions

```rust
#[test]
fn test_collection_assertions() {
    let vec = vec![1, 2, 3];
    
    // Check length
    assert_eq!(vec.len(), 3);
    
    // Check contains
    assert!(vec.contains(&2));
    
    // Check empty
    let empty: Vec<i32> = vec![];
    assert!(empty.is_empty());
}
```

### String Assertions

```rust
#[test]
fn test_string_assertions() {
    let text = "Hello, World!";
    
    // Check equality
    assert_eq!(text, "Hello, World!");
    
    // Check contains
    assert!(text.contains("World"));
    
    // Check starts/ends with
    assert!(text.starts_with("Hello"));
    assert!(text.ends_with("!"));
}
```

## Test Fixtures

### Simple Fixtures

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn create_user() -> User {
        User {
            id: 1,
            name: "John".to_string(),
            email: "john@example.com".to_string(),
        }
    }

    #[test]
    fn test_user_creation() {
        let user = create_user();
        assert_eq!(user.name, "John");
    }
}
```

### Builder Pattern for Fixtures

```rust
#[cfg(test)]
mod tests {
    use super::*;

    struct UserBuilder {
        name: String,
        email: String,
    }

    impl UserBuilder {
        fn new() -> Self {
            UserBuilder {
                name: "John".to_string(),
                email: "john@example.com".to_string(),
            }
        }

        fn with_name(mut self, name: &str) -> Self {
            self.name = name.to_string();
            self
        }

        fn with_email(mut self, email: &str) -> Self {
            self.email = email.to_string();
            self
        }

        fn build(self) -> User {
            User {
                id: 1,
                name: self.name,
                email: self.email,
            }
        }
    }

    #[test]
    fn test_user_with_custom_name() {
        let user = UserBuilder::new()
            .with_name("Jane")
            .build();
        assert_eq!(user.name, "Jane");
    }
}
```

### Fixture Modules

For shared fixtures across multiple test files:

```rust
// tests/common/mod.rs

pub struct TestContext {
    pub db: TestDatabase,
    pub config: TestConfig,
}

impl TestContext {
    pub fn new() -> Self {
        TestContext {
            db: TestDatabase::new(),
            config: TestConfig::default(),
        }
    }
}

pub struct TestDatabase {
    // Test database implementation
}

impl TestDatabase {
    pub fn new() -> Self {
        TestDatabase {}
    }
}

pub struct TestConfig {
    // Test configuration
}

impl Default for TestConfig {
    fn default() -> Self {
        TestConfig {}
    }
}
```

## Testing Error Cases

### Testing Panics

```rust
#[test]
#[should_panic]
fn test_panic() {
    panic!("This test expects a panic");
}

#[test]
#[should_panic(expected = "index out of bounds")]
fn test_panic_with_message() {
    let vec = vec![1, 2, 3];
    let _ = vec[10]; // Panics with "index out of bounds"
}
```

### Testing Result Errors

```rust
#[test]
fn test_error_handling() {
    let result = parse_number("not a number");
    
    assert!(result.is_err());
    
    match result {
        Err(e) => assert_eq!(e.to_string(), "invalid number"),
        Ok(_) => panic!("Expected error"),
    }
}

#[test]
fn test_error_with_question_mark() -> Result<(), String> {
    let result = parse_number("42")?;
    assert_eq!(result, 42);
    Ok(())
}
```

## Running Tests

### Running All Tests

```bash
cargo test
```

### Running Specific Tests

```bash
# Run tests matching a pattern
cargo test test_add

# Run a specific test
cargo test --lib module::tests::test_add

# Run only unit tests
cargo test --lib

# Run only integration tests
cargo test --test '*'
```

### Test Output

```bash
# Show println! output
cargo test -- --nocapture

# Run single-threaded (useful for debugging)
cargo test -- --test-threads=1

# Show test names without running
cargo test -- --list
```

## Best Practices

### 1. Test Names Should Be Descriptive

```rust
// Good
#[test]
fn test_parse_valid_json_returns_object() { }

#[test]
fn test_parse_invalid_json_returns_error() { }

// Bad
#[test]
fn test_parse() { }

#[test]
fn test_json() { }
```

### 2. Follow AAA Pattern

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

### 3. Test Both Success and Failure

```rust
#[test]
fn test_valid_input() {
    let result = validate_email("john@example.com");
    assert!(result.is_ok());
}

#[test]
fn test_invalid_input() {
    let result = validate_email("invalid-email");
    assert!(result.is_err());
}
```

### 4. Keep Tests Independent

```rust
// Good - each test is independent
#[test]
fn test_add() {
    assert_eq!(add(2, 2), 4);
}

#[test]
fn test_subtract() {
    assert_eq!(subtract(4, 2), 2);
}

// Bad - tests share state
static mut COUNTER: i32 = 0;

#[test]
fn test_increment() {
    unsafe { COUNTER += 1; }
}

#[test]
fn test_counter() {
    unsafe { assert_eq!(COUNTER, 1); }
}
```

### 5. Use Meaningful Assertions

```rust
// Good - clear what's being tested
assert_eq!(user.name, "John");
assert!(user.email.contains("@"));

// Less clear
assert!(user.name == "John" && user.email.contains("@"));
```

## Common Testing Patterns

### Testing Trait Implementations

```rust
#[test]
fn test_display_implementation() {
    let user = User::new("John", "john@example.com");
    assert_eq!(format!("{}", user), "John (john@example.com)");
}

#[test]
fn test_debug_implementation() {
    let user = User::new("John", "john@example.com");
    let debug_str = format!("{:?}", user);
    assert!(debug_str.contains("John"));
}
```

### Testing Trait Bounds

```rust
fn process<T: Clone>(item: T) -> T {
    item.clone()
}

#[test]
fn test_clone_trait_bound() {
    let value = 42;
    let cloned = process(value);
    assert_eq!(cloned, 42);
}
```

### Testing Generic Functions

```rust
fn find_max<T: Ord>(items: &[T]) -> Option<&T> {
    items.iter().max()
}

#[test]
fn test_find_max_integers() {
    let items = vec![3, 1, 4, 1, 5];
    assert_eq!(find_max(&items), Some(&5));
}

#[test]
fn test_find_max_strings() {
    let items = vec!["apple", "zebra", "banana"];
    assert_eq!(find_max(&items), Some(&"zebra"));
}
```

## Debugging Tests

### Using println! in Tests

```rust
#[test]
fn test_with_debug_output() {
    let value = 42;
    println!("Value: {}", value);
    assert_eq!(value, 42);
}

// Run with: cargo test -- --nocapture
```

### Using dbg! Macro

```rust
#[test]
fn test_with_dbg() {
    let value = 42;
    dbg!(value);
    assert_eq!(value, 42);
}
```

### Using Backtrace

```bash
RUST_BACKTRACE=1 cargo test
```

## Related Documentation

- [Integration Testing](./integration-testing.md) - Testing component interactions
- [Async Testing](./async-testing.md) - Testing async code
- [Test Fixtures](./test-fixtures.md) - Advanced fixture patterns
- [Test Organization](./test-organization.md) - Project structure for tests

