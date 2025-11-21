# Standard: Service Layer

## Description

The Service Layer pattern defines an application's boundary and its set of available operations from the perspective of interfacing client layers. It encapsulates the application's business logic, serving as a set of available services.

## Applicability

This standard applies to:

- All projects with business logic
- Applications requiring transaction management
- Systems with complex workflows
- Projects needing to coordinate multiple repositories
- Applications requiring consistent error handling

## Requirements

1. **Encapsulate Business Logic**
   - Keep business rules in services
   - Don't scatter logic across controllers
   - Implement domain workflows
   - Support reuse across interfaces

2. **Coordinate Between Repositories**
   - Orchestrate multi-step operations
   - Manage relationships between entities
   - Handle cross-aggregate operations
   - Support complex queries

3. **Handle Transactions**
   - Group related operations
   - Support rollback on failure
   - Maintain data consistency
   - Handle concurrent access

4. **Provide Domain-Focused API**
   - Use domain language in method names
   - Return domain objects
   - Support domain-specific operations
   - Hide implementation details

## Implementation

### Step 1: Define Service Interfaces

```typescript
interface IUserService {
  createUser(email: string, name: string): Promise<User>;
  updateUser(id: string, updates: Partial<User>): Promise<User>;
  deleteUser(id: string): Promise<void>;
}
```

### Step 2: Implement Business Logic

Implement the service with proper error handling and validation.

### Step 3: Handle Error Cases

- Validate input
- Handle not found cases
- Manage conflicts
- Provide meaningful error messages

### Step 4: Support Dependency Injection

- Inject repositories
- Inject other services
- Support testing with mocks
- Enable loose coupling

## Examples

### TypeScript/NestJS Service

```typescript
@Injectable()
export class UserService implements IUserService {
  constructor(private userRepository: UserRepository) {}

  async createUser(email: string, name: string): Promise<User> {
    const existing = await this.userRepository.findByEmail(email);
    if (existing) {
      throw new ConflictException('User with this email already exists');
    }

    const user = new User(email, name);
    return this.userRepository.save(user);
  }

  async updateUser(id: string, updates: Partial<User>): Promise<User> {
    const user = await this.userRepository.findById(id);
    if (!user) {
      throw new NotFoundException(`User ${id} not found`);
    }

    Object.assign(user, updates);
    return this.userRepository.save(user);
  }

  async deleteUser(id: string): Promise<void> {
    const user = await this.userRepository.findById(id);
    if (!user) {
      throw new NotFoundException(`User ${id} not found`);
    }

    await this.userRepository.delete(id);
  }
}
```

### Python/FastAPI Service

```python
class UserService:
    def __init__(self, repository: UserRepository):
        self.repository = repository

    async def create_user(self, email: str, name: str) -> User:
        existing = await self.repository.find_by_email(email)
        if existing:
            raise HTTPException(status_code=409, detail="User already exists")

        user = User(email=email, name=name)
        return await self.repository.save(user)

    async def update_user(self, user_id: str, updates: dict) -> User:
        user = await self.repository.find_by_id(user_id)
        if not user:
            raise HTTPException(status_code=404, detail="User not found")

        for key, value in updates.items():
            setattr(user, key, value)
        return await self.repository.save(user)

    async def delete_user(self, user_id: str) -> None:
        user = await self.repository.find_by_id(user_id)
        if not user:
            raise HTTPException(status_code=404, detail="User not found")

        await self.repository.delete(user_id)
```

### Rust/Axum Service

```rust
pub struct UserService {
    repository: Arc<dyn UserRepository>,
}

impl UserService {
    pub async fn create_user(&self, email: &str, name: &str) -> Result<User, AppError> {
        let existing = self.repository.find_by_email(email).await?;
        if existing.is_some() {
            return Err(AppError::Conflict("User already exists".to_string()));
        }

        let user = User::new(email.to_string(), name.to_string());
        self.repository.save(&user).await
    }

    pub async fn update_user(&self, id: &str, updates: UserUpdate) -> Result<User, AppError> {
        let mut user = self.repository
            .find_by_id(id)
            .await?
            .ok_or(AppError::NotFound)?;

        user.apply_updates(updates);
        self.repository.save(&user).await
    }

    pub async fn delete_user(&self, id: &str) -> Result<(), AppError> {
        let _user = self.repository
            .find_by_id(id)
            .await?
            .ok_or(AppError::NotFound)?;

        self.repository.delete(id).await
    }
}
```

## Related Standards

- [Layered Architecture](./layered-architecture.md)
- [Repository Pattern](./repository-pattern.md)
- [Dependency Injection](./dependency-injection.md)

## Sources

- **Pattern**: Service Layer (Enterprise Application Architecture Patterns)
- **Extracted from**: 8 workspace documents
- **Industry Standard**: Fundamental pattern in layered architectures
- **References**:
  - Enterprise Application Architecture Patterns by Martin Fowler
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
