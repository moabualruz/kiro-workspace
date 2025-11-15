# Go Fiber Hexagonal Architecture Boilerplate

A production-ready Go Fiber boilerplate implementing hexagonal architecture with GORM.

## Technology Stack

- **Framework**: Fiber v3
- **Language**: Go 1.21+
- **Database**: PostgreSQL with GORM
- **UUID**: google/uuid

## Features

- ✅ Complete hexagonal architecture implementation
- ✅ Domain-Driven Design tactical patterns
- ✅ GORM with auto-migration
- ✅ RESTful API with proper error handling
- ✅ Dependency injection pattern
- ✅ Unit tests for domain logic
- ✅ Docker support
- ✅ All 5 use cases implemented

## Architecture

```
internal/
├── domain/              # Core business logic
│   ├── entities/        # Task entity
│   ├── valueobjects/    # TaskID, TaskStatus
│   └── repositories/    # Repository interfaces
├── application/         # Use cases
│   ├── usecases/        # All 5 use cases
│   └── dto/             # Data Transfer Objects
├── infrastructure/      # External adapters
│   └── persistence/     # GORM repository
└── interfaces/          # HTTP handlers
    └── http/            # Fiber handlers
```

## Getting Started

### Prerequisites

- Go 1.21 or higher
- Docker and Docker Compose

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

3. **Run the application** (auto-migration runs on startup)

   ```bash
   go run cmd/api/main.go
   ```

4. **Run tests**

   ```bash
   go test ./...
   ```

The application will be available at `http://localhost:3000`.

## API Endpoints

### Tasks

- `POST /api/tasks` - Create a new task
- `GET /api/tasks/:id` - Get a task by ID
- `GET /api/tasks` - List all tasks
- `PATCH /api/tasks/:id/complete` - Mark task as completed
- `DELETE /api/tasks/:id` - Delete a task

### Example Requests

**Create a task**:

```bash
curl -X POST http://localhost:3000/api/tasks \
  -H "Content-Type: application/json" \
  -d '{"title": "My Task", "description": "Task description"}'
```

**List all tasks**:

```bash
curl http://localhost:3000/api/tasks
```

**Complete a task**:

```bash
curl -X PATCH http://localhost:3000/api/tasks/{id}/complete
```

## Development

### Testing

```bash
# Run all tests
go test ./...

# Run with coverage
go test -cover ./...

# Run specific package tests
go test ./internal/domain/entities/...
```

## Best Practices

1. **Keep domain pure** - No framework dependencies in domain layer
2. **Use value objects** - Wrap primitives (TaskID, TaskStatus)
3. **Repository pattern** - All data access through repository interfaces
4. **Use cases** - One use case per business operation
5. **DTOs for boundaries** - Use DTOs at application boundaries
6. **Error handling** - Use Go error types consistently

## Docker Support

```bash
# Build and run with Docker Compose
docker-compose up --build
```

## License

MIT
