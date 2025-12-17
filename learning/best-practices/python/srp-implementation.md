# SRP Implementation - Python

## Variable Level SRP

### ❌ Violations
```python
# Multiple responsibilities in one variable
user_data = "John|25|Engineer|New York"

# Mixed data types in collection
config = ["debug", 8080, True, {"theme": "dark"}]
```

### ✅ Compliant
```python
# Single responsibility per variable
user_name = "John"
user_age = 25
user_role = "Engineer"
user_city = "New York"

# Clear typing with dataclasses
from dataclasses import dataclass

@dataclass
class User:
    name: str
    age: int
    role: str
    city: str
```

## Function Level SRP

### ❌ Violations
```python
def process_user(user):
    """Multiple operations: validation, persistence, notification, logging"""
    validate_user(user)        # Validation
    save_to_database(user)     # Persistence
    send_email(user)           # Notification
    log_activity(user)         # Logging

def save_data(data, validate=True, log=True):
    """Flag parameters changing behavior"""
    if validate:
        validate_data(data)
    save_to_db(data)
    if log:
        log_operation(data)
```

### ✅ Compliant
```python
def validate_user(user: User) -> None:
    """Validation only"""
    if not user.name:
        raise ValueError("Name required")
    if user.age < 18:
        raise ValueError("Must be 18+")

def save_user_to_database(user: User) -> int:
    """Persistence only"""
    return database.save("users", user.__dict__)

def send_welcome_email(user: User) -> None:
    """Email notification only"""
    email_service.send(
        to=user.email,
        subject="Welcome!",
        template="welcome.html"
    )

def log_user_creation(user: User) -> None:
    """Logging only"""
    logger.info(
        f"User created: {user.name}",
        extra={"user_id": user.id}
    )
```

## Class Level SRP

### ❌ Violations
```python
class UserService:
    """Too many responsibilities"""
    def validate_user(self, user): pass      # Validation
    def save_user(self, user): pass          # Persistence
    def send_email(self, user): pass         # Email
    def log_activity(self, user): pass       # Logging
    def handle_request(self, request): pass  # HTTP
    def generate_report(self): pass          # Reporting
```

### ✅ Compliant
```python
class UserValidator:
    """Validation responsibility only"""
    def validate(self, user: User) -> None:
        if not user.name:
            raise ValueError("Name required")
        if user.age < 18:
            raise ValueError("Must be 18+")

class UserRepository:
    """Data access responsibility only"""
    def save(self, user: User) -> int:
        return self.db.save(user)

    def find_by_id(self, user_id: int) -> User:
        return self.db.find(user_id)

class EmailService:
    """Communication responsibility only"""
    def send_welcome(self, user: User) -> None:
        self.mailer.send_welcome_email(user.email)

class UserService:
    """Orchestration responsibility only"""
    def __init__(self, validator, repository, email_service, logger):
        self.validator = validator
        self.repository = repository
        self.email_service = email_service
        self.logger = logger

    def register_user(self, user_data: dict) -> User:
        user = User(**user_data)
        self.validator.validate(user)
        user.id = self.repository.save(user)
        self.email_service.send_welcome(user)
        self.logger.info(f"User registered: {user.id}")
        return user
```

## Module Level SRP

### ❌ Violations
```python
# user_module.py - Multiple concerns
def validate_user(user): pass
def save_user(user): pass
def send_email(user): pass
def log_activity(user): pass
def handle_api_request(request): pass
```

### ✅ Compliant
```python
# user_domain.py - Business rules only
class User:
    def is_valid(self) -> bool: pass
    def can_register(self) -> bool: pass

# user_persistence.py - Data access only
class UserRepository:
    def save(self, user): pass
    def find_by_id(self, id): pass

# user_api.py - HTTP interface only
def create_user(request): pass
def get_user(request): pass
```

## Django-Specific SRP

### ❌ Violations
```python
# models.py - Too many concerns
class User(models.Model):
    name = models.CharField(max_length=100)
    email = models.EmailField()

    def save(self, *args, **kwargs):
        # Business logic in model
        self.validate_email()
        self.send_welcome_email()
        self.log_creation()
        super().save(*args, **kwargs)

    def validate_email(self):
        # Validation logic in model
        pass

    def send_welcome_email(self):
        # Email logic in model
        pass

    def log_creation(self):
        # Logging in model
        pass
```

### ✅ Compliant
```python
# models.py - Data structure only
class User(models.Model):
    name = models.CharField(max_length=100)
    email = models.EmailField()

    class Meta:
        app_label = 'users'

# validators.py - Validation only
class UserValidator:
    def validate_email(self, email: str) -> None:
        if '@' not in email:
            raise ValidationError("Invalid email")

# services.py - Business logic only
class UserService:
    def create_user(self, name: str, email: str) -> User:
        validator = UserValidator()
        validator.validate_email(email)

        user = User.objects.create(name=name, email=email)
        EmailService().send_welcome(user)
        Logger().log_user_creation(user)

        return user

# views.py - HTTP handling only
class UserCreateView(CreateView):
    model = User
    form_class = UserForm

    def form_valid(self, form):
        user = UserService().create_user(
            form.cleaned_data['name'],
            form.cleaned_data['email']
        )
        return redirect('user_detail', pk=user.pk)
```

## Flask-Specific SRP

### ❌ Violations
```python
@app.route('/users', methods=['POST'])
def create_user():
    # Multiple responsibilities in one endpoint
    data = request.get_json()

    # Validation
    if not data.get('name'):
        return jsonify({'error': 'Name required'}), 400

    # Business logic
    user_id = str(uuid.uuid4())

    # Persistence
    db.users.insert_one({
        'id': user_id,
        'name': data['name'],
        'email': data['email']
    })

    # Email
    send_email(data['email'], 'Welcome!')

    # Logging
    app.logger.info(f'User created: {user_id}')

    return jsonify({'id': user_id}), 201
```

### ✅ Compliant
```python
# schemas.py - Validation only
class CreateUserSchema(Schema):
    name = fields.Str(required=True)
    email = fields.Email(required=True)

# services.py - Business logic only
class UserService:
    def create_user(self, name: str, email: str) -> dict:
        user_id = str(uuid.uuid4())
        user_data = {
            'id': user_id,
            'name': name,
            'email': email
        }
        self.repository.save(user_data)
        self.email_service.send_welcome(email)
        self.logger.log_user_creation(user_id)
        return user_data

# repositories.py - Data access only
class UserRepository:
    def save(self, user_data: dict) -> None:
        db.users.insert_one(user_data)

# views.py - HTTP handling only
@app.route('/users', methods=['POST'])
def create_user():
    schema = CreateUserSchema()
    data = schema.load(request.get_json())

    user = UserService().create_user(data['name'], data['email'])
    return jsonify(user), 201
```

## Testing SRP

### ❌ Violations
```python
# ❌ VIOLATION: Tests mixed with source code
# user_service.py contains both implementation and tests
def validate_user(user):
    """Validation logic"""
    return True

def save_user(user):
    """Persistence logic"""
    return True

# Tests in the same file as production code
def test_user_registration():
    """Tests validation, persistence, email, logging"""
    user = create_test_user()
    assert validate_user(user) == True      # Validation
    assert save_user(user) == True          # Persistence
    assert len(email_service.sent_emails) == 1  # Email
    assert len(logger.logs) == 2           # Logging
```

### ✅ Compliant
```python
# ✅ COMPLIANT: Production code only in source package
# src/user_service.py
def validate_user(user):
    """Validation logic"""
    return True

def save_user(user):
    """Persistence logic"""
    return True

# ✅ COMPLIANT: Tests isolated in tests/ directory
# tests/test_user_service.py
import pytest
from src.user_service import validate_user, save_user

class TestUserValidator:
    def test_validates_name(self):
        validator = UserValidator()
        assert validator.validate_name("John") == True
        assert validator.validate_name("") == False

    def test_validates_age(self):
        validator = UserValidator()
        assert validator.validate_age(25) == True
        assert validator.validate_age(15) == False

class TestUserRepository:
    def test_saves_user(self):
        repo = UserRepository()
        user = create_test_user()
        saved = repo.save(user)
        assert saved.id is not None

class TestEmailService:
    def test_sends_welcome_email(self):
        service = EmailService()
        user = create_test_user()
        service.send_welcome(user)
        assert len(service.sent_emails) == 1
```

## FastAPI-Specific SRP

### ❌ Violations
```python
@router.post("/users")
async def create_user(user: UserCreate, db: Session = Depends(get_db)):
    # Multiple responsibilities
    # Validation mixed with business logic
    if user.age < 18:
        raise HTTPException(400, "Must be 18+")

    # Business logic mixed with persistence
    user_dict = user.dict()
    user_dict["id"] = uuid.uuid4()

    # Persistence mixed with side effects
    db.add(User(**user_dict))
    db.commit()

    # Side effects mixed with response
    await send_welcome_email(user.email)
    logger.info(f"User created: {user_dict['id']}")

    return UserResponse(**user_dict)
```

### ✅ Compliant
```python
# schemas.py - Data validation only
class UserCreate(BaseModel):
    name: str
    email: EmailStr
    age: int

    @validator('age')
    def validate_age(cls, v):
        if v < 18:
            raise ValueError('Must be 18+')
        return v

# services.py - Business logic only
class UserService:
    def create_user(self, user_data: dict) -> dict:
        user_dict = user_data.copy()
        user_dict["id"] = str(uuid.uuid4())
        return user_dict

# repositories.py - Data access only
class UserRepository:
    def save(self, db: Session, user_data: dict) -> User:
        user = User(**user_data)
        db.add(user)
        db.commit()
        return user

# routes.py - HTTP handling only
@router.post("/users", response_model=UserResponse)
async def create_user(
    user: UserCreate,
    db: Session = Depends(get_db),
    user_service: UserService = Depends(),
    user_repo: UserRepository = Depends(),
    email_service: EmailService = Depends(),
    logger: Logger = Depends()
):
    # Business logic
    user_dict = user_service.create_user(user.dict())

    # Persistence
    saved_user = user_repo.save(db, user_dict)

    # Side effects
    await email_service.send_welcome(saved_user.email)
    logger.info(f"User created: {saved_user.id}")

    return UserResponse.from_orm(saved_user)
```

## Tools for SRP Enforcement

### Type Checkers
```bash
# mypy for static type checking
mypy --strict src/

# pyright for advanced type checking
pyright src/
```

### Linters
```ini
# .flake8
[flake8]
max-line-length = 88
max-complexity = 10
max-function-length = 20

# pylint configuration
[pylint]
max-line-length=88
max-module-lines=300
max-function-lines=20
```

### Code Analysis
- **Bandit**: Security-focused static analysis
- **Radon**: Cyclomatic complexity analysis
- **Xenon**: Strict complexity checking
- **Import Linter**: Module dependency analysis

### Testing Tools
- **pytest**: Framework for isolated unit tests
- **hypothesis**: Property-based testing
- **coverage**: Test coverage analysis
- **mutmut**: Mutation testing