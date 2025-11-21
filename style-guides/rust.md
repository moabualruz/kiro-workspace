# Rust Style Guide

## Overview

This style guide provides comprehensive coding standards for Rust development, covering backend services (Axum, Actix) and general Rust best practices. It follows the official Rust style guide and incorporates modern patterns for 2024-2025, emphasizing safety, performance, and idiomatic Rust code.

## Philosophy

- **Safety First**: Leverage Rust's ownership system to prevent memory errors
- **Zero-Cost Abstractions**: Write high-level code that compiles to efficient machine code
- **Explicit Over Implicit**: Make intentions clear through types and naming
- **Fearless Concurrency**: Use Rust's type system to write safe concurrent code
- **Idiomatic Rust**: Write code that feels natural in Rust, not translated from other languages

## Naming Conventions

### General Rules

- Use **snake_case** for variables, functions, modules, and macros
- Use **PascalCase** for types, traits, and enum variants
- Use **SCREAMING_SNAKE_CASE** for constants and statics
- Use **'lowercase** for lifetime parameters
- Prefix unused variables with underscore: `_unused`

### Types and Traits

```rust
// ✅ Good
struct UserRepository;
enum TaskStatus {
    Pending,
    InProgress,
    Completed,
}
trait TaskService {
    fn process(&self) -> Result<(), Error>;
}
type UserId = uuid::Uuid;

// ❌ Bad
struct user_repository;
enum taskStatus {
    pending,
    in_progress,
}
trait taskService {
}
```

### Functions and Variables

```rust
// ✅ Good
fn calculate_total_price(items: &[Item]) -> Money {
    // implementation
}

let user_name = "John Doe";
let is_processing = true;
const MAX_RETRY_ATTEMPTS: u32 = 3;
static DATABASE_URL: &str = "postgres://localhost";

// ❌ Bad
fn CalculateTotalPrice(items: &[Item]) -> Money {
}

let UserName = "John Doe";
const maxRetryAttempts: u32 = 3;
```

### Modules

```rust
// ✅ Good
mod domain {
    pub mod entities;
    pub mod value_objects;
}

mod infrastructure {
    pub mod persistence;
    pub mod http;
}

// ❌ Bad
mod Domain {
}

mod Infrastructure_Persistence {
}
```

### Lifetimes and Type Parameters

```rust
// ✅ Good
fn process<'a, T: Display>(data: &'a T) -> &'a str {
    // implementation
}

struct Cache<'a, K, V> {
    data: &'a HashMap<K, V>,
}

// Common lifetime names
'a, 'b, 'c  // Generic lifetimes
'static     // Static lifetime
```

## Code Organization

### File Structure

```rust
// src/domain/entities/task.rs

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::value_objects::{TaskId, TaskStatus};

/// Represents a task in the system.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    id: TaskId,
    title: String,
    status: TaskStatus,
    created_at: DateTime<Utc>,
}

impl Task {
    /// Creates a new task.
    pub fn new(title: String) -> Self {
        Self {
            id: TaskId::new(),
            title,
            status: TaskStatus::Pending,
            created_at: Utc::now(),
        }
    }

    pub fn id(&self) -> &TaskId {
        &self.id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn update_title(&mut self, title: String) {
        self.title = title;
    }
}
```

### Module Organization

```rust
// src/lib.rs or src/main.rs
pub mod domain {
    pub mod entities;
    pub mod repositories;
    pub mod value_objects;
}

pub mod application {
    pub mod use_cases;
    pub mod commands;
    pub mod queries;
}

pub mod infrastructure {
    pub mod persistence;
    pub mod http;
}

pub mod interfaces {
    pub mod api;
}
```

### Import Organization

Group imports in this order:

1. Standard library
2. External crates
3. Internal modules (absolute paths)
4. Internal modules (relative paths)

```rust
// ✅ Good
use std::collections::HashMap;
use std::sync::Arc;

use axum::{Router, Json};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::domain::entities::Task;
use crate::domain::repositories::TaskRepository;

use super::dto::TaskResponse;

// ❌ Bad - mixed order
use crate::domain::entities::Task;
use std::collections::HashMap;
use axum::Router;
```

## Formatting

### Indentation and Line Length

- Use **4 spaces** for indentation (rustfmt default)
- Maximum line length: **100 characters** (rustfmt default)
- Break long lines at logical points

### Braces and Blocks

```rust
// ✅ Good - opening brace on same line
fn process_task(task: &Task) -> Result<(), Error> {
    if task.is_valid() {
        save_task(task)?;
    }
    Ok(())
}

// ✅ Good - single-line blocks without braces
if condition {
    do_something();
}

// ✅ Good - match arms
match status {
    TaskStatus::Pending => process_pending(),
    TaskStatus::Completed => process_completed(),
}
```

### Function Signatures

```rust
// ✅ Good - short signature
pub fn find_by_id(id: TaskId) -> Option<Task> {
    // implementation
}

// ✅ Good - long signature on multiple lines
pub async fn create_user(
    email: String,
    name: String,
    age: u32,
    address: Address,
) -> Result<User, Error> {
    // implementation
}

// ✅ Good - with where clause
pub fn process<T, E>(
    data: T,
) -> Result<ProcessedData, E>
where
    T: Serialize + DeserializeOwned,
    E: std::error::Error,
{
    // implementation
}
```

### Struct and Enum Definitions

```rust
// ✅ Good - struct with named fields
pub struct User {
    id: UserId,
    email: String,
    name: String,
    created_at: DateTime<Utc>,
}

// ✅ Good - tuple struct
pub struct TaskId(Uuid);

// ✅ Good - enum with variants
pub enum TaskStatus {
    Pending,
    InProgress,
    Completed,
    Cancelled { reason: String },
}

// ✅ Good - enum with data
pub enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

## Ownership and Borrowing

### Ownership Patterns

```rust
// ✅ Good - take ownership when needed
pub fn process_task(task: Task) -> Result<(), Error> {
    // task is consumed here
    save_to_database(task)?;
    Ok(())
}

// ✅ Good - borrow when you don't need ownership
pub fn validate_task(task: &Task) -> bool {
    !task.title().is_empty()
}

// ✅ Good - mutable borrow for modification
pub fn update_task(task: &mut Task, title: String) {
    task.update_title(title);
}
```

### Borrowing Best Practices

```rust
// ✅ Good - return borrowed data when possible
pub fn get_title(&self) -> &str {
    &self.title
}

// ✅ Good - clone only when necessary
pub fn get_tasks(&self) -> Vec<Task> {
    self.tasks.clone() // Clone if caller needs ownership
}

// ✅ Good - use Cow for conditional cloning
use std::borrow::Cow;

pub fn process_string(s: &str) -> Cow<str> {
    if s.contains("special") {
        Cow::Owned(s.replace("special", "normal"))
    } else {
        Cow::Borrowed(s)
    }
}
```

### Lifetimes

```rust
// ✅ Good - explicit lifetimes when needed
pub struct TaskView<'a> {
    task: &'a Task,
    metadata: &'a Metadata,
}

impl<'a> TaskView<'a> {
    pub fn new(task: &'a Task, metadata: &'a Metadata) -> Self {
        Self { task, metadata }
    }

    pub fn title(&self) -> &'a str {
        self.task.title()
    }
}

// ✅ Good - lifetime elision when possible
pub fn find_task(tasks: &[Task], id: &TaskId) -> Option<&Task> {
    tasks.iter().find(|t| t.id() == id)
}
```

## Error Handling

### Result and Option

```rust
// ✅ Good - use Result for operations that can fail
pub fn parse_user(json: &str) -> Result<User, serde_json::Error> {
    serde_json::from_str(json)
}

// ✅ Good - use Option for optional values
pub fn find_user(id: UserId) -> Option<User> {
    // implementation
}

// ✅ Good - ? operator for error propagation
pub fn create_user(request: CreateUserRequest) -> Result<User, Error> {
    let email = validate_email(&request.email)?;
    let user = User::new(email, request.name);
    save_user(&user)?;
    Ok(user)
}
```

### Custom Error Types

```rust
// ✅ Good - use thiserror for custom errors
use thiserror::Error;

#[derive(Error, Debug)]
pub enum UserError {
    #[error("User not found: {0}")]
    NotFound(UserId),

    #[error("Invalid email: {0}")]
    InvalidEmail(String),

    #[error("Duplicate email: {0}")]
    DuplicateEmail(String),

    #[error("Database error")]
    Database(#[from] sqlx::Error),
}

// Usage
pub fn get_user(id: UserId) -> Result<User, UserError> {
    repository.find_by_id(id)
        .ok_or(UserError::NotFound(id))
}
```

### Error Context with anyhow

```rust
// ✅ Good - use anyhow for application errors
use anyhow::{Context, Result};

pub async fn load_config(path: &str) -> Result<Config> {
    let content = tokio::fs::read_to_string(path)
        .await
        .context("Failed to read config file")?;

    let config: Config = toml::from_str(&content)
        .context("Failed to parse config")?;

    Ok(config)
}
```

### Avoid unwrap and expect in Production

```rust
// ❌ Bad - unwrap can panic
let user = find_user(id).unwrap();

// ✅ Good - handle errors explicitly
let user = find_user(id)
    .ok_or(UserError::NotFound(id))?;

// ✅ Good - use expect only for truly impossible cases
let config = CONFIG.get()
    .expect("Config must be initialized before use");

// ✅ Good - use unwrap_or for defaults
let port = env::var("PORT")
    .ok()
    .and_then(|p| p.parse().ok())
    .unwrap_or(8080);
```

## Type System and Traits

### Newtype Pattern

```rust
// ✅ Good - use newtype for type safety
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(Uuid);

impl UserId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_string(s: &str) -> Result<Self, uuid::Error> {
        Ok(Self(Uuid::parse_str(s)?))
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

// ✅ Good - implement Display for user-facing output
impl std::fmt::Display for UserId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
```

### Trait Implementation

```rust
// ✅ Good - implement common traits
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    id: TaskId,
    title: String,
}

// ✅ Good - custom trait implementation
impl Default for Task {
    fn default() -> Self {
        Self {
            id: TaskId::new(),
            title: String::new(),
        }
    }
}

// ✅ Good - trait bounds
pub fn process<T>(item: T) -> String
where
    T: Display + Debug,
{
    format!("{} - {:?}", item, item)
}
```

### Associated Types vs Generic Parameters

```rust
// ✅ Good - use associated types for single implementation
pub trait Repository {
    type Entity;
    type Error;

    fn find_by_id(&self, id: Uuid) -> Result<Self::Entity, Self::Error>;
}

// ✅ Good - use generic parameters for multiple implementations
pub trait Processor<T> {
    fn process(&self, item: T) -> Result<(), Error>;
}
```

## Async Programming with Tokio

### Async Functions

```rust
// ✅ Good - async function
pub async fn fetch_user(id: UserId) -> Result<User, Error> {
    let user = sqlx::query_as!(
        User,
        "SELECT * FROM users WHERE id = $1",
        id.as_uuid()
    )
    .fetch_one(&pool)
    .await?;

    Ok(user)
}

// ✅ Good - async trait methods (with async-trait)
use async_trait::async_trait;

#[async_trait]
pub trait UserRepository {
    async fn find_by_id(&self, id: UserId) -> Result<Option<User>, Error>;
    async fn save(&self, user: &User) -> Result<(), Error>;
}
```

### Concurrent Operations

```rust
// ✅ Good - use join! for concurrent operations
use tokio::join;

pub async fn fetch_user_data(user_id: UserId) -> Result<UserData, Error> {
    let (profile, settings, preferences) = join!(
        fetch_profile(user_id),
        fetch_settings(user_id),
        fetch_preferences(user_id),
    );

    Ok(UserData {
        profile: profile?,
        settings: settings?,
        preferences: preferences?,
    })
}

// ✅ Good - use select! for racing operations
use tokio::select;

pub async fn fetch_with_timeout(id: UserId) -> Result<User, Error> {
    select! {
        result = fetch_user(id) => result,
        _ = tokio::time::sleep(Duration::from_secs(5)) => {
            Err(Error::Timeout)
        }
    }
}
```

### Spawning Tasks

```rust
// ✅ Good - spawn background tasks
pub async fn process_in_background(task: Task) {
    tokio::spawn(async move {
        if let Err(e) = process_task(task).await {
            eprintln!("Background task failed: {}", e);
        }
    });
}

// ✅ Good - use JoinHandle for awaitable tasks
pub async fn process_batch(tasks: Vec<Task>) -> Result<(), Error> {
    let handles: Vec<_> = tasks
        .into_iter()
        .map(|task| tokio::spawn(async move { process_task(task).await }))
        .collect();

    for handle in handles {
        handle.await??;
    }

    Ok(())
}
```

### Shared State

```rust
// ✅ Good - use Arc for shared ownership
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Database>,
    pub cache: Arc<RwLock<Cache>>,
}

// ✅ Good - use RwLock for read-heavy workloads
pub async fn get_cached_value(
    cache: &Arc<RwLock<Cache>>,
    key: &str,
) -> Option<String> {
    cache.read().await.get(key).cloned()
}

pub async fn set_cached_value(
    cache: &Arc<RwLock<Cache>>,
    key: String,
    value: String,
) {
    cache.write().await.insert(key, value);
}
```

## Axum Specific Patterns

### Router Setup

```rust
// ✅ Good - organized router
use axum::{
    Router,
    routing::{get, post},
};

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .nest("/api", api_routes())
        .with_state(state)
}

fn api_routes() -> Router<AppState> {
    Router::new()
        .nest("/users", user_routes())
        .nest("/tasks", task_routes())
}

fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_users).post(create_user))
        .route("/:id", get(get_user).put(update_user).delete(delete_user))
}
```

### Handlers

```rust
// ✅ Good - handler with extractors
use axum::{
    extract::{Path, State, Json},
    http::StatusCode,
    response::IntoResponse,
};

pub async fn create_user(
    State(state): State<AppState>,
    Json(request): Json<CreateUserRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user = state.user_service.create_user(request).await?;

    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<User>, AppError> {
    let user_id = UserId::from_string(&id)?;
    let user = state.user_service.find_by_id(user_id).await?
        .ok_or(AppError::NotFound)?;

    Ok(Json(user))
}
```

### Error Handling in Axum

```rust
// ✅ Good - custom error type with IntoResponse
use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

pub enum AppError {
    NotFound,
    BadRequest(String),
    Internal(anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "Resource not found"),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.as_str()),
            AppError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error",
            ),
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}

// Implement From for common error types
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Internal(err.into())
    }
}
```

### Middleware

```rust
// ✅ Good - custom middleware
use axum::{
    middleware::{self, Next},
    http::Request,
    response::Response,
};

pub async fn logging_middleware<B>(
    req: Request<B>,
    next: Next<B>,
) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();

    let response = next.run(req).await;

    tracing::info!(
        method = %method,
        uri = %uri,
        status = %response.status(),
        "Request processed"
    );

    response
}

// Apply middleware
let app = Router::new()
    .route("/", get(handler))
    .layer(middleware::from_fn(logging_middleware));
```

## Actix-Web Specific Patterns

### App Configuration

```rust
// ✅ Good - actix-web app setup
use actix_web::{web, App, HttpServer};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let app_state = web::Data::new(AppState::new().await);

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .configure(configure_routes)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .service(user_routes())
            .service(task_routes())
    );
}
```

### Handlers

```rust
// ✅ Good - actix-web handler
use actix_web::{web, HttpResponse, Result};

pub async fn create_user(
    state: web::Data<AppState>,
    request: web::Json<CreateUserRequest>,
) -> Result<HttpResponse> {
    let user = state.user_service.create_user(request.into_inner()).await
        .map_err(|e| actix_web::error::ErrorInternalServerError(e))?;

    Ok(HttpResponse::Created().json(user))
}

pub async fn get_user(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> Result<HttpResponse> {
    let user_id = UserId::from_string(&path.into_inner())
        .map_err(|e| actix_web::error::ErrorBadRequest(e))?;

    let user = state.user_service.find_by_id(user_id).await
        .map_err(|e| actix_web::error::ErrorInternalServerError(e))?
        .ok_or_else(|| actix_web::error::ErrorNotFound("User not found"))?;

    Ok(HttpResponse::Ok().json(user))
}
```

## Testing

### Unit Tests

```rust
// ✅ Good - unit test structure
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_creation() {
        // Arrange
        let title = "Test Task".to_string();

        // Act
        let task = Task::new(title.clone());

        // Assert
        assert_eq!(task.title(), title);
        assert_eq!(task.status(), &TaskStatus::Pending);
    }

    #[test]
    fn test_task_title_update() {
        // Arrange
        let mut task = Task::new("Original".to_string());
        let new_title = "Updated".to_string();

        // Act
        task.update_title(new_title.clone());

        // Assert
        assert_eq!(task.title(), new_title);
    }

    #[test]
    #[should_panic(expected = "Title cannot be empty")]
    fn test_empty_title_panics() {
        Task::new(String::new());
    }
}
```

### Async Tests

```rust
// ✅ Good - async test with tokio
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fetch_user() {
        // Arrange
        let user_id = UserId::new();
        let repository = MockUserRepository::new();

        // Act
        let result = repository.find_by_id(user_id).await;

        // Assert
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_concurrent_operations() {
        // Arrange
        let ids = vec![UserId::new(), UserId::new()];

        // Act
        let results = futures::future::join_all(
            ids.iter().map(|id| fetch_user(*id))
        ).await;

        // Assert
        assert_eq!(results.len(), 2);
    }
}
```

### Property-Based Testing

```rust
// ✅ Good - property-based testing with proptest
#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn test_user_id_roundtrip(id in any::<u128>()) {
            let user_id = UserId::from_u128(id);
            let serialized = user_id.to_string();
            let deserialized = UserId::from_string(&serialized).unwrap();

            prop_assert_eq!(user_id, deserialized);
        }
    }
}
```

## Documentation

### Doc Comments

```rust
/// Represents a user in the system.
///
/// # Examples
///
/// ```
/// use myapp::domain::User;
///
/// let user = User::new("user@example.com", "John Doe");
/// assert_eq!(user.email(), "user@example.com");
/// ```
pub struct User {
    id: UserId,
    email: String,
    name: String,
}

impl User {
    /// Creates a new user with the given email and name.
    ///
    /// # Arguments
    ///
    /// * `email` - The user's email address
    /// * `name` - The user's full name
    ///
    /// # Returns
    ///
    /// A new `User` instance with a generated ID
    ///
    /// # Examples
    ///
    /// ```
    /// let user = User::new("user@example.com", "John Doe");
    /// ```
    pub fn new(email: String, name: String) -> Self {
        Self {
            id: UserId::new(),
            email,
            name,
        }
    }

    /// Returns the user's email address.
    pub fn email(&self) -> &str {
        &self.email
    }
}
```

### Module Documentation

```rust
//! Domain entities for the application.
//!
//! This module contains the core business entities that represent
//! the fundamental concepts in the domain model.
//!
//! # Examples
//!
//! ```
//! use myapp::domain::entities::User;
//!
//! let user = User::new("user@example.com", "John Doe");
//! ```

pub mod user;
pub mod task;
```

## Tooling

### rustfmt

Configure rustfmt in `rustfmt.toml`:

```toml
edition = "2021"
max_width = 100
hard_tabs = false
tab_spaces = 4
newline_style = "Auto"
use_small_heuristics = "Default"
reorder_imports = true
reorder_modules = true
remove_nested_parens = true
```

### Clippy

Enable clippy lints in `Cargo.toml`:

```toml
[lints.clippy]
all = "warn"
pedantic = "warn"
nursery = "warn"
cargo = "warn"

# Allow some pedantic lints
module_name_repetitions = "allow"
missing_errors_doc = "allow"
```

Run clippy:

```bash
cargo clippy -- -D warnings
```

### Cargo Commands

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Run clippy
cargo clippy

# Run tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Build release
cargo build --release

# Check without building
cargo check
```

## Common Idioms

### Builder Pattern

```rust
// ✅ Good - builder pattern
pub struct UserBuilder {
    email: String,
    name: String,
    age: Option<u32>,
    address: Option<Address>,
}

impl UserBuilder {
    pub fn new(email: String, name: String) -> Self {
        Self {
            email,
            name,
            age: None,
            address: None,
        }
    }

    pub fn age(mut self, age: u32) -> Self {
        self.age = Some(age);
        self
    }

    pub fn address(mut self, address: Address) -> Self {
        self.address = Some(address);
        self
    }

    pub fn build(self) -> User {
        User {
            id: UserId::new(),
            email: self.email,
            name: self.name,
            age: self.age,
            address: self.address,
        }
    }
}

// Usage
let user = UserBuilder::new("user@example.com".to_string(), "John".to_string())
    .age(30)
    .address(address)
    .build();
```

### Iterator Chains

```rust
// ✅ Good - use iterator methods
let active_users: Vec<_> = users
    .iter()
    .filter(|u| u.is_active())
    .map(|u| u.email())
    .collect();

// ✅ Good - early return with find
let admin = users
    .iter()
    .find(|u| u.is_admin())
    .ok_or(Error::NoAdminFound)?;
```

### Pattern Matching

```rust
// ✅ Good - exhaustive matching
match result {
    Ok(value) => process(value),
    Err(e) => handle_error(e),
}

// ✅ Good - if let for single pattern
if let Some(user) = find_user(id) {
    process_user(user);
}

// ✅ Good - while let for iteration
while let Some(item) = iterator.next() {
    process_item(item);
}
```

## CLI Application Patterns

### Clap v4 Derive Macros

Use clap v4 derive macros for modern, declarative CLI argument parsing:

```rust
// ✅ Good - clap v4 derive macros
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "myapp")]
#[command(about = "A powerful CLI tool", long_about = None)]
#[command(version = "1.0.0")]
#[command(author = "Your Name")]
struct Cli {
    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Configuration file path
    #[arg(short, long)]
    config: Option<String>,

    /// Number of threads to use
    #[arg(short, long, default_value = "4")]
    threads: usize,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Process files
    Process {
        /// Input file path
        #[arg(value_name = "FILE")]
        input: String,

        /// Output file path
        #[arg(short, long)]
        output: Option<String>,

        /// Force overwrite existing files
        #[arg(short, long)]
        force: bool,
    },

    /// Show configuration
    Config {
        /// Show all settings
        #[arg(long)]
        all: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Process { input, output, force } => {
            process_files(&input, output, force, cli.verbose);
        }
        Commands::Config { all } => {
            show_config(all);
        }
    }
}
```

### Command Hierarchies and Subcommands

```rust
// ✅ Good - nested subcommands
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// User management commands
    User {
        #[command(subcommand)]
        command: UserCommands,
    },

    /// Task management commands
    Task {
        #[command(subcommand)]
        command: TaskCommands,
    },
}

#[derive(Subcommand)]
enum UserCommands {
    /// Create a new user
    Create {
        #[arg(value_name = "EMAIL")]
        email: String,

        #[arg(value_name = "NAME")]
        name: String,
    },

    /// List all users
    List {
        #[arg(short, long)]
        format: Option<String>,
    },

    /// Delete a user
    Delete {
        #[arg(value_name = "ID")]
        id: String,
    },
}

#[derive(Subcommand)]
enum TaskCommands {
    /// Create a new task
    Create {
        #[arg(value_name = "TITLE")]
        title: String,
    },

    /// List tasks
    List,
}
```

### Argument Validation

```rust
// ✅ Good - validate arguments
use clap::Parser;

#[derive(Parser)]
struct Args {
    /// Port number (1-65535)
    #[arg(short, long, value_parser = clap::value_parser!(u16).range(1..))]
    port: u16,

    /// Log level
    #[arg(short, long, value_parser = ["debug", "info", "warn", "error"])]
    log_level: String,

    /// Number of workers
    #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..=1000))]
    workers: u32,
}

// ✅ Good - custom validation
use clap::Parser;

#[derive(Parser)]
struct Args {
    /// Input file (must exist)
    #[arg(value_name = "FILE", value_parser = clap::builder::PathBufValueParser::new())]
    input: std::path::PathBuf,
}

fn main() {
    let args = Args::parse();
    if !args.input.exists() {
        eprintln!("Error: Input file does not exist: {:?}", args.input);
        std::process::exit(1);
    }
}
```

### Shell Completion Generation

```rust
// ✅ Good - generate shell completions
use clap::{Parser, Subcommand};
use clap_complete::{generate, Generator};
use std::io;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate shell completions
    Completions {
        /// Shell type
        #[arg(value_parser = ["bash", "zsh", "fish", "powershell"])]
        shell: String,
    },
}

fn print_completions<G: Generator>(gen: G, cmd: &mut clap::Command) {
    generate(gen, cmd, cmd.get_name().to_string(), &mut io::stdout());
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Completions { shell } => {
            let mut cmd = Cli::command();
            match shell.as_str() {
                "bash" => print_completions(clap_complete::shells::Bash, &mut cmd),
                "zsh" => print_completions(clap_complete::shells::Zsh, &mut cmd),
                "fish" => print_completions(clap_complete::shells::Fish, &mut cmd),
                "powershell" => print_completions(clap_complete::shells::PowerShell, &mut cmd),
                _ => eprintln!("Unknown shell: {}", shell),
            }
        }
    }
}

// Usage in Cargo.toml:
// [build]
// script = "build.rs"
//
// In build.rs:
// use clap_complete::{generate, shells};
// use std::env;
// use std::path::PathBuf;
//
// fn main() {
//     let outdir = PathBuf::from(env::var("OUT_DIR").unwrap());
//     let mut cmd = Cli::command();
//     generate(shells::Bash, &mut cmd, "myapp", &outdir);
// }
```

### Interactive Prompts

```rust
// ✅ Good - interactive prompts with inquire
use inquire::{Text, Confirm, Select};

fn interactive_user_creation() -> Result<(), Box<dyn std::error::Error>> {
    let email = Text::new("Email:")
        .with_validator(|input: &str| {
            if input.contains('@') {
                Ok(())
            } else {
                Err("Invalid email format")
            }
        })
        .prompt()?;

    let name = Text::new("Name:").prompt()?;

    let is_admin = Confirm::new("Is admin?")
        .with_default(false)
        .prompt()?;

    let role = Select::new(
        "Select role:",
        vec!["user", "moderator", "admin"],
    )
    .prompt()?;

    println!("Creating user: {} ({}) - Role: {}", name, email, role);
    Ok(())
}

// ✅ Good - interactive prompts with dialoguer
use dialoguer::{Input, Confirm, Select};

fn interactive_config() -> Result<(), Box<dyn std::error::Error>> {
    let port: u16 = Input::new()
        .with_prompt("Port")
        .default(8080)
        .interact_text()?;

    let enable_tls = Confirm::new()
        .with_prompt("Enable TLS?")
        .default(false)
        .interact()?;

    let log_level = Select::new()
        .with_prompt("Log level")
        .items(&["debug", "info", "warn", "error"])
        .default(1)
        .interact()?;

    println!("Configuration: port={}, tls={}, log_level={}", port, enable_tls, log_level);
    Ok(())
}
```

### Configuration Management

```rust
// ✅ Good - configuration with config crate
use config::{Config, ConfigError, Environment, File};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub pool_size: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LoggingConfig {
    pub level: String,
    pub format: String,
}

impl AppConfig {
    pub fn from_file(path: &str) -> Result<Self, ConfigError> {
        let config = Config::builder()
            // Load from file
            .add_source(File::with_name(path))
            // Override with environment variables
            .add_source(Environment::with_prefix("APP").try_parsing(true).separator("_"))
            .build()?;

        config.try_deserialize()
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        let config = Config::builder()
            .add_source(Environment::with_prefix("APP").try_parsing(true).separator("_"))
            .build()?;

        config.try_deserialize()
    }
}

// Usage
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = AppConfig::from_file("config.toml")
        .or_else(|_| AppConfig::from_env())?;

    println!("Server: {}:{}", config.server.host, config.server.port);
    Ok(())
}
```

### Output Formatting

```rust
// ✅ Good - colored output
use colored::*;

fn print_status(status: &str, message: &str) {
    match status {
        "success" => println!("{} {}", "✓".green(), message.green()),
        "error" => println!("{} {}", "✗".red(), message.red()),
        "warning" => println!("{} {}", "⚠".yellow(), message.yellow()),
        "info" => println!("{} {}", "ℹ".blue(), message.blue()),
        _ => println!("{}", message),
    }
}

// ✅ Good - JSON output
use serde_json::json;

fn output_json<T: serde::Serialize>(data: &T) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(data)?;
    println!("{}", json);
    Ok(())
}

// ✅ Good - progress bars with indicatif
use indicatif::{ProgressBar, ProgressStyle};

fn process_items(items: Vec<String>) {
    let pb = ProgressBar::new(items.len() as u64);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})")
            .unwrap()
            .progress_chars("#>-"),
    );

    for item in items {
        // Process item
        pb.inc(1);
    }

    pb.finish_with_message("Done!");
}

// ✅ Good - tables with prettytable
use prettytable::{Table, cell, row};

fn print_users_table(users: &[User]) {
    let mut table = Table::new();
    table.add_row(row!["ID", "Name", "Email", "Status"]);

    for user in users {
        table.add_row(row![user.id, user.name, user.email, user.status]);
    }

    table.printstd();
}
```

### Error Message Patterns

```rust
// ✅ Good - user-friendly error messages
use std::fmt;

#[derive(Debug)]
pub enum CliError {
    FileNotFound(String),
    InvalidFormat(String),
    ProcessingFailed(String),
    ConfigError(String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CliError::FileNotFound(path) => {
                write!(f, "Error: File not found: {}", path)
            }
            CliError::InvalidFormat(format) => {
                write!(f, "Error: Invalid format: {}. Supported formats: json, yaml, toml", format)
            }
            CliError::ProcessingFailed(reason) => {
                write!(f, "Error: Processing failed: {}", reason)
            }
            CliError::ConfigError(reason) => {
                write!(f, "Error: Configuration error: {}", reason)
            }
        }
    }
}

impl std::error::Error for CliError {}

// ✅ Good - exit codes
fn main() {
    match run() {
        Ok(_) => std::process::exit(0),
        Err(e) => {
            eprintln!("{}", e);
            match e {
                CliError::FileNotFound(_) => std::process::exit(2),
                CliError::InvalidFormat(_) => std::process::exit(3),
                CliError::ProcessingFailed(_) => std::process::exit(1),
                CliError::ConfigError(_) => std::process::exit(4),
            }
        }
    }
}

// ✅ Good - error context with anyhow
use anyhow::{Context, Result};

fn load_and_process(path: &str) -> Result<()> {
    let content = std::fs::read_to_string(path)
        .context(format!("Failed to read file: {}", path))?;

    let data: serde_json::Value = serde_json::from_str(&content)
        .context("Failed to parse JSON. Ensure the file contains valid JSON")?;

    process_data(&data)
        .context("Failed to process data")?;

    Ok(())
}
```

### REPL-like Interfaces

```rust
// ✅ Good - REPL with rustyline
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;

fn run_repl() -> rustyline::Result<()> {
    let mut rl = DefaultEditor::new()?;

    loop {
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                rl.add_history_entry(line.as_str())?;
                match process_command(&line) {
                    Ok(output) => println!("{}", output),
                    Err(e) => eprintln!("Error: {}", e),
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("^C");
                break;
            }
            Err(ReadlineError::Eof) => {
                println!("^D");
                break;
            }
            Err(err) => {
                println!("Error: {:?}", err);
                break;
            }
        }
    }

    Ok(())
}

fn process_command(input: &str) -> Result<String, String> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    match parts.as_slice() {
        ["help"] => Ok("Available commands: help, exit, process <file>".to_string()),
        ["exit"] => std::process::exit(0),
        ["process", file] => process_file(file),
        _ => Err("Unknown command".to_string()),
    }
}
```

## Summary

- Follow official Rust style guide and use rustfmt
- Leverage ownership system for memory safety
- Use Result and Option for error handling
- Write idiomatic async code with tokio
- Implement comprehensive tests
- Use clippy for code quality
- Document public APIs with doc comments
- Follow framework-specific patterns (Axum, Actix)
- Use clap v4 derive macros for CLI argument parsing
- Implement shell completion generation for better UX
- Use interactive prompts for user-friendly CLIs
- Manage configuration with config crate and environment variables
- Format output with colored, prettytable, and indicatif
- Provide clear, actionable error messages with proper exit codes
