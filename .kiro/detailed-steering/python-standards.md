# Python Standards

**Command**: PEP 8 compliance. Type hints mandatory. Specific exceptions. Context managers. Pythonic patterns.

## Tools & Commands

| Task | Command | Configuration |
|------|---------|---------------|
| **Environment** | `python -m venv venv; venv\Scripts\activate` | Virtual environment required |
| **Format** | `black .` | Line length 88, target py39+ |
| **Imports** | `isort .` | Black profile, multi-line output 3 |
| **Lint** | `flake8` | PEP 8 compliance |
| **Type Check** | `mypy .` | Strict mode, warn unused configs |
| **Test** | `pytest --cov` | Coverage reporting |

## Standards

| Aspect | Requirement | Example |
|--------|-------------|---------|
| **Naming** | `snake_case` functions, `PascalCase` classes, `SCREAMING_SNAKE_CASE` constants | `def get_user()`, `class UserService`, `MAX_RETRIES = 3` |
| **Error Handling** | Specific exception types, context managers | `class ValidationError(ValueError)`, `with open(file) as f:` |
| **Type Hints** | All public APIs, complex functions | `def get_users(active: bool = True) -> List[User]:` |
| **Testing** | pytest, dataclasses, arrange-act-assert | `@dataclass class User:`, `assert result.success is True` |

## Code Examples

```python
# Error handling
class ValidationError(ValueError):
    """Raised when data validation fails."""
    pass

# Type hints with dataclasses
@dataclass
class User:
    id: str
    name: str
    email: str
    age: Optional[int] = None

# Context managers
def process_file(filename: str) -> None:
    with open(filename, 'r') as file:
        content = file.read()
```

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "python", "pip", "pytest", "django", "fastapi", "flask", "pandas", "numpy", "jupyter", ".py", "requirements.txt", "pyproject.toml"

**Python Enforcement**:

- Enforce PEP 8 compliance and type hints
- Recommend specific exception types over generic ones
- Use `getDiagnostics` for Python syntax and type errors
- Validate context manager usage and Pythonic patterns

## Conditional Loading

**Always Load**: When working with Python projects

**Load When Needed**:

- **Project Setup**: ../../learning/boilerplates/python-*+ ../../learning/best-practices/project-structures/python-*
- **Quality**: quality-standards.md + ../../learning/best-practices/testing/
- **Security**: security-compliance.md + ../../learning/best-practices/security/
- **API Design**: ../../learning/best-practices/api-design/ for web APIs

## Resources

**Language**: [language-steering](./language-steering.md) | [quality-standards](./quality-standards.md) | [security-compliance](./security-compliance.md)

**Python-Specific**: ../../learning/style-guides/python.md | ../../learning/knowledge-base/python/ | ../../learning/boilerplates/python-*

**Structure**: ../../learning/best-practices/project-structures/python-fastapi.md
