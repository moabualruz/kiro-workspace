# Dependency Inversion and Inversion of Control

## Overview

The Dependency Inversion Principle (DIP) states that high-level modules should not depend on low-level modules; both should depend on abstractions. Inversion of Control (IoC) is the practice of inverting the flow of control by having a framework or container manage object creation and dependency injection. Rust's trait system makes dependency inversion natural and efficient.

## Key Concepts

- **Dependency Inversion Principle**: High-level code depends on abstractions, not low-level implementations
- **Abstraction**: A trait that defines an interface without specifying implementation
- **Concrete Implementation**: A struct that implements a trait
- **Dependency Injection**: Providing dependencies to a component rather than having it create them
- **Inversion of Control**: Transferring control of object creation and lifecycle to a framework or container

## The Dependency Inversion Principle

### Without Dependency Inversion (Tightly Coupled)

```rust
// ❌ High-level code depends on low-level implementation
pub struct UserService {
    db: PostgresDatabase,  // Concrete dependency
}

impl UserService {
    pub fn new() -> Self {
        UserService {
            db: PostgresDatabase::new("postgres://localhost/mydb"),
        }
    }

    pub async fn get_user(&self, id: UserId) -> Result<User> {
        self.db.query_user(id).await  // Tightly coupled to PostgreSQL
    }
}

// Problems:
// - Cannot test without a real database
// - Cannot switch to SQLite without changing UserService
// - UserService creates its own dependencies
```

### With Dependency Inversion (Loosely Coupled)

```rust
// ✓ High-level code depends on abstraction
pub trait UserRepository {
    async fn find_by_id(&self, id: UserId) -> Result<User>;
    async fn save(&self, user: &User) -> Result<()>;
}

pub struct UserService<R: UserRepository> {
    repository: R,  // Depends on abstraction
}

impl<R: UserRepository> UserService<R> {
    pub fn new(repository: R) -> Self {
        UserService { repository }
    }

    pub async fn get_user(&self, id: UserId) -> Result<User> {
        self.repository.find_by_id(id).await
    }
}

// Benefits:
// - Can test with mock repository
// - Can switch implementations without changing UserService
// - UserService receives dependencies from outside
```

## Dependency Injection Patterns

### Constructor Injection (Recommended)

Pass dependencies through the constructor:

```rust
pub struct OrderService<R: OrderRepository, N: NotificationService> {
    repository: R,
    notifier: N,
}

impl<R: OrderRepository, N: NotificationService> OrderService<R, N> {
    pub fn new(repository: R, notifier: N) -> Self {
        OrderService { repository, notifier }
    }

    pub async fn confirm_order(&self, order_id: OrderId) -> Result<()> {
        let mut order = self.repository.find_by_id(order_id).await?;
        order.confirm()?;
        self.repository.save(&order).await?;
        self.notifier.send_confirmation(&order).await?;
        Ok(())
    }
}

// Usage
let repository = PostgresOrderRepository::new(pool);
let notifier = EmailNotificationService::new(smtp_client);
let service = OrderService::new(repository, notifier);
```

### Trait Objects for Runtime Polymorphism

Use trait objects when you need to store different implementations:

```rust
pub struct Application {
    user_repository: Box<dyn UserRepository>,
    order_repository: Box<dyn OrderRepository>,
    notification_service: Box<dyn NotificationService>,
}

impl Application {
    pub fn new(
        user_repository: Box<dyn UserRepository>,
        order_repository: Box<dyn OrderRepository>,
        notification_service: Box<dyn NotificationService>,
    ) -> Self {
        Application {
            user_repository,
            order_repository,
            notification_service,
        }
    }

    pub async fn create_order(&self, user_id: UserId) -> Result<Order> {
        let user = self.user_repository.find_by_id(user_id).await?;
        let order = Order::new(OrderId::generate(), user_id);
        self.order_repository.save(&order).await?;
        self.notification_service.send_order_created(&order).await?;
        Ok(order)
    }
}

// Usage with different implementations
let app = Application::new(
    Box::new(PostgresUserRepository::new(pool.clone())),
    Box::new(PostgresOrderRepository::new(pool)),
    Box::new(EmailNotificationService::new(smtp_client)),
);
```

### Generic Parameters for Static Dispatch

Use generics when you know the concrete type at compile time:

```rust
pub struct UserService<R: UserRepository> {
    repository: R,
}

impl<R: UserRepository> UserService<R> {
    pub fn new(repository: R) -> Self {
        UserService { repository }
    }

    pub async fn get_user(&self, id: UserId) -> Result<User> {
        self.repository.find_by_id(id).await
    }
}

// Compile-time specialization (monomorphization)
let postgres_service = UserService::new(PostgresUserRepository::new(pool));
let sqlite_service = UserService::new(SqliteUserRepository::new(connection));

// Each gets its own specialized code - no runtime overhead
```

### Builder Pattern for Complex Composition

```rust
pub struct ServiceBuilder {
    db_url: String,
    cache_enabled: bool,
    notification_method: NotificationMethod,
}

impl ServiceBuilder {
    pub fn new(db_url: String) -> Self {
        ServiceBuilder {
            db_url,
            cache_enabled: false,
            notification_method: NotificationMethod::Email,
        }
    }

    pub fn with_cache(mut self) -> Self {
        self.cache_enabled = true;
        self
    }

    pub fn with_notification(mut self, method: NotificationMethod) -> Self {
        self.notification_method = method;
        self
    }

    pub async fn build(self) -> Result<Application> {
        let pool = PgPoolOptions::new()
            .connect(&self.db_url)
            .await?;

        let user_repo = Box::new(PostgresUserRepository::new(pool.clone()));
        let order_repo = Box::new(PostgresOrderRepository::new(pool));
        
        let notifier: Box<dyn NotificationService> = match self.notification_method {
            NotificationMethod::Email => Box::new(EmailNotificationService::new(smtp_client)),
            NotificationMethod::Sms => Box::new(SmsNotificationService::new(sms_client)),
        };

        Ok(Application::new(user_repo, order_repo, notifier))
    }
}

// Usage
let app = ServiceBuilder::new("postgres://localhost/mydb".to_string())
    .with_cache()
    .with_notification(NotificationMethod::Sms)
    .build()
    .await?;
```

## Abstraction Design

### Trait Design Principles

**Keep Traits Focused**

```rust
// ✓ Focused trait
pub trait UserRepository {
    async fn find_by_id(&self, id: UserId) -> Result<User>;
    async fn save(&self, user: &User) -> Result<()>;
}

// ❌ Too broad
pub trait Repository {
    async fn find_by_id(&self, id: impl Any) -> Result<impl Any>;
    async fn save(&self, entity: impl Any) -> Result<()>;
    async fn delete(&self, id: impl Any) -> Result<()>;
    async fn find_all(&self) -> Result<Vec<impl Any>>;
}
```

**Use Associated Types for Flexibility**

```rust
pub trait Repository {
    type Entity;
    type Id;
    type Error;

    async fn find_by_id(&self, id: Self::Id) -> Result<Self::Entity, Self::Error>;
    async fn save(&self, entity: &Self::Entity) -> Result<(), Self::Error>;
}

impl Repository for PostgresUserRepository {
    type Entity = User;
    type Id = UserId;
    type Error = RepositoryError;

    async fn find_by_id(&self, id: UserId) -> Result<User, RepositoryError> {
        // Implementation
    }

    async fn save(&self, user: &User) -> Result<(), RepositoryError> {
        // Implementation
    }
}
```

**Sealed Traits for Controlled Extensibility**

```rust
// Prevent external implementations of this trait
pub mod sealed {
    pub trait Sealed {}
    
    impl Sealed for crate::PostgresUserRepository {}
    impl Sealed for crate::MockUserRepository {}
}

pub trait UserRepository: sealed::Sealed {
    async fn find_by_id(&self, id: UserId) -> Result<User>;
}
```

## Testing with Dependency Injection

### Mock Implementations

```rust
pub struct MockUserRepository {
    users: Arc<Mutex<HashMap<UserId, User>>>,
}

impl MockUserRepository {
    pub fn new() -> Self {
        MockUserRepository {
            users: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn add_user(&self, user: User) {
        self.users.lock().await.insert(user.id, user);
    }
}

impl UserRepository for MockUserRepository {
    async fn find_by_id(&self, id: UserId) -> Result<User> {
        self.users
            .lock()
            .await
            .get(&id)
            .cloned()
            .ok_or(RepositoryError::NotFound)
    }

    async fn save(&self, user: &User) -> Result<()> {
        self.users.lock().await.insert(user.id, user.clone());
        Ok(())
    }
}

#[tokio::test]
async fn test_create_user() {
    let repository = MockUserRepository::new();
    let service = UserService::new(repository);

    let user = service.create_user(email, name).await.unwrap();
    assert_eq!(user.email, email);
}
```

### Spy Implementations

```rust
pub struct SpyNotificationService {
    sent_notifications: Arc<Mutex<Vec<Notification>>>,
}

impl SpyNotificationService {
    pub fn new() -> Self {
        SpyNotificationService {
            sent_notifications: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub async fn get_sent_notifications(&self) -> Vec<Notification> {
        self.sent_notifications.lock().await.clone()
    }
}

impl NotificationService for SpyNotificationService {
    async fn send(&self, notification: Notification) -> Result<()> {
        self.sent_notifications.lock().await.push(notification);
        Ok(())
    }
}

#[tokio::test]
async fn test_order_confirmation_sends_notification() {
    let repository = MockOrderRepository::new();
    let notifier = SpyNotificationService::new();
    let service = OrderService::new(repository, notifier.clone());

    service.confirm_order(order_id).await.unwrap();

    let notifications = notifier.get_sent_notifications().await;
    assert_eq!(notifications.len(), 1);
    assert!(matches!(notifications[0], Notification::OrderConfirmed { .. }));
}
```

## Best Practices

1. **Depend on Abstractions**: Always depend on traits, not concrete types
2. **Constructor Injection**: Pass dependencies through constructors
3. **Keep Traits Focused**: Each trait should have a single responsibility
4. **Use Generics for Performance**: Use generic parameters when you know the type at compile time
5. **Use Trait Objects for Flexibility**: Use trait objects when you need runtime polymorphism
6. **Test with Mocks**: Create mock implementations for testing
7. **Document Trait Contracts**: Clearly document what each trait method does
8. **Avoid Service Locators**: Don't use global registries; prefer explicit dependency injection

## Common Pitfalls

- **Over-Abstraction**: Don't create traits for everything; only abstract what varies
- **Trait Explosion**: Don't create too many small traits; keep them focused
- **Generic Parameter Explosion**: Don't use too many generic parameters; consider trait objects
- **Circular Dependencies**: Be careful with trait dependencies; use events to decouple
- **Leaky Abstractions**: Don't expose implementation details through trait methods

## Related Topics

- [Modular Composition](./modular-composition.md) - Organizing code with clear boundaries
- [Domain-Driven Design](./domain-driven-design.md) - Using traits for repositories
- [Command Bus](./command-bus.md) - Decoupling command handlers

