# Standard: Layered Architecture

## Description

Layered Architecture is a fundamental architectural pattern that organizes an application into distinct layers, each with specific responsibilities. This pattern promotes separation of concerns, making applications more maintainable, testable, and scalable.

## Applicability

This standard applies to:

- All projects with clear separation of concerns
- Applications with distinct business logic, data access, and presentation layers
- Projects where multiple teams work on different layers
- Systems requiring independent testing of layers
- Applications that need to evolve independently across layers

## Requirements

1. **Presentation Layer**: Handles user interface and API endpoints
   - Responsible for receiving user input
   - Formats and presents data to users
   - Handles HTTP requests/responses
   - No business logic in this layer

2. **Business Logic Layer**: Contains core domain logic
   - Implements business rules and workflows
   - Orchestrates operations across repositories
   - Handles transactions and error handling
   - Independent of presentation and data access

3. **Data Access Layer**: Manages persistence
   - Abstracts database operations
   - Provides repository interfaces
   - Handles query optimization
   - Manages database connections

4. **Clear Dependencies**: Layers depend only on layers below
   - Presentation depends on Business Logic
   - Business Logic depends on Data Access
   - No circular dependencies
   - No skipping layers

## Implementation

### Step 1: Define Layer Boundaries

```
Application
├── Presentation Layer (Controllers, API Handlers)
├── Business Logic Layer (Services, Use Cases)
├── Data Access Layer (Repositories, DAOs)
└── Domain Models (Entities, Value Objects)
```

### Step 2: Establish Communication Patterns

- Layers communicate through well-defined interfaces
- Use dependency injection to pass dependencies
- Avoid tight coupling between layers
- Support multiple implementations per layer

### Step 3: Document Layer Responsibilities

Each layer should have clear documentation of:
- What it's responsible for
- What it's NOT responsible for
- How it communicates with other layers
- Error handling strategy

### Step 4: Provide Language-Specific Examples

Create examples for each supported language showing:
- How to structure the layers
- How to implement interfaces
- How to handle dependencies
- How to test each layer

## Examples

### TypeScript/NestJS Implementation

```typescript
// Presentation Layer
@Controller('users')
export class UserController {
  constructor(private userService: UserService) {}

  @Get(':id')
  async getUser(@Param('id') id: string) {
    return this.userService.findById(id);
  }
}

// Business Logic Layer
@Injectable()
export class UserService {
  constructor(private userRepository: UserRepository) {}

  async findById(id: string): Promise<User> {
    const user = await this.userRepository.findById(id);
    if (!user) {
      throw new NotFoundException(`User ${id} not found`);
    }
    return user;
  }
}

// Data Access Layer
@Injectable()
export class UserRepository {
  constructor(private db: Database) {}

  async findById(id: string): Promise<User | null> {
    return this.db.query('SELECT * FROM users WHERE id = ?', [id]);
  }
}
```

### Python/FastAPI Implementation

```python
# Presentation Layer
@app.get("/users/{user_id}")
async def get_user(user_id: str, service: UserService = Depends()):
    return await service.find_by_id(user_id)

# Business Logic Layer
class UserService:
    def __init__(self, repository: UserRepository):
        self.repository = repository

    async def find_by_id(self, user_id: str) -> User:
        user = await self.repository.find_by_id(user_id)
        if not user:
            raise HTTPException(status_code=404, detail="User not found")
        return user

# Data Access Layer
class UserRepository:
    def __init__(self, db: Database):
        self.db = db

    async def find_by_id(self, user_id: str) -> Optional[User]:
        return await self.db.query("SELECT * FROM users WHERE id = ?", [user_id])
```

### Rust/Axum Implementation

```rust
// Presentation Layer
async fn get_user(
    Path(id): Path<String>,
    State(service): State<Arc<UserService>>,
) -> Result<Json<User>, AppError> {
    service.find_by_id(&id).await.map(Json)
}

// Business Logic Layer
pub struct UserService {
    repository: Arc<UserRepository>,
}

impl UserService {
    pub async fn find_by_id(&self, id: &str) -> Result<User, AppError> {
        self.repository
            .find_by_id(id)
            .await?
            .ok_or(AppError::NotFound)
    }
}

// Data Access Layer
pub struct UserRepository {
    db: Arc<Database>,
}

impl UserRepository {
    pub async fn find_by_id(&self, id: &str) -> Result<Option<User>, DbError> {
        self.db.query("SELECT * FROM users WHERE id = ?", &[id]).await
    }
}
```

## Related Standards

- [Dependency Injection](./dependency-injection.md)
- [Repository Pattern](./repository-pattern.md)
- [Service Layer](./service-layer.md)
- [Hexagonal Architecture](./hexagonal-architecture.md)

## Sources

- **Pattern**: Layered Architecture (Enterprise Application Architecture Patterns)
- **Extracted from**: 8 workspace documents
- **Industry Standard**: Widely adopted in enterprise applications
- **References**:
  - Martin Fowler's Architecture Patterns
  - Enterprise Application Architecture Patterns by Fowler
  - Clean Architecture by Robert C. Martin

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
