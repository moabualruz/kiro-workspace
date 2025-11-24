# Design: M3.F9 - Modular Layered Architecture

## Overview

The Modular Layered Architecture design establishes a clear, maintainable structure for the automation system by organizing code into four distinct layers with explicit dependencies and responsibilities. This design enables independent development, testing, and evolution of each layer while maintaining system cohesion.

### Design Goals

1. **Clarity**: Make architectural boundaries explicit and easy to understand
2. **Maintainability**: Enable developers to locate and modify code with confidence
3. **Testability**: Allow each layer to be tested independently
4. **Scalability**: Support growth without architectural degradation
5. **Flexibility**: Enable technology changes within layers without affecting others

## Architecture

### Layer Structure

```
┌─────────────────────────────────────────────────────────┐
│                  PRESENTATION LAYER                      │
│  (CLI, REST API, User Interfaces)                        │
└────────────────────┬────────────────────────────────────┘
                     │ depends on
┌────────────────────▼────────────────────────────────────┐
│                 APPLICATION LAYER                        │
│  (Use Cases, Application Services, Orchestration)        │
└────────────────────┬────────────────────────────────────┘
                     │ depends on
        ┌────────────┴────────────┐
        │                         │
┌───────▼──────────┐    ┌────────▼──────────┐
│  DOMAIN LAYER    │    │ INFRASTRUCTURE    │
│  (Business Logic,│    │ LAYER             │
│   Domain Models) │    │ (Persistence,     │
│                  │    │  External APIs)   │
└──────────────────┘    └───────────────────┘
        │                         │
        └─────────────┬───────────┘
                      │ no dependencies
                      ▼
              (External Libraries)
```

### Layer Responsibilities

#### Presentation Layer

- **Responsibility**: User-facing interfaces and command handling
- **Concerns**: CLI argument parsing, HTTP request/response handling, output formatting
- **Dependencies**: Application layer only
- **Examples**: CLI commands, REST controllers, GraphQL resolvers

#### Application Layer

- **Responsibility**: Use case orchestration and application services
- **Concerns**: Transaction management, cross-layer coordination, business workflow
- **Dependencies**: Domain layer, Infrastructure layer
- **Examples**: Use case handlers, application services, command/query handlers

#### Domain Layer

- **Responsibility**: Core business logic and domain models
- **Concerns**: Business rules, domain validation, domain events
- **Dependencies**: None (only external libraries)
- **Examples**: Entities, value objects, domain services, aggregates

#### Infrastructure Layer

- **Responsibility**: Technical implementations and external integrations
- **Concerns**: Database access, API clients, file systems, external services
- **Dependencies**: Domain layer (for interfaces), external libraries
- **Examples**: Repository implementations, API clients, database adapters

## Components and Interfaces

### Presentation Layer Components

#### CLI Command Handler

```rust
pub trait CommandHandler {
    type Command;
    type Response;
    
    async fn handle(&self, command: Self::Command) -> Result<Self::Response>;
}
```

**Responsibility**: Parse CLI arguments and delegate to application layer

**Interface**:

- Input: Parsed command-line arguments
- Output: Formatted response for user display
- Error Handling: Convert application errors to user-friendly messages

#### REST Controller

```rust
pub trait RestController {
    async fn handle_request(&self, request: HttpRequest) -> HttpResponse;
}
```

**Responsibility**: Handle HTTP requests and delegate to application layer

**Interface**:

- Input: HTTP request with path, method, headers, body
- Output: HTTP response with status, headers, body
- Error Handling: Convert application errors to HTTP status codes

### Application Layer Components

#### Use Case Handler

```rust
pub trait UseCase {
    type Request;
    type Response;
    
    async fn execute(&self, request: Self::Request) -> Result<Self::Response>;
}
```

**Responsibility**: Orchestrate domain logic and infrastructure calls

**Interface**:

- Input: Request DTO with validated input
- Output: Response DTO with results
- Error Handling: Application-level error handling

#### Application Service

```rust
pub trait ApplicationService {
    async fn execute(&self) -> Result<()>;
}
```

**Responsibility**: Coordinate multiple use cases or domain operations

**Interface**:

- Input: Service-specific parameters
- Output: Service-specific results
- Error Handling: Transactional error handling

### Domain Layer Components

#### Entity

```rust
pub trait Entity {
    type Id;
    
    fn id(&self) -> Self::Id;
    fn validate(&self) -> Result<()>;
}
```

**Responsibility**: Represent core business concepts with identity

**Interface**:

- Identity: Unique identifier
- Validation: Business rule validation
- Behavior: Domain-specific operations

#### Value Object

```rust
pub trait ValueObject: Eq + Clone {
    fn validate(&self) -> Result<()>;
}
```

**Responsibility**: Represent immutable business concepts without identity

**Interface**:

- Equality: Value-based comparison
- Validation: Business rule validation
- Immutability: No mutable operations

#### Domain Service

```rust
pub trait DomainService {
    async fn execute(&self) -> Result<()>;
}
```

**Responsibility**: Implement business logic that spans multiple entities

**Interface**:

- Input: Domain objects
- Output: Domain objects or events
- Error Handling: Domain-level error handling

#### Repository Interface

```rust
pub trait Repository<T: Entity> {
    async fn save(&self, entity: T) -> Result<()>;
    async fn find_by_id(&self, id: T::Id) -> Result<Option<T>>;
    async fn delete(&self, id: T::Id) -> Result<()>;
}
```

**Responsibility**: Define persistence contract (implementation in infrastructure)

**Interface**:

- Input: Domain objects
- Output: Domain objects or None
- Error Handling: Persistence errors

### Infrastructure Layer Components

#### Repository Implementation

```rust
pub struct DatabaseRepository<T> {
    db: Arc<Database>,
    _phantom: PhantomData<T>,
}

impl<T: Entity> Repository<T> for DatabaseRepository<T> {
    async fn save(&self, entity: T) -> Result<()> {
        // Implementation
    }
}
```

**Responsibility**: Implement persistence using specific technology

**Interface**:

- Input: Domain objects
- Output: Domain objects or None
- Error Handling: Convert database errors to domain errors

#### API Client

```rust
pub trait ExternalApiClient {
    async fn call(&self, request: ApiRequest) -> Result<ApiResponse>;
}
```

**Responsibility**: Integrate with external APIs

**Interface**:

- Input: API request
- Output: API response
- Error Handling: Convert API errors to domain errors

#### Configuration Provider

```rust
pub trait ConfigProvider {
    fn get(&self, key: &str) -> Result<String>;
}
```

**Responsibility**: Provide configuration from various sources

**Interface**:

- Input: Configuration key
- Output: Configuration value
- Error Handling: Missing or invalid configuration

## Data Models

### Domain Models

#### User Entity

```rust
pub struct User {
    id: UserId,
    name: String,
    email: Email,
    created_at: DateTime<Utc>,
}

impl Entity for User {
    type Id = UserId;
    
    fn id(&self) -> Self::Id {
        self.id.clone()
    }
    
    fn validate(&self) -> Result<()> {
        // Validate business rules
    }
}
```

#### Email Value Object

```rust
pub struct Email(String);

impl Email {
    pub fn new(value: String) -> Result<Self> {
        if value.contains('@') {
            Ok(Email(value))
        } else {
            Err(DomainError::InvalidEmail)
        }
    }
}

impl ValueObject for Email {
    fn validate(&self) -> Result<()> {
        // Validate email format
    }
}
```

### Application DTOs

#### CreateUserRequest

```rust
pub struct CreateUserRequest {
    pub name: String,
    pub email: String,
}
```

#### CreateUserResponse

```rust
pub struct CreateUserResponse {
    pub id: String,
    pub name: String,
    pub email: String,
}
```

### Infrastructure Models

#### UserRow (Database)

```rust
pub struct UserRow {
    pub id: String,
    pub name: String,
    pub email: String,
    pub created_at: DateTime<Utc>,
}
```

## Error Handling

### Error Hierarchy

```text
ApplicationError
├── DomainError
│   ├── InvalidEmail
│   ├── UserNotFound
│   └── ValidationFailed
├── InfrastructureError
│   ├── DatabaseError
│   ├── ApiError
│   └── ConfigurationError
└── PresentationError
    ├── InvalidArguments
    └── SerializationError
```

### Error Propagation

1. **Infrastructure Layer**: Convert technical errors to domain errors
2. **Application Layer**: Handle domain errors and coordinate recovery
3. **Presentation Layer**: Convert application errors to user-friendly messages

### Error Handling Strategy

- **Domain Layer**: Fail fast with domain errors
- **Application Layer**: Catch and handle domain errors, implement retry logic
- **Presentation Layer**: Convert errors to appropriate output format (HTTP status, CLI message)

## Testing Strategy

### Unit Testing

**Domain Layer Tests**:

- Test entities and value objects in isolation
- Verify business rule validation
- Test domain services with mocked repositories

**Application Layer Tests**:

- Test use cases with mocked domain and infrastructure
- Verify orchestration logic
- Test error handling and recovery

**Infrastructure Layer Tests**:

- Test repository implementations with test database
- Test API clients with mocked external services
- Test configuration providers

### Integration Testing

**Layer Integration Tests**:

- Test application layer with real infrastructure
- Test presentation layer with real application layer
- Verify layer boundaries and dependencies

**End-to-End Tests**:

- Test complete workflows from presentation to infrastructure
- Verify data flow through all layers
- Test error scenarios across layers

### Property-Based Testing

**Property Tests**:

- Verify invariants across layer boundaries
- Test round-trip serialization/deserialization
- Verify idempotence of operations

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Layer Dependency Acyclicity

*For any* module in the codebase, there SHALL be no circular dependency path through the layer hierarchy. Specifically, if module A depends on module B, then module B SHALL NOT depend on module A, either directly or transitively.

**Validates: Requirements F9-2**

**Rationale**: Circular dependencies create tight coupling and make the system difficult to understand and modify. By ensuring acyclicity, we maintain the layer hierarchy and enable independent development.

### Property 2: Single Responsibility per Module

*For any* module in the system, the module SHALL have a single, well-defined responsibility that can be described in one sentence. When the module is analyzed, no two distinct concerns SHALL be present in the module's implementation.

**Validates: Requirements F9-3**

**Rationale**: Single responsibility makes modules easier to understand, test, and modify. It reduces the impact of changes and improves code reusability.

### Property 3: Layer Boundary Enforcement

*For any* module in the presentation layer, the module SHALL only depend on modules in the application layer. For any module in the application layer, the module SHALL only depend on modules in the domain or infrastructure layers. For any module in the domain layer, the module SHALL NOT depend on any other layer.

**Validates: Requirements F9-2**

**Rationale**: Enforcing layer boundaries maintains architectural integrity and prevents architectural erosion over time.

### Property 4: Interface Stability

*For any* public interface in a module, if the interface is used by other modules, then changes to the interface SHALL be documented with a version number and migration guide before the change is released.

**Validates: Requirements F9-4**

**Rationale**: Interface stability allows consumers to upgrade at their own pace and prevents breaking changes from cascading through the system.

### Property 5: Module Classification Completeness

*For any* module in the codebase, the module SHALL be classified into exactly one layer (presentation, application, domain, or infrastructure). No module SHALL belong to multiple layers, and no module SHALL be unclassified.

**Validates: Requirements F9-1**

**Rationale**: Complete classification ensures that every module has a clear place in the architecture and that the architecture is fully defined.

## Related Context Files

- [architecture-patterns/rust/modular-composition.md](../../../../../../architecture-patterns/rust/modular-composition.md)
- [best-practices/architecture/hexagonal-architecture.md](../../../../../../best-practices/architecture/hexagonal-architecture.md)
- [.kiro/steering/rust-module-organization.md](.kiro/steering/rust-module-organization.md)
