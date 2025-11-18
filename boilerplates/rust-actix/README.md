# Rust Actix-web Hexagonal Architecture Boilerplate

A production-ready Rust Actix-web boilerplate implementing hexagonal architecture with Diesel ORM.

## Technology Stack

- **Framework**: Actix-web 4.9
- **Language**: Rust 1.75+
- **Database**: PostgreSQL with Diesel ORM 2.2
- **Connection Pool**: r2d2
- **Serialization**: Serde
- **Error Handling**: anyhow, thiserror
- **Logging**: env_logger, log

## Features

- ✅ Complete hexagonal architecture implementation
- ✅ Domain-Driven Design tactical patterns
- ✅ Diesel ORM with automatic migrations
- ✅ RESTful API with proper error handling
- ✅ Connection pooling with r2d2
- ✅ Unit tests for domain logic
- ✅ Docker support
- ✅ All 5 use cases implemented (Create, Get, List, Complete, Delete)

## Architecture

```
src/
├── domain/              # Core business logic
│   ├── entities/        # Task entity with business rules
│   ├── value_objects/   # TaskId, TaskStatus
│   └── repositories/    # TaskRepository trait
├── application/         # Use cases and orchestration
│   ├── use_cases.rs    # All 5 use cases
│   └── dto.rs          # Data Transfer Objects
├── infrastructure/      # External adapters
│   ├── persistence.rs  # Diesel repository implementation
│   └── schema.rs       # Diesel schema
└── interfaces/          # HTTP handlers
    └── http.rs         # Actix-web routes
```

## Getting Started

### Prerequisites

- Rust 1.75 or higher
- Docker and Docker Compose
- Diesel CLI: `cargo install diesel_cli --no-default-features --features postgres`

### Setup

1. **Start the database**

   ```bash
   docker-compose up -d
   ```

2. **Configure environment**

   ```bash
   cp .env .env.local
   # Edit .env.local with your database credentials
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

**Complete a task**:

```bash
curl -X PATCH http://localhost:8080/api/tasks/{id}/complete
```

## Development

### Database Migrations

Migrations are automatically run on application startup. To manage migrations manually:

```bash
# Create a new migration
diesel migration generate migration_name

# Run migrations
diesel migration run

# Revert last migration
diesel migration revert
```

### Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_create_task
```

## Best Practices

1. **Keep domain pure** - No framework dependencies in domain layer
2. **Use value objects** - Wrap primitives (TaskId, TaskStatus)
3. **Repository pattern** - All data access through repository traits
4. **Use cases** - One use case per business operation
5. **DTOs for boundaries** - Use DTOs at application boundaries
6. **Error handling** - Use Result types and custom error types
7. **Connection pooling** - Reuse database connections efficiently

## Docker Support

```bash
# Build and run with Docker Compose
docker-compose up --build

# The application will be available at http://localhost:8080
```

## License

MIT
