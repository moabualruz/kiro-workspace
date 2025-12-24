# Rust Comprehensive Guide

**Purpose**: Unified reference for all Rust development in the workspace, consolidating guidance from steering files, best practices, style guides, checklists, and knowledge base.

**Last Updated**: November 24, 2025

---

## Quick Navigation

- [Language Conventions](#language-conventions)
- [Type System and Safety](#type-system-and-safety)
- [Error Handling](#error-handling)
- [Async and Concurrency](#async-and-concurrency)
- [Testing](#testing)
- [Performance](#performance)
- [Web Development](#web-development)
- [CLI Development](#cli-development)
- [Code Quality](#code-quality)
- [Resources](#resources)

---

## Language Conventions

### Naming Conventions

**Variables and Functions**: `snake_case`
```rust
let user_name = "John";
fn create_user(email: &str) -> User { }
```

**Types and Traits**: `PascalCase`
```rust
struct User { }
trait UserRepository { }
enum Status { }
```

**Constants**: `SCREAMING_SNAKE_CASE`
```rust
const MAX_RETRIES: u32 = 3;
const DEFAULT_TIMEOUT_MS: u64 = 5000;
```

**Modules**: `snake_case`
```rust
mod user_service;
mod database;
```

**Files**: `snake_case`
```
src/
├── user_service.rs
├── database.rs
└── main.rs
```

### Code Organization

**Module Structure**:
```rust
// src/lib.rs
pub mod domain;
pub mod application;
pub mod infrastructure;

// Re-export commonly used types
pub use domain::{User, Order};
pub use application::CreateUserUseCase;

// Prelude for common imports
pub mod prelude {
    pub use super::{User, Order, CreateUserUseCase};
}
```

**Visibility Guidelines**:
```rust
// Public API
pub struct User { }
pub fn create_user() { }

// Internal to crate
pub(crate) struct Internal { }

// Module private
struct Private { }
```

---

## Type System and Safety

### Leveraging the Type System

**Use Types for Validation**:
```rust
// ❌ Weak: String can be anything
fn create_user(email: String) -> Result<User> { }

// ✅ Strong: Type ensures validity
pub struct Email(String);

impl Email {
    pub fn new(email: &str) -> Result<Self, ValidationError> {
        if email.contains('@') && email.len() <= 255 {
            Ok(Email(email.to_string()))
        } else {
            Err(ValidationError::InvalidEmail)
        }
    }
}

fn create_user(email: Email) -> Result<User> { }
```

**Use Enums for State**:
```rust
// ❌ Weak: Multiple booleans
struct Order {
    is_pending: bool,
    is_processing: bool,
    is_completed: bool,
}

// ✅ Strong: Single enum
#[derive(Debug, Clone, PartialEq)]
enum OrderStatus {
    Pending,
    Processing { started_at: DateTime<Utc> },
    Completed { completed_at: DateTime<Utc> },
    Cancelled { reason: String },
}

struct Order {
    id: OrderId,
    status: OrderStatus,
    items: Vec<OrderItem>,
}
```

### Ownership and Borrowing

**Prefer Borrowing**:
```rust
// ❌ Unnecessary clone
fn process_user(user: User) {
    println!("{}", user.name);
}

// ✅ Borrow instead
fn process_user(user: &User) {
    println!("{}", user.name);
}
```

**Smart Pointers**:
```rust
use std::rc::Rc;
use std::sync::Arc;
use std::cell::RefCell;
use std::sync::Mutex;

// Single-threaded reference counting
let shared_data: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(vec![1, 2, 3]));

// Multi-threaded reference counting
let shared_data: Arc<Mutex<Vec<i32>>> = Arc::new(Mutex::new(vec![1, 2, 3]));
```

---

## Error Handling

### Custom Error Types with thiserror

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum UserError {
    #[error("User not found: {id}")]
    NotFound { id: String },
    
    #[error("Invalid email format: {email}")]
    InvalidEmail { email: String },
    
    #[error("Email already exists: {email}")]
    EmailExists { email: String },
    
    #[error("Database error")]
    Database(#[from] sqlx::Error),
    
    #[error("Network error")]
    Network(#[from] reqwest::Error),
    
    #[error("Validation error: {0}")]
    Validation(String),
}

pub type UserResult<T> = Result<T, UserError>;
```

### Error Context with anyhow

```rust
use anyhow::{Context, Result};

fn load_config(path: &str) -> Result<Config> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read config from {}", path))?;
    
    toml::from_str(&content)
        .context("Failed to parse config file")
}

fn process_user(user_id: &str) -> Result<()> {
    let user = get_user(user_id)
        .with_context(|| format!("Failed to get user {}", user_id))?;
    
    validate_user(&user)
        .context("User validation failed")?;
    
    save_user(&user)
        .context("Failed to save user")?;
    
    Ok(())
}
```

### Error Propagation

```rust
// ❌ Verbose
fn create_user(email: &str) -> Result<User, UserError> {
    let email = Email::new(email)
        .map_err(|e| UserError::Validation(e.to_string()))?;
    
    let user = User::new(email)
        .map_err(|e| UserError::Validation(e.to_string()))?;
    
    db.save(&user)
        .map_err(|e| UserError::Database(e))?;
    
    Ok(user)
}

// ✅ Clean with ?
fn create_user(email: &str) -> UserResult<User> {
    let email = Email::new(email)?;
    let user = User::new(email)?;
    db.save(&user)?;
    Ok(user)
}
```

---

## Async and Concurrency

### Async/Await with Tokio

**Basic Async Function**:
```rust
use tokio::time::{sleep, Duration};

async fn fetch_user(id: &str) -> UserResult<User> {
    let user = db.query_one("SELECT * FROM users WHERE id = $1", &[id]).await?;
    Ok(user)
}

#[tokio::main]
async fn main() -> Result<()> {
    let user = fetch_user("123").await?;
    println!("{:?}", user);
    Ok(())
}
```

**Concurrent Operations**:
```rust
// Run multiple tasks concurrently
async fn get_user_data(user_id: &str) -> UserResult<(User, Vec<Order>, UserProfile)> {
    let (user, orders, profile) = tokio::try_join!(
        fetch_user(user_id),
        fetch_user_orders(user_id),
        fetch_user_profile(user_id)
    )?;
    
    Ok((user, orders, profile))
}

// Process items concurrently with limited parallelism
use futures::stream::{self, StreamExt};

async fn process_users_concurrently(user_ids: Vec<String>) -> Vec<UserResult<User>> {
    stream::iter(user_ids)
        .map(|id| async move { process_user(&id).await })
        .buffer_unordered(10) // Process up to 10 concurrently
        .collect()
        .await
}
```

### Channels for Communication

**MPSC Channel**:
```rust
use tokio::sync::mpsc;

#[derive(Debug)]
enum Message {
    Process(String),
    Shutdown,
}

async fn worker(mut rx: mpsc::Receiver<Message>) {
    while let Some(message) = rx.recv().await {
        match message {
            Message::Process(data) => {
                println!("Processing: {}", data);
            }
            Message::Shutdown => {
                println!("Worker shutting down");
                break;
            }
        }
    }
}

async fn main() {
    let (tx, rx) = mpsc::channel(100);
    
    let worker_handle = tokio::spawn(worker(rx));
    
    tx.send(Message::Process("data1".to_string())).await.unwrap();
    tx.send(Message::Shutdown).await.unwrap();
    
    worker_handle.await.unwrap();
}
```

---

## Testing

### Unit Tests

**Basic Unit Tests**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_email_validation() {
        let email = Email::new("user@example.com");
        assert!(email.is_ok());
        
        let email = Email::new("invalid");
        assert!(email.is_err());
    }

    #[test]
    fn test_user_creation() {
        let email = Email::new("user@example.com").unwrap();
        let user = User::new(email, "John Doe".to_string());
        
        assert_eq!(user.email().as_str(), "user@example.com");
        assert_eq!(user.name(), "John Doe");
    }
}
```

**Async Tests**:
```rust
#[tokio::test]
async fn test_fetch_user() {
    let user = fetch_user("123").await.unwrap();
    assert_eq!(user.id(), "123");
}

#[tokio::test]
async fn test_concurrent_operations() {
    let (user, orders, profile) = get_user_data("123").await.unwrap();
    
    assert_eq!(user.id(), "123");
    assert!(!orders.is_empty());
    assert_eq!(profile.user_id(), "123");
}
```

### Property-Based Testing

**Using proptest**:
```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_email_roundtrip(email in "[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}") {
        let email_obj = Email::new(&email).unwrap();
        prop_assert_eq!(email_obj.as_str(), email);
    }
}
```

---

## Performance

### Benchmarking

**Using criterion**:
```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn bench_user_creation(c: &mut Criterion) {
    c.bench_function("create_user", |b| {
        b.iter(|| User::new(black_box("user@example.com")))
    });
}

criterion_group!(benches, bench_user_creation);
criterion_main!(benches);
```

**Run Benchmarks**:
```bash
cargo bench
```

### Profiling

**Using flamegraph**:
```bash
cargo install flamegraph
cargo flamegraph --bin myapp
```

---

## Web Development

### Recommended Frameworks

**Axum** (Recommended for most projects):
```rust
use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/users", get(list_users))
        .route("/users/:id", get(get_user));
    
    axum::Server::bind(&"127.0.0.1:3000".parse().unwrap())
        .serve(app.into_make_service())
        .await
        .unwrap();
}
```

**Database Frameworks**:
- **SQLx** (Recommended - compile-time checked)
- **Diesel** (ORM)
- **SeaORM** (Async ORM)

---

## CLI Development

### Argument Parsing with clap

```rust
use clap::Parser;

#[derive(Parser)]
#[command(name = "myapp")]
#[command(about = "A powerful CLI tool", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Create {
        #[arg(short, long)]
        name: String,
    },
    List {
        #[arg(short, long)]
        format: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();
    // Handle commands
}
```

---

## Code Quality

### Clippy Configuration

**Recommended Settings**:
```toml
[lints.clippy]
all = "deny"
pedantic = "warn"
nursery = "warn"
```

**Run Clippy**:
```bash
cargo clippy --all-targets --all-features -- -D warnings
```

### Documentation

**Doc Comments**:
```rust
/// Creates a new user with the given email and name.
///
/// # Arguments
///
/// * `email` - The user's email address
/// * `name` - The user's full name
///
/// # Returns
///
/// Returns a new `User` instance or an error if validation fails.
///
/// # Errors
///
/// Returns `UserError::InvalidEmail` if the email is invalid.
///
/// # Examples
///
/// ```
/// let user = User::new("user@example.com", "John Doe")?;
/// assert_eq!(user.email(), "user@example.com");
/// ```
pub fn new(email: &str, name: &str) -> Result<User, UserError> {
    // Implementation
}
```

---

## Resources

### Steering Guidance
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - Rust conventions
- [Rust Code Quality](../../.ai/control-sack/rust-code-quality.md)
- [Rust Module Organization](../../.ai/control-sack/rust-module-organization.md)
- [Rust CLI Patterns](../../.ai/control-sack/rust-cli-patterns.md)

### Checklists
- [Rust Security Checklist](../../checklists/rust-security-checklist.md)
- [Rust Performance Checklist](../../checklists/rust-performance-checklist.md)
- [Rust Release Checklist](../../checklists/rust-release-checklist.md)
- [Rust Pre-Publish Checklist](../../checklists/rust-pre-publish-checklist.md)

### Templates
- [Rust Templates](../../templates/rust/)

### Boilerplates
- [Rust Axum](../../boilerplates/rust-axum/)
- [Rust CLI](../../boilerplates/rust-simple-cli/)

### Style Guide
- [Rust Style Guide](../../style-guides/rust.md)

### Knowledge Base
- [Rust Knowledge Base](./README.md)

---

## Anti-Patterns to Avoid

### ❌ Excessive Cloning
```rust
// Bad
fn process(data: Vec<String>) {
    let copy = data.clone();
}

// Good
fn process(data: &[String]) {
}
```

### ❌ Unwrap in Production Code
```rust
// Bad
let user = db.query(...).unwrap();

// Good
let user = db.query(...)?;
```

### ❌ Ignoring Errors
```rust
// Bad
let _ = save_user(&user);

// Good
save_user(&user).context("Failed to save user")?;
```

---

## Quick Reference

| Topic | Pattern | Example |
|-------|---------|---------|
| Variables | snake_case | `user_name` |
| Functions | snake_case | `create_user()` |
| Types | PascalCase | `User`, `UserService` |
| Constants | SCREAMING_SNAKE_CASE | `MAX_RETRIES` |
| Error Handling | Result<T, E> | `Result<User, UserError>` |
| Async | async/await | `async fn fetch()` |
| Testing | #[test] | `#[test] fn test_()` |
| Documentation | /// | `/// Creates a user` |

---

## Getting Help

- **Internal**: Check [Rust Troubleshooting](./troubleshooting/)
- **Community**: [Rust Users Forum](https://users.rust-lang.org/)
- **Discord**: [Rust Community Discord](https://discord.gg/rust-lang)
- **Documentation**: [Official Rust Documentation](https://doc.rust-lang.org/)
