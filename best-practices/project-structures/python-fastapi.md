# Python/FastAPI Project Structure

## Overview

Standard folder structure for Python projects using the FastAPI framework.

## Directory Layout

```
project-root/
├── app/
│   ├── __init__.py             # Package initialization
│   ├── main.py                 # Application entry point
│   ├── config.py               # Configuration management
│   ├── api/
│   │   ├── __init__.py
│   │   ├── v1/
│   │   │   ├── __init__.py
│   │   │   ├── endpoints/
│   │   │   │   ├── __init__.py
│   │   │   │   ├── users.py    # User endpoints
│   │   │   │   ├── orders.py   # Order endpoints
│   │   │   │   └── health.py   # Health check endpoint
│   │   │   └── api.py          # API router
│   │   └── dependencies.py     # Shared dependencies
│   ├── core/
│   │   ├── __init__.py
│   │   ├── config.py           # Core configuration
│   │   ├── security.py         # Security utilities
│   │   ├── constants.py        # Application constants
│   │   └── exceptions.py       # Custom exceptions
│   ├── models/
│   │   ├── __init__.py
│   │   ├── user.py             # User model
│   │   ├── order.py            # Order model
│   │   └── base.py             # Base model
│   ├── schemas/
│   │   ├── __init__.py
│   │   ├── user.py             # User schemas (Pydantic)
│   │   │   ├── UserBase
│   │   │   ├── UserCreate
│   │   │   ├── UserUpdate
│   │   │   └── User
│   │   ├── order.py            # Order schemas
│   │   └── common.py           # Common schemas
│   ├── crud/
│   │   ├── __init__.py
│   │   ├── base.py             # Base CRUD operations
│   │   ├── user.py             # User CRUD
│   │   └── order.py            # Order CRUD
│   ├── services/
│   │   ├── __init__.py
│   │   ├── user_service.py     # User business logic
│   │   └── order_service.py    # Order business logic
│   ├── db/
│   │   ├── __init__.py
│   │   ├── base.py             # Database base class
│   │   ├── session.py          # Database session management
│   │   └── init_db.py          # Database initialization
│   ├── middleware/
│   │   ├── __init__.py
│   │   ├── logging.py          # Logging middleware
│   │   └── error_handler.py    # Error handling middleware
│   ├── utils/
│   │   ├── __init__.py
│   │   ├── validators.py       # Validation utilities
│   │   ├── formatters.py       # Formatting utilities
│   │   └── helpers.py          # Helper functions
│   └── migrations/             # Alembic migrations
│       ├── env.py
│       ├── script.py.mako
│       └── versions/
│           ├── 001_create_users_table.py
│           └── 002_create_orders_table.py
├── tests/
│   ├── __init__.py
│   ├── conftest.py             # Pytest configuration
│   ├── unit/
│   │   ├── __init__.py
│   │   ├── test_user_service.py
│   │   └── test_order_service.py
│   ├── integration/
│   │   ├── __init__.py
│   │   ├── test_users_api.py
│   │   └── test_orders_api.py
│   ├── fixtures/
│   │   ├── __init__.py
│   │   ├── users.py            # User fixtures
│   │   └── orders.py           # Order fixtures
│   └── factories/
│       ├── __init__.py
│       ├── user_factory.py
│       └── order_factory.py
├── .env.example                # Environment variables template
├── .env                        # Environment variables (gitignored)
├── .gitignore                  # Git ignore rules
├── .flake8                     # Flake8 configuration
├── .pylintrc                   # Pylint configuration
├── pyproject.toml              # Project configuration
├── requirements.txt            # Production dependencies
├── requirements-dev.txt        # Development dependencies
├── README.md                   # Project documentation
├── CHANGELOG.md                # Change log
└── docker/
    ├── Dockerfile              # Docker image definition
    └── docker-compose.yml      # Docker compose configuration
```

## Module Organization

### `app/main.py`

- Application entry point
- FastAPI app initialization
- Middleware and exception handler setup
- Server startup

### `app/config.py`

- Configuration management
- Environment variable loading
- Settings validation

### `app/api/`

- API route definitions
- Organized by API version
- Endpoints grouped by resource

### `app/core/`

- Core application logic
- Security utilities
- Constants and exceptions

### `app/models/`

- SQLAlchemy ORM models
- Database table definitions
- Model relationships

### `app/schemas/`

- Pydantic models for request/response validation
- Separate schemas for Create, Update, Read operations
- Nested schemas for relationships

### `app/crud/`

- CRUD operations for database models
- Base CRUD class for common operations
- Model-specific CRUD implementations

### `app/services/`

- Business logic layer
- Service classes for domain operations
- Transaction management

### `app/db/`

- Database connection management
- Session management
- Database initialization

### `app/middleware/`

- Request/response middleware
- Logging and error handling

### `app/utils/`

- Shared utility functions
- Validators and formatters
- Helper functions

### `tests/`

- **unit/**: Unit tests for services and utilities
- **integration/**: API endpoint tests
- **fixtures/**: Test data and factories

## Naming Conventions

- **Modules**: `snake_case` (e.g., `user_service.py`)
- **Classes**: `PascalCase` (e.g., `UserService`, `UserCreate`)
- **Functions**: `snake_case` (e.g., `create_user()`)
- **Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_USERS`)
- **Files**: `snake_case` matching module name

## Key Principles

1. **Layered Architecture**: Clear separation between API, business logic, and data access
2. **Pydantic Validation**: Strong type validation with Pydantic schemas
3. **Dependency Injection**: FastAPI's dependency system for loose coupling
4. **Testability**: Easy to test each layer independently
5. **Scalability**: Structure supports growing applications
6. **Convention over Configuration**: Follow FastAPI conventions

## Dependencies

Typical requirements.txt dependencies:

- `fastapi`: Web framework
- `uvicorn`: ASGI server
- `sqlalchemy`: ORM
- `alembic`: Database migrations
- `pydantic`: Data validation
- `python-dotenv`: Environment variables
- `python-jose`: JWT handling
- `passlib`: Password hashing
- `python-multipart`: Form data handling
- `pytest`: Testing framework
- `pytest-asyncio`: Async test support

## Testing

- Unit tests in `tests/unit/`
- Integration tests in `tests/integration/`
- Use pytest as test runner
- Use pytest fixtures for test data
- Mock external dependencies
