# Go/Gin Project Structure

## Overview

Standard folder structure for Go projects using the Gin web framework.

## Directory Layout

```
project-root/
├── cmd/
│   └── app/
│       └── main.go             # Application entry point
├── internal/
│   ├── config/
│   │   ├── config.go           # Configuration management
│   │   ├── database.go         # Database configuration
│   │   └── logger.go           # Logger configuration
│   ├── handler/
│   │   ├── handler.go          # Handler base
│   │   ├── health.go           # Health check handler
│   │   ├── user.go             # User handlers
│   │   └── order.go            # Order handlers
│   ├── service/
│   │   ├── user.go             # User business logic
│   │   └── order.go            # Order business logic
│   ├── repository/
│   │   ├── repository.go       # Repository base
│   │   ├── user.go             # User data access
│   │   └── order.go            # Order data access
│   ├── model/
│   │   ├── user.go             # User model
│   │   ├── order.go            # Order model
│   │   └── error.go            # Error models
│   ├── dto/
│   │   ├── user.go             # User DTOs
│   │   └── order.go            # Order DTOs
│   ├── middleware/
│   │   ├── auth.go             # Authentication middleware
│   │   ├── logging.go          # Logging middleware
│   │   └── error.go            # Error handling middleware
│   ├── util/
│   │   ├── validator.go        # Validation utilities
│   │   ├── formatter.go        # Formatting utilities
│   │   └── helper.go           # Helper functions
│   ├── db/
│   │   ├── db.go               # Database connection
│   │   ├── migration.go        # Database migrations
│   │   └── seed.go             # Database seeding
│   ├── constant/
│   │   ├── app.go              # Application constants
│   │   └── error.go            # Error constants
│   └── router/
│       └── router.go           # Route definitions
├── pkg/
│   ├── logger/
│   │   └── logger.go           # Logging utilities
│   ├── validator/
│   │   └── validator.go        # Validation utilities
│   └── errors/
│       └── errors.go           # Error handling
├── migrations/
│   ├── 001_create_users_table.sql
│   └── 002_create_orders_table.sql
├── test/
│   ├── unit/
│   │   ├── service/
│   │   │   ├── user_test.go
│   │   │   └── order_test.go
│   │   └── repository/
│   │       ├── user_test.go
│   │       └── order_test.go
│   ├── integration/
│   │   ├── handler/
│   │   │   ├── user_test.go
│   │   │   └── order_test.go
│   │   └── db/
│   │       └── db_test.go
│   ├── fixture/
│   │   ├── user.go
│   │   └── order.go
│   └── testutil/
│       ├── db.go
│       └── http.go
├── .env.example                # Environment variables template
├── .env                        # Environment variables (gitignored)
├── .gitignore                  # Git ignore rules
├── go.mod                      # Go module definition
├── go.sum                      # Go module checksums
├── Makefile                    # Build automation
├── README.md                   # Project documentation
├── CHANGELOG.md                # Change log
└── docker/
    ├── Dockerfile              # Docker image definition
    └── docker-compose.yml      # Docker compose configuration
```

## Module Organization

### `cmd/app/main.go`

- Application entry point
- Initializes configuration
- Sets up database connection
- Starts the Gin server

### `internal/config/`

- Configuration management
- Environment variable loading
- Configuration validation

### `internal/handler/`

- HTTP request handlers
- Request/response handling
- Delegates to services

### `internal/service/`

- Business logic layer
- Service implementations
- Transaction management

### `internal/repository/`

- Data access layer
- Database queries
- Repository pattern implementation

### `internal/model/`

- Domain models
- Data structures
- Error models

### `internal/dto/`

- Data transfer objects
- Request/response models
- Validation tags

### `internal/middleware/`

- Gin middleware
- Authentication and authorization
- Logging and error handling

### `internal/util/`

- Utility functions
- Validators and formatters
- Helper functions

### `internal/db/`

- Database connection management
- Migration utilities
- Database initialization

### `internal/router/`

- Route definitions
- Route grouping
- Middleware attachment

### `pkg/`

- Reusable packages
- Logging utilities
- Validation utilities
- Error handling

### `test/`

- **unit/**: Unit tests for services and repositories
- **integration/**: Integration tests for handlers and database
- **fixture/**: Test data and factories
- **testutil/**: Test utilities

## Naming Conventions

- **Files**: `snake_case` (e.g., `user_handler.go`)
- **Packages**: `lowercase` (e.g., `handler`, `service`)
- **Types/Structs**: `PascalCase` (e.g., `UserService`, `CreateUserRequest`)
- **Functions**: `PascalCase` for exported, `camelCase` for unexported (e.g., `CreateUser()`, `createUser()`)
- **Constants**: `PascalCase` for exported, `camelCase` for unexported (e.g., `MaxUsers`, `maxUsers`)
- **Variables**: `camelCase` (e.g., `userName`)
- **Interfaces**: `PascalCase` with `er` suffix (e.g., `UserRepository`)

## Key Principles

1. **Layered Architecture**: Clear separation between handler, service, and repository layers
2. **Dependency Injection**: Constructor injection for loose coupling
3. **Error Handling**: Explicit error handling throughout
4. **Testability**: Easy to test each layer independently
5. **Scalability**: Structure supports growing applications
6. **Go Conventions**: Follow Go idioms and best practices

## Dependencies

Typical go.mod dependencies:

- `github.com/gin-gonic/gin`: Web framework
- `gorm.io/gorm`: ORM
- `gorm.io/driver/postgres`: PostgreSQL driver
- `github.com/golang-jwt/jwt`: JWT handling
- `github.com/go-playground/validator`: Validation
- `go.uber.org/zap`: Logging
- `github.com/joho/godotenv`: Environment variables
- `github.com/google/uuid`: UUID generation
- `github.com/stretchr/testify`: Testing utilities

## Testing

- Unit tests in `test/unit/`
- Integration tests in `test/integration/`
- Use Go's built-in testing package
- Use testify for assertions
- Use table-driven tests for multiple scenarios
