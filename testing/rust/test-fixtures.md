# Test Fixtures in Rust

Comprehensive guide to creating and using test fixtures, covering reusable test data, setup/teardown patterns, and fixture builders.

## Overview

Test fixtures provide reusable test data and setup/teardown logic. They help keep tests DRY (Don't Repeat Yourself) and make tests more maintainable.

## Simple Fixtures

### Basic Fixture Functions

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

    #[test]
    fn test_user_email() {
        let user = create_user();
        assert_eq!(user.email, "john@example.com");
    }
}
```

### Fixture with Parameters

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn create_user_with_name(name: &str) -> User {
        User {
            id: 1,
            name: name.to_string(),
            email: "test@example.com".to_string(),
        }
    }

    #[test]
    fn test_user_with_custom_name() {
        let user = create_user_with_name("Jane");
        assert_eq!(user.name, "Jane");
    }
}
```

## Builder Pattern for Fixtures

### Simple Builder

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
    fn test_user_with_builder() {
        let user = UserBuilder::new()
            .with_name("Jane")
            .with_email("jane@example.com")
            .build();
        
        assert_eq!(user.name, "Jane");
        assert_eq!(user.email, "jane@example.com");
    }
}
```

### Builder with Default Values

```rust
#[cfg(test)]
mod tests {
    use super::*;

    struct UserBuilder {
        name: String,
        email: String,
        age: u32,
    }

    impl Default for UserBuilder {
        fn default() -> Self {
            UserBuilder {
                name: "John".to_string(),
                email: "john@example.com".to_string(),
                age: 30,
            }
        }
    }

    impl UserBuilder {
        fn new() -> Self {
            Self::default()
        }

        fn with_name(mut self, name: &str) -> Self {
            self.name = name.to_string();
            self
        }

        fn with_email(mut self, email: &str) -> Self {
            self.email = email.to_string();
            self
        }

        fn with_age(mut self, age: u32) -> Self {
            self.age = age;
            self
        }

        fn build(self) -> User {
            User {
                id: 1,
                name: self.name,
                email: self.email,
                age: self.age,
            }
        }
    }

    #[test]
    fn test_user_with_defaults() {
        let user = UserBuilder::new().build();
        assert_eq!(user.name, "John");
        assert_eq!(user.age, 30);
    }

    #[test]
    fn test_user_with_custom_age() {
        let user = UserBuilder::new()
            .with_age(25)
            .build();
        assert_eq!(user.age, 25);
    }
}
```

## Shared Fixture Modules

### Common Test Utilities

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
    data: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

impl TestDatabase {
    pub fn new() -> Self {
        TestDatabase {
            data: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }

    pub fn insert(&self, value: String) {
        self.data.lock().unwrap().push(value);
    }

    pub fn get_all(&self) -> Vec<String> {
        self.data.lock().unwrap().clone()
    }
}

pub struct TestConfig {
    pub timeout: u64,
}

impl Default for TestConfig {
    fn default() -> Self {
        TestConfig { timeout: 5000 }
    }
}
```

### Using Shared Fixtures

```rust
// tests/integration_test.rs

mod common;

use common::TestContext;

#[test]
fn test_with_context() {
    let ctx = TestContext::new();
    ctx.db.insert("test".to_string());
    
    let data = ctx.db.get_all();
    assert_eq!(data, vec!["test"]);
}
```

## Temporary Resources

### Temporary Directories

```rust
use tempfile::TempDir;
use std::fs;

#[test]
fn test_with_temp_dir() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test.txt");
    
    fs::write(&file_path, "test content").unwrap();
    
    let content = fs::read_to_string(&file_path).unwrap();
    assert_eq!(content, "test content");
    
    // Cleanup happens automatically
}
```

### Temporary Files

```rust
use tempfile::NamedTempFile;
use std::io::Write;

#[test]
fn test_with_temp_file() {
    let mut temp_file = NamedTempFile::new().unwrap();
    writeln!(temp_file, "test content").unwrap();
    
    let path = temp_file.path();
    let content = std::fs::read_to_string(path).unwrap();
    assert_eq!(content, "test content\n");
}
```

## Fixture Cleanup

### Using Drop Trait

```rust
#[cfg(test)]
mod tests {
    use super::*;

    struct TestResource {
        id: u32,
        cleanup_called: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }

    impl TestResource {
        fn new(id: u32) -> Self {
            TestResource {
                id,
                cleanup_called: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            }
        }
    }

    impl Drop for TestResource {
        fn drop(&mut self) {
            self.cleanup_called.store(true, std::sync::atomic::Ordering::SeqCst);
            println!("Cleaning up resource {}", self.id);
        }
    }

    #[test]
    fn test_with_cleanup() {
        let resource = TestResource::new(1);
        // Use resource
        // Cleanup happens automatically when resource is dropped
    }
}
```

### Using Guard Pattern

```rust
#[cfg(test)]
mod tests {
    use super::*;

    struct TestGuard {
        cleanup_fn: Box<dyn Fn()>,
    }

    impl TestGuard {
        fn new<F: Fn() + 'static>(cleanup_fn: F) -> Self {
            TestGuard {
                cleanup_fn: Box::new(cleanup_fn),
            }
        }
    }

    impl Drop for TestGuard {
        fn drop(&mut self) {
            (self.cleanup_fn)();
        }
    }

    #[test]
    fn test_with_guard() {
        let _guard = TestGuard::new(|| {
            println!("Cleaning up");
        });
        // Use guard
        // Cleanup happens automatically
    }
}
```

## Database Fixtures

### In-Memory Database

```rust
#[cfg(test)]
mod tests {
    use super::*;

    async fn create_test_db() -> sqlx::SqlitePool {
        let database_url = "sqlite::memory:";
        let pool = sqlx::sqlite::SqlitePool::connect(database_url)
            .await
            .unwrap();
        
        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .unwrap();
        
        pool
    }

    #[tokio::test]
    async fn test_with_database() {
        let pool = create_test_db().await;
        
        // Use database
        let result = sqlx::query("SELECT 1")
            .fetch_one(&pool)
            .await
            .unwrap();
        
        assert!(result.len() > 0);
    }
}
```

### Database with Transactions

```rust
#[tokio::test]
async fn test_with_transaction() {
    let pool = create_test_db().await;
    
    let mut tx = pool.begin().await.unwrap();
    
    // Make changes in transaction
    sqlx::query("INSERT INTO users (name) VALUES (?)")
        .bind("John")
        .execute(&mut *tx)
        .await
        .unwrap();
    
    // Rollback (automatic on drop)
    drop(tx);
    
    // Verify changes were rolled back
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    
    assert_eq!(count.0, 0);
}
```

## Fixture Collections

### Multiple Fixtures

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn create_users() -> Vec<User> {
        vec![
            User {
                id: 1,
                name: "John".to_string(),
                email: "john@example.com".to_string(),
            },
            User {
                id: 2,
                name: "Jane".to_string(),
                email: "jane@example.com".to_string(),
            },
        ]
    }

    #[test]
    fn test_with_multiple_users() {
        let users = create_users();
        assert_eq!(users.len(), 2);
        assert_eq!(users[0].name, "John");
    }
}
```

### Fixture Factories

```rust
#[cfg(test)]
mod tests {
    use super::*;

    struct UserFactory;

    impl UserFactory {
        fn john() -> User {
            User {
                id: 1,
                name: "John".to_string(),
                email: "john@example.com".to_string(),
            }
        }

        fn jane() -> User {
            User {
                id: 2,
                name: "Jane".to_string(),
                email: "jane@example.com".to_string(),
            }
        }

        fn with_name(name: &str) -> User {
            User {
                id: 1,
                name: name.to_string(),
                email: "test@example.com".to_string(),
            }
        }
    }

    #[test]
    fn test_with_factory() {
        let john = UserFactory::john();
        let jane = UserFactory::jane();
        
        assert_eq!(john.name, "John");
        assert_eq!(jane.name, "Jane");
    }
}
```

## Best Practices

### 1. Keep Fixtures Simple

```rust
// Good - simple fixture
fn create_user() -> User {
    User {
        id: 1,
        name: "John".to_string(),
        email: "john@example.com".to_string(),
    }
}

// Bad - complex fixture
fn create_user() -> User {
    let mut user = User::default();
    user.id = generate_random_id();
    user.name = generate_random_name();
    user.email = generate_random_email();
    // ... more setup
    user
}
```

### 2. Use Builders for Flexibility

```rust
// Good - builder allows customization
let user = UserBuilder::new()
    .with_name("Jane")
    .build();

// Bad - fixture function doesn't allow customization
let user = create_user();  // Always "John"
```

### 3. Document Fixture Behavior

```rust
/// Creates a test user with default values.
/// 
/// Default values:
/// - name: "John"
/// - email: "john@example.com"
/// - age: 30
fn create_user() -> User {
    User {
        id: 1,
        name: "John".to_string(),
        email: "john@example.com".to_string(),
        age: 30,
    }
}
```

### 4. Use Meaningful Names

```rust
// Good - clear what fixture creates
fn create_admin_user() -> User { }
fn create_inactive_user() -> User { }

// Bad - unclear
fn create_user1() -> User { }
fn create_user2() -> User { }
```

## Related Documentation

- [Unit Testing](./unit-testing.md) - Unit test patterns
- [Integration Testing](./integration-testing.md) - Integration test patterns
- [Test Organization](./test-organization.md) - Project structure for tests

