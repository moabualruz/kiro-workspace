# FastAPI Hexagonal Architecture Boilerplate

A production-ready FastAPI boilerplate implementing hexagonal (ports and adapters) architecture with clean separation of concerns.

## Features

- **Hexagonal Architecture**: Clear separation between domain, application, infrastructure, and interfaces layers
- **FastAPI Framework**: Modern, fast (high-performance) web framework for building APIs
- **SQLAlchemy ORM**: Powerful and flexible ORM for database operations
- **Dependency Injection**: FastAPI's built-in DI system for clean, testable code
- **Async Support**: Full async/await support for high performance
- **Type Safety**: Comprehensive type hints with Pydantic models
- **Docker Support**: Ready-to-use Docker and docker-compose configuration
- **Testing Setup**: Pytest configuration with example tests

## Project Structure

```
python-fastapi/
├── src/
│   ├── domain/                 # Core business logic
│   │   ├── entities/          # Business entities
│   │   ├── value_objects/     # Value objects
│   │   ├── repositories/      # Repository interfaces (ports)
│   │   └── services/          # Domain services
│   ├── application/           # Use cases and orchestration
│   │   ├── use_cases/        # Application use cases
│   │   ├── dtos/             # Data Transfer Objects
│   │   └── ports/            # Application ports
│   ├── infrastructure/        # External concerns
│   │   ├── persistence/      # Database implementations
│   │   ├── config/           # Configuration
│   │   └── dependencies.py   # Dependency injection setup
│   └── interfaces/            # Entry points
│       └── http/             # REST API controllers
├── tests/                     # Test suite
│   ├── unit/
│   ├── integration/
│   └── conftest.py
├── alembic/                   # Database migrations
├── .env.example              # Environment variables template
├── .gitignore
├── docker-compose.yml
├── Dockerfile
├── pyproject.toml            # Project dependencies and config
├── requirements.txt          # Pip requirements (generated from pyproject.toml)
└── README.md
```

## Architecture Layers

### Domain Layer (`src/domain/`)

The core business logic layer, completely independent of external frameworks and libraries.

- **Entities**: Business objects with identity and lifecycle (e.g., `Task`)
- **Value Objects**: Immutable objects defined by their attributes (e.g., `TaskId`, `TaskStatus`)
- **Repository Interfaces**: Abstract definitions of data access (ports)
- **Domain Services**: Business logic that doesn't belong to a specific entity

### Application Layer (`src/application/`)

Orchestrates the flow of data and coordinates domain objects to perform use cases.

- **Use Cases**: Application-specific business rules (e.g., `CreateTaskUseCase`)
- **DTOs**: Data structures for transferring data between layers
- **Ports**: Interfaces for external services

### Infrastructure Layer (`src/infrastructure/`)

Implements the technical details and external integrations.

- **Persistence**: Database implementations using SQLAlchemy
- **Config**: Application configuration and settings
- **Dependencies**: Dependency injection container setup

### Interfaces Layer (`src/interfaces/`)

Entry points to the application (adapters).

- **HTTP**: REST API endpoints using FastAPI routers

## Technology Stack

- **Python**: 3.11+
- **FastAPI**: 0.115+ - Modern web framework
- **SQLAlchemy**: 2.0+ - ORM with async support
- **Pydantic**: 2.0+ - Data validation using Python type hints
- **Alembic**: Database migration tool
- **Pytest**: Testing framework
- **Uvicorn**: ASGI server
- **PostgreSQL**: Primary database (configurable)

## Getting Started

### Prerequisites

- Python 3.11 or higher
- PostgreSQL (or use Docker)
- pip or poetry

### Installation

1. **Clone or copy this boilerplate**:

   ```bash
   cp -r boilerplates/python-fastapi/ projects/my-api/
   cd projects/my-api/
   ```

2. **Create virtual environment**:

   ```bash
   python -m venv venv
   source venv/bin/activate  # On Windows: venv\Scripts\activate
   ```

3. **Install dependencies**:

   ```bash
   pip install -r requirements.txt
   ```

4. **Set up environment variables**:

   ```bash
   cp .env.example .env
   # Edit .env with your configuration
   ```

5. **Run database migrations**:

   ```bash
   alembic upgrade head
   ```

6. **Start the development server**:

   ```bash
   uvicorn src.main:app --reload
   ```

The API will be available at `http://localhost:8000`

API documentation (Swagger UI): `http://localhost:8000/docs`

### Using Docker

1. **Build and run with docker-compose**:

   ```bash
   docker-compose up --build
   ```

2. **Run migrations in container**:

   ```bash
   docker-compose exec api alembic upgrade head
   ```

## Example Usage

The boilerplate includes a complete Task management example:

### Create a Task

```bash
curl -X POST "http://localhost:8000/api/tasks" \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Complete project",
    "description": "Finish the FastAPI boilerplate"
  }'
```

### Get All Tasks

```bash
curl "http://localhost:8000/api/tasks"
```

### Get Task by ID

```bash
curl "http://localhost:8000/api/tasks/{task_id}"
```

### Update Task

```bash
curl -X PUT "http://localhost:8000/api/tasks/{task_id}" \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Updated title",
    "description": "Updated description",
    "completed": true
  }'
```

### Delete Task

```bash
curl -X DELETE "http://localhost:8000/api/tasks/{task_id}"
```

## Testing

Run the test suite:

```bash
# Run all tests
pytest

# Run with coverage
pytest --cov=src --cov-report=html

# Run specific test file
pytest tests/unit/domain/test_task.py
```

## Database Migrations

Create a new migration:

```bash
alembic revision --autogenerate -m "Description of changes"
```

Apply migrations:

```bash
alembic upgrade head
```

Rollback migration:

```bash
alembic downgrade -1
```

## Configuration

Configuration is managed through environment variables and the `src/infrastructure/config/settings.py` file.

Key environment variables (see `.env.example`):

- `DATABASE_URL`: PostgreSQL connection string
- `DEBUG`: Enable debug mode
- `API_PREFIX`: API route prefix (default: `/api`)
- `CORS_ORIGINS`: Allowed CORS origins

## Dependency Injection

FastAPI's built-in dependency injection is used throughout the application:

```python
from fastapi import Depends
from src.infrastructure.dependencies import get_task_repository

@router.get("/tasks")
async def get_tasks(
    repository: TaskRepository = Depends(get_task_repository)
):
    # Use repository
    pass
```

## Best Practices

1. **Keep domain logic pure**: Domain layer should not depend on external frameworks
2. **Use dependency injection**: Inject dependencies through FastAPI's `Depends()`
3. **Type everything**: Use type hints for better IDE support and runtime validation
4. **Async by default**: Use `async/await` for I/O operations
5. **Test through ports**: Mock repository interfaces for unit tests
6. **Use DTOs**: Never expose domain entities directly in API responses
7. **Handle errors properly**: Use FastAPI's exception handlers
8. **Follow SOLID principles**: Especially Dependency Inversion Principle

## Project Customization

To adapt this boilerplate for your project:

1. **Rename the Task example**: Replace with your domain entities
2. **Update database models**: Modify `src/infrastructure/persistence/models.py`
3. **Add new use cases**: Create in `src/application/use_cases/`
4. **Add new endpoints**: Create routers in `src/interfaces/http/`
5. **Configure environment**: Update `.env` and `settings.py`

## Common Patterns

### Adding a New Entity

1. Create entity in `src/domain/entities/`
2. Create value objects in `src/domain/value_objects/`
3. Define repository interface in `src/domain/repositories/`
4. Implement repository in `src/infrastructure/persistence/`
5. Create use cases in `src/application/use_cases/`
6. Add DTOs in `src/application/dtos/`
7. Create HTTP router in `src/interfaces/http/`
8. Register router in `src/main.py`

### Adding a New Use Case

1. Create use case class in `src/application/use_cases/`
2. Define input/output DTOs if needed
3. Inject required repositories through constructor
4. Implement business logic
5. Call from HTTP controller

## Troubleshooting

### Database Connection Issues

- Verify `DATABASE_URL` in `.env`
- Ensure PostgreSQL is running
- Check network connectivity if using Docker

### Import Errors

- Ensure virtual environment is activated
- Verify all dependencies are installed: `pip install -r requirements.txt`
- Check Python version: `python --version` (should be 3.11+)

### Migration Errors

- Ensure database is accessible
- Check Alembic configuration in `alembic.ini`
- Verify models are imported in `alembic/env.py`

## Additional Resources

- [FastAPI Documentation](https://fastapi.tiangolo.com/)
- [SQLAlchemy Documentation](https://docs.sqlalchemy.org/)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [Clean Architecture](https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html)

## License

This boilerplate is provided as-is for use in your projects.
