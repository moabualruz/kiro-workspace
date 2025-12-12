# Rust/Axum Project Structure

## Overview

Standard folder structure for Rust projects using the Axum web framework.

## Directory Layout

```
project-root/
├── src/
│   ├── main.rs                 # Application entry point
│   ├── lib.rs                  # Library root (if applicable)
│   ├── config/
│   │   ├── mod.rs              # Configuration module
│   │   ├── app.rs              # Application configuration
│   │   ├── database.rs         # Database configuration
│   │   └── logging.rs          # Logging configuration
│   ├── models/
│   │   ├── mod.rs              # Models module
│   │   ├── entities/           # Domain entities
│   │   │   ├── mod.rs
│   │   │   ├── user.rs
│   │   │   └── order.rs
│   │   ├── dto/                # Data transfer objects
│   │   │   ├── mod.rs
│   │   │   ├── user_dto.rs
│   │   │   └── order_dto.rs
│   │   └── errors.rs           # Error types
│   ├── handlers/
│   │   ├── mod.rs              # Handlers module
│   │   ├── health.rs           # Health check handler
│   │   ├── users/
│   │   │   ├── mod.rs
│   │   │   ├── create.rs
│   │   │   ├── read.rs
│   │   │   ├── update.rs
│   │   │   └── delete.rs
│   │   └── orders/
│   │       ├── mod.rs
│   │       ├── create.rs
│   │       ├── read.rs
│   │       ├── update.rs
│   │       └── delete.rs
│   ├── services/
│   │   ├── mod.rs              # Services module
│   │   ├── user_service.rs     # User business logic
│   │   └── order_service.rs    # Order business logic
│   ├── repositories/
│   │   ├── mod.rs              # Repositories module
│   │   ├── user_repository.rs  # User data access
│   │   └── order_repository.rs # Order data access
│   ├── middleware/
│   │   ├── mod.rs              # Middleware module
│   │   ├── auth.rs             # Authentication middleware
│   │   ├── logging.rs          # Logging middleware
│   │   └── error_handling.rs   # Error handling middleware
│   ├── utils/
│   │   ├── mod.rs              # Utilities module
│   │   ├── validators.rs       # Validation utilities
│   │   ├── formatters.rs       # Formatting utilities
│   │   └── helpers.rs          # Helper functions
│   ├── db/
│   │   ├── mod.rs              # Database module
│   │   ├── connection.rs       # Database connection
│   │   └── migrations/         # Database migrations
│   │       └── .gitkeep
│   ├── routes.rs               # Route definitions
│   └── state.rs                # Application state
├── tests/
│   ├── integration/            # Integration tests
│   │   ├── mod.rs
│   │   ├── users_test.rs
│   │   └── orders_test.rs
│   ├── unit/                   # Unit tests (co-located with source)
│   └── fixtures/               # Test fixtures and data
│       ├── mod.rs
│       ├── users.rs
│       └── orders.rs
├── migrations/                 # Database migrations
│   ├── 001_create_users_table.sql
│   └── 002_create_orders_table.sql
├── Cargo.toml                  # Project manifest
├── Cargo.lock                  # Dependency lock file
├── .env.example                # Environment variables template
├── .env                        # Environment variables (gitignored)
├── .gitignore                  # Git ignore rules
├── README.md                   # Project documentation
├── CHANGELOG.md                # Change log
└── docker/
    ├── Dockerfile              # Docker image definition
    └── docker-compose.yml      # Docker compose configuration
```

## Module Organization

### `src/main.rs`

- Application entry point
- Initializes logging and configuration
- Sets up database connection
- Starts the Axum server

### `src/config/`

- Application configuration management
- Environment variable loading
- Configuration validation

### `src/models/`

- **entities/**: Domain models representing database tables
- **dto/**: Data transfer objects for API requests/responses
- **errors.rs**: Custom error types and error handling

### `src/handlers/`

- HTTP request handlers organized by resource
- Each resource has CRUD operations in separate files
- Handlers delegate to services for business logic

### `src/services/`

- Business logic implementation
- Service layer between handlers and repositories
- Transaction management

### `src/repositories/`

- Data access layer
- Database queries and operations
- Repository pattern implementation

### `src/middleware/`

- Request/response middleware
- Authentication and authorization
- Logging and error handling

### `src/utils/`

- Shared utility functions
- Validators, formatters, helpers
- Cross-cutting concerns

### `src/db/`

- Database connection management
- Migration utilities
- Database initialization

### `tests/`

- **integration/**: End-to-end tests
- **unit/**: Unit tests (can be co-located with source)
- **fixtures/**: Test data and factories

## Naming Conventions

- **Modules**: `snake_case` (e.g., `user_service.rs`)
- **Types/Structs**: `PascalCase` (e.g., `UserService`)
- **Functions**: `snake_case` (e.g., `create_user()`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_USERS`)
- **Files**: `snake_case` matching module name

## Key Principles

1. **Separation of Concerns**: Each layer has a specific responsibility
2. **Modularity**: Code organized into logical modules
3. **Testability**: Easy to test each layer independently
4. **Scalability**: Structure supports growing projects
5. **Maintainability**: Clear organization and naming conventions

## Dependencies

Typical Cargo.toml dependencies:

- `axum`: Web framework
- `tokio`: Async runtime
- `sqlx`: Database access
- `serde`: Serialization
- `tracing`: Logging
- `tower`: Middleware
- `uuid`: ID generation
- `chrono`: Date/time handling
