# Command Bus and CQRS Patterns

## Overview

The Command Bus pattern provides a central dispatcher for commands, decoupling command issuers from handlers. CQRS (Command Query Responsibility Segregation) extends this by separating read and write models. These patterns enable scalable, maintainable systems with clear separation of concerns.

## Key Concepts

- **Command**: An immutable request to perform an action, representing user intent
- **Command Handler**: Processes a command and produces a result
- **Command Bus**: Central dispatcher that routes commands to handlers
- **Query**: An immutable request to retrieve data
- **Query Handler**: Processes a query and returns results
- **Event**: An immutable record of something that happened
- **Read Model**: Optimized data structure for queries
- **Write Model**: Optimized data structure for commands

## Command Pattern

### Basic Command Structure

```rust
// Commands represent user intentions
pub trait Command: Send {
    type Result: Send;
}

pub struct CreateUserCommand {
    pub email: Email,
    pub name: String,
}

impl Command for CreateUserCommand {
    type Result = User;
}

pub struct ConfirmOrderCommand {
    pub order_id: OrderId,
}

impl Command for ConfirmOrderCommand {
    type Result = ();
}
```

### Command Handlers

```rust
pub trait CommandHandler<C: Command>: Send + Sync {
    async fn handle(&self, cmd: C) -> Result<C::Result>;
}

pub struct CreateUserHandler<R: UserRepository> {
    repository: R,
}

impl<R: UserRepository> CommandHandler<CreateUserCommand> for CreateUserHandler<R> {
    async fn handle(&self, cmd: CreateUserCommand) -> Result<User> {
        let user = User::new(UserId::generate(), cmd.email, cmd.name);
        self.repository.save(&user).await?;
        Ok(user)
    }
}

pub struct ConfirmOrderHandler<R: OrderRepository, N: NotificationService> {
    repository: R,
    notifier: N,
}

impl<R: OrderRepository, N: NotificationService> CommandHandler<ConfirmOrderCommand>
    for ConfirmOrderHandler<R, N>
{
    async fn handle(&self, cmd: ConfirmOrderCommand) -> Result<()> {
        let mut order = self.repository.find_by_id(cmd.order_id).await?;
        order.confirm()?;
        self.repository.save(&order).await?;
        self.notifier.send_confirmation(&order).await?;
        Ok(())
    }
}
```

### Command Bus Implementation

```rust
use std::any::{Any, TypeId};
use std::collections::HashMap;

pub struct CommandBus {
    handlers: HashMap<TypeId, Box<dyn Any>>,
}

impl CommandBus {
    pub fn new() -> Self {
        CommandBus {
            handlers: HashMap::new(),
        }
    }

    pub fn register<C: Command + 'static, H: CommandHandler<C> + 'static>(
        &mut self,
        handler: H,
    ) {
        self.handlers.insert(TypeId::of::<C>(), Box::new(handler));
    }

    pub async fn execute<C: Command + 'static>(&self, cmd: C) -> Result<C::Result> {
        let type_id = TypeId::of::<C>();
        
        let handler = self.handlers
            .get(&type_id)
            .ok_or(CommandError::HandlerNotFound)?
            .downcast_ref::<Box<dyn CommandHandler<C>>>()
            .ok_or(CommandError::InvalidHandler)?;

        handler.handle(cmd).await
    }
}

// Usage
let mut bus = CommandBus::new();
bus.register(CreateUserHandler::new(user_repo));
bus.register(ConfirmOrderHandler::new(order_repo, notifier));

let cmd = CreateUserCommand {
    email: Email::new("user@example.com".to_string())?,
    name: "Alice".to_string(),
};

let user = bus.execute(cmd).await?;
```

## CQRS Pattern

### Separating Commands and Queries

```rust
// Commands modify state
pub trait Command: Send {
    type Result: Send;
}

// Queries read state
pub trait Query: Send {
    type Result: Send;
}

pub struct CreateUserCommand {
    pub email: Email,
    pub name: String,
}

impl Command for CreateUserCommand {
    type Result = User;
}

pub struct GetUserQuery {
    pub id: UserId,
}

impl Query for GetUserQuery {
    type Result = Option<User>;
}

pub struct ListUsersQuery {
    pub limit: u32,
    pub offset: u32,
}

impl Query for ListUsersQuery {
    type Result = Vec<UserSummary>;
}
```

### Query Handlers

```rust
pub trait QueryHandler<Q: Query>: Send + Sync {
    async fn handle(&self, query: Q) -> Result<Q::Result>;
}

pub struct GetUserQueryHandler<R: UserRepository> {
    repository: R,
}

impl<R: UserRepository> QueryHandler<GetUserQuery> for GetUserQueryHandler<R> {
    async fn handle(&self, query: GetUserQuery) -> Result<Option<User>> {
        self.repository.find_by_id(query.id).await.ok()
    }
}

pub struct ListUsersQueryHandler<R: UserReadRepository> {
    read_repository: R,
}

impl<R: UserReadRepository> QueryHandler<ListUsersQuery> for ListUsersQueryHandler<R> {
    async fn handle(&self, query: ListUsersQuery) -> Result<Vec<UserSummary>> {
        self.read_repository
            .list_users(query.limit, query.offset)
            .await
    }
}
```

### Query Bus

```rust
pub struct QueryBus {
    handlers: HashMap<TypeId, Box<dyn Any>>,
}

impl QueryBus {
    pub fn new() -> Self {
        QueryBus {
            handlers: HashMap::new(),
        }
    }

    pub fn register<Q: Query + 'static, H: QueryHandler<Q> + 'static>(
        &mut self,
        handler: H,
    ) {
        self.handlers.insert(TypeId::of::<Q>(), Box::new(handler));
    }

    pub async fn execute<Q: Query + 'static>(&self, query: Q) -> Result<Q::Result> {
        let type_id = TypeId::of::<Q>();
        
        let handler = self.handlers
            .get(&type_id)
            .ok_or(QueryError::HandlerNotFound)?
            .downcast_ref::<Box<dyn QueryHandler<Q>>>()
            .ok_or(QueryError::InvalidHandler)?;

        handler.handle(query).await
    }
}
```

### Separate Read and Write Models

```rust
// Write model - optimized for commands
pub trait UserWriteRepository {
    async fn save(&self, user: &User) -> Result<()>;
    async fn delete(&self, id: UserId) -> Result<()>;
}

// Read model - optimized for queries
pub trait UserReadRepository {
    async fn find_by_id(&self, id: UserId) -> Result<Option<UserSummary>>;
    async fn list_users(&self, limit: u32, offset: u32) -> Result<Vec<UserSummary>>;
    async fn search_by_email(&self, email: &str) -> Result<Vec<UserSummary>>;
}

// Implementation can use different storage
pub struct PostgresUserWriteRepository {
    pool: PgPool,
}

pub struct ElasticsearchUserReadRepository {
    client: elasticsearch::Elasticsearch,
}

impl UserWriteRepository for PostgresUserWriteRepository {
    async fn save(&self, user: &User) -> Result<()> {
        // Write to PostgreSQL
    }
}

impl UserReadRepository for ElasticsearchUserReadRepository {
    async fn find_by_id(&self, id: UserId) -> Result<Option<UserSummary>> {
        // Query Elasticsearch
    }
}
```

## Event Sourcing Integration

### Domain Events

```rust
#[derive(Debug, Clone)]
pub enum DomainEvent {
    UserCreated {
        user_id: UserId,
        email: Email,
        name: String,
        timestamp: DateTime<Utc>,
    },
    OrderConfirmed {
        order_id: OrderId,
        user_id: UserId,
        total: Money,
        timestamp: DateTime<Utc>,
    },
}

pub trait EventStore {
    async fn append(&self, event: DomainEvent) -> Result<()>;
    async fn get_events(&self, aggregate_id: &str) -> Result<Vec<DomainEvent>>;
}
```

### Commands Producing Events

```rust
pub struct CreateUserHandler<E: EventStore> {
    event_store: E,
}

impl<E: EventStore> CommandHandler<CreateUserCommand> for CreateUserHandler<E> {
    async fn handle(&self, cmd: CreateUserCommand) -> Result<User> {
        let user_id = UserId::generate();
        let user = User::new(user_id, cmd.email.clone(), cmd.name);

        // Publish domain event
        let event = DomainEvent::UserCreated {
            user_id,
            email: cmd.email,
            name: cmd.name,
            timestamp: Utc::now(),
        };

        self.event_store.append(event).await?;
        Ok(user)
    }
}
```

### Event Handlers Update Read Models

```rust
pub struct UserCreatedEventHandler<R: UserReadRepository> {
    read_repository: R,
}

impl<R: UserReadRepository> EventHandler for UserCreatedEventHandler<R> {
    async fn handle(&self, event: &DomainEvent) -> Result<()> {
        if let DomainEvent::UserCreated { user_id, email, name, .. } = event {
            let summary = UserSummary {
                id: *user_id,
                email: email.clone(),
                name: name.clone(),
            };
            self.read_repository.save(&summary).await?;
        }
        Ok(())
    }
}
```

## Async Command Bus with Tokio

```rust
pub struct AsyncCommandBus {
    handlers: Arc<HashMap<TypeId, Box<dyn Any + Send + Sync>>>,
}

impl AsyncCommandBus {
    pub fn new() -> Self {
        AsyncCommandBus {
            handlers: Arc::new(HashMap::new()),
        }
    }

    pub async fn execute<C: Command + 'static>(&self, cmd: C) -> Result<C::Result> {
        let type_id = TypeId::of::<C>();
        
        let handler = self.handlers
            .get(&type_id)
            .ok_or(CommandError::HandlerNotFound)?
            .downcast_ref::<Box<dyn CommandHandler<C>>>()
            .ok_or(CommandError::InvalidHandler)?;

        // Execute handler asynchronously
        handler.handle(cmd).await
    }

    pub async fn execute_async<C: Command + 'static>(
        &self,
        cmd: C,
    ) -> tokio::task::JoinHandle<Result<C::Result>> {
        let bus = self.clone();
        tokio::spawn(async move {
            bus.execute(cmd).await
        })
    }
}
```

## Best Practices

1. **Keep Commands Simple**: Commands should represent user intent, not implementation
2. **Idempotent Handlers**: Command handlers should be idempotent when possible
3. **Separate Read and Write**: Use different models for commands and queries
4. **Event Sourcing**: Consider event sourcing for audit trails and temporal queries
5. **Async Handlers**: Use async/await for I/O-bound operations
6. **Error Handling**: Provide clear error messages for command failures
7. **Validation**: Validate commands at the boundary, not in handlers
8. **Testing**: Test handlers with mock repositories and event stores

## Common Pitfalls

- **Over-Complication**: Don't use CQRS for simple CRUD applications
- **Eventual Consistency**: Be aware of eventual consistency in read models
- **Event Versioning**: Plan for event schema evolution
- **Circular Dependencies**: Avoid circular command/event dependencies
- **Performance**: Monitor query performance on read models

## Related Topics

- [Domain-Driven Design](./domain-driven-design.md) - Domain events and aggregates
- [State Machines](./state-machines.md) - State transitions in commands
- [Dependency Inversion](./dependency-inversion.md) - Handler abstraction

