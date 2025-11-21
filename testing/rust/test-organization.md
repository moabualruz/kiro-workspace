# Test Organization in Rust

Comprehensive guide to organizing tests in Rust projects, covering directory structure, naming conventions, and best practices.

## Overview

Proper test organization makes tests easier to find, maintain, and run. Rust provides flexible options for organizing tests at different levels.

## Directory Structure

### Small Project Layout

```
my-project/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── calculator.rs
│   └── utils.rs
└── tests/
    └── integration_test.rs
```

### Medium Project Layout

```
my-project/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── user.rs
│   │   └── product.rs
│   ├── service/
│   │   ├── mod.rs
│   │   ├── user_service.rs
│   │   └── product_service.rs
│   └── repository/
│       ├── mod.rs
│       ├── user_repository.rs
│       └── product_repository.rs
└── tests/
    ├── common/
    │   └── mod.rs
    ├── integration_test.rs
    ├── api_test.rs
    └── database_test.rs
```

### Large Project Layout

```
my-project/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── user/
│   │   │   ├── mod.rs
│   │   │   ├── entity.rs
│   │   │   └── repository.rs
│   │   └── product/
│   │       ├── mod.rs
│   │       ├── entity.rs
│   │       └── repository.rs
│   ├── service/
│   │   ├── mod.rs
│   │   ├── user_service.rs
│   │   └── product_service.rs
│   └── api/
│       ├── mod.rs
│       ├── user_routes.rs
│       └── product_routes.rs
└── tests/
    ├── common/
    │   ├── mod.rs
    │   ├── fixtures.rs
    │   └── test_db.rs
    ├── integration/
    │   ├── mod.rs
    │   ├── user_api_test.rs
    │   └── product_api_test.rs
    ├── e2e/
    │   ├── mod.rs
    │   └── workflow_test.rs
    └── fixtures/
        ├── users.json
        └── products.json
```

## Unit Test Organization

### Co-located Tests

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

### Organized Test Modules

```rust
// src/calculator.rs

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

pub fn multiply(a: i32, b: i32) -> i32 {
    a * b
}

pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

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

        #[test]
        fn test_mixed_signs() {
            assert_eq!(add(5, -3), 2);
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
            assert_eq!(subtract(-5, -3), -2);
        }
    }

    mod multiplication {
        use super::*;

        #[test]
        fn test_positive_numbers() {
            assert_eq!(multiply(3, 4), 12);
        }

        #[test]
        fn test_by_zero() {
            assert_eq!(multiply(5, 0), 0);
        }
    }

    mod division {
        use super::*;

        #[test]
        fn test_valid_division() {
            assert_eq!(divide(10, 2), Ok(5));
        }

        #[test]
        fn test_division_by_zero() {
            assert!(divide(10, 0).is_err());
        }
    }
}
```

## Integration Test Organization

### Basic Integration Tests

```rust
// tests/integration_test.rs

use my_project::Calculator;

#[test]
fn test_calculator_operations() {
    let calc = Calculator::new();
    assert_eq!(calc.add(2, 2), 4);
    assert_eq!(calc.subtract(4, 2), 2);
}
```

### Multiple Integration Test Files

```rust
// tests/api_test.rs

use my_project::api::create_app;

#[tokio::test]
async fn test_api_endpoints() {
    let app = create_app();
    // Test API
}

// tests/database_test.rs

use my_project::db::Database;

#[tokio::test]
async fn test_database_operations() {
    let db = Database::new().await;
    // Test database
}
```

### Shared Test Utilities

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

pub struct TestDatabase;

impl TestDatabase {
    pub fn new() -> Self {
        TestDatabase
    }
}

pub struct TestConfig;

impl Default for TestConfig {
    fn default() -> Self {
        TestConfig
    }
}

// tests/integration_test.rs

mod common;

use common::TestContext;

#[test]
fn test_with_context() {
    let ctx = TestContext::new();
    // Use context
}
```

## Naming Conventions

### Test File Naming

```
tests/
├── integration_test.rs          # Main integration tests
├── api_test.rs                  # API-specific tests
├── database_test.rs             # Database-specific tests
├── user_service_test.rs         # Service-specific tests
└── common/
    └── mod.rs                   # Shared utilities
```

### Test Function Naming

```rust
// Good - descriptive names
#[test]
fn test_add_positive_numbers() { }

#[test]
fn test_add_negative_numbers() { }

#[test]
fn test_divide_by_zero_returns_error() { }

// Bad - unclear names
#[test]
fn test_add() { }

#[test]
fn test_divide() { }

#[test]
fn test_error() { }
```

### Test Module Naming

```rust
#[cfg(test)]
mod tests {
    // Unit tests
}

#[cfg(test)]
mod integration_tests {
    // Integration tests
}

#[cfg(test)]
mod fixtures {
    // Test fixtures
}
```

## Test Data Organization

### Fixture Files

```
tests/
├── fixtures/
│   ├── users.json
│   ├── products.json
│   └── config.toml
└── integration_test.rs
```

### Loading Fixtures

```rust
use std::fs;

#[test]
fn test_with_fixture() {
    let fixture = fs::read_to_string("tests/fixtures/users.json").unwrap();
    let users: Vec<User> = serde_json::from_str(&fixture).unwrap();
    
    assert!(!users.is_empty());
}
```

## Running Tests

### Run All Tests

```bash
cargo test
```

### Run Unit Tests Only

```bash
cargo test --lib
```

### Run Integration Tests Only

```bash
cargo test --test '*'
```

### Run Specific Test File

```bash
cargo test --test integration_test
```

### Run Tests Matching Pattern

```bash
cargo test test_add
```

### Run Single Test

```bash
cargo test --lib calculator::tests::test_add
```

### Run with Output

```bash
cargo test -- --nocapture
```

### Run Single-Threaded

```bash
cargo test -- --test-threads=1
```

### Run with Backtrace

```bash
RUST_BACKTRACE=1 cargo test
```

## Best Practices

### 1. Keep Tests Close to Code

```rust
// Good - unit tests in same file
// src/calculator.rs

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 2), 4);
    }
}

// Bad - tests far from code
// src/calculator.rs
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

// tests/calculator_test.rs (separate file)
```

### 2. Organize by Functionality

```rust
// Good - organized by function
#[cfg(test)]
mod tests {
    mod addition {
        #[test]
        fn test_positive() { }
    }

    mod subtraction {
        #[test]
        fn test_positive() { }
    }
}

// Bad - all tests mixed together
#[cfg(test)]
mod tests {
    #[test]
    fn test_add_positive() { }

    #[test]
    fn test_subtract_positive() { }

    #[test]
    fn test_add_negative() { }

    #[test]
    fn test_subtract_negative() { }
}
```

### 3. Use Meaningful Names

```rust
// Good - clear what's being tested
#[test]
fn test_add_positive_numbers_returns_sum() { }

#[test]
fn test_divide_by_zero_returns_error() { }

// Bad - unclear
#[test]
fn test_add() { }

#[test]
fn test_divide() { }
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

// Bad - tests depend on each other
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

### 5. Share Common Utilities

```rust
// Good - shared utilities
// tests/common/mod.rs
pub fn create_test_db() -> TestDatabase {
    // Setup
}

// tests/integration_test.rs
mod common;
use common::create_test_db;

#[test]
fn test_with_db() {
    let db = create_test_db();
    // Test
}

// Bad - duplicated setup
#[test]
fn test_1() {
    let db = TestDatabase::new();
    // Setup repeated
}

#[test]
fn test_2() {
    let db = TestDatabase::new();
    // Setup repeated
}
```

## Related Documentation

- [Unit Testing](./unit-testing.md) - Unit test patterns
- [Integration Testing](./integration-testing.md) - Integration test patterns
- [Test Fixtures](./test-fixtures.md) - Test fixture patterns

