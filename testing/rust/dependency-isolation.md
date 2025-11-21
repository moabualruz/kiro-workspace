# Dependency Isolation in Rust

Comprehensive guide to testing without mocks, using trait-based design and in-memory implementations for dependency isolation.

## Overview

Dependency isolation enables testing components in isolation without using mocks. The key is designing code with trait-based abstractions and providing in-memory implementations for testing.

## Trait-Based Design for Testability

### Defining Traits

```rust
// src/repository.rs

pub trait UserRepository {
    fn find_by_id(&self, id: u32) -> Option<User>;
    fn create(&self, name: &str, email: &str) -> User;
    fn update(&self, id: u32, name: &str, email: &str) -> Result<(), String>;
    fn delete(&self, id: u32) -> Result<(), String>;
}

pub struct User {
    pub id: u32,
    pub name: String,
    pub email: String,
}
```

### Production Implementation

```rust
// src/database.rs

use crate::repository::{UserRepository, User};
use sqlx::SqlitePool;

pub struct DatabaseUserRepository {
    pool: SqlitePool,
}

impl DatabaseUserRepository {
    pub fn new(pool: SqlitePool) -> Self {
        DatabaseUserRepository { pool }
    }
}

impl UserRepository for DatabaseUserRepository {
    fn find_by_id(&self, id: u32) -> Option<User> {
        // Real database query
        todo!()
    }

    fn create(&self, name: &str, email: &str) -> User {
        // Real database insert
        todo!()
    }

    fn update(&self, id: u32, name: &str, email: &str) -> Result<(), String> {
        // Real database update
        todo!()
    }

    fn delete(&self, id: u32) -> Result<(), String> {
        // Real database delete
        todo!()
    }
}
```

### Test Implementation

```rust
// src/repository.rs

#[cfg(test)]
pub struct InMemoryUserRepository {
    users: std::sync::Arc<std::sync::Mutex<Vec<User>>>,
}

#[cfg(test)]
impl InMemoryUserRepository {
    pub fn new() -> Self {
        InMemoryUserRepository {
            users: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }
}

#[cfg(test)]
impl UserRepository for InMemoryUserRepository {
    fn find_by_id(&self, id: u32) -> Option<User> {
        self.users
            .lock()
            .unwrap()
            .iter()
            .find(|u| u.id == id)
            .cloned()
    }

    fn create(&self, name: &str, email: &str) -> User {
        let id = self.users.lock().unwrap().len() as u32 + 1;
        let user = User {
            id,
            name: name.to_string(),
            email: email.to_string(),
        };
        self.users.lock().unwrap().push(user.clone());
        user
    }

    fn update(&self, id: u32, name: &str, email: &str) -> Result<(), String> {
        let mut users = self.users.lock().unwrap();
        if let Some(user) = users.iter_mut().find(|u| u.id == id) {
            user.name = name.to_string();
            user.email = email.to_string();
            Ok(())
        } else {
            Err("User not found".to_string())
        }
    }

    fn delete(&self, id: u32) -> Result<(), String> {
        let mut users = self.users.lock().unwrap();
        if let Some(pos) = users.iter().position(|u| u.id == id) {
            users.remove(pos);
            Ok(())
        } else {
            Err("User not found".to_string())
        }
    }
}
```

## Dependency Injection

### Constructor Injection

```rust
// src/service.rs

use crate::repository::UserRepository;

pub struct UserService {
    repository: Box<dyn UserRepository>,
}

impl UserService {
    pub fn new(repository: Box<dyn UserRepository>) -> Self {
        UserService { repository }
    }

    pub fn get_user(&self, id: u32) -> Option<User> {
        self.repository.find_by_id(id)
    }

    pub fn create_user(&self, name: &str, email: &str) -> User {
        self.repository.create(name, email)
    }
}
```

### Testing with Dependency Injection

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::InMemoryUserRepository;

    #[test]
    fn test_get_user() {
        let repo = Box::new(InMemoryUserRepository::new());
        let service = UserService::new(repo);

        let user = service.create_user("John", "john@example.com");
        let found = service.get_user(user.id);

        assert_eq!(found.unwrap().name, "John");
    }

    #[test]
    fn test_create_user() {
        let repo = Box::new(InMemoryUserRepository::new());
        let service = UserService::new(repo);

        let user = service.create_user("Jane", "jane@example.com");

        assert_eq!(user.name, "Jane");
        assert_eq!(user.email, "jane@example.com");
    }
}
```

## Fake Implementations

### Simple Fake

```rust
#[cfg(test)]
pub struct FakeEmailService {
    pub sent_emails: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

#[cfg(test)]
impl FakeEmailService {
    pub fn new() -> Self {
        FakeEmailService {
            sent_emails: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }

    pub fn get_sent_emails(&self) -> Vec<String> {
        self.sent_emails.lock().unwrap().clone()
    }
}

pub trait EmailService {
    fn send(&self, to: &str, subject: &str, body: &str) -> Result<(), String>;
}

#[cfg(test)]
impl EmailService for FakeEmailService {
    fn send(&self, to: &str, subject: &str, body: &str) -> Result<(), String> {
        let email = format!("To: {}, Subject: {}, Body: {}", to, subject, body);
        self.sent_emails.lock().unwrap().push(email);
        Ok(())
    }
}
```

### Testing with Fake

```rust
#[test]
fn test_send_welcome_email() {
    let email_service = Box::new(FakeEmailService::new());
    let user_service = UserService::new(email_service.clone());

    user_service.create_user_and_send_welcome("john@example.com");

    let sent = email_service.get_sent_emails();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].contains("john@example.com"));
}
```

## Spy Pattern

### Spy Implementation

```rust
#[cfg(test)]
pub struct SpyRepository {
    inner: Box<dyn UserRepository>,
    pub calls: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

#[cfg(test)]
impl SpyRepository {
    pub fn new(inner: Box<dyn UserRepository>) -> Self {
        SpyRepository {
            inner,
            calls: std::sync::Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }

    pub fn get_calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

#[cfg(test)]
impl UserRepository for SpyRepository {
    fn find_by_id(&self, id: u32) -> Option<User> {
        self.calls.lock().unwrap().push(format!("find_by_id({})", id));
        self.inner.find_by_id(id)
    }

    fn create(&self, name: &str, email: &str) -> User {
        self.calls.lock().unwrap().push(format!("create({}, {})", name, email));
        self.inner.create(name, email)
    }

    fn update(&self, id: u32, name: &str, email: &str) -> Result<(), String> {
        self.calls.lock().unwrap().push(format!("update({}, {}, {})", id, name, email));
        self.inner.update(id, name, email)
    }

    fn delete(&self, id: u32) -> Result<(), String> {
        self.calls.lock().unwrap().push(format!("delete({})", id));
        self.inner.delete(id)
    }
}
```

### Testing with Spy

```rust
#[test]
fn test_repository_calls() {
    let inner = Box::new(InMemoryUserRepository::new());
    let spy = SpyRepository::new(inner);
    let service = UserService::new(Box::new(spy.clone()));

    service.create_user("John", "john@example.com");
    service.get_user(1);

    let calls = spy.get_calls();
    assert_eq!(calls.len(), 2);
    assert!(calls[0].contains("create"));
    assert!(calls[1].contains("find_by_id"));
}
```

## Stub Pattern

### Stub Implementation

```rust
#[cfg(test)]
pub struct StubRepository {
    response: Option<User>,
}

#[cfg(test)]
impl StubRepository {
    pub fn new(response: Option<User>) -> Self {
        StubRepository { response }
    }
}

#[cfg(test)]
impl UserRepository for StubRepository {
    fn find_by_id(&self, _id: u32) -> Option<User> {
        self.response.clone()
    }

    fn create(&self, name: &str, email: &str) -> User {
        User {
            id: 1,
            name: name.to_string(),
            email: email.to_string(),
        }
    }

    fn update(&self, _id: u32, _name: &str, _email: &str) -> Result<(), String> {
        Ok(())
    }

    fn delete(&self, _id: u32) -> Result<(), String> {
        Ok(())
    }
}
```

### Testing with Stub

```rust
#[test]
fn test_with_stub() {
    let user = User {
        id: 1,
        name: "John".to_string(),
        email: "john@example.com".to_string(),
    };
    
    let repo = Box::new(StubRepository::new(Some(user.clone())));
    let service = UserService::new(repo);

    let found = service.get_user(1);
    assert_eq!(found.unwrap().name, "John");
}
```

## Best Practices

### 1. Design for Testability

```rust
// Good - trait-based design
pub trait Repository {
    fn find(&self, id: u32) -> Option<Item>;
}

pub struct Service {
    repo: Box<dyn Repository>,
}

// Bad - hard to test
pub struct Service {
    db: DatabaseConnection,
}
```

### 2. Use In-Memory Implementations

```rust
// Good - in-memory implementation for testing
#[cfg(test)]
pub struct InMemoryRepository {
    data: Vec<Item>,
}

// Bad - using real database in tests
#[test]
fn test_something() {
    let db = connect_to_production_database();
    // Test with real database
}
```

### 3. Keep Fakes Simple

```rust
// Good - simple fake
#[cfg(test)]
pub struct FakeService {
    pub calls: Vec<String>,
}

// Bad - complex fake that mirrors production
#[cfg(test)]
pub struct FakeService {
    // Hundreds of lines of complex logic
}
```

### 4. Test Real Behavior

```rust
// Good - tests real behavior
#[test]
fn test_user_creation() {
    let repo = Box::new(InMemoryUserRepository::new());
    let service = UserService::new(repo);
    
    let user = service.create_user("John", "john@example.com");
    assert_eq!(user.name, "John");
}

// Bad - tests don't verify behavior
#[test]
fn test_user_creation() {
    let repo = Box::new(StubRepository::new(None));
    let service = UserService::new(repo);
    
    // Doesn't actually test anything
}
```

## Related Documentation

- [Unit Testing](./unit-testing.md) - Unit test patterns
- [Integration Testing](./integration-testing.md) - Integration test patterns
- [Test Fixtures](./test-fixtures.md) - Test fixture patterns

