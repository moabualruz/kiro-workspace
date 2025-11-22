# Integration Testing in Rust

Comprehensive guide to integration testing in Rust, covering test structure, ephemeral resources, and component interactions.

## Overview

Integration tests verify that multiple components work together correctly. In Rust, integration tests are placed in the `tests/` directory at the crate root and are compiled as separate binaries.

## Integration Test Structure

### Basic Integration Test

```rust
// tests/integration_test.rs

use my_crate::Calculator;

#[test]
fn test_calculator_operations() {
    let calc = Calculator::new();
    assert_eq!(calc.add(2, 2), 4);
    assert_eq!(calc.subtract(4, 2), 2);
}
```

### Multiple Integration Tests

Each file in `tests/` becomes a separate test binary:

```
tests/
├── integration_test.rs
├── api_test.rs
└── database_test.rs
```

Run specific integration tests:

```bash
cargo test --test integration_test
cargo test --test api_test
```

### Shared Test Utilities

Create a common module for shared test utilities:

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
    // Implementation
}

impl TestDatabase {
    pub fn new() -> Self {
        TestDatabase {}
    }
}

pub struct TestConfig {
    // Implementation
}

impl Default for TestConfig {
    fn default() -> Self {
        TestConfig {}
    }
}
```

Use shared utilities in tests:

```rust
// tests/integration_test.rs

mod common;

use common::TestContext;

#[test]
fn test_with_context() {
    let ctx = TestContext::new();
    // Use ctx in test
}
```

## Ephemeral Resources

### Temporary Directories

```rust
use tempfile::TempDir;
use std::fs;

#[test]
fn test_file_operations() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test.txt");
    
    // Write file
    fs::write(&file_path, "test content").unwrap();
    
    // Read and verify
    let content = fs::read_to_string(&file_path).unwrap();
    assert_eq!(content, "test content");
    
    // Cleanup happens automatically when temp_dir is dropped
}
```

### Test Databases

```rust
use sqlx::sqlite::SqlitePool;

#[tokio::test]
async fn test_database_operations() {
    // Create in-memory database
    let database_url = "sqlite::memory:";
    let pool = SqlitePool::connect(database_url).await.unwrap();
    
    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .unwrap();
    
    // Run test
    let result = query_users(&pool).await.unwrap();
    assert!(!result.is_empty());
    
    // Cleanup happens automatically
}
```

### Test Servers

```rust
use std::net::TcpListener;

fn find_free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

#[tokio::test]
async fn test_server_integration() {
    let port = find_free_port();
    let addr = format!("127.0.0.1:{}", port);
    
    // Start test server
    let server = start_server(&addr).await.unwrap();
    
    // Make requests
    let client = reqwest::Client::new();
    let response = client.get(format!("http://{}/health", addr))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), 200);
    
    // Cleanup happens automatically
}
```

## Testing Component Interactions

### Testing API Endpoints

```rust
use my_app::create_app;
use axum_test::TestServer;

#[tokio::test]
async fn test_create_user_endpoint() {
    let app = create_app();
    let server = TestServer::new(app).unwrap();
    
    let response = server
        .post("/users")
        .json(&serde_json::json!({
            "name": "John",
            "email": "john@example.com"
        }))
        .await;
    
    assert_eq!(response.status(), 201);
    
    let body: serde_json::Value = response.json();
    assert_eq!(body["name"], "John");
}
```

### Testing Database Interactions

```rust
#[tokio::test]
async fn test_user_repository() {
    let pool = create_test_pool().await;
    let repo = UserRepository::new(pool);
    
    // Create user
    let user = repo.create("John", "john@example.com").await.unwrap();
    assert_eq!(user.name, "John");
    
    // Find user
    let found = repo.find_by_id(user.id).await.unwrap();
    assert_eq!(found.email, "john@example.com");
    
    // Update user
    repo.update(user.id, "Jane", "jane@example.com").await.unwrap();
    let updated = repo.find_by_id(user.id).await.unwrap();
    assert_eq!(updated.name, "Jane");
    
    // Delete user
    repo.delete(user.id).await.unwrap();
    let deleted = repo.find_by_id(user.id).await;
    assert!(deleted.is_err());
}
```

### Testing Message Queues

```rust
#[tokio::test]
async fn test_message_processing() {
    let queue = create_test_queue().await;
    
    // Send message
    queue.send("test_topic", "test_message").await.unwrap();
    
    // Process message
    let message = queue.receive("test_topic").await.unwrap();
    assert_eq!(message, "test_message");
    
    // Verify processing
    let processed = process_message(&message).await.unwrap();
    assert_eq!(processed, "PROCESSED");
}
```

## Test Isolation

### Database Isolation

```rust
#[tokio::test]
async fn test_user_creation() {
    let pool = create_test_pool().await;
    
    // Each test gets a fresh database
    let user = create_user(&pool, "John").await.unwrap();
    assert_eq!(user.name, "John");
}

#[tokio::test]
async fn test_user_deletion() {
    let pool = create_test_pool().await;
    
    // This test doesn't see data from other tests
    let users = list_users(&pool).await.unwrap();
    assert!(users.is_empty());
}
```

### Transaction Rollback

```rust
#[tokio::test]
async fn test_with_rollback() {
    let pool = create_test_pool().await;
    
    // Start transaction
    let mut tx = pool.begin().await.unwrap();
    
    // Make changes
    create_user_tx(&mut *tx, "John").await.unwrap();
    
    // Rollback (automatic on drop)
    drop(tx);
    
    // Verify changes were rolled back
    let users = list_users(&pool).await.unwrap();
    assert!(users.is_empty());
}
```

## Cleanup Patterns

### Using Drop Trait

```rust
struct TestResource {
    id: u32,
}

impl Drop for TestResource {
    fn drop(&mut self) {
        // Cleanup code
        println!("Cleaning up resource {}", self.id);
    }
}

#[test]
fn test_with_cleanup() {
    let resource = TestResource { id: 1 };
    // Use resource
    // Cleanup happens automatically when resource is dropped
}
```

### Using Fixtures with Setup and Teardown

```rust
struct TestFixture {
    db: TestDatabase,
}

impl TestFixture {
    fn new() -> Self {
        TestFixture {
            db: TestDatabase::new(),
        }
    }
}

impl Drop for TestFixture {
    fn drop(&mut self) {
        self.db.cleanup();
    }
}

#[test]
fn test_with_fixture() {
    let fixture = TestFixture::new();
    // Use fixture
    // Cleanup happens automatically
}
```

## Best Practices

### 1. Test Real Interactions

```rust
// Good - tests real database interaction
#[tokio::test]
async fn test_user_creation() {
    let pool = create_test_pool().await;
    let user = create_user(&pool, "John").await.unwrap();
    assert_eq!(user.name, "John");
}

// Bad - mocks the database
#[test]
fn test_user_creation_mocked() {
    let mock_db = MockDatabase::new();
    mock_db.expect_create().return_once(Ok(User::new("John")));
    // Test doesn't verify real behavior
}
```

### 2. Keep Tests Independent

```rust
// Good - each test is independent
#[tokio::test]
async fn test_create_user() {
    let pool = create_test_pool().await;
    let user = create_user(&pool, "John").await.unwrap();
    assert_eq!(user.name, "John");
}

#[tokio::test]
async fn test_list_users() {
    let pool = create_test_pool().await;
    let users = list_users(&pool).await.unwrap();
    assert!(users.is_empty());
}

// Bad - tests depend on each other
#[tokio::test]
async fn test_create_user_first() {
    // Assumes this runs first
}

#[tokio::test]
async fn test_list_users_second() {
    // Depends on test_create_user_first running first
}
```

### 3. Use Meaningful Test Names

```rust
// Good
#[tokio::test]
async fn test_create_user_with_valid_data() { }

#[tokio::test]
async fn test_create_user_with_duplicate_email() { }

// Bad
#[tokio::test]
async fn test_user() { }

#[tokio::test]
async fn test_error() { }
```

### 4. Test Error Cases

```rust
#[tokio::test]
async fn test_create_user_with_invalid_email() {
    let pool = create_test_pool().await;
    let result = create_user(&pool, "invalid-email").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_create_user_with_duplicate_email() {
    let pool = create_test_pool().await;
    create_user(&pool, "john@example.com").await.unwrap();
    
    let result = create_user(&pool, "john@example.com").await;
    assert!(result.is_err());
}
```

## Running Integration Tests

### Run All Integration Tests

```bash
cargo test --test '*'
```

### Run Specific Integration Test

```bash
cargo test --test integration_test
```

### Run Integration Tests with Output

```bash
cargo test --test integration_test -- --nocapture
```

### Run Single-Threaded

```bash
cargo test --test integration_test -- --test-threads=1
```

## Related Documentation

- [Unit Testing](./unit-testing.md) - Unit test patterns
- [Async Testing](./async-testing.md) - Testing async code
- [Test Fixtures](./test-fixtures.md) - Advanced fixture patterns
- [Test Organization](./test-organization.md) - Project structure for tests

