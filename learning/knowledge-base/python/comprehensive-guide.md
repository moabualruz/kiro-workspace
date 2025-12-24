# Python Comprehensive Guide

**Purpose**: Unified reference for all Python development in the workspace.

**Last Updated**: November 24, 2025

---

## Quick Navigation

- [Language Conventions](#language-conventions)
- [Type Hints](#type-hints)
- [Error Handling](#error-handling)
- [Async/Await](#asyncawait)
- [Testing](#testing)
- [Frameworks](#frameworks)
- [Code Quality](#code-quality)
- [Resources](#resources)

---

## Language Conventions

### Naming Conventions (PEP 8)

**Variables and Functions**: `snake_case`
```python
user_name = "John"
def create_user(email: str) -> User:
    pass
```

**Classes**: `PascalCase`
```python
class User:
    pass

class UserService:
    pass
```

**Constants**: `SCREAMING_SNAKE_CASE`
```python
MAX_RETRIES = 3
DEFAULT_TIMEOUT_MS = 5000
```

**Modules**: `snake_case`
```
src/
├── user_service.py
├── database.py
└── main.py
```

---

## Type Hints

### Always Use Type Hints

```python
# ❌ Weak: No type hints
def create_user(email, name):
    return {"email": email, "name": name}

# ✅ Strong: Full type hints
def create_user(email: str, name: str) -> User:
    return User(email=email, name=name)
```

### Complex Type Hints

```python
from typing import Optional, List, Dict, Union, Callable

# Optional types
def get_user(user_id: str) -> Optional[User]:
    pass

# Collections
def get_users() -> List[User]:
    pass

def get_user_map() -> Dict[str, User]:
    pass

# Union types
def process(value: Union[int, str]) -> None:
    pass

# Callable types
def apply_filter(items: List[User], filter_fn: Callable[[User], bool]) -> List[User]:
    pass
```

### Type Checking with mypy

```bash
# Run mypy
mypy src/

# Strict mode
mypy --strict src/
```

---

## Error Handling

### Custom Exception Classes

```python
class UserError(Exception):
    """Base exception for user-related errors"""
    def __init__(self, code: str, message: str, status_code: int = 400):
        self.code = code
        self.message = message
        self.status_code = status_code
        super().__init__(message)

class UserNotFoundError(UserError):
    def __init__(self, user_id: str):
        super().__init__('USER_NOT_FOUND', f'User {user_id} not found', 404)
```

### Error Handling Pattern

```python
# ❌ Weak: Bare except
try:
    result = risky_operation()
except:
    pass

# ✅ Strong: Specific exception handling
try:
    result = risky_operation()
except UserNotFoundError as e:
    logger.error(f"User not found: {e.message}")
    raise
except Exception as e:
    logger.error(f"Unexpected error: {e}")
    raise
```

---

## Async/Await

### Async Functions with asyncio

```python
import asyncio

async def fetch_user(user_id: str) -> User:
    user = await db.query_one("SELECT * FROM users WHERE id = ?", [user_id])
    return user

async def main():
    user = await fetch_user("123")
    print(user)

asyncio.run(main())
```

### Concurrent Operations

```python
# Run multiple operations concurrently
async def get_user_and_orders(user_id: str):
    user, orders = await asyncio.gather(
        fetch_user(user_id),
        fetch_orders(user_id)
    )
    return user, orders
```

---

## Testing

### Unit Tests with pytest

```python
import pytest

class TestUserService:
    @pytest.fixture
    def user_service(self):
        repository = MockUserRepository()
        email_service = MockEmailService()
        return UserService(repository, email_service)

    def test_create_user(self, user_service):
        user = user_service.create_user("user@example.com", "John")
        assert user.email == "user@example.com"
        assert user.name == "John"

    def test_create_user_with_invalid_email(self, user_service):
        with pytest.raises(UserError):
            user_service.create_user("invalid", "John")
```

### Async Testing

```python
@pytest.mark.asyncio
async def test_fetch_user():
    user = await fetch_user("123")
    assert user.id == "123"
```

---

## Frameworks

### Backend Frameworks

**FastAPI** (Recommended for modern APIs):
```python
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

app = FastAPI()

class User(BaseModel):
    email: str
    name: str

@app.get("/users/{user_id}")
async def get_user(user_id: str) -> User:
    user = await user_service.get_user(user_id)
    if not user:
        raise HTTPException(status_code=404, detail="User not found")
    return user

@app.post("/users", status_code=201)
async def create_user(user: User) -> User:
    return await user_service.create_user(user)
```

**Django** (Full-featured):
```python
from django.http import JsonResponse
from django.views import View

class UserView(View):
    def get(self, request, user_id):
        user = User.objects.get(id=user_id)
        return JsonResponse(user.to_dict())

    def post(self, request):
        user = User.objects.create(**request.POST)
        return JsonResponse(user.to_dict(), status=201)
```

---

## Code Quality

### Black Configuration

```toml
[tool.black]
line-length = 100
target-version = ['py39']
```

### Pylint Configuration

```ini
[MASTER]
disable=
    missing-docstring,
    too-few-public-methods

[FORMAT]
max-line-length=100
```

### mypy Configuration

```ini
[mypy]
python_version = 3.9
warn_return_any = True
warn_unused_configs = True
disallow_untyped_defs = True
```

---

## Resources

### Steering Guidance
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - Python conventions

### Style Guide
- [Python Style Guide](../../style-guides/python.md)

### Boilerplates
- [FastAPI Boilerplate](../../boilerplates/python-fastapi/)

---

## Anti-Patterns to Avoid

### ❌ Mutable Default Arguments
```python
# Bad
def add_user(user: User, users: List[User] = []):
    users.append(user)
    return users

# Good
def add_user(user: User, users: Optional[List[User]] = None) -> List[User]:
    if users is None:
        users = []
    users.append(user)
    return users
```

### ❌ Bare except
```python
# Bad
try:
    result = risky_operation()
except:
    pass

# Good
try:
    result = risky_operation()
except SpecificError as e:
    logger.error(f"Error: {e}")
    raise
```

---

## Quick Reference

| Topic | Pattern | Example |
|-------|---------|---------|
| Variables | snake_case | `user_name` |
| Functions | snake_case | `create_user()` |
| Classes | PascalCase | `User`, `UserService` |
| Constants | SCREAMING_SNAKE_CASE | `MAX_RETRIES` |
| Type Hints | Explicit | `: User` |
| Error Handling | raise Exception | `raise UserError()` |
| Testing | pytest | `def test_()` |

---

## Getting Help

- **Community**: [Python Docs](https://docs.python.org/)
- **FastAPI**: [FastAPI Docs](https://fastapi.tiangolo.com/)
- **Django**: [Django Docs](https://docs.djangoproject.com/)
