# Django Hexagonal Architecture Boilerplate

A production-ready Django application template implementing hexagonal (ports and adapters) architecture adapted to Django's conventions with clean separation of concerns.

## Features

- **Hexagonal Architecture**: Adapted to Django's app structure with clear layer separation
- **Django Framework**: Robust, batteries-included web framework
- **Django ORM**: Powerful ORM with migrations and admin interface
- **Service Layer**: Business logic separated from views and models
- **Repository Pattern**: Data access abstraction over Django ORM
- **Docker Support**: Ready-to-use Docker and docker-compose configuration
- **Testing Setup**: pytest-django configuration with example tests
- **Admin Interface**: Django admin for data management

## Project Structure

```
python-django/
├── config/                    # Project configuration
│   ├── settings/
│   │   ├── base.py           # Base settings
│   │   ├── development.py    # Development settings
│   │   └── production.py     # Production settings
│   ├── urls.py               # Root URL configuration
│   ├── wsgi.py               # WSGI configuration
│   └── asgi.py               # ASGI configuration
├── apps/                      # Django apps
│   └── tasks/                # Example task app
│       ├── domain/           # Core business logic
│       │   ├── entities/     # Business entities
│       │   ├── value_objects/  # Value objects
│       │   ├── repositories/   # Repository interfaces (ports)
│       │   └── services/       # Domain services
│       ├── application/      # Use cases and orchestration
│       │   ├── use_cases/    # Application use cases
│       │   └── dtos/         # Data Transfer Objects
│       ├── infrastructure/   # External concerns
│       │   ├── persistence/  # Django ORM models and repositories
│       │   └── admin.py      # Django admin configuration
│       ├── interfaces/       # Entry points
│       │   ├── views.py      # Django views
│       │   ├── serializers.py  # DRF serializers (if using DRF)
│       │   └── urls.py       # App URL configuration
│       ├── migrations/       # Database migrations
│       ├── tests/            # App-specific tests
│       └── apps.py           # App configuration
├── tests/                    # Project-level tests
│   ├── unit/
│   ├── integration/
│   └── conftest.py
├── static/                   # Static files
├── media/                    # Media files
├── templates/                # HTML templates
├── manage.py                 # Django management script
├── requirements.txt          # Python dependencies
├── Dockerfile
├── docker-compose.yml
├── .env.example
└── README.md
```

## Architecture Layers

### Domain Layer (`apps/<app>/domain/`)

The core business logic layer, independent of Django framework specifics.

- **Entities**: Business objects with identity (e.g., `Task`)
- **Value Objects**: Immutable objects defined by attributes (e.g., `TaskId`, `TaskStatus`)
- **Repository Interfaces**: Abstract data access definitions (ports)
- **Domain Services**: Business logic spanning multiple entities

### Application Layer (`apps/<app>/application/`)

Orchestrates domain objects to fulfill use cases.

- **Use Cases**: Application-specific business rules (e.g., `CreateTaskUseCase`)
- **DTOs**: Data structures for transferring data between layers

### Infrastructure Layer (`apps/<app>/infrastructure/`)

Implements technical details using Django's features.

- **Persistence**: Django ORM models and repository implementations
- **Admin**: Django admin interface configuration

### Interfaces Layer (`apps/<app>/interfaces/`)

Entry points to the application (adapters).

- **Views**: Django views (function-based or class-based)
- **Serializers**: Django REST Framework serializers (optional)
- **URLs**: URL routing configuration

## Technology Stack

- **Python**: 3.11+
- **Django**: 5.0+ - Full-featured web framework
- **Django ORM**: Built-in ORM with migrations
- **PostgreSQL**: Primary database (configurable)
- **pytest-django**: Testing framework
- **Gunicorn**: WSGI HTTP server for production
- **Django REST Framework**: Optional, for API development

## Getting Started

### Prerequisites

- Python 3.11 or higher
- PostgreSQL (or use Docker)
- pip or poetry

### Installation

1. **Clone or copy this boilerplate**:

   ```bash
   cp -r boilerplates/python-django/ projects/my-django-app/
   cd projects/my-django-app/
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
   python manage.py migrate
   ```

6. **Create superuser** (for admin access):

   ```bash
   python manage.py createsuperuser
   ```

7. **Start the development server**:

   ```bash
   python manage.py runserver
   ```

The application will be available at `http://localhost:8000`

Admin interface: `http://localhost:8000/admin`

### Using Docker

1. **Build and run with docker-compose**:

   ```bash
   docker-compose up --build
   ```

2. **Run migrations in container**:

   ```bash
   docker-compose exec web python manage.py migrate
   ```

3. **Create superuser in container**:

   ```bash
   docker-compose exec web python manage.py createsuperuser
   ```

## Example Usage

The boilerplate includes a complete Task management example:

### API Endpoints

- `GET /tasks/` - List all tasks
- `POST /tasks/` - Create a new task
- `GET /tasks/<id>/` - Get task details
- `PUT /tasks/<id>/` - Update a task
- `DELETE /tasks/<id>/` - Delete a task

### Using the API

```bash
# Create a task
curl -X POST "http://localhost:8000/tasks/" \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Complete project",
    "description": "Finish the Django boilerplate"
  }'

# Get all tasks
curl "http://localhost:8000/tasks/"

# Get task by ID
curl "http://localhost:8000/tasks/1/"

# Update task
curl -X PUT "http://localhost:8000/tasks/1/" \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Updated title",
    "description": "Updated description",
    "completed": true
  }'

# Delete task
curl -X DELETE "http://localhost:8000/tasks/1/"
```

## Testing

Run the test suite:

```bash
# Run all tests
pytest

# Run with coverage
pytest --cov=apps --cov-report=html

# Run specific test file
pytest apps/tasks/tests/test_domain.py

# Run only unit tests
pytest tests/unit/

# Run only integration tests
pytest tests/integration/
```

## Database Migrations

Django's migration system:

```bash
# Create migrations after model changes
python manage.py makemigrations

# Apply migrations
python manage.py migrate

# Show migration status
python manage.py showmigrations

# Rollback migration
python manage.py migrate <app_name> <migration_name>
```

## Configuration

Configuration is managed through Django settings and environment variables.

### Settings Structure

- `config/settings/base.py`: Common settings for all environments
- `config/settings/development.py`: Development-specific settings
- `config/settings/production.py`: Production-specific settings

### Environment Variables

Key environment variables (see `.env.example`):

- `DJANGO_SETTINGS_MODULE`: Settings module to use
- `SECRET_KEY`: Django secret key
- `DEBUG`: Enable debug mode
- `DATABASE_URL`: PostgreSQL connection string
- `ALLOWED_HOSTS`: Comma-separated list of allowed hosts

## Django Admin

Access the admin interface at `/admin` after creating a superuser.

The Task model is registered in `apps/tasks/infrastructure/admin.py` with:

- List display customization
- Search functionality
- Filtering options
- Inline editing

## Dependency Injection

Django doesn't have built-in DI, so this boilerplate uses:

1. **Function parameters**: Pass dependencies explicitly
2. **View initialization**: Instantiate services in views
3. **Middleware**: For cross-cutting concerns

Example:

```python
# In views.py
from apps.tasks.application.use_cases.create_task import CreateTaskUseCase
from apps.tasks.infrastructure.persistence.django_task_repository import DjangoTaskRepository

def create_task_view(request):
    repository = DjangoTaskRepository()
    use_case = CreateTaskUseCase(repository)
    # Use the use case
```

## Best Practices

1. **Keep domain logic pure**: Domain layer should not import Django
2. **Use services for business logic**: Don't put logic in views or models
3. **Repository pattern**: Abstract Django ORM behind repository interfaces
4. **Thin views**: Views should only handle HTTP concerns
5. **Use DTOs**: Convert between domain entities and Django models
6. **Test through ports**: Mock repository interfaces for unit tests
7. **Follow Django conventions**: Use Django's features where appropriate
8. **Separate concerns**: Each layer has a specific responsibility

## Project Customization

To adapt this boilerplate for your project:

1. **Rename the tasks app**: Replace with your domain
2. **Update models**: Modify `apps/tasks/infrastructure/persistence/models.py`
3. **Add new use cases**: Create in `apps/tasks/application/use_cases/`
4. **Add new views**: Create in `apps/tasks/interfaces/views.py`
5. **Configure settings**: Update `config/settings/`
6. **Add new apps**: Create following the same structure

## Common Patterns

### Adding a New Django App

1. Create app: `python manage.py startapp <app_name> apps/<app_name>`
2. Restructure to hexagonal architecture:

   ```
   apps/<app_name>/
   ├── domain/
   ├── application/
   ├── infrastructure/
   ├── interfaces/
   ├── tests/
   └── apps.py
   ```

3. Register in `INSTALLED_APPS` in settings
4. Create URL patterns and include in root `urls.py`

### Adding a New Entity

1. Create entity in `domain/entities/`
2. Create value objects in `domain/value_objects/`
3. Define repository interface in `domain/repositories/`
4. Create Django model in `infrastructure/persistence/models.py`
5. Implement repository in `infrastructure/persistence/`
6. Create use cases in `application/use_cases/`
7. Add views in `interfaces/views.py`
8. Configure URLs in `interfaces/urls.py`
9. Register in admin if needed

## Troubleshooting

### Database Connection Issues

- Verify `DATABASE_URL` in `.env`
- Ensure PostgreSQL is running
- Check database credentials
- Run migrations: `python manage.py migrate`

### Import Errors

- Ensure virtual environment is activated
- Verify all dependencies: `pip install -r requirements.txt`
- Check Python version: `python --version` (should be 3.11+)
- Ensure `PYTHONPATH` includes project root

### Migration Errors

- Check for model conflicts
- Review migration files in `apps/*/migrations/`
- Try: `python manage.py makemigrations --dry-run`
- Reset migrations if needed (development only)

## Additional Resources

- [Django Documentation](https://docs.djangoproject.com/)
- [Django Best Practices](https://django-best-practices.readthedocs.io/)
- [HackSoft Django Style Guide](https://github.com/HackSoftware/Django-Styleguide)
- [Hexagonal Architecture](https://alistair.cockburn.us/hexagonal-architecture/)
- [Clean Architecture](https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html)

## License

This boilerplate is provided as-is for use in your projects.
