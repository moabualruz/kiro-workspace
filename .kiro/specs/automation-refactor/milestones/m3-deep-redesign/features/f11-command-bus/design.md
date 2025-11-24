# Design: M3.F11 - Command Bus Implementation

## Overview

Feature F11 implements a command bus pattern for centralized CLI command dispatch and CQRS (Command Query Responsibility Segregation) pattern separation. The command bus provides a consistent mechanism for routing commands to their handlers, enabling uniform validation, error handling, and state management across the automation system.

**Design Rationale**: A command bus pattern centralizes command dispatch logic, making it easier to add cross-cutting concerns (logging, validation, error handling) and enabling clear separation between commands (state-modifying operations) and queries (data-retrieval operations).

## Architecture

### High-Level Design

```
CLI Input
    ↓
Command Parser
    ↓
Command Bus (Dispatcher)
    ↓
Command Handler Registry
    ↓
Specific Handler (CommandHandler trait)
    ↓
Business Logic Execution
    ↓
Result/Error
```

### Command Bus Pattern

The command bus acts as a central dispatcher that:

1. **Receives** commands from CLI or other sources
2. **Routes** commands to their registered handlers
3. **Executes** handlers with proper error handling
4. **Returns** results or propagates errors

### CQRS Separation

- **Commands**: Immutable objects representing intent to modify state
  - Routed to command handlers
  - Handlers modify state and return `Result<(), CommandError>`
  - No data returned to caller
  
- **Queries**: Immutable objects representing intent to retrieve data
  - Routed to query handlers
  - Handlers read state and return `Result<T, QueryError>`
  - No state modifications allowed

## Components and Interfaces

### 1. Command Trait

```rust
pub trait Command: Send + Sync {
    type Output;
    type Error;
}
```

**Purpose**: Base trait for all commands, enabling type-safe command dispatch

**Responsibilities**:
- Define associated types for output and error
- Ensure commands are thread-safe (Send + Sync)

### 2. CommandHandler Trait

```rust
pub trait CommandHandler<C: Command>: Send + Sync {
    async fn handle(&self, command: C) -> Result<C::Output, C::Error>;
}
```

**Purpose**: Trait for handling specific command types

**Responsibilities**:
- Implement command-specific business logic
- Validate command fields
- Modify application state
- Return results or errors

### 3. CommandBus

```rust
pub struct CommandBus {
    handlers: Arc<DashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
}
```

**Purpose**: Central dispatcher for routing commands to handlers

**Responsibilities**:
- Register command handlers
- Dispatch commands to appropriate handlers
- Handle type resolution and routing
- Propagate errors from handlers

### 4. CommandError

```rust
pub enum CommandError {
    ValidationError(String),
    ExecutionError(String),
    NotFound(String),
    Conflict(String),
}
```

**Purpose**: Unified error type for command execution failures

**Responsibilities**:
- Categorize different error types
- Provide descriptive error messages
- Enable error handling and logging

### 5. QueryHandler Trait

```rust
pub trait QueryHandler<Q: Query>: Send + Sync {
    async fn handle(&self, query: Q) -> Result<Q::Output, Q::Error>;
}
```

**Purpose**: Trait for handling query operations (read-only)

**Responsibilities**:
- Implement query-specific logic
- Read application state without modification
- Return query results

## Data Models

### Command Structure

Commands are immutable data structures containing only the information needed for execution:

```rust
pub struct CreateUserCommand {
    pub name: String,
    pub email: String,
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

**Invariants**:
- All fields are immutable
- Commands contain only input data, no derived state
- Commands are serializable for logging/auditing

### Query Structure

Queries are immutable data structures for data retrieval:

```rust
pub struct GetUserQuery {
    pub user_id: String,
}

pub struct ListUsersQuery {
    pub limit: usize,
    pub offset: usize,
}
```

**Invariants**:
- All fields are immutable
- Queries do not modify state
- Queries return data without side effects

### Handler Registration

Handlers are registered with the command bus at startup:

```rust
let bus = CommandBus::new();
bus.register_handler(Arc::new(CreateUserHandler::new(repository)));
bus.register_handler(Arc::new(UpdateUserHandler::new(repository)));
bus.register_handler(Arc::new(DeleteUserHandler::new(repository)));
```

## Error Handling

### Command Execution Errors

Commands can fail during execution for several reasons:

1. **Validation Errors**: Command fields fail validation
   - Example: Invalid email format
   - Response: `CommandError::ValidationError`

2. **Execution Errors**: Business logic fails during execution
   - Example: Database connection failure
   - Response: `CommandError::ExecutionError`

3. **Not Found Errors**: Referenced entity doesn't exist
   - Example: User ID not found
   - Response: `CommandError::NotFound`

4. **Conflict Errors**: State conflict prevents operation
   - Example: Duplicate email address
   - Response: `CommandError::Conflict`

### Error Propagation

Errors are propagated with context:

```rust
pub async fn handle(&self, command: CreateUserCommand) -> Result<(), CommandError> {
    // Validate
    if command.email.is_empty() {
        return Err(CommandError::ValidationError("Email cannot be empty".to_string()));
    }
    
    // Execute
    self.repository.create_user(&command)
        .await
        .map_err(|e| CommandError::ExecutionError(e.to_string()))?;
    
    Ok(())
}
```

## Testing Strategy

### Unit Testing

**Command Handler Tests**:
- Test successful command execution
- Test validation error cases
- Test business logic edge cases
- Test error propagation

**Example**:
```rust
#[tokio::test]
async fn test_create_user_with_valid_data() {
    let handler = CreateUserHandler::new(mock_repository);
    let command = CreateUserCommand {
        name: "John".to_string(),
        email: "john@example.com".to_string(),
    };
    
    let result = handler.handle(command).await;
    assert!(result.is_ok());
}
```

### Integration Testing

**Command Bus Tests**:
- Test command registration
- Test command dispatch
- Test handler invocation
- Test error handling across bus

**Example**:
```rust
#[tokio::test]
async fn test_command_bus_dispatch() {
    let bus = CommandBus::new();
    bus.register_handler(Arc::new(CreateUserHandler::new(repository)));
    
    let command = CreateUserCommand { /* ... */ };
    let result = bus.dispatch(command).await;
    
    assert!(result.is_ok());
}
```

### Property-Based Testing

**Command Invariants**:
- Commands are immutable after creation
- Handlers produce consistent results for same input
- Error types are properly categorized

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Command Immutability

*For any* command instance, modifying a field after creation SHALL NOT affect the original command or any copies of it.

**Validates: Requirements F11-2 (commands are immutable)**

**Rationale**: Commands must be immutable to ensure they represent a consistent snapshot of intent. This prevents accidental state changes and enables safe concurrent access.

### Property 2: Handler Registration Uniqueness

*For any* command type, registering multiple handlers for the same command type SHALL result in the most recent handler being used, with previous handlers being replaced.

**Validates: Requirements F11-2 (each command type has exactly one handler)**

**Rationale**: Each command type should have exactly one active handler to prevent ambiguous dispatch behavior. The most recent registration takes precedence to allow handler updates.

### Property 3: Command Dispatch Routing

*For any* registered command, dispatching that command through the command bus SHALL route to the correct handler for that command type.

**Validates: Requirements F11-2 (commands route through command bus)**

**Rationale**: The command bus must correctly identify and route commands to their handlers. Incorrect routing would result in commands being handled by wrong handlers or not handled at all.

### Property 4: Handler Validation Enforcement

*For any* command handler, if validation fails, the handler SHALL return a CommandError without modifying application state.

**Validates: Requirements F11-3 (handlers validate before processing)**

**Rationale**: Validation must occur before state modification to prevent invalid data from corrupting application state. Failed validations must not have side effects.

### Property 5: CQRS Command Isolation

*For any* command handler, executing the handler SHALL modify application state and SHALL NOT return data to the caller (returns only Result<(), Error>).

**Validates: Requirements F11-4 (command handlers only modify state)**

**Rationale**: Commands should only modify state, not return data. This separation enables clear reasoning about side effects and enables query optimization.

### Property 6: CQRS Query Isolation

*For any* query handler, executing the handler SHALL NOT modify application state and SHALL only return data.

**Validates: Requirements F11-4 (query handlers only read state)**

**Rationale**: Queries should only read state, not modify it. This enables safe concurrent query execution and prevents accidental state changes through read operations.

### Property 7: Error Context Preservation

*For any* command handler error, the error message SHALL contain sufficient context to identify the command type, the specific validation/execution failure, and the affected resource.

**Validates: Requirements F11-3 (errors propagate with context)**

**Rationale**: Error messages must provide enough context for debugging and logging. Insufficient context makes troubleshooting difficult.

## Exit Criteria

- [ ] Command patterns analyzed
- [ ] Command bus implemented
- [ ] Command handlers created
- [ ] CQRS patterns applied
- [ ] `cargo build` succeeds
- [ ] `cargo test --all` passes
- [ ] Command bus documentation provided
