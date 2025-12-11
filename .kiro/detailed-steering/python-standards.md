# Python Standards

**Purpose**: Python-specific development standards, tooling, and best practices for workspace projects.

---

## Core Principles

1. **PEP 8 Compliance**: Follow Python Enhancement Proposal 8 for code style
2. **Type Hints**: Use type hints for all public APIs and complex functions
3. **Explicit Error Handling**: Use specific exception types, avoid bare `except` clauses
4. **Context Managers**: Use `with` statements for resource management
5. **Pythonic Patterns**: Embrace Python idioms and patterns (duck typing, list comprehensions, etc.)

---

## Development Commands

### Project Commands
```bash
# Virtual environment
python -m venv venv
source venv/bin/activate  # Linux/Mac
venv\Scripts\activate     # Windows

# Dependencies
pip install -r requirements.txt
pip install -e .          # Install in development mode

# Testing
pytest                    # Run all tests
pytest --cov             # Run tests with coverage
pytest -v                # Verbose output

# Code quality
black .                   # Format code
isort .                   # Sort imports
flake8                    # Lint code
mypy .                    # Type checking
```

### Project Configuration
```toml
# pyproject.toml
[tool.black]
line-length = 88
target-version = ['py39']

[tool.isort]
profile = "black"
multi_line_output = 3

[tool.mypy]
strict = true
warn_return_any = true
warn_unused_configs = true
```

## Code Quality Standards

### Naming Conventions
- **Variables/Functions**: `snake_case`
- **Classes**: `PascalCase`
- **Constants**: `SCREAMING_SNAKE_CASE`
- **Modules**: `snake_case.py`
- **Private**: `_leading_underscore`

### Error Handling
```python
# Use specific exception types
class ValidationError(ValueError):
    """Raised when data validation fails."""
    pass

# Use context managers for resources
def process_file(filename: str) -> None:
    with open(filename, 'r') as file:
        content = file.read()
        # Process content
```

### Type Hints
```python
from typing import Optional, List, Dict, Union
from dataclasses import dataclass

@dataclass
class User:
    id: str
    name: str
    email: str
    age: Optional[int] = None

def get_users(active_only: bool = True) -> List[User]:
    """Get list of users."""
    pass
```

## Testing Standards

### Testing Framework
- **pytest**: Primary testing framework
- **pytest-cov**: Coverage reporting
- **pytest-mock**: Mocking utilities

### Test Structure
```python
import pytest
from myapp.services import UserService

class TestUserService:
    def test_create_user_with_valid_data(self):
        # Arrange
        user_data = {"name": "John", "email": "john@example.com"}
        service = UserService()
        
        # Act
        result = service.create_user(user_data)
        
        # Assert
        assert result.success is True
        assert result.user.name == "John"
```

## See Also

### Detailed Steering
- **[Language Steering](./language-steering.md)** - General language guidance
- **[Quality Standards](./quality-standards.md)** - General quality standards
- **[Security and Compliance](./security-compliance.md)** - Security practices

### Python-Specific Resources
- **[Python Style Guide](../style-guides/python.md)** - Comprehensive Python coding standards (PEP 8+)
- **[Python Knowledge Base](../knowledge-base/python/)** - Python technical documentation
- **[Python Boilerplates](../boilerplates/python-*)** - Python project templates (FastAPI, Django, Flask)
- **[Python/FastAPI Structure](../best-practices/project-structures/python-fastapi.md)** - Python backend organization

### Best Practices
- **[Code Quality](../best-practices/code-quality/)** - Comprehensive code quality standards
- **[Testing](../best-practices/testing/)** - Testing strategies and frameworks
- **[Security](../best-practices/security/)** - Security implementation patterns
- **[API Design](../best-practices/api-design/)** - API design and versioning standards

### Templates and Examples
- **[Python Templates](../templates/)** - Reusable Python code templates
- **[FastAPI Boilerplate](../boilerplates/python-fastapi/)** - FastAPI project template
- **[Django Boilerplate](../boilerplates/python-django/)** - Django project template
- **[Flask Boilerplate](../boilerplates/python-flask/)** - Flask project template

---

*For general technology standards, see [Technology Standards](../steering/tech.md)*