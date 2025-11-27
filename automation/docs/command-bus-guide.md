# Command Bus Architecture Guide

## Overview

The command bus is a centralized dispatcher for routing commands to their respective handlers. It provides a consistent mechanism for command processing, validation, and error handling across the automation system.

## Architecture

### High-Level Design

```
CLI Input / API Request
    ↓
Command Creation
    ↓
Command Bus (Dispatcher)
    ↓
Handler Registry Lookup
    ↓
Specific Handler (CommandHandler trait)
    ↓
Business Logic Execution
    ↓
Result / Error
```

### Key Components

1. **Command Bus**: Central dispatcher that routes commands to handlers
2. **Command**: Immutable object representing an intent to modify state
3. **CommandHandler**: Trait for handling specific command types
4. **CommandError**: Unified error type for command execution failures
5. **Handler Registry**: Type-safe mapping of command types to handlers

## Core Concepts

### Commands

Commands are immutable data structures that represent an intent to perform an action that modifies state.

**Characteristics**:
- Immutable after creation
- Contain only input data needed for execution
- Represent a single, specific action
- Are thread-safe (Send + Sync)

**Example**:
```rust
pub struct CreateProjectCommand {
    pub name: String,
    pub description: String,
}

pub struct UpdateProjectCommand {
    pub project_id: String,
    pub name: Option<String>,
    pub description: Option<String>,
}

pub struct DeleteProjectCommand {
    pub project_id: String,
}
```

### Command Handlers

Command handlers implement the `CommandHandler` trait and process specific command types.

**Responsibilities**:
- Validate command fields before processing
- Execute business logic
- Modify application state
- Return results or errors with context

**Example**:
```rust
pub struct CreateProjectHandler {
    repository: Arc<ProjectRepository>,
}

impl CommandHandler<CreateProjectCommand> for CreateProjectHandler {
    async fn handle(&self, command: CreateProjectCommand) -> Result<(), CommandError> {
        // Validate
        if command.name.is_empty() {
            return Err(CommandError::ValidationError {
                command_type: "CreateProjectCommand".to_string(),
                reason: "Project name cannot be empty".to_string(),
            });
        }

        // Execute
        self.repository.create_project(&command)
            .await
            .map_err(|e| CommandError::ExecutionError {
                command_type: "CreateProjectCommand".to_string(),
                reason: e.to_string(),
            })?;

        Ok(())
    }
}
```

### Handler Registration

Handlers are registered with the command bus at application startup.

**Example**:
```rust
let bus = CommandBus::new();

// Register handlers
let create_handler = Arc::new(CreateProjectHandler::new(repository.clone()));
bus.register::<CreateProjectCommand, _>(create_handler);

let update_handler = Arc::new(UpdateProjectHandler::new(repository.clone()));
bus.register::<UpdateProjectCommand, _>(update_handler);

let delete_handler = Arc::new(DeleteProjectHandler::new(repository.clone()));
bus.register::<DeleteProjectCommand, _>(delete_handler);
```

## Error Handling

### Error Types

The command bus uses `CommandError` to represent different failure scenarios:

1. **ValidationError**: Command fields failed validation
   - Example: Invalid email format, missing required field
   - Action: Return error without modifying state

2. **ExecutionError**: Business logic failed during execution
   - Example: Database connection failure, external service error
   - Action: Return error with context information

3. **NotFound**: Referenced entity doesn't exist
   - Example: User ID not found in database
   - Action: Return error with resource details

4. **Conflict**: State conflict prevents operation
   - Example: Duplicate email address, concurrent modification
   - Action: Return error with conflict details

5. **HandlerNotFound**: No handler registered for command type
   - Example: Command type has no registered handler
   - Action: Return error indicating missing handler

### Error Propagation

Errors are propagated with context information for debugging and logging:

```rust
pub async fn handle(&self, command: CreateProjectCommand) -> Result<(), CommandError> {
    // Validation
    if command.name.is_empty() {
        return Err(CommandError::ValidationError {
            command_type: "CreateProjectCommand".to_string(),
            reason: "Project name cannot be empty".to_string(),
        });
    }

    // Execution with error context
    self.repository.create_project(&command)
        .await
        .map_err(|e| CommandError::ExecutionError {
            command_type: "CreateProjectCommand".to_string(),
            reason: format!("Failed to create project: {}", e),
        })?;

    Ok(())
}
```

## Usage Patterns

### Basic Command Dispatch

```rust
use crate::application::CommandBus;
use crate::application::commands::CreateProjectCommand;

// Create command
let command = CreateProjectCommand {
    name: "My Project".to_string(),
    description: "A new project".to_string(),
};

// Dispatch through bus
match bus.dispatch(command).await {
    Ok(_) => println!("Project created successfully"),
    Err(e) => eprintln!("Failed to create project: {}", e),
}
```

### Handler Registration Pattern

```rust
use std::sync::Arc;
use crate::application::CommandBus;

pub fn register_handlers(bus: &CommandBus, repository: Arc<ProjectRepository>) {
    // Register all command handlers
    bus.register::<CreateProjectCommand, _>(
        Arc::new(CreateProjectHandler::new(repository.clone()))
    );
    
    bus.register::<UpdateProjectCommand, _>(
        Arc::new(UpdateProjectHandler::new(repository.clone()))
    );
    
    bus.register::<DeleteProjectCommand, _>(
        Arc::new(DeleteProjectHandler::new(repository.clone()))
    );
}
```

### Error Handling Pattern

```rust
pub async fn execute_command(
    bus: &CommandBus,
    command: CreateProjectCommand,
) -> Result<(), Box<dyn std::error::Error>> {
    match bus.dispatch(command).await {
        Ok(_) => {
            println!("Command executed successfully");
            Ok(())
        }
        Err(CommandError::ValidationError { reason, .. }) => {
            eprintln!("Validation failed: {}", reason);
            Err(reason.into())
        }
        Err(CommandError::ExecutionError { reason, .. }) => {
            eprintln!("Execution failed: {}", reason);
            Err(reason.into())
        }
        Err(e) => {
            eprintln!("Command failed: {}", e);
            Err(e.to_string().into())
        }
    }
}
```

## Best Practices

### 1. Command Design

- **Keep commands simple**: Commands should contain only the data needed for execution
- **Make commands immutable**: Use `pub` fields or private fields with no setters
- **Use meaningful names**: Command names should clearly indicate the action (e.g., `CreateProjectCommand`)
- **Validate in handlers**: Perform validation in handlers, not in command constructors

### 2. Handler Implementation

- **Validate first**: Always validate command fields before executing business logic
- **Provide context**: Include command type and failure reason in error messages
- **Handle errors explicitly**: Never silently swallow errors; always propagate with context
- **Keep handlers focused**: Each handler should handle one command type

### 3. Error Handling

- **Use appropriate error types**: Choose the right `CommandError` variant for each failure scenario
- **Include context**: Provide command type, resource ID, and failure reason in errors
- **Log errors**: Log errors with trace context for debugging
- **Return early**: Return errors as soon as they occur; don't continue processing

### 4. Handler Registration

- **Register at startup**: Register all handlers when the application starts
- **Use dependency injection**: Pass dependencies (repositories, services) to handlers
- **Validate registration**: Optionally validate that all expected handlers are registered

## Advanced Topics

### Custom Error Types

You can create custom error types that implement `From<CommandError>`:

```rust
pub enum ProjectError {
    CommandFailed(CommandError),
    ValidationFailed(String),
}

impl From<CommandError> for ProjectError {
    fn from(error: CommandError) -> Self {
        ProjectError::CommandFailed(error)
    }
}
```

### Handler Composition

Handlers can be composed to share common logic:

```rust
pub struct ValidatingHandler<H> {
    inner: H,
    validator: Arc<Validator>,
}

impl<C, H> CommandHandler<C> for ValidatingHandler<H>
where
    C: Command,
    H: CommandHandler<C>,
{
    async fn handle(&self, command: C) -> Result<C::Output, C::Error> {
        // Validate first
        self.validator.validate(&command)?;
        
        // Then delegate to inner handler
        self.inner.handle(command).await
    }
}
```

### Async Operations

Handlers support async operations for I/O-bound tasks:

```rust
pub async fn handle(&self, command: CreateProjectCommand) -> Result<(), CommandError> {
    // Async database operation
    let project = self.repository.create_project(&command).await?;
    
    // Async external service call
    self.notification_service.notify_project_created(&project).await?;
    
    Ok(())
}
```

## Testing

### Unit Testing Handlers

```rust
#[tokio::test]
async fn test_create_project_handler_success() {
    let repository = Arc::new(MockProjectRepository::new());
    let handler = CreateProjectHandler::new(repository);
    
    let command = CreateProjectCommand {
        name: "Test Project".to_string(),
        description: "A test project".to_string(),
    };
    
    let result = handler.handle(command).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_create_project_handler_validation_error() {
    let repository = Arc::new(MockProjectRepository::new());
    let handler = CreateProjectHandler::new(repository);
    
    let command = CreateProjectCommand {
        name: "".to_string(), // Invalid: empty name
        description: "A test project".to_string(),
    };
    
    let result = handler.handle(command).await;
    assert!(result.is_err());
}
```

### Integration Testing Command Bus

```rust
#[tokio::test]
async fn test_command_bus_dispatch() {
    let bus = CommandBus::new();
    let repository = Arc::new(MockProjectRepository::new());
    
    // Register handler
    bus.register::<CreateProjectCommand, _>(
        Arc::new(CreateProjectHandler::new(repository))
    );
    
    // Dispatch command
    let command = CreateProjectCommand {
        name: "Test Project".to_string(),
        description: "A test project".to_string(),
    };
    
    let result = bus.dispatch(command).await;
    assert!(result.is_ok());
}
```

## Troubleshooting

### Handler Not Found

**Problem**: `CommandError::HandlerNotFound` when dispatching a command

**Solution**: Ensure the handler is registered before dispatching:
```rust
bus.register::<MyCommand, _>(Arc::new(MyHandler::new(...)));
```

### Type Mismatch

**Problem**: Compilation error about type mismatch in handler registration

**Solution**: Ensure the handler implements `CommandHandler<C>` for the correct command type:
```rust
impl CommandHandler<CreateProjectCommand> for CreateProjectHandler {
    // ...
}
```

### Async Runtime Error

**Problem**: `RuntimeError` when dispatching commands

**Solution**: Ensure you're using an async runtime (tokio) and dispatching from an async context:
```rust
#[tokio::main]
async fn main() {
    let result = bus.dispatch(command).await;
}
```

## See Also

- [CQRS Pattern Documentation](./cqrs-patterns.md) - Command vs. Query separation
- [Error Handling Guide](./error-codes.md) - Detailed error codes and meanings
- [API Reference](./api-reference.md) - Complete API documentation
