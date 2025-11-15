# Python Style Guide

## Overview

This style guide provides comprehensive coding standards for Python development, covering FastAPI, Flask, and Django frameworks. It follows PEP 8, PEP 484 (type hints), and modern Python best practices for 2024-2025.

## Philosophy

- **Readability Counts**: Code is read more often than written
- **Explicit is Better Than Implicit**: Be clear about intentions
- **Simple is Better Than Complex**: Favor straightforward solutions
- **Type Hints**: Use type annotations for better tooling and documentation
- **Pythonic Code**: Write idiomatic Python, not translated from other languages

## Naming Conventions

### General Rules (PEP 8)

- Use **snake_case** for variables, functions, and modules
- Use **PascalCase** for classes
- Use **SCREAMING_SNAKE_CASE** for constants
- Use **_leading_underscore** for internal/private members
- Use **__double_leading_underscore** for name mangling (rare)

### Examples

```python
# ✅ Good
class UserRepository:
    pass

def calculate_total_price(items: list[Item]) -> Money:
    pass

user_name = "John Doe"
is_processing = True
MAX_RETRY_ATTEMPTS = 3

# ❌ Bad
class user_repository:
    pass

def CalculateTotalPrice(items: list[Item]) -> Money:
    pass

UserName = "John Doe"
maxRetryAttempts = 3
```

## Type Hints (PEP 484)

### Always Use Type Hints

```python
# ✅ Good - with type hints
from typing import Optional

def find_user(user_id: str) -> Optional[User]:
    return repository.find_by_id(user_id)

def create_user(email: str, name: str) -> User:
    return User(email=email, name=name)

# ❌ Bad - no type hints
def find_user(user_id):
    return repository.find_by_id(user_id)
```

### Modern Type Hints (Python 3.10+)

```python
# ✅ Good - modern syntax
def process_items(items: list[Item]) -> dict[str, int]:
    return {item.name: item.count for item in items}

def get_user(user_id: str) -> User | None:
    return repository.find_by_id(user_id)

# ❌ Bad - old syntax (pre-3.10)
from typing import List, Dict, Optional

def process_items(items: List[Item]) -> Dict[str, int]:
    pass

def get_user(user_id: str) -> Optional[User]:
    pass
```

### Generic Types

```python
from typing import TypeVar, Generic

T = TypeVar('T')

class Repository(Generic[T]):
    def find_by_id(self, id: str) -> T | None:
        pass

    def save(self, entity: T) -> None:
        pass
```

## Code Formatting

### Black Configuration

```toml
# pyproject.toml
[tool.black]
line-length = 88
target-version = ['py311']
include = '\.pyi?$'
```

### Line Length

- Maximum line length: **88 characters** (Black default)
- Break long lines at logical points

### Imports

```python
# ✅ Good - organized imports
import os
import sys
from pathlib import Path

from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

from app.domain.entities import User
from app.domain.repositories import UserRepository

# ❌ Bad - mixed order
from app.domain.entities import User
import os
from fastapi import FastAPI
```

### Use isort

```toml
# pyproject.toml
[tool.isort]
profile = "black"
multi_line_output = 3
```

## FastAPI Specific Patterns

### Router Setup

```python
# ✅ Good - organized routers
from fastapi import APIRouter, Depends, HTTPException, status

router = APIRouter(prefix="/users", tags=["users"])

@router.get("/{user_id}", response_model=UserResponse)
async def get_user(
    user_id: str,
    service: UserService = Depends(get_user_service),
) -> UserResponse:
    user = await service.find_by_id(user_id)
    if not user:
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail="User not found",
        )
    return UserResponse.from_entity(user)

@router.post("/", response_model=UserResponse, status_code=status.HTTP_201_CREATED)
async def create_user(
    request: CreateUserRequest,
    service: UserService = Depends(get_user_service),
) -> UserResponse:
    user = await service.create_user(request)
    return UserResponse.from_entity(user)
```

### Pydantic Models

```python
# ✅ Good - Pydantic models for validation
from pydantic import BaseModel, EmailStr, Field

class CreateUserRequest(BaseModel):
    email: EmailStr
    name: str = Field(..., min_length=2, max_length=100)
    age: int = Field(..., ge=0, le=150)

    model_config = {
        "json_schema_extra": {
            "examples": [
                {
                    "email": "user@example.com",
                    "name": "John Doe",
                    "age": 30,
                }
            ]
        }
    }
```

### Dependency Injection

```python
# ✅ Good - dependency injection
from fastapi import Depends

def get_database() -> Database:
    db = Database()
    try:
        yield db
    finally:
        db.close()

def get_user_repository(
    db: Database = Depends(get_database),
) -> UserRepository:
    return UserRepository(db)

def get_user_service(
    repository: UserRepository = Depends(get_user_repository),
) -> UserService:
    return UserService(repository)
```

## Flask Specific Patterns

### Application Factory

```python
# ✅ Good - application factory pattern
from flask import Flask

def create_app(config_name: str) -> Flask:
    app = Flask(__name__)
    app.config.from_object(config[config_name])

    # Register blueprints
    from app.interfaces.http import user_bp
    app.register_blueprint(user_bp, url_prefix="/api/users")

    return app
```

### Blueprints

```python
# ✅ Good - Flask blueprints
from flask import Blueprint, jsonify, request

user_bp = Blueprint("users", __name__)

@user_bp.route("/<user_id>", methods=["GET"])
def get_user(user_id: str):
    user = user_service.find_by_id(user_id)
    if not user:
        return jsonify({"error": "User not found"}), 404
    return jsonify(user.to_dict())

@user_bp.route("/", methods=["POST"])
def create_user():
    data = request.get_json()
    user = user_service.create_user(data)
    return jsonify(user.to_dict()), 201
```

## Django Specific Patterns

### Models

```python
# ✅ Good - Django models
from django.db import models

class User(models.Model):
    id = models.UUIDField(primary_key=True, default=uuid.uuid4, editable=False)
    email = models.EmailField(unique=True)
    name = models.CharField(max_length=100)
    created_at = models.DateTimeField(auto_now_add=True)
    updated_at = models.DateTimeField(auto_now=True)

    class Meta:
        db_table = "users"
        ordering = ["-created_at"]

    def __str__(self) -> str:
        return self.email
```

### Views

```python
# ✅ Good - Django REST Framework views
from rest_framework import status, viewsets
from rest_framework.response import Response

class UserViewSet(viewsets.ModelViewSet):
    queryset = User.objects.all()
    serializer_class = UserSerializer

    def create(self, request):
        serializer = self.get_serializer(data=request.data)
        serializer.is_valid(raise_exception=True)
        user = serializer.save()
        return Response(
            UserSerializer(user).data,
            status=status.HTTP_201_CREATED,
        )
```

## Error Handling

### Custom Exceptions

```python
# ✅ Good - custom exceptions
class UserNotFoundError(Exception):
    def __init__(self, user_id: str):
        self.user_id = user_id
        super().__init__(f"User not found: {user_id}")

class ValidationError(Exception):
    def __init__(self, message: str, errors: dict[str, list[str]]):
        self.errors = errors
        super().__init__(message)
```

### Try/Except

```python
# ✅ Good - specific exception handling
async def create_user(request: CreateUserRequest) -> User:
    try:
        user = User(email=request.email, name=request.name)
        await repository.save(user)
        return user
    except DuplicateEmailError as e:
        logger.warning(f"Duplicate email attempt: {request.email}")
        raise HTTPException(
            status_code=status.HTTP_409_CONFLICT,
            detail="Email already exists",
        ) from e
    except ValidationError as e:
        logger.info(f"Validation failed: {e.errors}")
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=str(e),
        ) from e
```

## Async Programming

### Async/Await

```python
# ✅ Good - async functions
async def fetch_user(user_id: str) -> User:
    async with httpx.AsyncClient() as client:
        response = await client.get(f"/api/users/{user_id}")
        response.raise_for_status()
        return User(**response.json())

# ✅ Good - gather for concurrent operations
async def fetch_user_data(user_id: str) -> UserData:
    profile, settings, preferences = await asyncio.gather(
        fetch_profile(user_id),
        fetch_settings(user_id),
        fetch_preferences(user_id),
    )
    return UserData(
        profile=profile,
        settings=settings,
        preferences=preferences,
    )
```

## Testing with pytest

### Test Structure

```python
# ✅ Good - pytest tests
import pytest
from unittest.mock import Mock, AsyncMock

class TestUserService:
    @pytest.fixture
    def user_repository(self):
        return Mock(spec=UserRepository)

    @pytest.fixture
    def user_service(self, user_repository):
        return UserService(user_repository)

    def test_create_user_success(self, user_service, user_repository):
        # Arrange
        request = CreateUserRequest(
            email="user@example.com",
            name="John Doe",
        )
        user_repository.save = Mock()

        # Act
        user = user_service.create_user(request)

        # Assert
        assert user.email == request.email
        user_repository.save.assert_called_once()

    def test_create_user_invalid_email(self, user_service):
        # Arrange
        request = CreateUserRequest(
            email="invalid-email",
            name="John Doe",
        )

        # Act & Assert
        with pytest.raises(ValidationError):
            user_service.create_user(request)

    @pytest.mark.asyncio
    async def test_fetch_user_async(self, user_service, user_repository):
        # Arrange
        user_id = "123"
        user_repository.find_by_id = AsyncMock(return_value=User(...))

        # Act
        user = await user_service.fetch_user(user_id)

        # Assert
        assert user is not None
        user_repository.find_by_id.assert_called_once_with(user_id)
```

### Fixtures

```python
# ✅ Good - pytest fixtures
@pytest.fixture
def database():
    db = Database()
    db.connect()
    yield db
    db.disconnect()

@pytest.fixture
def user_repository(database):
    return UserRepository(database)
```

## Documentation

### Docstrings (Google Style)

```python
def create_user(email: str, name: str) -> User:
    """Creates a new user in the system.

    Args:
        email: The user's email address.
        name: The user's full name.

    Returns:
        The created user instance.

    Raises:
        ValidationError: If the email format is invalid.
        DuplicateEmailError: If the email already exists.

    Example:
        >>> user = create_user("user@example.com", "John Doe")
        >>> print(user.email)
        user@example.com
    """
    pass
```

## Tooling

### mypy Configuration

```toml
# pyproject.toml
[tool.mypy]
python_version = "3.11"
strict = true
warn_return_any = true
warn_unused_configs = true
disallow_untyped_defs = true
```

### pylint Configuration

```toml
# pyproject.toml
[tool.pylint.messages_control]
disable = [
    "missing-docstring",
    "too-few-public-methods",
]

[tool.pylint.format]
max-line-length = 88
```

## Summary

- Follow PEP 8 and use Black for formatting
- Always use type hints (PEP 484)
- Use modern Python 3.10+ syntax
- Follow framework-specific patterns
- Write comprehensive tests with pytest
- Use mypy for static type checking
- Document with Google-style docstrings

