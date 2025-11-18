# Python Flask Hexagonal Architecture Boilerplate

A production-ready Flask application template following hexagonal (ports and adapters) architecture principles with clean separation of concerns.

## Architecture Overview

This boilerplate implements hexagonal architecture with the following layers:

```
src/
├── domain/              # Core business logic (entities, value objects, repository interfaces)
├── application/         # Use cases and application services
├── infrastructure/      # External concerns (database, external APIs)
└── interfaces/          # Entry points (HTTP routes, CLI)
```

### Layer Responsibilities

- **Domain Layer**: Pure business logic, entities, value objects, and repository interfaces (ports)
- **Application Layer**: Use cases that orchestrate domain logic
- **Infrastructure Layer**: Implementations of repository interfaces, database access, external services
- **Interfaces Layer**: HTTP routes, request/response handling, dependency injection

## Features

- ✅ Hexagonal architecture with clear layer separation
- ✅ SQLAlchemy ORM for database persistence
- ✅ Dependency injection with Flask blueprints and application factory
- ✅ Example Task entity with CRUD operations
- ✅ Repository pattern for data access
- ✅ RESTful API endpoints
- ✅ Docker support with PostgreSQL
- ✅ Environment-based configuration
- ✅ Unit and integration tests with pytest
- ✅ Type hints throughout

## Technology Stack

- **Framework**: Flask 3.x
- **ORM**: SQLAlchemy 2.x
- **Database**: PostgreSQL (configurable)
- **Testing**: pytest
- **Type Checking**: mypy
- **Linting**: pylint, black

## Prerequisites

- Python 3.11+
- PostgreSQL 15+ (or use Docker)
- pip or poetry for dependency management

## Getting Started

### 1. Clone or Copy This Boilerplate

```bash
cp -r boilerplates/python-flask/ projects/my-flask-api/
cd projects/my-flask-api/
```

### 2. Create Virtual Environment

```bash
python -m venv venv
source venv/bin/activate  # On Windows: venv\Scripts\activate
```

### 3. Install Dependencies

```bash
pip install -r requirements.txt
```

### 4. Configure Environment

Create a `.env` file:

```env
FLASK_APP=src.main:create_app
FLASK_ENV=development
DATABASE_URL=postgresql://user:password@localhost:5432/flask_db
SECRET_KEY=your-secret-key-change-in-production
```

### 5. Run with Docker (Recommended)

```bash
docker-compose up -d
```

The API will be available at `http://localhost:5000`

### 6. Run Locally (Without Docker)

Start PostgreSQL, then:

```bash
# Initialize database
flask db upgrade

# Run development server
flask run
```

## Project Structure

```
python-flask/
├── src/
│   ├── domain/
│   │   ├── entities/
│   │   │   └── task.py              # Task entity with business logic
│   │   ├── value_objects/
│   │   │   └── task_id.py           # Task ID value object
│   │   └── repositories/
│   │       └── task_repository.py   # Repository interface (port)
│   ├── application/
│   │   ├── use_cases/
│   │   │   ├── create_task.py       # Create task use case
│   │   │   ├── get_task.py          # Get task use case
│   │   │   ├── list_tasks.py        # List tasks use case
│   │   │   └── update_task.py       # Update task use case
│   │   └── dto/
│   │       └── task_dto.py          # Data transfer objects
│   ├── infrastructure/
│   │   ├── persistence/
│   │   │   ├── models.py            # SQLAlchemy models
│   │   │   └── sqlalchemy_task_repository.py  # Repository implementation
│   │   ├── config.py                # Application configuration
│   │   └── database.py              # Database setup
│   ├── interfaces/
│   │   └── http/
│   │       ├── task_routes.py       # Task HTTP routes
│   │       └── error_handlers.py    # Error handling
│   └── main.py                      # Application factory
├── tests/
│   ├── unit/
│   │   └── domain/
│   │       └── test_task.py         # Domain entity tests
│   └── integration/
│       └── test_task_repository.py  # Repository integration tests
├── requirements.txt                  # Python dependencies
├── Dockerfile                        # Docker configuration
├── docker-compose.yml               # Docker Compose setup
└── README.md                        # This file
```

## API Endpoints

### Tasks

- `POST /api/tasks` - Create a new task
- `GET /api/tasks` - List all tasks
- `GET /api/tasks/{id}` - Get a specific task
- `PUT /api/tasks/{id}` - Update a task
- `DELETE /api/tasks/{id}` - Delete a task

### Example Request

```bash
# Create a task
curl -X POST http://localhost:5000/api/tasks \
  -H "Content-Type: application/json" \
  -d '{"title": "Learn Flask", "description": "Study hexagonal architecture"}'

# Get all tasks
curl http://localhost:5000/api/tasks

# Get a specific task
curl http://localhost:5000/api/tasks/1

# Update a task
curl -X PUT http://localhost:5000/api/tasks/1 \
  -H "Content-Type: application/json" \
  -d '{"title": "Master Flask", "completed": true}'

# Delete a task
curl -X DELETE http://localhost:5000/api/tasks/1
```

## Running Tests

```bash
# Run all tests
pytest

# Run with coverage
pytest --cov=src --cov-report=html

# Run specific test file
pytest tests/unit/domain/test_task.py

# Run integration tests only
pytest tests/integration/
```

## Development

### Adding a New Entity

1. Create entity in `src/domain/entities/`
2. Create repository interface in `src/domain/repositories/`
3. Create use cases in `src/application/use_cases/`
4. Implement repository in `src/infrastructure/persistence/`
5. Create routes in `src/interfaces/http/`
6. Add tests

### Code Quality

```bash
# Format code
black src/ tests/

# Lint code
pylint src/

# Type checking
mypy src/
```

## Dependency Injection

This boilerplate uses Flask's application factory pattern with blueprints for dependency injection:

```python
# In main.py
def create_app(config_name='development'):
    app = Flask(__name__)
    
    # Initialize database
    db.init_app(app)
    
    # Create repository instance
    task_repository = SQLAlchemyTaskRepository(db.session)
    
    # Register blueprints with dependencies
    from src.interfaces.http.task_routes import create_task_blueprint
    app.register_blueprint(create_task_blueprint(task_repository))
    
    return app
```

## Configuration

Configuration is managed through environment variables and `src/infrastructure/config.py`:

- `FLASK_ENV`: Environment (development, production, testing)
- `DATABASE_URL`: Database connection string
- `SECRET_KEY`: Secret key for sessions
- `DEBUG`: Enable debug mode

## Docker Support

### Build and Run

```bash
# Build image
docker build -t flask-api .

# Run with docker-compose
docker-compose up -d

# View logs
docker-compose logs -f app

# Stop services
docker-compose down
```

### Database Migrations

```bash
# Create migration
docker-compose exec app flask db migrate -m "Description"

# Apply migrations
docker-compose exec app flask db upgrade

# Rollback migration
docker-compose exec app flask db downgrade
```

## Best Practices

### Domain Layer

- Keep entities focused on business logic
- Use value objects for domain concepts
- Define repository interfaces (ports) without implementation details

### Application Layer

- Use cases should be thin orchestrators
- Handle transactions at this layer
- Convert between domain entities and DTOs

### Infrastructure Layer

- Implement repository interfaces
- Handle database-specific concerns
- Manage external service integrations

### Interfaces Layer

- Handle HTTP concerns (routing, serialization)
- Validate input
- Map DTOs to/from JSON
- Keep controllers thin

## Troubleshooting

### Database Connection Issues

```bash
# Check PostgreSQL is running
docker-compose ps

# View database logs
docker-compose logs db

# Reset database
docker-compose down -v
docker-compose up -d
```

### Import Errors

Ensure you're running from the project root and the virtual environment is activated:

```bash
export PYTHONPATH="${PYTHONPATH}:$(pwd)"
```

## Next Steps

1. Replace example Task entity with your domain entities
2. Implement authentication and authorization
3. Add API documentation (Swagger/OpenAPI)
4. Set up CI/CD pipeline
5. Configure logging and monitoring
6. Add rate limiting and security headers

## Resources

- [Flask Documentation](https://flask.palletsprojects.com/)
- [SQLAlchemy Documentation](https://docs.sqlalchemy.org/)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [Clean Architecture](https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html)

## License

This boilerplate is provided as-is for use in your projects.
