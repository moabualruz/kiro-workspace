# Rust Axum Hexagonal Architecture Boilerplate

A production-ready Rust Axum boilerplate implementing hexagonal architecture (ports and adapters pattern) with clean separation of concerns.

## Technology Stack

- **Framework**: Axum 0.7
- **Language**: Rust 1.75+
- **Database**: PostgreSQL with SQLx 0.8
- **Async Runtime**: Tokio
- **Serialization**: Serde
- **Error Handling**: anyhow, thiserror
- **Logging**: tracing, tracing-subscriber
- **Build Tool**: Cargo
- **Testing**: Rust built-in test framework

## Features

- ✅ Complete hexagonal architecture implementation
- ✅ Domain-Driven Design tactical patterns
- ✅ SQLx for type-safe SQL queries
- ✅ Automatic database migrations
- ✅ RESTful API with proper error handling
- ✅ Dependency injection with Arc<dyn Trait>
- ✅ Unit tests for domain logic
- ✅ Docker support for development and production
- ✅ Example Task entity with full CRUD operations
- ✅ All 5 use cases implemented (Create, Get, List, Complete, Delete)

## Architecture Overview

```
src/
├── domain/              # Core business logic (framework-agnostic)
│   ├── entities/        # Business entities with behavior
│   │   └── task.rs     # Task entity with business rules
│   ├── value_objects/   # Immutable value objects
│   │   ├── task_id.rs  # UUID-based task identifier
│   │   └── task_status.rs # Task status enum
│   └── repositories/    # Repository traits (ports)
│       └── task_repository.rs # TaskRepository trait
├── application/         # Use cases and orchestration
│   ├── use_cases.rs    # All 5 use cases
│   └── dto.rs          # Data Transfer Objects
├── infrastructure/      # External concerns (adapters)
│   └── persistence.rs  # SQLx repository implementation
└── interfaces/          # Entry points (primary adapters)
    └── http.rs         # REST API handlers
```

## Getting Started

### Prerequisites

- Rust 1.75 or higher
- Docker and Docker Compose (for database)
- Cargo

### Setup

1. **Start the database**

   ```bash
   docker-compose up -d
   ```

2. **Configure environment**

   ```bash
   cp .env .env.local
   # Edit .env.local with your database credentials
   # DATABASE_URL=postgres://user:password@localhost:5432/rust_axum
   ```

3. **Run the application** (migrations run automatically)

   ```bash
   cargo run
   ```

4. **Run tests**

   ```bash
   cargo test
   ```

The application will be available at `http://localhost:8080`.

## API Endpoints

### Tasks

- `POST /api/tasks` - Create a new task
- `GET /api/tasks/{id}` - Get a task by ID
- `GET /api/tasks` - List all tasks
- `PATCH /api/tasks/{id}/complete` - Mark task as completed
- `DELETE /api/tasks/{id}` - Delete a task

### Example Requests

**Create a task**:

```bash
curl -X POST http://localhost:8080/api/tasks \
  -H "Content-Type: application/json" \
  -d '{"title": "My Task", "description": "Task description"}'
```

**List all tasks**:

```bash
curl http://localhost:8080/api/tasks
```

**Get a specific task**:

```bash
curl http://localhost:8080/api/tasks/{id}
```

**Complete a task**:

```bash
curl -X PATCH http://localhost:8080/api/tasks/{id}/complete
```

**Delete a task**:

```bash
curl -X DELETE http://localhost:8080/api/tasks/{id}
```

## Docker Support

```bash
docker build -t rust-axum-app .
docker-compose up
```

## License

MIT License

## Project Structure

### Domain Layer (`src/domain/`)

Contains the core business logic, independent of frameworks and infrastructure:

- **Entities**: `Task` - Business objects with identity and lifecycle
- **Value Objects**: `TaskId`, `TaskStatus` - Immutable objects defined by their values
- **Repository Traits**: `TaskRepository` - Ports for data access

**Key Principles**:

- No framework dependencies
- Pure Rust business logic
- Enforces invariants and business rules

### Application Layer (`src/application/`)

Orchestrates domain logic and defines use cases:

- **Use Cases**:
  - `CreateTaskUseCase` - Create new tasks
  - `GetTaskUseCase` - Retrieve single task
  - `ListTasksUseCase` - List all tasks
  - `CompleteTaskUseCase` - Mark task as completed
  - `DeleteTaskUseCase` - Delete tasks
- **DTOs**: `CreateTaskRequest`, `TaskResponse` - Data transfer objects

### Infrastructure Layer (`src/infrastructure/`)

Implements technical concerns and external adapters:

- **Persistence**: `SqlxTaskRepository` - SQLx implementation of TaskRepository
- **AppState**: Shared application state with dependency injection

### Interfaces Layer (`src/interfaces/`)

Primary adapters that drive the application:

- **HTTP Handlers**: REST API endpoints with error handling

## Testing

Run the test suite:

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_create_task

# Run with coverage (requires cargo-tarpaulin)
cargo tarpaulin --out Html
```

## Development

### Adding a New Entity

1. **Create the entity** in `src/domain/entities/`
2. **Add value objects** in `src/domain/value_objects/`
3. **Define repository trait** in `src/domain/repositories/`
4. **Implement repository** in `src/infrastructure/persistence.rs`
5. **Create use cases** in `src/application/use_cases.rs`
6. **Add DTOs** in `src/application/dto.rs`
7. **Add HTTP handlers** in `src/interfaces/http.rs`

### Database Migrations

Migrations are automatically run on application startup. To create a new migration:

```bash
# Create a new migration file
touch migrations/002_your_migration.sql

# Add your SQL
# Migrations run in alphabetical order
```

## Best Practices

1. **Keep domain pure** - No framework dependencies in domain layer
2. **Use value objects** - Wrap primitives in meaningful types (TaskId, TaskStatus)
3. **Repository pattern** - All data access through repository traits
4. **Use cases** - One use case per business operation
5. **DTOs for boundaries** - Use DTOs at application boundaries
6. **Test domain logic** - Focus unit tests on domain entities and value objects
7. **Error handling** - Use Result types and custom error types
8. **Async/await** - Leverage Tokio for async operations

## Configuration

### Environment Variables

Create a `.env` file:

```env
DATABASE_URL=postgres://user:password@localhost:5432/rust_axum
RUST_LOG=info
```

### Logging

Logging is configured via the `RUST_LOG` environment variable:

```bash
# Info level (default)
RUST_LOG=info cargo run

# Debug level
RUST_LOG=debug cargo run

# Trace level for specific module
RUST_LOG=rust_axum=trace cargo run
```

## Docker Support

The included `Dockerfile` and `docker-compose.yml` provide:

- Rust 1.75+ with cargo
- PostgreSQL 16
- Multi-stage build for smaller images
- Development and production configurations

Build and run:

```bash
docker-compose up --build
```

## Performance Considerations

- **Connection Pooling**: SQLx automatically manages connection pools
- **Async Operations**: All I/O operations are async for better concurrency
- **Zero-Copy**: Uses references where possible to avoid unnecessary clones
- **Type Safety**: SQLx provides compile-time checked SQL queries

## Common Pitfalls

- ❌ Putting business logic in HTTP handlers
- ❌ Domain entities depending on SQLx
- ❌ Not using Result types for error handling
- ❌ Blocking operations in async context
- ❌ Exposing internal domain models as API responses

## Resources

- [Axum Documentation](https://docs.rs/axum/latest/axum/)
- [SQLx Documentation](https://docs.rs/sqlx/latest/sqlx/)
- [Tokio Documentation](https://tokio.rs/)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [Rust Book](https://doc.rust-lang.org/book/)

## License

MIT License - feel free to use this boilerplate for your projects.
