# Domain-Driven Design in Rust

## Overview

Domain-Driven Design (DDD) is a software development approach that centers on modeling the business domain. Rust's powerful type system and ownership model make it exceptionally well-suited for implementing DDD principles. This guide covers how to apply DDD concepts in Rust, leveraging the language's unique features to encode domain constraints at compile time.

## Key Concepts

- **Entity**: An object with a unique identity that persists over time. Typically mutable and tracked by identity rather than equality.
- **Value Object**: An immutable object without identity, defined by its attributes. Two value objects with the same attributes are considered equal.
- **Aggregate**: A cluster of entities and value objects bound together by a root entity (aggregate root). Maintains consistency boundaries.
- **Repository**: An abstraction for persisting and retrieving aggregates. Hides storage implementation details.
- **Domain Service**: A stateless service that performs operations across aggregates or represents domain logic that doesn't fit in an entity or value object.
- **Domain Event**: An immutable record of something significant that happened in the domain. Used to communicate state changes.
- **Bounded Context**: A boundary within which a particular domain model is defined and applicable.
- **Ubiquitous Language**: A shared vocabulary between domain experts and developers, reflected in code.

## Type-Driven Domain Modeling

### Newtype Pattern for Strong Typing

Use the newtype pattern to create distinct types for domain concepts, preventing accidental mixing of incompatible types:

```rust
// Strong typing prevents mixing UserId with OrderId
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderId(u64);

#[derive(Debug, Clone)]
pub struct Email(String);

impl Email {
    pub fn new(value: String) -> Result<Self, EmailError> {
        if value.contains('@') && value.len() > 5 {
            Ok(Email(value))
        } else {
            Err(EmailError::Invalid)
        }
    }
}

// Type system prevents this mistake at compile time:
// let user_id = UserId(1);
// let order_id: OrderId = user_id; // ❌ Compile error!
```

### Value Objects

Value objects are immutable, equality-based objects with no identity:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    amount: i64,  // in cents
    currency: Currency,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    USD,
    EUR,
    GBP,
}

impl Money {
    pub fn new(amount: i64, currency: Currency) -> Result<Self, MoneyError> {
        if amount < 0 {
            return Err(MoneyError::NegativeAmount);
        }
        Ok(Money { amount, currency })
    }

    pub fn add(&self, other: &Money) -> Result<Money, MoneyError> {
        if self.currency != other.currency {
            return Err(MoneyError::CurrencyMismatch);
        }
        Money::new(self.amount + other.amount, self.currency)
    }
}

// Value objects are immutable and equality-based
let price1 = Money::new(1000, Currency::USD)?;
let price2 = Money::new(1000, Currency::USD)?;
assert_eq!(price1, price2);  // Equal by value, not identity
```

### Entities with Identity

Entities have unique identity and can be mutable:

```rust
#[derive(Debug, Clone)]
pub struct User {
    id: UserId,
    email: Email,
    name: String,
    created_at: DateTime<Utc>,
}

impl User {
    pub fn new(id: UserId, email: Email, name: String) -> Self {
        User {
            id,
            email,
            name,
            created_at: Utc::now(),
        }
    }

    pub fn id(&self) -> UserId {
        self.id
    }

    pub fn email(&self) -> &Email {
        &self.email
    }

    pub fn change_email(&mut self, new_email: Email) -> Result<(), UserError> {
        if new_email == self.email {
            return Err(UserError::EmailUnchanged);
        }
        self.email = new_email;
        Ok(())
    }
}

// Entities are identified by their id, not their attributes
let user1 = User::new(UserId(1), email1, "Alice".to_string());
let user2 = User::new(UserId(1), email1, "Alice".to_string());
// user1 and user2 have the same id, so they represent the same entity
```

### Aggregates

Aggregates are clusters of entities and value objects with a root entity:

```rust
#[derive(Debug, Clone)]
pub struct Order {
    id: OrderId,
    user_id: UserId,
    items: Vec<OrderItem>,
    total: Money,
    status: OrderStatus,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct OrderItem {
    product_id: ProductId,
    quantity: u32,
    price: Money,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus {
    Pending,
    Confirmed,
    Shipped,
    Delivered,
    Cancelled,
}

impl Order {
    pub fn new(id: OrderId, user_id: UserId) -> Self {
        Order {
            id,
            user_id,
            items: Vec::new(),
            total: Money::new(0, Currency::USD).unwrap(),
            status: OrderStatus::Pending,
            created_at: Utc::now(),
        }
    }

    pub fn add_item(&mut self, item: OrderItem) -> Result<(), OrderError> {
        if self.status != OrderStatus::Pending {
            return Err(OrderError::CannotModifyOrder);
        }
        self.total = self.total.add(&item.price)?;
        self.items.push(item);
        Ok(())
    }

    pub fn confirm(&mut self) -> Result<(), OrderError> {
        if self.status != OrderStatus::Pending {
            return Err(OrderError::InvalidStateTransition);
        }
        if self.items.is_empty() {
            return Err(OrderError::EmptyOrder);
        }
        self.status = OrderStatus::Confirmed;
        Ok(())
    }

    // Aggregate enforces consistency boundaries
    pub fn items(&self) -> &[OrderItem] {
        &self.items
    }
}
```

## Domain Services

Domain services handle operations that don't naturally fit in an entity or value object:

```rust
pub trait UserRepository {
    async fn find_by_id(&self, id: UserId) -> Result<User, RepositoryError>;
    async fn save(&self, user: &User) -> Result<(), RepositoryError>;
}

pub struct RegisterUserService<R: UserRepository> {
    repository: R,
}

impl<R: UserRepository> RegisterUserService<R> {
    pub fn new(repository: R) -> Self {
        RegisterUserService { repository }
    }

    pub async fn register(&self, email: Email, name: String) -> Result<User, RegisterError> {
        // Domain service orchestrates domain logic across aggregates
        let user = User::new(UserId::generate(), email, name);
        self.repository.save(&user).await?;
        Ok(user)
    }
}
```

## Domain Events

Domain events represent significant occurrences in the domain:

```rust
#[derive(Debug, Clone)]
pub enum DomainEvent {
    UserRegistered {
        user_id: UserId,
        email: Email,
        timestamp: DateTime<Utc>,
    },
    OrderConfirmed {
        order_id: OrderId,
        user_id: UserId,
        total: Money,
        timestamp: DateTime<Utc>,
    },
    OrderShipped {
        order_id: OrderId,
        timestamp: DateTime<Utc>,
    },
}

// Aggregates produce events
impl Order {
    pub fn confirm(&mut self) -> Result<DomainEvent, OrderError> {
        if self.status != OrderStatus::Pending {
            return Err(OrderError::InvalidStateTransition);
        }
        self.status = OrderStatus::Confirmed;
        
        Ok(DomainEvent::OrderConfirmed {
            order_id: self.id,
            user_id: self.user_id,
            total: self.total,
            timestamp: Utc::now(),
        })
    }
}

// Event handlers react to domain events
pub struct OrderConfirmedHandler;

impl OrderConfirmedHandler {
    pub async fn handle(&self, event: &DomainEvent) -> Result<(), HandlerError> {
        if let DomainEvent::OrderConfirmed { order_id, user_id, total, .. } = event {
            // Send confirmation email, update inventory, etc.
            println!("Order {} confirmed for user {}", order_id.0, user_id.0);
        }
        Ok(())
    }
}
```

## Repositories

Repositories abstract persistence, allowing domain logic to remain independent of storage:

```rust
// Domain trait - no storage details
pub trait OrderRepository {
    async fn find_by_id(&self, id: OrderId) -> Result<Order, RepositoryError>;
    async fn save(&self, order: &Order) -> Result<(), RepositoryError>;
    async fn find_by_user(&self, user_id: UserId) -> Result<Vec<Order>, RepositoryError>;
}

// Infrastructure implementation - storage details hidden
pub struct PostgresOrderRepository {
    pool: PgPool,
}

impl OrderRepository for PostgresOrderRepository {
    async fn find_by_id(&self, id: OrderId) -> Result<Order, RepositoryError> {
        let row = sqlx::query_as::<_, OrderRow>(
            "SELECT * FROM orders WHERE id = $1"
        )
        .bind(id.0)
        .fetch_one(&self.pool)
        .await?;
        
        Ok(row.into_domain())
    }

    async fn save(&self, order: &Order) -> Result<(), RepositoryError> {
        sqlx::query(
            "INSERT INTO orders (id, user_id, total, status) VALUES ($1, $2, $3, $4)"
        )
        .bind(order.id.0)
        .bind(order.user_id.0)
        .bind(order.total.amount)
        .bind(order.status as i32)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }

    async fn find_by_user(&self, user_id: UserId) -> Result<Vec<Order>, RepositoryError> {
        let rows = sqlx::query_as::<_, OrderRow>(
            "SELECT * FROM orders WHERE user_id = $1"
        )
        .bind(user_id.0)
        .fetch_all(&self.pool)
        .await?;
        
        Ok(rows.into_iter().map(|r| r.into_domain()).collect())
    }
}
```

## Bounded Contexts

Bounded contexts define boundaries where a particular domain model applies:

```rust
// User Management Context
pub mod user_management {
    pub struct User {
        id: UserId,
        email: Email,
        name: String,
    }
}

// Order Management Context
pub mod order_management {
    pub struct User {
        id: UserId,
        // Different representation in order context
        credit_limit: Money,
        payment_method: PaymentMethod,
    }
}

// Anti-Corruption Layer translates between contexts
pub struct UserAdapter;

impl UserAdapter {
    pub fn to_order_context(user: &user_management::User) -> order_management::User {
        order_management::User {
            id: user.id,
            credit_limit: Money::new(10000, Currency::USD).unwrap(),
            payment_method: PaymentMethod::CreditCard,
        }
    }
}
```

## Best Practices

1. **Encode Constraints in Types**: Use the type system to prevent invalid states at compile time
2. **Keep Aggregates Small**: Smaller aggregates are easier to reason about and test
3. **Use Value Objects**: Immutable value objects reduce bugs and improve clarity
4. **Trait-Based Repositories**: Abstract persistence to keep domain logic independent
5. **Domain Events**: Use events to communicate state changes between aggregates
6. **Ubiquitous Language**: Use domain terminology consistently in code and documentation
7. **Validate at Boundaries**: Validate input at aggregate boundaries, not throughout the code
8. **Immutability by Default**: Make value objects immutable; only entities should be mutable

## Common Pitfalls

- **Over-Engineering**: Don't apply DDD to simple CRUD applications
- **Anemic Domain Models**: Avoid putting all logic in services; entities should contain domain logic
- **Circular Dependencies**: Be careful with aggregate references; use IDs instead of direct references
- **Ignoring Bounded Contexts**: Don't force a single model across different contexts
- **Mixing Layers**: Keep domain logic separate from infrastructure and presentation

## Related Topics

- [Modular Composition](./modular-composition.md) - Organizing DDD concepts into modules
- [Dependency Inversion](./dependency-inversion.md) - Using traits for repository abstraction
- [State Machines](./state-machines.md) - Encoding state transitions in types
- [Command Bus](./command-bus.md) - Orchestrating domain operations

