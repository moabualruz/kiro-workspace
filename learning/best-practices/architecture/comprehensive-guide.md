# Architecture Comprehensive Guide

**Purpose**: Unified reference for architecture patterns, design principles, and system design across the workspace.

**Last Updated**: November 24, 2025

---

## Quick Navigation

- [Core Principles](#core-principles)
- [Architecture Patterns](#architecture-patterns)
- [Layered Architecture](#layered-architecture)
- [Domain-Driven Design](#domain-driven-design)
- [Microservices](#microservices)
- [Event-Driven Architecture](#event-driven-architecture)
- [Offline-First Architecture](#offline-first-architecture)
- [Resources](#resources)

---

## Core Principles

### 1. Separation of Concerns

Divide system into distinct layers with clear responsibilities:
- **Domain Layer**: Business logic and rules
- **Application Layer**: Use cases and orchestration
- **Infrastructure Layer**: External integrations
- **Interface Layer**: API and user interaction

### 2. Dependency Inversion

Depend on abstractions, not concrete implementations:
```
High-level modules → Abstractions ← Low-level modules
```

### 3. Single Responsibility

Each component should have one reason to change.

### 4. Open/Closed Principle

Open for extension, closed for modification.

### 5. Liskov Substitution

Subtypes must be substitutable for their base types.

---

## Architecture Patterns

### Layered Architecture

**Structure**:
```
┌─────────────────────────────┐
│   Interface Layer (API)     │
├─────────────────────────────┤
│   Application Layer         │
├─────────────────────────────┤
│   Domain Layer              │
├─────────────────────────────┤
│   Infrastructure Layer      │
└─────────────────────────────┘
```

**Characteristics**:
- Clear separation of concerns
- Easy to understand and organize
- Good for small to medium projects
- Can become monolithic

### Hexagonal Architecture (Ports & Adapters)

**Structure**:
```
        ┌─────────────────────┐
        │   Domain Logic      │
        └─────────────────────┘
              ▲         ▲
              │         │
        ┌─────┴─────────┴─────┐
        │   Ports (Interfaces)│
        └─────┬─────────┬─────┘
              │         │
        ┌─────▼─┐   ┌──▼──────┐
        │Adapter│   │ Adapter │
        └───────┘   └─────────┘
```

**Benefits**:
- Technology independence
- Testability
- Flexibility
- Clear boundaries

### CQRS (Command Query Responsibility Segregation)

**Concept**: Separate read and write models

```
Write Model:
  Command → Domain Logic → Event Store → Write DB

Read Model:
  Event Store → Projection → Read DB
  
Query → Read DB → Response
```

**Benefits**:
- Optimized read/write performance
- Independent scaling
- Event sourcing support
- Complex domain handling

---

## Layered Architecture

### Domain Layer

**Responsibilities**:
- Business logic and rules
- Entity definitions
- Value objects
- Domain events
- Repository interfaces

**Example**:
```rust
// Domain entity
pub struct User {
    id: UserId,
    email: Email,
    name: String,
}

// Domain service
pub trait UserRepository {
    fn save(&self, user: &User) -> Result<()>;
    fn find_by_id(&self, id: &UserId) -> Result<Option<User>>;
}
```

### Application Layer

**Responsibilities**:
- Use case orchestration
- Transaction management
- Application services
- DTOs and mappers
- Error handling

**Example**:
```rust
pub struct CreateUserUseCase {
    repository: Arc<dyn UserRepository>,
    email_service: Arc<dyn EmailService>,
}

impl CreateUserUseCase {
    pub async fn execute(&self, email: Email, name: String) -> Result<User> {
        let user = User::new(email, name)?;
        self.repository.save(&user)?;
        self.email_service.send_welcome(&user).await?;
        Ok(user)
    }
}
```

### Infrastructure Layer

**Responsibilities**:
- Database access
- External API integration
- Caching
- Message queues
- File storage

**Example**:
```rust
pub struct PostgresUserRepository {
    pool: PgPool,
}

impl UserRepository for PostgresUserRepository {
    fn save(&self, user: &User) -> Result<()> {
        // Database implementation
    }
}
```

### Interface Layer

**Responsibilities**:
- HTTP endpoints
- GraphQL resolvers
- CLI commands
- WebSocket handlers
- Request/response mapping

**Example**:
```rust
#[post("/users")]
async fn create_user(
    req: CreateUserRequest,
    use_case: web::Data<CreateUserUseCase>,
) -> Result<HttpResponse> {
    let user = use_case.execute(req.email, req.name).await?;
    Ok(HttpResponse::Created().json(user))
}
```

---

## Domain-Driven Design

### Core Concepts

**Entities**: Objects with identity
```rust
pub struct User {
    id: UserId,  // Identity
    email: Email,
    name: String,
}
```

**Value Objects**: Objects without identity
```rust
pub struct Email(String);
pub struct Money {
    amount: Decimal,
    currency: Currency,
}
```

**Aggregates**: Clusters of entities and value objects
```rust
pub struct Order {
    id: OrderId,
    user_id: UserId,
    items: Vec<OrderItem>,
    status: OrderStatus,
}
```

**Domain Events**: Events that represent state changes
```rust
pub struct UserCreatedEvent {
    user_id: UserId,
    email: Email,
    created_at: DateTime<Utc>,
}
```

### Bounded Contexts

Separate domains with clear boundaries:
```
┌──────────────────┐
│  User Context    │
│  - User entity   │
│  - Auth service  │
└──────────────────┘
        │
        │ (API)
        │
┌──────────────────┐
│ Order Context    │
│  - Order entity  │
│  - Order service │
└──────────────────┘
```

---

## Microservices

### When to Use

✅ Large teams (>10 developers)
✅ Independent deployment needed
✅ Technology diversity required
✅ Scalability critical
✅ Long-term project

### When NOT to Use

❌ Small team (<5 developers)
❌ Simple domain
❌ Tight coupling required
❌ Frequent cross-service changes

### Service Boundaries

```
┌─────────────────┐
│  User Service   │
│  - User mgmt    │
│  - Auth         │
└─────────────────┘
        │
        │ (REST/gRPC)
        │
┌─────────────────┐
│ Order Service   │
│  - Order mgmt   │
│  - Fulfillment  │
└─────────────────┘
```

### Communication Patterns

**Synchronous** (REST/gRPC):
```
Service A → Service B (request/response)
```

**Asynchronous** (Message Queue):
```
Service A → Message Queue → Service B
```

---

## Event-Driven Architecture

### Event Flow

```
┌──────────────┐
│   Event      │
│   Source     │
└──────┬───────┘
       │
       ▼
┌──────────────┐
│   Event      │
│   Bus        │
└──────┬───────┘
       │
       ├──────────────┐
       ▼              ▼
   Handler 1     Handler 2
```

### Event Sourcing

```
Commands → Domain Logic → Events → Event Store
                              ↓
                         Projections
                              ↓
                         Read Models
```

---

## Offline-First Architecture

### Sync Strategy

```
Local State → Command Queue → Network → Server
                                ↓
                          Conflict Resolution
                                ↓
                          Sync Response
```

### Conflict Resolution

**Last-Write-Wins**:
```
Local: { name: "Jane", updated: 2024-01-02 }
Server: { name: "Bob", updated: 2024-01-01 }
Result: { name: "Jane" } (local is newer)
```

**Custom Logic**:
```
Merge strategies based on domain rules
```

---

## Design Patterns

### Builder Pattern

```rust
let config = ConfigBuilder::new()
    .host("localhost")
    .port(8080)
    .timeout(Duration::from_secs(30))
    .build()?;
```

### Strategy Pattern

```rust
trait PaymentStrategy {
    fn process(&self, amount: Money) -> Result<()>;
}

struct CreditCardPayment { /* ... */ }
struct PayPalPayment { /* ... */ }
```

### Observer Pattern

```rust
trait EventListener {
    fn on_event(&self, event: &Event);
}

struct EventBus {
    listeners: Vec<Box<dyn EventListener>>,
}
```

---

## Resources

### Steering Guidance
- [Architecture Standards](.ai/control-sack/architecture-standards.md)

### Best Practices
- [DDD Tactical Patterns](./ddd-tactical-patterns.md)
- [Hexagonal Architecture](./hexagonal-architecture.md)
- [CQRS and Event-Driven](./cqrs-event-driven.md)
- [Offline-First](./offline-first.md)

### Knowledge Base
- [DDD Implementation](../../knowledge-base/architecture/ddd-implementation-guide.md)
- [Microservices](../../knowledge-base/architecture/microservices/)
- [Event Sourcing](../../knowledge-base/architecture/event-sourcing/)

### Templates
- [Domain Entity](../../templates/domain/entity/)
- [Repository](../../templates/domain/repository/)
- [Use Case](../../templates/application/use-case/)

---

## Quick Reference

| Pattern | Use Case | Complexity |
|---------|----------|-----------|
| Layered | Standard projects | Low |
| Hexagonal | Technology independence | Medium |
| CQRS | Complex read/write | High |
| Microservices | Large teams | Very High |
| Event-Driven | Real-time systems | High |
| Offline-First | Mobile apps | Medium |

---

## Getting Help

- **DDD**: [Domain-Driven Design](https://domainlanguage.com/ddd/)
- **Microservices**: [Microservices.io](https://microservices.io/)
- **Event Sourcing**: [Event Sourcing](https://martinfowler.com/eaaDev/EventSourcing.html)
