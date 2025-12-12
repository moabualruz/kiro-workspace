# Test Organization in Rust

## Overview

Rust provides multiple testing mechanisms at different levels. Proper organization of tests ensures they're easy to find, maintain, and run. This guide covers unit tests, integration tests, test fixtures, and test data management.

## Testing Levels

### Unit Tests
- **Location**: Co-located with source code
- **Scope**: Single function or small module
- **Speed**: Very fast (< 100ms)
- **Dependencies**: Minimal or mocked

### Integration Tests
- **Location**: `tests/` directory
- **Scope**: Multiple components working together
- **Speed**: Moderate (< 5s)
- **Dependencies**: Real or test doubles

### End-to-End Tests
- **Location**: `tests/` directory
- **Scope**: Complete user workflows
- **Speed**: Slow (10s+)
- **Dependencies**: Full system

## Directory Structure

```
my-project/
├── src/
│   ├── lib.rs
│   ├── domain/
│   │   ├── mod.rs
│   │   ├── models.rs
│   │   │   └── [unit tests]
│   │   └── services.rs
│   │       └── [unit tests]
│   ├── repository/
│   │   ├── mod.rs
│   │   ├── memory.rs
│   │   │   └── [unit tests]
│   │   └── database.rs
│   │       └── [unit tests]
│   └── utils/
│       ├── mod.rs
│       └── errors.rs
│           └── [unit tests]
│
├── tests/
│   ├── common/
│   │   ├── mod.rs
│   │   ├── fixtures.rs
│   │   └── helpers.rs
│   ├── integration_tests.rs
│   ├── domain_tests.rs
│   ├── repository_tests.rs
│   └── e2e_tests.rs
│
└── benches/
    └── benchmarks.rs
```

## Unit Tests (Co-located)

### Basic Unit Test

```rust
// src/domain/models.rs
#[derive(Debug, Clone)]
pub struct Item {
    pub id: String,
    pub name: String,
}

impl Item {
    pub fn new(name: String) -> Result<Self> {
        if name.is_empty() {
            return Err("Name cannot be empty".into());
        }
        if name.len() > 100 {
            return Err("Name too long".into());
        }
        Ok(Item {
            id: uuid::Uuid::new_v4().to_string(),
            name,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_item_creation_success() {
        let item = Item::new("Test Item".to_string()).unwrap();
        assert_eq!(item.name, "Test Item");
        assert!(!item.id.is_empty());
    }

    #[test]
    fn test_empty_name_rejected() {
        let result = Item::new("".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_name_too_long_rejected() {
        let long_name = "a".repeat(101);
        let result = Item::new(long_name);
        assert!(result.is_err());
    }
}
```

### Async Unit Tests

```rust
// src/repository/memory.rs
pub struct MemoryRepository {
    items: Arc<Mutex<Vec<Item>>>,
}

impl MemoryRepository {
    pub async fn create(&self, item: Item) -> Result<()> {
        let mut items = self.items.lock().await;
        items.push(item);
        Ok(())
    }

    pub async fn find(&self, id: &str) -> Result<Option<Item>> {
        let items = self.items.lock().await;
        Ok(items.iter().find(|i| i.id == id).cloned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_create_and_find() {
        let repo = MemoryRepository::new();
        let item = Item::new("Test".to_string()).unwrap();
        let id = item.id.clone();

        repo.create(item).await.unwrap();
        let found = repo.find(&id).await.unwrap();
        assert!(found.is_some());
    }

    #[tokio::test]
    async fn test_find_nonexistent() {
        let repo = MemoryRepository::new();
        let found = repo.find("nonexistent").await.unwrap();
        assert!(found.is_none());
    }
}
```

## Integration Tests

### Basic Integration Test

```rust
// tests/integration_tests.rs
use my_project::{Item, MemoryRepository};

#[tokio::test]
async fn test_item_lifecycle() {
    let repo = MemoryRepository::new();

    // Create
    let item = Item::new("Integration Test".to_string()).unwrap();
    let id = item.id.clone();
    repo.create(item).await.unwrap();

    // Read
    let found = repo.find(&id).await.unwrap();
    assert!(found.is_some());
    assert_eq!(found.unwrap().name, "Integration Test");
}

#[tokio::test]
async fn test_multiple_items() {
    let repo = MemoryRepository::new();

    // Create multiple items
    for i in 0..5 {
        let item = Item::new(format!("Item {}", i)).unwrap();
        repo.create(item).await.unwrap();
    }

    // Verify all created
    let items = repo.list().await.unwrap();
    assert_eq!(items.len(), 5);
}
```

### Database Integration Tests

```rust
// tests/database_tests.rs
use my_project::{Item, DatabaseRepository};
use sqlx::sqlite::SqlitePool;

#[sqlx::test]
async fn test_database_operations(pool: SqlitePool) {
    let repo = DatabaseRepository::new(pool);

    // Create
    let item = Item::new("DB Test".to_string()).unwrap();
    repo.create(item.clone()).await.unwrap();

    // Read
    let found = repo.find(&item.id).await.unwrap();
    assert_eq!(found.unwrap().name, "DB Test");
}
```

## Test Fixtures and Helpers

### Common Module

```rust
// tests/common/mod.rs
pub mod fixtures;
pub mod helpers;

pub use fixtures::*;
pub use helpers::*;
```

### Fixtures

```rust
// tests/common/fixtures.rs
use my_project::Item;

pub fn create_test_item(name: &str) -> Item {
    Item::new(name.to_string()).unwrap()
}

pub fn create_test_items(count: usize) -> Vec<Item> {
    (0..count)
        .map(|i| create_test_item(&format!("Item {}", i)))
        .collect()
}

pub struct TestData {
    pub items: Vec<Item>,
}

impl TestData {
    pub fn new() -> Self {
        TestData {
            items: create_test_items(3),
        }
    }
}
```

### Helpers

```rust
// tests/common/helpers.rs
use my_project::MemoryRepository;
use std::sync::Arc;

pub async fn setup_repository() -> Arc<MemoryRepository> {
    Arc::new(MemoryRepository::new())
}

pub async fn populate_repository(
    repo: &MemoryRepository,
    count: usize,
) {
    for i in 0..count {
        let item = Item::new(format!("Item {}", i)).unwrap();
        repo.create(item).await.unwrap();
    }
}
```

### Using Fixtures in Tests

```rust
// tests/integration_tests.rs
mod common;
use common::{create_test_item, setup_repository, populate_repository};

#[tokio::test]
async fn test_with_fixtures() {
    let repo = setup_repository().await;
    populate_repository(&repo, 5).await;

    let items = repo.list().await.unwrap();
    assert_eq!(items.len(), 5);
}
```

## Test Data Management

### Temporary Files

```rust
// tests/file_tests.rs
use tempfile::NamedTempFile;
use std::io::Write;

#[test]
fn test_file_processing() {
    let mut file = NamedTempFile::new().unwrap();
    writeln!(file, "test data").unwrap();

    let path = file.path();
    let result = my_project::process_file(path).unwrap();
    assert_eq!(result, "test data");
}
```

### Test Databases

```rust
// tests/database_tests.rs
use sqlx::sqlite::SqlitePool;

#[sqlx::test]
async fn test_with_database(pool: SqlitePool) {
    // Pool is automatically created and cleaned up
    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .unwrap();

    // Test code
}
```

### Fixtures Directory

```
tests/
├── fixtures/
│   ├── sample.json
│   ├── sample.csv
│   └── sample.toml
└── fixture_tests.rs
```

```rust
// tests/fixture_tests.rs
#[test]
fn test_with_fixture() {
    let fixture_path = "tests/fixtures/sample.json";
    let data = std::fs::read_to_string(fixture_path).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&data).unwrap();
    assert!(parsed.is_object());
}
```

## Test Organization Patterns

### By Module

```
tests/
├── domain_tests.rs      # Tests for domain module
├── repository_tests.rs  # Tests for repository module
├── service_tests.rs     # Tests for service module
└── common/
```

### By Feature

```
tests/
├── user_management_tests.rs
├── item_management_tests.rs
├── authentication_tests.rs
└── common/
```

### By Test Type

```
tests/
├── unit_tests.rs
├── integration_tests.rs
├── e2e_tests.rs
└── common/
```

## Running Tests

### Run All Tests

```bash
cargo test
```

### Run Specific Test

```bash
cargo test test_item_creation
```

### Run Tests for Specific Module

```bash
cargo test domain::
```

### Run Integration Tests Only

```bash
cargo test --test integration_tests
```

### Run with Output

```bash
cargo test -- --nocapture
```

### Run Single-Threaded

```bash
cargo test -- --test-threads=1
```

## Test Naming Conventions

### Unit Tests
```rust
#[test]
fn test_function_name_with_condition() { }

#[test]
fn test_function_name_returns_expected_value() { }

#[test]
fn test_function_name_with_invalid_input_returns_error() { }
```

### Integration Tests
```rust
#[test]
fn test_workflow_name() { }

#[test]
fn test_component_a_with_component_b() { }
```

## Best Practices

### 1. Test Organization
- Keep tests close to code (unit tests)
- Use tests/ for integration tests
- Use common/ for shared fixtures
- Organize by feature or module

### 2. Test Naming
- Use descriptive names
- Include what is being tested
- Include expected behavior
- Avoid generic names like "test1"

### 3. Test Independence
- Each test should be independent
- Don't rely on test execution order
- Clean up after tests
- Use fixtures for setup

### 4. Async Testing
- Use #[tokio::test] for async tests
- Use tokio::spawn for concurrent tests
- Handle timeouts appropriately
- Test cancellation safety

### 5. Error Testing
- Test both success and failure paths
- Use Result<T> for fallible tests
- Test error messages
- Test error recovery

## Common Pitfalls

### ❌ Tests Depending on Execution Order
```rust
// Bad: Tests depend on each other
static mut COUNTER: i32 = 0;

#[test]
fn test_first() {
    unsafe { COUNTER = 1; }
}

#[test]
fn test_second() {
    unsafe { assert_eq!(COUNTER, 1); } // Fails if run first
}
```

**Solution**: Make tests independent

### ❌ Hardcoded Paths
```rust
// Bad: Hardcoded path
#[test]
fn test_file() {
    let data = std::fs::read_to_string("/home/user/test.txt").unwrap();
}
```

**Solution**: Use relative paths or temporary files

### ❌ Slow Tests
```rust
// Bad: Unnecessary sleep
#[tokio::test]
async fn test_something() {
    tokio::time::sleep(Duration::from_secs(1)).await;
    // test code
}
```

**Solution**: Use mocks or test doubles

## Related Documentation

- **Unit Testing**: [testing/rust/unit-testing.md](../../testing/rust/unit-testing.md)
- **Integration Testing**: [testing/rust/integration-testing.md](../../testing/rust/integration-testing.md)
- **Async Testing**: [testing/rust/async-testing.md](../../testing/rust/async-testing.md)
- **Best Practices**: [best-practices/rust/modular-design.md](../../best-practices/rust/modular-design.md)

