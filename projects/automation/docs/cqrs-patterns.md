# CQRS Pattern Documentation

## Overview

CQRS (Command Query Responsibility Segregation) is an architectural pattern that separates read and write operations into distinct models. Commands modify state, while queries retrieve data without side effects.

## Core Principles

### 1. Command-Query Separation

**Commands**: Operations that modify state
- Represent intent to change application state
- Return only success/failure (no data)
- Can have side effects
- Should be validated before execution

**Queries**: Operations that retrieve data
- Represent intent to read application state
- Return data without modifying state
- Have no side effects
- Can be cached or optimized for read performance

### 2. Single Responsibility

Each handler has a single, well-defined responsibility:
- Command handlers: Modify state and return results
- Query handlers: Read state and return data

### 3. Explicit Intent

The separation makes intent explicit:
- Commands clearly indicate state modifications
- Queries clearly indicate read-only operations
- Easier to reason about side effects

## Command Pattern

### Definition

A command is an immutable object representing an intent to perform an action that modifies application state.

### Characteristics

- **Immutable**: Cannot be modified after creation
- **Intent-based**: Represents what action to perform, not how
- **Validated**: Fields are validated before execution
- **Traceable**: Can be logged and audited
- **Serializable**: Can be persisted or transmitted

### Command Structure

```rust
pub struct CreateUserCommand {
    pub name: String,
    pub email: String,
    pub role: UserRole,
}

pub struct UpdateUserCommand {
    pub user_id: String,
    pub name: Option<String>,
    pub email: Option<String>,
}

pub struct DeleteUserCommand {
    pub user_id: String,
}
```

### Command Handler

Command handlers implement the `CommandHandler` trait:

```rust
pub trait CommandHandler<C: Command>: Send + Sync {
    async fn handle(&self, command: C) -> Result<C::Output, C::Error>;
}
```

**Responsibilities**:
1. Validate command fields
2. Execute business logic
3. Modify application state
4. Return success or error

### Command Handler Example

```rust
pub struct CreateUserHandler {
    repository: Arc<UserRepository>,
}

impl CommandHandler<CreateUserCommand> for CreateUserHandler {
    async fn handle(&self, command: CreateUserCommand) -> Result<(), CommandError> {
        // 1. Validate
        if command.email.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: "CreateUserCommand".to_string(),
                reason: "Email cannot be empty".to_string(),
            });
        }

        // 2. Execute business logic
        let user = User::new(command.name, command.email, command.role);

        // 3. Modify state
        self.repository.create_user(user)
            .await
            .map_err(|e| CommandError::ExecutionError {
                command_type: "CreateUserCommand".to_string(),
                reason: e.to_string(),
            })?;

        // 4. Return success (no data)
        Ok(())
    }
}
```

### Command Execution Flow

```
1. Create Command
   ↓
2. Dispatch to Command Bus
   ↓
3. Bus finds Handler
   ↓
4. Handler validates Command
   ↓
5. Handler executes Business Logic
   ↓
6. Handler modifies State
   ↓
7. Return Result<(), Error>
```

## Query Pattern

### Definition

A query is an immutable object representing an intent to retrieve data from application state without modifying it.

### Characteristics

- **Immutable**: Cannot be modified after creation
- **Read-only**: Does not modify state
- **Optimizable**: Can be cached or optimized
- **Composable**: Multiple queries can be combined
- **Serializable**: Can be persisted or transmitted

### Query Structure

```rust
pub struct GetUserQuery {
    pub user_id: String,
}

pub struct ListUsersQuery {
    pub limit: usize,
    pub offset: usize,
}

pub struct SearchUsersQuery {
    pub search_term: String,
    pub role: Option<UserRole>,
}
```

### Query Handler

Query handlers implement the `QueryHandler` trait:

```rust
pub trait QueryHandler<Q: Query>: Send + Sync {
    async fn handle(&self, query: Q) -> Result<Q::Output, Q::Error>;
}
```

**Responsibilities**:
1. Validate query fields
2. Read application state
3. Return data (no state modification)

### Query Handler Example

```rust
pub struct GetUserQueryHandler {
    repository: Arc<UserRepository>,
}

impl QueryHandler<GetUserQuery> for GetUserQueryHandler {
    async fn handle(&self, query: GetUserQuery) -> Result<User, QueryError> {
        // 1. Validate
        if query.user_id.is_empty() {
            return Err(QueryError::ValidationError {
                query_type: "GetUserQuery".to_string(),
                reason: "User ID cannot be empty".to_string(),
            });
        }

        // 2. Read state
        let user = self.repository.get_user(&query.user_id)
            .await
            .map_err(|e| QueryError::ExecutionError {
                query_type: "GetUserQuery".to_string(),
                reason: e.to_string(),
            })?;

        // 3. Return data (no state modification)
        Ok(user)
    }
}
```

### Query Execution Flow

```
1. Create Query
   ↓
2. Dispatch to Query Bus
   ↓
3. Bus finds Handler
   ↓
4. Handler validates Query
   ↓
5. Handler reads State
   ↓
6. Return Result<Data, Error>
```

## Command vs. Query Comparison

| Aspect | Command | Query |
|--------|---------|-------|
| **Purpose** | Modify state | Retrieve data |
| **Return Type** | `Result<(), Error>` | `Result<T, Error>` |
| **Side Effects** | Yes (state changes) | No (read-only) |
| **Caching** | Not typically cached | Can be cached |
| **Concurrency** | Serialized (one at a time) | Parallel (many concurrent) |
| **Validation** | Before execution | Before execution |
| **Error Handling** | Explicit error types | Explicit error types |

## CQRS Benefits

### 1. Clear Intent

```rust
// Clear that this modifies state
bus.dispatch(CreateUserCommand { ... }).await?;

// Clear that this only reads data
let user = bus.dispatch(GetUserQuery { ... }).await?;
```

### 2. Optimized Read/Write

- Commands can be optimized for write performance
- Queries can be optimized for read performance
- Different storage strategies for each

### 3. Scalability

- Read and write operations can scale independently
- Queries can be cached or replicated
- Commands can be queued or processed asynchronously

### 4. Testability

- Commands and queries can be tested independently
- Handlers have single responsibility
- Easy to mock dependencies

### 5. Auditability

- All state changes go through commands
- Commands can be logged and audited
- Easy to track who changed what and when

## Implementation Patterns

### Pattern 1: Basic CQRS

Separate command and query handlers in different modules:

```
src/
├── application/
│   ├── commands/
│   │   ├── create_user.rs
│   │   ├── update_user.rs
│   │   └── mod.rs
│   ├── queries/
│   │   ├── get_user.rs
│   │   ├── list_users.rs
│   │   └── mod.rs
│   ├── handlers/
│   │   ├── command_handlers/
│   │   │   ├── create_user_handler.rs
│   │   │   └── mod.rs
│   │   ├── query_handlers/
│   │   │   ├── get_user_handler.rs
│   │   │   └── mod.rs
│   │   └── mod.rs
│   └── mod.rs
```

### Pattern 2: Separate Read/Write Models

Use different data models for commands and queries:

```rust
// Write model (for commands)
pub struct UserWriteModel {
    id: String,
    name: String,
    email: String,
}

// Read model (for queries)
pub struct UserReadModel {
    id: String,
    name: String,
    email: String,
    created_at: DateTime,
    updated_at: DateTime,
}
```

### Pattern 3: Event Sourcing

Commands generate events that are stored and replayed:

```rust
pub struct CreateUserCommand { ... }

// Handler generates event
pub struct UserCreatedEvent {
    user_id: String,
    name: String,
    email: String,
}

// Event is stored and can be replayed
pub async fn handle(&self, command: CreateUserCommand) -> Result<(), CommandError> {
    let event = UserCreatedEvent { ... };
    self.event_store.append(event).await?;
    Ok(())
}
```

## Usage Examples

### Example 1: Creating a User

```rust
// Command: Create user
let command = CreateUserCommand {
    name: "John Doe".to_string(),
    email: "john@example.com".to_string(),
    role: UserRole::User,
};

// Dispatch command (modifies state)
bus.dispatch(command).await?;

// Query: Get user
let query = GetUserQuery {
    user_id: "user-123".to_string(),
};

// Dispatch query (reads state)
let user = bus.dispatch(query).await?;
println!("User: {:?}", user);
```

### Example 2: Updating a User

```rust
// Command: Update user
let command = UpdateUserCommand {
    user_id: "user-123".to_string(),
    name: Some("Jane Doe".to_string()),
    email: None,
};

// Dispatch command (modifies state)
bus.dispatch(command).await?;

// Query: List users
let query = ListUsersQuery {
    limit: 10,
    offset: 0,
};

// Dispatch query (reads state)
let users = bus.dispatch(query).await?;
println!("Users: {:?}", users);
```

### Example 3: Deleting a User

```rust
// Command: Delete user
let command = DeleteUserCommand {
    user_id: "user-123".to_string(),
};

// Dispatch command (modifies state)
bus.dispatch(command).await?;

// Query: Verify deletion
let query = GetUserQuery {
    user_id: "user-123".to_string(),
};

// Dispatch query (should return NotFound)
match bus.dispatch(query).await {
    Ok(_) => println!("User still exists"),
    Err(QueryError::NotFound { .. }) => println!("User deleted"),
    Err(e) => eprintln!("Error: {}", e),
}
```

## Best Practices

### 1. Command Design

- **Single action**: Each command represents one action
- **Immutable**: Commands cannot be modified after creation
- **Validated**: Validate in handlers, not constructors
- **Traceable**: Include enough context for auditing

### 2. Query Design

- **Single responsibility**: Each query retrieves one type of data
- **Optimized**: Design queries for read performance
- **Cacheable**: Consider caching query results
- **Composable**: Queries should be independent

### 3. Handler Implementation

- **Validate first**: Always validate before executing
- **Handle errors**: Return appropriate error types
- **Log operations**: Log commands for auditing
- **Keep focused**: Each handler handles one command/query

### 4. Error Handling

- **Use appropriate types**: Choose right error variant
- **Include context**: Provide command/query type and reason
- **Propagate errors**: Don't silently swallow errors
- **Log errors**: Log with trace context

### 5. Testing

- **Test handlers independently**: Unit test each handler
- **Test bus dispatch**: Integration test command/query dispatch
- **Test error cases**: Test validation and error handling
- **Use mocks**: Mock repositories and external services

## Common Pitfalls

### Pitfall 1: Commands Returning Data

❌ **Wrong**:
```rust
pub async fn handle(&self, command: CreateUserCommand) -> Result<User, CommandError> {
    // ...
    Ok(user) // Commands should not return data
}
```

✓ **Correct**:
```rust
pub async fn handle(&self, command: CreateUserCommand) -> Result<(), CommandError> {
    // ...
    Ok(()) // Commands return only success/failure
}
```

### Pitfall 2: Queries Modifying State

❌ **Wrong**:
```rust
pub async fn handle(&self, query: GetUserQuery) -> Result<User, QueryError> {
    let user = self.repository.get_user(&query.user_id).await?;
    user.last_accessed = now(); // Queries should not modify state
    self.repository.update_user(&user).await?;
    Ok(user)
}
```

✓ **Correct**:
```rust
pub async fn handle(&self, query: GetUserQuery) -> Result<User, QueryError> {
    let user = self.repository.get_user(&query.user_id).await?;
    Ok(user) // Queries only read state
}
```

### Pitfall 3: Mixing Command and Query Logic

❌ **Wrong**:
```rust
pub struct UserHandler {
    repository: Arc<UserRepository>,
}

impl CommandHandler<CreateUserCommand> for UserHandler {
    async fn handle(&self, command: CreateUserCommand) -> Result<(), CommandError> {
        // ...
    }
}

impl QueryHandler<GetUserQuery> for UserHandler {
    async fn handle(&self, query: GetUserQuery) -> Result<User, QueryError> {
        // ...
    }
}
```

✓ **Correct**:
```rust
pub struct CreateUserHandler {
    repository: Arc<UserRepository>,
}

impl CommandHandler<CreateUserCommand> for CreateUserHandler {
    async fn handle(&self, command: CreateUserCommand) -> Result<(), CommandError> {
        // ...
    }
}

pub struct GetUserQueryHandler {
    repository: Arc<UserRepository>,
}

impl QueryHandler<GetUserQuery> for GetUserQueryHandler {
    async fn handle(&self, query: GetUserQuery) -> Result<User, QueryError> {
        // ...
    }
}
```

## Advanced Topics

### Event Sourcing with CQRS

Combine CQRS with event sourcing for complete auditability:

```rust
pub async fn handle(&self, command: CreateUserCommand) -> Result<(), CommandError> {
    // Create event
    let event = UserCreatedEvent {
        user_id: generate_id(),
        name: command.name,
        email: command.email,
    };

    // Store event
    self.event_store.append(event).await?;

    // Update read model
    self.read_model.create_user(...).await?;

    Ok(())
}
```

### Eventual Consistency

Commands and queries may have eventual consistency:

```rust
// Command: Create user
bus.dispatch(CreateUserCommand { ... }).await?;

// Query: Get user (might not be available immediately)
// Retry logic or eventual consistency handling needed
let user = retry(|| bus.dispatch(GetUserQuery { ... })).await?;
```

### Scaling Read/Write

Scale commands and queries independently:

```
Commands:
- Single write model
- Serialized execution
- Optimized for consistency

Queries:
- Multiple read models
- Parallel execution
- Optimized for performance
- Can be cached or replicated
```

## See Also

- [Command Bus Architecture Guide](./command-bus-guide.md) - Command bus implementation details
- [Error Handling Guide](./error-codes.md) - Error types and handling
- [API Reference](./api-reference.md) - Complete API documentation
