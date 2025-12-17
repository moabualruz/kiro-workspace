# SRP Implementation - Rust

## Variable Level SRP

### ❌ Violations
```rust
// Multiple responsibilities in one variable
let user_data = "John|25|Engineer|New York".to_string();

// Mixed data types (Rust prevents this at compile time)
let config = vec!["debug", 8080, true]; // Compilation error
```

### ✅ Compliant
```rust
// Single responsibility per variable
let user_name = "John".to_string();
let user_age = 25;
let user_role = "Engineer".to_string();
let user_city = "New York".to_string();

// Clear typing with structs
#[derive(Debug, Clone)]
struct User {
    name: String,
    age: u32,
    role: String,
    city: String,
}
```

## Function Level SRP

### ❌ Violations
```rust
// Multiple operations
fn process_user(user: &User) -> Result<(), Error> {
    validate_user(user)?;      // Validation
    save_to_database(user)?;   // Persistence
    send_email(user)?;         // Notification
    log_activity(user)?;       // Logging
    Ok(())
}

// Flag parameters
fn save_data(data: &Data, validate: bool, log: bool) -> Result<(), Error> {
    if validate { validate_data(data)?; }
    save_to_db(data)?;
    if log { log_operation(data); }
    Ok(())
}
```

### ✅ Compliant
```rust
// Single responsibility per function
fn validate_user(user: &User) -> Result<(), ValidationError> {
    if user.name.is_empty() {
        return Err(ValidationError::MissingName);
    }
    if user.age < 18 {
        return Err(ValidationError::TooYoung);
    }
    Ok(())
}

fn save_user_to_database(user: &User) -> Result<i64, DatabaseError> {
    database::save_user(user)
}

fn send_welcome_email(user: &User) -> Result<(), EmailError> {
    email_service::send_welcome_email(&user.email)
}

fn log_user_creation(user: &User) -> Result<(), LogError> {
    log::info!("User created: {}", user.name);
    Ok(())
}
```

## Struct/Impl Level SRP

### ❌ Violations
```rust
// Single struct with multiple responsibilities
struct UserService {
    db: Database,
    email: EmailService,
    logger: Logger,
}

impl UserService {
    fn register_user(&self, user_data: UserData) -> Result<User, Error> {
        // Validation
        if user_data.age < 18 {
            return Err(Error::Validation("Too young".to_string()));
        }

        // Persistence
        let user = User::from(user_data);
        self.db.save_user(&user)?;

        // Email
        self.email.send_welcome(&user.email)?;

        // Logging
        self.logger.info(&format!("User registered: {}", user.id));

        Ok(user)
    }
}
```

### ✅ Compliant
```rust
// Separate structs for each responsibility
struct UserValidator;

impl UserValidator {
    fn validate(&self, user_data: &UserData) -> Result<(), ValidationError> {
        if user_data.age < 18 {
            return Err(ValidationError::TooYoung);
        }
        Ok(())
    }
}

struct UserRepository {
    db: Database,
}

impl UserRepository {
    fn save(&self, user: &User) -> Result<(), DatabaseError> {
        self.db.save_user(user)
    }
}

struct EmailService {
    mailer: Mailer,
}

impl EmailService {
    fn send_welcome(&self, email: &str) -> Result<(), EmailError> {
        self.mailer.send(email, "Welcome!", "welcome.html")
    }
}

struct UserService {
    validator: UserValidator,
    repository: UserRepository,
    email_service: EmailService,
    logger: Logger,
}

impl UserService {
    fn register_user(&self, user_data: UserData) -> Result<User, ServiceError> {
        // Orchestration only - delegates to focused components
        self.validator.validate(&user_data)?;
        let user = User::from(user_data);
        self.repository.save(&user)?;
        self.email_service.send_welcome(&user.email)?;
        self.logger.info(&format!("User registered: {}", user.id));
        Ok(user)
    }
}
```

## Module Level SRP

### ❌ Violations
```rust
// lib.rs - Multiple concerns
pub mod user_validation;    // Input validation
pub mod user_persistence;   // Database operations
pub mod user_email;         // Email notifications
pub mod user_logging;       // Activity logging
pub mod user_api;           // HTTP handlers

// All mixed in one module
pub fn process_user(user: User) -> Result<(), Error> {
    user_validation::validate(&user)?;
    user_persistence::save(&user)?;
    user_email::send_welcome(&user)?;
    user_logging::log_creation(&user)?;
    Ok(())
}
```

### ✅ Compliant
```rust
// Focused modules
pub mod domain {
    // Business rules only
    pub struct User { /* domain logic */ }
}

pub mod infrastructure {
    pub mod persistence {
        // Data access only
        pub struct UserRepository { /* persistence logic */ }
    }

    pub mod email {
        // Communication only
        pub struct EmailService { /* email logic */ }
    }

    pub mod logging {
        // Observability only
        pub struct Logger { /* logging logic */ }
    }
}

pub mod application {
    // Orchestration only
    use super::domain::User;
    use super::infrastructure::*;

    pub struct UserService {
        repo: persistence::UserRepository,
        email: email::EmailService,
        logger: logging::Logger,
    }

    impl UserService {
        pub fn register_user(&self, user_data: UserData) -> Result<User, Error> {
            let user = User::new(user_data)?;
            self.repo.save(&user)?;
            self.email.send_welcome(&user)?;
            self.logger.log_creation(&user)?;
            Ok(user)
        }
    }
}

pub mod presentation {
    // HTTP interface only
    pub mod api {
        // HTTP handlers only
        pub fn create_user(request: HttpRequest) -> HttpResponse {
            // HTTP logic only
        }
    }
}
```

## Trait Level SRP

### ❌ Violations
```rust
// Single trait with multiple responsibilities
trait UserService {
    fn validate(&self, user: &User) -> Result<(), Error>;     // Validation
    fn save(&self, user: &User) -> Result<(), Error>;         // Persistence
    fn send_email(&self, user: &User) -> Result<(), Error>;   // Email
    fn log(&self, user: &User) -> Result<(), Error>;          // Logging
    fn handle_request(&self, req: HttpRequest) -> HttpResponse; // HTTP
}
```

### ✅ Compliant
```rust
// Interface segregation - focused traits
trait UserValidator {
    fn validate(&self, user: &User) -> Result<(), ValidationError>;
}

trait UserRepository {
    fn save(&self, user: &User) -> Result<(), DatabaseError>;
}

trait EmailService {
    fn send_welcome(&self, email: &str) -> Result<(), EmailError>;
}

trait Logger {
    fn log_user_creation(&self, user_id: &str) -> Result<(), LogError>;
}

trait UserService {
    // Orchestration only - depends on focused traits
    fn register_user(&self, user_data: UserData) -> Result<User, ServiceError>;
}
```

## Error Handling SRP

### ❌ Violations
```rust
// Generic error type handling multiple concerns
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Validation error: {0}")]
    Validation(String),           // Input validation

    #[error("Database error: {0}")]
    Database(String),             // Data persistence

    #[error("Email error: {0}")]
    Email(String),                // Communication

    #[error("Log error: {0}")]
    Log(String),                  // Observability

    #[error("HTTP error: {0}")]
    Http(String),                 // Network/HTTP
}
```

### ✅ Compliant
```rust
// Focused error types for each concern
#[derive(Debug, thiserror::Error)]
#[error("Validation failed: {message}")]
pub struct ValidationError {
    pub message: String,
}

#[derive(Debug, thiserror::Error)]
#[error("Database operation failed: {message}")]
pub struct DatabaseError {
    pub message: String,
    pub operation: String,
}

#[derive(Debug, thiserror::Error)]
#[error("Email sending failed: {message}")]
pub struct EmailError {
    pub message: String,
    pub recipient: String,
}

#[derive(Debug, thiserror::Error)]
#[error("Logging failed: {message}")]
pub struct LogError {
    pub message: String,
}

// Service-level error that composes focused errors
#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("Validation failed: {0}")]
    Validation(#[from] ValidationError),

    #[error("Database error: {0}")]
    Database(#[from] DatabaseError),

    #[error("Email error: {0}")]
    Email(#[from] EmailError),

    #[error("Logging error: {0}")]
    Log(#[from] LogError),
}
```

## Testing SRP

### ❌ Violations
```rust
// ❌ VIOLATION: Tests mixed with source code
// src/user_service.rs contains both implementation and tests
pub fn validate_user(user: &User) -> Result<(), Error> {
    // Implementation code
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_user_registration() {
        // Tests validation, persistence, email, logging
        let user = create_test_user();
        assert!(validate_user(&user).is_ok());      // Validation
        assert!(save_user(&user).is_ok());          // Persistence
        assert_eq!(email_service.sent_emails(), 1); // Email
        assert_eq!(logger.logs().len(), 2);         // Logging
    }
}
```

### ✅ Compliant
```rust
// ✅ COMPLIANT: Production code only in src/
// src/user_service.rs
pub fn validate_user(user: &User) -> Result<(), Error> {
    // Implementation code only
    Ok(())
}

// ✅ COMPLIANT: Tests isolated in tests/ directory
// tests/user_validator_tests.rs
#[cfg(test)]
mod user_validator_tests {
    use super::*;

    #[test]
    fn test_validates_user_name() {
        let validator = UserValidator;
        assert!(validator.validate_name("John").is_ok());
        assert!(validator.validate_name("").is_err());
    }

    #[test]
    fn test_validates_user_age() {
        let validator = UserValidator;
        assert!(validator.validate_age(25).is_ok());
        assert!(validator.validate_age(15).is_err());
    }
}

// tests/user_repository_tests.rs
#[cfg(test)]
mod user_repository_tests {
    use super::*;

    #[test]
    fn test_saves_user() {
        let repo = UserRepository::new(test_db());
        let user = create_test_user();
        assert!(repo.save(&user).is_ok());
    }

    #[test]
    fn test_finds_user_by_id() {
        let repo = UserRepository::new(test_db());
        let user = create_test_user();
        repo.save(&user).unwrap();
        let found = repo.find_by_id(user.id).unwrap();
        assert_eq!(found.id, user.id);
    }
}

// tests/email_service_tests.rs
#[cfg(test)]
mod email_service_tests {
    use super::*;

    #[test]
    fn test_sends_welcome_email() {
        let service = EmailService::new(test_mailer());
        let user = create_test_user();
        assert!(service.send_welcome(&user.email).is_ok());
        assert_eq!(service.sent_emails(), 1);
    }
}
```

## Async/Await SRP

### ❌ Violations
```rust
// Multiple async operations in one function
async fn process_order(order: Order) -> Result<(), Error> {
    // Validation
    validate_order(&order).await?;

    // Persistence
    save_order(&order).await?;

    // External service calls
    update_inventory(&order).await?;
    process_payment(&order).await?;

    // Notifications
    send_order_confirmation(&order).await?;
    notify_warehouse(&order).await?;

    // Logging
    log_order_processed(&order).await?;

    Ok(())
}
```

### ✅ Compliant
```rust
// Focused async functions
async fn validate_order(order: &Order) -> Result<(), ValidationError> {
    // Validation logic only
    Ok(())
}

async fn persist_order(order: &Order) -> Result<i64, DatabaseError> {
    // Persistence only
    Ok(123)
}

async fn process_payment(order: &Order) -> Result<PaymentResult, PaymentError> {
    // Payment processing only
    Ok(PaymentResult::Success)
}

async fn send_notifications(order: &Order) -> Result<(), NotificationError> {
    // Notifications only
    Ok(())
}

async fn log_order(order: &Order) -> Result<(), LogError> {
    // Logging only
    Ok(())
}

// Orchestration function
async fn process_order(order: Order) -> Result<(), ServiceError> {
    validate_order(&order).await?;
    persist_order(&order).await?;
    process_payment(&order).await?;
    send_notifications(&order).await?;
    log_order(&order).await?;
    Ok(())
}
```

## Tools for SRP Enforcement

### Clippy Lints
```toml
# Cargo.toml
[lints.clippy]
# SRP-related lints
too_many_arguments = "warn"
fn_params_excessive = "warn"
struct_excessive_bools = "warn"
large_enum_variant = "warn"
```

### Code Analysis Tools
- **Clippy**: Comprehensive Rust linter with SRP-related rules
- **Rust Analyzer**: IDE support for refactoring and analysis
- **Cargo Geiger**: Security-focused dependency analysis
- **Cargo Deny**: License and dependency checking

### Testing Frameworks
- **rstest**: Fixture-based testing for isolated tests
- **proptest**: Property-based testing for complex behaviors
- **cargo-tarpaulin**: Code coverage analysis
- **cargo-mutants**: Mutation testing for test quality

### Metrics Tools
- **cargo-cyclomatic**: Cyclomatic complexity analysis
- **cargo-count**: Lines of code and other metrics
- **cargo-deps**: Dependency graph analysis
- **cargo-udeps**: Unused dependency detection

## Common Rust SRP Patterns

### 1. Newtype Pattern for Single Responsibility Types
```rust
// Strong typing prevents mixing responsibilities
#[derive(Debug, Clone)]
pub struct UserId(String);

#[derive(Debug, Clone)]
pub struct Email(String);

#[derive(Debug, Clone)]
pub struct UserName(String);

// Each type has one clear purpose
impl UserId {
    pub fn new(id: String) -> Self { UserId(id) }
    pub fn value(&self) -> &str { &self.0 }
}

impl Email {
    pub fn new(email: String) -> Result<Self, ValidationError> {
        // Email validation only
        Ok(Email(email))
    }
}
```

### 2. Extension Traits for Focused Functionality
```rust
// Core domain model
#[derive(Debug, Clone)]
pub struct User {
    pub id: UserId,
    pub name: UserName,
    pub email: Email,
}

// Focused extension traits
pub trait UserValidation {
    fn validate(&self) -> Result<(), ValidationError>;
}

pub trait UserPersistence {
    fn save(&self, db: &Database) -> Result<(), DatabaseError>;
}

pub trait UserCommunication {
    fn send_welcome_email(&self, service: &EmailService) -> Result<(), EmailError>;
}

// Implementation segregation
impl UserValidation for User {
    fn validate(&self) -> Result<(), ValidationError> {
        // Validation logic only
        Ok(())
    }
}

impl UserPersistence for User {
    fn save(&self, db: &Database) -> Result<(), DatabaseError> {
        // Persistence logic only
        Ok(())
    }
}
```

### 3. Builder Pattern for Complex Construction
```rust
// Complex object construction separated from business logic
#[derive(Debug)]
pub struct UserService {
    validator: Arc<dyn UserValidation>,
    repository: Arc<dyn UserRepository>,
    email_service: Arc<dyn EmailService>,
    logger: Arc<dyn Logger>,
}

#[derive(Default)]
pub struct UserServiceBuilder {
    validator: Option<Arc<dyn UserValidation>>,
    repository: Option<Arc<dyn UserRepository>>,
    email_service: Option<Arc<dyn EmailService>>,
    logger: Option<Arc<dyn Logger>>,
}

impl UserServiceBuilder {
    pub fn with_validator(mut self, validator: Arc<dyn UserValidation>) -> Self {
        self.validator = Some(validator);
        self
    }

    pub fn with_repository(mut self, repository: Arc<dyn UserRepository>) -> Self {
        self.repository = Some(repository);
        self
    }

    // ... other builders

    pub fn build(self) -> Result<UserService, BuilderError> {
        Ok(UserService {
            validator: self.validator.ok_or(BuilderError::MissingValidator)?,
            repository: self.repository.ok_or(BuilderError::MissingRepository)?,
            email_service: self.email_service.ok_or(BuilderError::MissingEmailService)?,
            logger: self.logger.ok_or(BuilderError::MissingLogger)?,
        })
    }
}
```

### 4. Type-Driven Design
```rust
// Types enforce SRP at compile time
pub trait Repository<T> {
    fn save(&self, entity: &T) -> Result<(), DatabaseError>;
    fn find_by_id(&self, id: &str) -> Result<Option<T>, DatabaseError>;
}

pub trait Validator<T> {
    fn validate(&self, entity: &T) -> Result<(), ValidationError>;
}

pub trait Notifier<T> {
    fn notify(&self, entity: &T, event: &str) -> Result<(), NotificationError>;
}

// Each trait has one clear responsibility
pub struct UserRepository;
impl Repository<User> for UserRepository {
    // Persistence only
}

pub struct UserValidator;
impl Validator<User> for UserValidator {
    // Validation only
}

pub struct EmailNotifier;
impl Notifier<User> for EmailNotifier {
    // Notification only
}
```