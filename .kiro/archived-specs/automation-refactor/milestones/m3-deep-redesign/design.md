# Design: Milestone 3 - Deep Architectural Redesign

## Overview

Milestone 3 transforms the automation codebase from a monolithic structure into a modular, layered architecture with clear separation of concerns, dependency inversion, and event-driven patterns. This design ensures that high-level business logic is decoupled from infrastructure concerns, enabling easier testing, maintenance, and evolution of the system.

## Architecture

### Layered Architecture Design

The system is organized into four distinct horizontal layers, each with specific responsibilities:

```
┌─────────────────────────────────────────────────────────┐
│ Interface Layer (CLI, API, Event Handlers)              │
│ - Command parsing and validation                        │
│ - Response formatting and output                        │
│ - User interaction orchestration                        │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Application Layer (Use Cases, Commands, Queries)        │
│ - Business process orchestration                        │
│ - Command/Query handling                                │
│ - Transaction boundaries                                │
│ - Application-level validation                          │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Infrastructure Layer (Repositories, Services, Adapters) │
│ - Data persistence (database, file system)              │
│ - External service integration                          │
│ - Technical implementations                             │
│ - Caching and performance optimization                  │
└─────────────────────────────────────────────────────────┘
                          ↓ depends on
┌─────────────────────────────────────────────────────────┐
│ Domain Layer (Entities, Value Objects, Domain Services) │
│ - Core business logic and rules                         │
│ - Domain entities and aggregates                        │
│ - Domain events                                         │
│ - No external dependencies                              │
└─────────────────────────────────────────────────────────┘
```

**Dependency Flow Rule**: Dependencies MUST flow only downward (Interface → Application → Infrastructure → Domain). No layer may depend on layers above it.

**Rationale**: This unidirectional dependency flow ensures that business logic (domain layer) remains independent of technical concerns (infrastructure), making the system more testable, maintainable, and resilient to technology changes.

### Domain Layer

**Responsibility**: Encapsulate core business logic and domain knowledge.

**Components**:

- **Entities**: Objects with identity that represent core business concepts (e.g., `User`, `Project`, `Template`)
- **Value Objects**: Immutable objects without identity that represent domain concepts (e.g., `Email`, `Version`, `Status`)
- **Aggregates**: Clusters of entities and value objects treated as a single unit (e.g., `UserAggregate` containing user and preferences)
- **Domain Events**: Events representing significant business occurrences (e.g., `UserCreatedEvent`, `TemplateGeneratedEvent`)
- **Domain Services**: Stateless services encapsulating business logic that doesn't fit in entities (e.g., `TemplateValidationService`)
- **Repository Interfaces**: Trait definitions for data access (e.g., `UserRepository`, `TemplateRepository`)

**Key Principles**:

- No external dependencies (no database, no HTTP, no file system)
- Pure business logic with no framework coupling
- Comprehensive validation of domain invariants
- Clear, expressive types that make invalid states unrepresentable

**Example Structure**:

```rust
// src/domain/
├── entities/
│   ├── user.rs
│   ├── project.rs
│   └── template.rs
├── value_objects/
│   ├── email.rs
│   ├── version.rs
│   └── status.rs
├── aggregates/
│   └── user_aggregate.rs
├── events/
│   ├── user_events.rs
│   └── template_events.rs
├── services/
│   └── template_validation_service.rs
├── repositories/
│   ├── user_repository.rs
│   └── template_repository.rs
└── mod.rs (re-exports)
```

### Infrastructure Layer

**Responsibility**: Implement technical concerns and external integrations.

**Components**:

- **Repository Implementations**: Concrete implementations of domain repository interfaces using databases, file systems, etc.
- **External Service Adapters**: Wrappers around external APIs and services
- **Persistence Mechanisms**: Database drivers, ORM configurations, migration management
- **Caching Layer**: Cache implementations for performance optimization
- **Configuration Management**: Loading and managing application configuration
- **Logging and Observability**: Structured logging, metrics collection, tracing

**Key Principles**:

- Implement domain repository interfaces
- Isolate technology-specific code
- Provide clean abstractions for external services
- Handle infrastructure failures gracefully

**Example Structure**:

```rust
// src/infrastructure/
├── repositories/
│   ├── user_repository_impl.rs
│   ├── project_repository_impl.rs
│   └── template_repository_impl.rs
├── persistence/
│   ├── database.rs
│   ├── migrations.rs
│   └── connection_pool.rs
├── adapters/
│   ├── external_api_adapter.rs
│   └── file_system_adapter.rs
├── cache/
│   └── cache_manager.rs
├── config/
│   └── configuration.rs
└── mod.rs (re-exports)
```

### Application Layer

**Responsibility**: Orchestrate business processes and coordinate between layers.

**Components**:

- **Use Cases / Application Services**: Orchestrate domain logic to fulfill user requests
- **Commands**: Requests to perform actions (e.g., `CreateUserCommand`, `GenerateTemplateCommand`)
- **Queries**: Requests to retrieve data (e.g., `GetUserQuery`, `ListTemplatesQuery`)
- **Command Handlers**: Process commands and return results
- **Query Handlers**: Process queries and return data
- **DTOs (Data Transfer Objects)**: Request/response models for data transfer
- **Application-Level Validation**: Validation that requires infrastructure access

**Key Principles**:

- Orchestrate domain logic without implementing business rules
- Use dependency injection for infrastructure access
- Define clear command/query contracts
- Handle transactions and error recovery

**Example Structure**:

```rust
// src/application/
├── commands/
│   ├── create_user_command.rs
│   ├── generate_template_command.rs
│   └── mod.rs
├── queries/
│   ├── get_user_query.rs
│   ├── list_templates_query.rs
│   └── mod.rs
├── handlers/
│   ├── command_handlers/
│   │   ├── create_user_handler.rs
│   │   └── mod.rs
│   ├── query_handlers/
│   │   ├── get_user_handler.rs
│   │   └── mod.rs
│   └── mod.rs
├── dtos/
│   ├── user_dto.rs
│   ├── template_dto.rs
│   └── mod.rs
├── services/
│   └── application_service.rs
└── mod.rs (re-exports)
```

### Interface Layer

**Responsibility**: Handle user interaction and external communication.

**Components**:

- **CLI Commands**: Command-line interface command definitions
- **Command Parsers**: Parse and validate user input
- **Response Formatters**: Format application responses for display
- **Error Handlers**: Convert domain errors to user-friendly messages
- **Event Listeners**: Listen for domain events and trigger side effects
- **API Endpoints**: REST or GraphQL endpoints (if applicable)

**Key Principles**:

- Minimal business logic (delegate to application layer)
- Clear separation between input parsing and processing
- Consistent error handling and reporting
- User-friendly output formatting

**Example Structure**:

```rust
// src/interface/
├── cli/
│   ├── commands/
│   │   ├── create_user_command.rs
│   │   ├── generate_template_command.rs
│   │   └── mod.rs
│   ├── parsers/
│   │   └── argument_parser.rs
│   ├── formatters/
│   │   └── output_formatter.rs
│   └── mod.rs
├── error_handler/
│   └── error_handler.rs
├── event_listeners/
│   └── domain_event_listener.rs
└── mod.rs (re-exports)
```

## Dependency Inversion Pattern

### Principle

High-level modules (application, interface) depend on abstractions (traits) rather than concrete implementations (infrastructure). This enables:

- **Testability**: Mock implementations can be injected for testing
- **Flexibility**: Implementations can be swapped without changing high-level code
- **Maintainability**: Changes to infrastructure don't affect business logic

### Implementation Strategy

**1. Define Trait Abstractions in Domain Layer**:

```rust
// src/domain/repositories/user_repository.rs
pub trait UserRepository {
    fn find_by_id(&self, id: &UserId) -> Result<User, RepositoryError>;
    fn save(&mut self, user: &User) -> Result<(), RepositoryError>;
    fn delete(&mut self, id: &UserId) -> Result<(), RepositoryError>;
}
```

**2. Implement Traits in Infrastructure Layer**:

```rust
// src/infrastructure/repositories/user_repository_impl.rs
pub struct UserRepositoryImpl {
    db: Arc<Database>,
}

impl UserRepository for UserRepositoryImpl {
    fn find_by_id(&self, id: &UserId) -> Result<User, RepositoryError> {
        // Database implementation
    }
    // ... other methods
}
```

**3. Inject Dependencies in Application Layer**:

```rust
// src/application/handlers/create_user_handler.rs
pub struct CreateUserHandler {
    user_repository: Arc<dyn UserRepository>,
}

impl CreateUserHandler {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }
    
    pub fn handle(&self, command: CreateUserCommand) -> Result<User> {
        // Use injected repository
        self.user_repository.save(&user)?;
        Ok(user)
    }
}
```

**4. Create Mock Implementations for Testing**:

```rust
// tests/mocks/mock_user_repository.rs
pub struct MockUserRepository {
    users: Arc<Mutex<HashMap<UserId, User>>>,
}

impl UserRepository for MockUserRepository {
    fn find_by_id(&self, id: &UserId) -> Result<User, RepositoryError> {
        // Mock implementation
    }
    // ... other methods
}
```

## Command Bus Pattern

### Design

The command bus provides a centralized mechanism for dispatching commands to handlers, enabling:

- **Decoupling**: Commands are dispatched without knowing handler details
- **Extensibility**: New commands and handlers can be added without modifying the dispatcher
- **Consistency**: All commands follow the same processing pipeline
- **Validation**: Commands are validated before dispatch

### Architecture

```
CLI Input
    ↓
Command Parser
    ↓
Command Bus
    ↓
Command Handler Registry
    ↓
Specific Handler (e.g., CreateUserHandler)
    ↓
Application Service
    ↓
Domain Logic
    ↓
Result/Error
```

### Implementation

**1. Define Command Trait**:

```rust
// src/application/commands/command.rs
pub trait Command: Send + Sync {
    type Output: Send + Sync;
    type Error: std::error::Error + Send + Sync;
}
```

**2. Define Command Handler Trait**:

```rust
// src/application/handlers/command_handler.rs
pub trait CommandHandler<C: Command>: Send + Sync {
    fn handle(&self, command: C) -> Result<C::Output, C::Error>;
}
```

**3. Implement Command Bus**:

```rust
// src/application/command_bus.rs
pub struct CommandBus {
    handlers: Arc<RwLock<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>>,
}

impl CommandBus {
    pub fn register<C: Command + 'static, H: CommandHandler<C> + 'static>(
        &self,
        handler: Arc<H>,
    ) {
        let mut handlers = self.handlers.write().unwrap();
        handlers.insert(TypeId::of::<C>(), handler as Arc<dyn Any + Send + Sync>);
    }
    
    pub fn dispatch<C: Command + 'static>(&self, command: C) -> Result<C::Output, C::Error> {
        let handlers = self.handlers.read().unwrap();
        let handler = handlers
            .get(&TypeId::of::<C>())
            .ok_or(/* handler not found error */)?;
        
        let handler = handler
            .clone()
            .downcast::<Arc<dyn CommandHandler<C>>>()
            .map_err(|_| /* downcast error */)?;
        
        handler.handle(command)
    }
}
```

**4. Register Handlers at Startup**:

```rust
// src/main.rs
let command_bus = Arc::new(CommandBus::new());

// Register handlers
command_bus.register::<CreateUserCommand, CreateUserHandler>(
    Arc::new(CreateUserHandler::new(user_repository.clone()))
);

command_bus.register::<GenerateTemplateCommand, GenerateTemplateHandler>(
    Arc::new(GenerateTemplateHandler::new(template_repository.clone()))
);
```

## Event-Driven Architecture

### Design

Event-driven architecture enables loose coupling between components through asynchronous event publishing and subscription:

- **Decoupling**: Publishers don't know about subscribers
- **Scalability**: New subscribers can be added without modifying publishers
- **Resilience**: Subscriber failures don't affect publishers
- **Auditability**: All significant events are recorded

### Architecture

```
Domain Operation
    ↓
Domain Event Created
    ↓
Event Bus
    ↓
Event Handler Registry
    ↓
Multiple Event Handlers (Subscribers)
    ↓
Side Effects (Logging, Notifications, etc.)
```

### Implementation

**1. Define Domain Event Trait**:

```rust
// src/domain/events/domain_event.rs
pub trait DomainEvent: Send + Sync {
    fn event_type(&self) -> &'static str;
    fn timestamp(&self) -> DateTime<Utc>;
    fn aggregate_id(&self) -> &str;
}
```

**2. Define Event Handler Trait**:

```rust
// src/application/event_handlers/event_handler.rs
pub trait EventHandler<E: DomainEvent>: Send + Sync {
    fn handle(&self, event: &E) -> Result<(), EventHandlingError>;
}
```

**3. Implement Event Bus**:

```rust
// src/application/event_bus.rs
pub struct EventBus {
    handlers: Arc<RwLock<HashMap<&'static str, Vec<Arc<dyn Any + Send + Sync>>>>>,
}

impl EventBus {
    pub fn subscribe<E: DomainEvent + 'static, H: EventHandler<E> + 'static>(
        &self,
        handler: Arc<H>,
    ) {
        let mut handlers = self.handlers.write().unwrap();
        let event_type = std::any::type_name::<E>();
        handlers
            .entry(event_type)
            .or_insert_with(Vec::new)
            .push(handler as Arc<dyn Any + Send + Sync>);
    }
    
    pub fn publish<E: DomainEvent + 'static>(&self, event: &E) -> Result<(), EventBusError> {
        let handlers = self.handlers.read().unwrap();
        if let Some(event_handlers) = handlers.get(event.event_type()) {
            for handler in event_handlers {
                // Handle subscriber failures gracefully
                if let Err(e) = self.invoke_handler(handler, event) {
                    // Log error but continue with other subscribers
                    eprintln!("Event handler error: {}", e);
                }
            }
        }
        Ok(())
    }
}
```

**4. Publish Events from Domain Logic**:

```rust
// src/domain/entities/user.rs
pub struct User {
    id: UserId,
    email: Email,
    events: Vec<Box<dyn DomainEvent>>,
}

impl User {
    pub fn create(id: UserId, email: Email) -> Self {
        let mut user = Self {
            id,
            email,
            events: Vec::new(),
        };
        
        user.events.push(Box::new(UserCreatedEvent {
            user_id: id.clone(),
            email: email.clone(),
            timestamp: Utc::now(),
        }));
        
        user
    }
    
    pub fn take_events(&mut self) -> Vec<Box<dyn DomainEvent>> {
        std::mem::take(&mut self.events)
    }
}
```

**5. Register Event Handlers at Startup**:

```rust
// src/main.rs
let event_bus = Arc::new(EventBus::new());

// Register handlers
event_bus.subscribe::<UserCreatedEvent, SendWelcomeEmailHandler>(
    Arc::new(SendWelcomeEmailHandler::new(email_service.clone()))
);

event_bus.subscribe::<UserCreatedEvent, LogUserCreationHandler>(
    Arc::new(LogUserCreationHandler::new(logger.clone()))
);
```

## Module Organization

### Directory Structure

```
src/
├── domain/                          # Core business logic
│   ├── entities/
│   ├── value_objects/
│   ├── aggregates/
│   ├── events/
│   ├── services/
│   ├── repositories/                # Trait definitions only
│   └── mod.rs
├── application/                     # Use cases and orchestration
│   ├── commands/
│   ├── queries/
│   ├── handlers/
│   │   ├── command_handlers/
│   │   └── query_handlers/
│   ├── dtos/
│   ├── services/
│   ├── command_bus.rs
│   ├── event_bus.rs
│   └── mod.rs
├── infrastructure/                  # Technical implementations
│   ├── repositories/                # Trait implementations
│   ├── persistence/
│   ├── adapters/
│   ├── cache/
│   ├── config/
│   └── mod.rs
├── interface/                       # User interaction
│   ├── cli/
│   │   ├── commands/
│   │   ├── parsers/
│   │   └── formatters/
│   ├── error_handler/
│   ├── event_listeners/
│   └── mod.rs
├── lib.rs                           # Root re-exports
└── main.rs                          # Application entry point
```

### Module Re-Exports

Each layer's `mod.rs` re-exports public types for simplified imports:

```rust
// src/domain/mod.rs
pub mod entities;
pub mod value_objects;
pub mod aggregates;
pub mod events;
pub mod services;
pub mod repositories;

pub use entities::{User, Project, Template};
pub use value_objects::{Email, Version, Status};
pub use events::{DomainEvent, UserCreatedEvent};
pub use repositories::{UserRepository, ProjectRepository};

pub mod prelude {
    pub use super::{User, Project, Template, Email, Version, Status};
}
```

## Error Handling

### Error Hierarchy

```
DomainError (domain layer)
    ├── ValidationError
    ├── EntityNotFoundError
    └── BusinessRuleViolation

ApplicationError (application layer)
    ├── CommandExecutionError
    ├── QueryExecutionError
    └── DomainError (wrapped)

InfrastructureError (infrastructure layer)
    ├── RepositoryError
    ├── PersistenceError
    └── ExternalServiceError

InterfaceError (interface layer)
    ├── CLIParsingError
    ├── FormattingError
    └── ApplicationError (wrapped)
```

### Error Propagation

- Domain errors are caught and wrapped in application errors
- Application errors are caught and wrapped in interface errors
- Each layer adds context appropriate to its responsibility
- Final error is formatted for user display

## Testing Strategy

### Unit Testing

- **Domain Layer**: Test business logic with pure functions and no external dependencies
- **Application Layer**: Test use cases with mock repositories and services
- **Infrastructure Layer**: Test implementations with test databases or mock external services
- **Interface Layer**: Test CLI parsing and formatting with mock application services

### Integration Testing

- Test command bus with real handlers
- Test event bus with real subscribers
- Test repository implementations with test database
- Test end-to-end workflows

### Property-Based Testing

- Test domain invariants hold across all operations
- Test command/query round-trips
- Test event sourcing consistency

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Layer Definition and Classification

*For any* module in the codebase, it SHALL be classified into exactly one of the four layers (interface, application, infrastructure, domain), and that classification SHALL be verifiable through the module's location in the directory structure.

**Validates: Requirements M3-1.1**

### Property 2: Dependency Flow Unidirectionality

*For any* module in the codebase, if it imports from another module, that import SHALL only be from a layer below it (Interface → Application → Infrastructure → Domain). No upward dependencies are permitted, and this SHALL be enforced at compile time.

**Validates: Requirements M3-1.2, M3-2.1**

### Property 3: Separation of Concerns

*For any* module, all exported types and functions SHALL be related to a single, well-defined responsibility. No module SHALL contain logic from multiple layers or multiple domains.

**Validates: Requirements M3-1.3**

### Property 4: Module Interface Documentation

*For any* public module interface, all exported types and functions SHALL have documentation including purpose, parameter types, return types, and usage examples.

**Validates: Requirements M3-1.4**

### Property 5: Trait-Based Abstractions

*For any* external dependency (repository, service, adapter), there SHALL exist a trait definition in the domain or application layer that defines the contract, and all implementations SHALL implement this trait without modification to the trait definition.

**Validates: Requirements M3-2.2, M3-2.5**

### Property 6: Dependency Injection Completeness

*For any* handler or service in the application layer, all external dependencies SHALL be injected through constructor parameters or trait objects, never accessed through global state or direct instantiation.

**Validates: Requirements M3-2.3**

### Property 7: Test Isolation

*For any* test, all trait dependencies SHALL be replaced with mock implementations, and no production code SHALL be modified to support testing.

**Validates: Requirements M3-2.4**

### Property 8: Command Bus Routing

*For any* CLI command, the command dispatch SHALL route through the central command bus, and the command bus SHALL map the command type to exactly one handler that implements the command handler trait.

**Validates: Requirements M3-3.2, M3-3.3**

### Property 9: Command Validation and Error Handling

*For any* command processed through the command bus, validation SHALL occur before handler dispatch, and all errors SHALL be caught and formatted consistently.

**Validates: Requirements M3-3.4**

### Property 10: Event Bus Publishing

*For any* domain operation that produces a significant state change, a domain event SHALL be published through the central event bus, and the event bus SHALL deliver the event to all registered subscribers.

**Validates: Requirements M3-4.1, M3-4.2**

### Property 11: Event Handler Registration

*For any* event handler, it SHALL implement the event handler trait and be registered with the event bus without requiring modifications to the event publisher.

**Validates: Requirements M3-4.3**

### Property 12: Event Handler Resilience

*For any* event type, the event bus SHALL support multiple subscribers, and failures in one subscriber SHALL not prevent other subscribers from receiving the event.

**Validates: Requirements M3-4.4**

### Property 13: Behavioral Equivalence

*For any* public API or CLI command, the observable behavior before and after architectural refactoring SHALL remain identical. All existing tests passing without modification verifies this property.

**Validates: Requirements M3-1.1, M3-1.2, M3-1.3, M3-1.4**

## Exit Criteria

- [ ] Architectural layers defined (presentation, application, domain, infrastructure)
- [ ] Each layer has documented purpose and non-overlapping responsibilities
- [ ] All modules classified into exactly one layer
- [ ] Dependency boundaries implemented and enforced at compile time
- [ ] Build system rejects cross-layer dependency violations
- [ ] Separation of concerns applied to all modules
- [ ] Module interfaces documented with examples
- [ ] `cargo build` succeeds without warnings
- [ ] `cargo test --all` returns exit code 0
- [ ] All existing tests pass without modification
- [ ] Module re-exports implemented for simplified imports
- [ ] Dependency inversion applied to all external dependencies
- [ ] Command bus implemented and integrated with CLI
- [ ] Event bus implemented and integrated with domain operations
- [ ] Architecture documentation provided
