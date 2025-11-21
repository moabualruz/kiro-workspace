# Standard: Repository Pattern

## Description

The Repository Pattern abstracts data access logic and provides a collection-like interface for accessing domain objects. It mediates between the domain and data mapping layers, acting like an in-memory collection of domain objects.

## Applicability

This standard applies to:

- All projects with data persistence
- Applications requiring abstraction of data access logic
- Systems with multiple data sources
- Projects needing to test business logic without database
- Applications requiring query optimization

## Requirements

1. **Abstract Data Access Logic**
   - Hide database implementation details
   - Provide domain-focused API
   - Support multiple storage backends
   - Enable testing with mocks

2. **Provide Domain-Focused API**
   - Use domain language in method names
   - Return domain objects, not database records
   - Support domain-specific queries
   - Hide SQL/database details

3. **Support Multiple Implementations**
   - Define repository interfaces
   - Support different storage backends
   - Enable easy switching between implementations
   - Support testing with in-memory repositories

4. **Enable Testing with Mocks**
   - Repositories should be mockable
   - Support dependency injection
   - Enable unit testing without database
   - Support test fixtures

## Implementation

### Step 1: Define Repository Interfaces

```typescript
interface IUserRepository {
  findById(id: string): Promise<User | null>;
  findByEmail(email: string): Promise<User | null>;
  save(user: User): Promise<User>;
  delete(id: string): Promise<void>;
}
```

### Step 2: Implement Concrete Repositories

Implement the interface for your specific storage backend.

### Step 3: Handle Query Optimization

- Use database indexes
- Implement query caching
- Support pagination
- Optimize N+1 queries

### Step 4: Support Transactions

- Group related operations
- Support rollback on failure
- Handle concurrent access
- Maintain data consistency

## Examples

### TypeScript/NestJS Repository

```typescript
@Injectable()
export class UserRepository implements IUserRepository {
  constructor(private db: Database) {}

  async findById(id: string): Promise<User | null> {
    return this.db.query('SELECT * FROM users WHERE id = ?', [id]);
  }

  async save(user: User): Promise<User> {
    return this.db.query(
      'INSERT INTO users (id, name, email) VALUES (?, ?, ?)',
      [user.id, user.name, user.email]
    );
  }
}
```

### Python/FastAPI Repository

```python
class UserRepository:
    def __init__(self, db: Database):
        self.db = db

    async def find_by_id(self, user_id: str) -> Optional[User]:
        return await self.db.query("SELECT * FROM users WHERE id = ?", [user_id])

    async def save(self, user: User) -> User:
        return await self.db.query(
            "INSERT INTO users (id, name, email) VALUES (?, ?, ?)",
            [user.id, user.name, user.email]
        )
```

### Rust/Axum Repository

```rust
pub trait UserRepository: Send + Sync {
    async fn find_by_id(&self, id: &str) -> Result<Option<User>, DbError>;
    async fn save(&self, user: &User) -> Result<User, DbError>;
}

pub struct SqlUserRepository {
    db: Arc<Database>,
}

#[async_trait]
impl UserRepository for SqlUserRepository {
    async fn find_by_id(&self, id: &str) -> Result<Option<User>, DbError> {
        self.db.query("SELECT * FROM users WHERE id = ?", &[id]).await
    }

    async fn save(&self, user: &User) -> Result<User, DbError> {
        self.db.execute(
            "INSERT INTO users (id, name, email) VALUES (?, ?, ?)",
            &[&user.id, &user.name, &user.email],
        ).await?;
        Ok(user.clone())
    }
}
```

## Related Standards

- [Layered Architecture](./layered-architecture.md)
- [Service Layer](./service-layer.md)
- [Dependency Injection](./dependency-injection.md)

## Sources

- **Pattern**: Repository Pattern (Enterprise Application Architecture Patterns)
- **Extracted from**: 7 workspace documents
- **Industry Standard**: Widely adopted in enterprise applications
- **References**:
  - Enterprise Application Architecture Patterns by Martin Fowler
  - Domain-Driven Design by Eric Evans

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
