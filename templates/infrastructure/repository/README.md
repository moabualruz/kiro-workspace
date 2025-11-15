# Repository Implementation Templates

## Overview

Repository implementations are adapters in hexagonal architecture that connect the domain layer to external data storage systems. They implement the repository interfaces (ports) defined in the domain layer using specific ORM or database technologies.

## Repository Implementation Pattern

A repository implementation in hexagonal architecture has the following characteristics:

- **Adapter**: Implements the repository port defined in the domain layer
- **Technology-Specific**: Uses specific ORM or database client (JPA, TypeORM, SQLAlchemy, etc.)
- **Mapping**: Converts between domain entities and database models
- **Error Handling**: Wraps database errors in domain-appropriate exceptions
- **Transaction Management**: Handles database transactions appropriately
- **Infrastructure Layer**: Lives in the infrastructure layer, not domain

## Template Structure

Each repository implementation template includes:

1. **ORM/Database Client Usage**: Integration with specific persistence technology
2. **Entity-to-Model Mapping**: Conversion between domain entities and database models
3. **CRUD Operations**: Implementation of save, find, delete operations
4. **Query Implementation**: Custom query methods using ORM query builders
5. **Transaction Handling**: Proper transaction management and rollback
6. **Error Handling**: Catching and wrapping database exceptions

## Available Templates

- `repository-impl.kt` - Kotlin with Spring Data JPA
- `repository-impl.ts` - TypeScript with TypeORM (NestJS)
- `repository-impl.py` - Python with SQLAlchemy (async)
- `repository-impl.rs` - Rust with SQLx (PostgreSQL)
- `repository-impl.go` - Go with GORM
- `repository-impl.php` - PHP with Doctrine ORM
- `repository-impl.java` - Java with Spring Data JPA
- `repository-impl.dart` - Dart with Drift (SQLite)

## Placeholders

Each template uses the following placeholders that should be replaced:

- `{{EntityName}}` - The name of the entity (e.g., `User`, `Order`, `Product`)
- `{{entityName}}` - Camel case version (e.g., `user`, `order`, `product`)
- `{{entity_name}}` - Snake case version (e.g., `user`, `order`, `product`)
- `{{IdType}}` - The type of the entity ID (e.g., `UserId`, `OrderId`, `ProductId`)
- `{{id_type}}` - Snake case ID type (e.g., `user_id`, `order_id`)
- `{{table_name}}` - Database table name (e.g., `users`, `orders`, `products`)
- `{{package}}` / `{{Namespace}}` / `{{module}}` - Package/namespace/module name
- `{{Property1}}`, `{{property1}}`, etc. - Properties for custom queries

## Usage Instructions

### 1. Choose the Template

Select the template for your target language and ORM:

```bash
# For TypeScript with TypeORM
cp templates/infrastructure/repository/repository-impl.ts \
   src/infrastructure/persistence/repository/typeorm-user-repository.ts

# For Python with SQLAlchemy
cp templates/infrastructure/repository/repository-impl.py \
   src/infrastructure/persistence/sqlalchemy_user_repository.py

# For Kotlin with Spring Data JPA
cp templates/infrastructure/repository/repository-impl.kt \
   src/main/kotlin/infrastructure/persistence/repository/JpaUserRepositoryAdapter.kt
```

### 2. Replace Placeholders

Replace all placeholders with your specific repository details:

**Example for a User repository:**

- `{{EntityName}}` → `User`
- `{{entityName}}` → `user`
- `{{entity_name}}` → `user`
- `{{IdType}}` → `UserId`
- `{{id_type}}` → `user_id`
- `{{table_name}}` → `users`
- `{{package}}` → `com.example.myapp`

### 3. Implement Mapping Logic

Complete the entity-to-model and model-to-entity mapping methods:

```typescript
// TypeScript example
class TypeOrmUserRepository implements UserRepository {
  // ...
  
  private toEntity(dbUser: UserEntity): User {
    return new User(
      new UserId(dbUser.id),
      new Email(dbUser.email),
      new UserName(dbUser.name),
      dbUser.isActive,
      dbUser.createdAt,
      dbUser.updatedAt
    );
  }
  
  private toDbEntity(user: User): UserEntity {
    const entity = new UserEntity();
    entity.id = user.id.value;
    entity.email = user.email.value;
    entity.name = user.name.value;
    entity.isActive = user.isActive;
    entity.createdAt = user.createdAt;
    entity.updatedAt = user.updatedAt;
    return entity;
  }
}
```

### 4. Add Custom Query Methods

Implement domain-specific query methods:

```python
# Python example
class SQLAlchemyUserRepository(UserRepository):
    # ... standard methods ...
    
    async def find_by_email(self, email: Email) -> Optional[User]:
        """Find user by email address."""
        try:
            stmt = select(UserModel).where(UserModel.email == email.value)
            result = await self._session.execute(stmt)
            model = result.scalar_one_or_none()
            
            if model is None:
                return None
            
            return self._to_entity(model)
        except SQLAlchemyError as e:
            raise RepositoryException(f"Failed to find user by email: {str(e)}") from e
    
    async def find_active_users(self) -> List[User]:
        """Find all active users."""
        try:
            stmt = select(UserModel).where(UserModel.is_active == True)
            result = await self._session.execute(stmt)
            models = result.scalars().all()
            
            return [self._to_entity(model) for model in models]
        except SQLAlchemyError as e:
            raise RepositoryException(f"Failed to find active users: {str(e)}") from e
```

### 5. Configure Dependency Injection

Register the repository implementation in your DI container:

```typescript
// NestJS example
@Module({
  imports: [TypeOrmModule.forFeature([UserEntity])],
  providers: [
    {
      provide: 'UserRepository',
      useClass: TypeOrmUserRepository,
    },
  ],
  exports: ['UserRepository'],
})
export class PersistenceModule {}
```

```kotlin
// Spring Boot example
@Configuration
class RepositoryConfiguration {
    @Bean
    fun userRepository(
        springDataRepository: SpringDataUserRepository
    ): UserRepository {
        return JpaUserRepositoryAdapter(springDataRepository)
    }
}
```

## Best Practices

### 1. Separate Domain and Persistence Models

Always maintain separate domain entities and database models:

```typescript
// ✅ Good: Separate models
// Domain entity
class User {
  constructor(
    public readonly id: UserId,
    public readonly email: Email,
    public readonly name: UserName
  ) {}
}

// Database entity
@Entity('users')
class UserEntity {
  @PrimaryColumn()
  id: string;
  
  @Column()
  email: string;
  
  @Column()
  name: string;
}

// ❌ Bad: Using database annotations on domain entity
@Entity('users')  // ❌ Domain entity shouldn't know about database
class User {
  @PrimaryColumn()  // ❌ Leaking infrastructure concerns
  id: UserId;
}
```

### 2. Handle Errors Appropriately

Wrap database errors in domain-appropriate exceptions:

```python
# ✅ Good: Wrapping database errors
async def save(self, user: User) -> User:
    try:
        model = self._to_model(user)
        self._session.add(model)
        await self._session.commit()
        return self._to_entity(model)
    except SQLAlchemyError as e:
        await self._session.rollback()
        raise RepositoryException(f"Failed to save user: {str(e)}") from e

# ❌ Bad: Letting database errors propagate
async def save(self, user: User) -> User:
    model = self._to_model(user)
    self._session.add(model)
    await self._session.commit()  # ❌ SQLAlchemyError leaks to domain
    return self._to_entity(model)
```

### 3. Use Transactions Properly

Ensure proper transaction management:

```kotlin
// ✅ Good: Transaction management
@Transactional
override fun save(user: User): User {
    try {
        val jpaEntity = UserMapper.toJpaEntity(user)
        val saved = springDataRepository.save(jpaEntity)
        return UserMapper.toDomain(saved)
    } catch (e: Exception) {
        // Transaction will rollback automatically
        throw RepositoryException("Failed to save user", e)
    }
}

// ❌ Bad: No transaction management
override fun save(user: User): User {
    val jpaEntity = UserMapper.toJpaEntity(user)
    val saved = springDataRepository.save(jpaEntity)
    // ❌ No transaction boundary, partial saves possible
    return UserMapper.toDomain(saved)
}
```

### 4. Map Value Objects Correctly

Properly convert between domain value objects and primitive database types:

```rust
// ✅ Good: Proper value object mapping
fn row_to_entity(&self, row: &PgRow) -> Result<User, RepositoryError> {
    let id: String = row.try_get("id")?;
    let email: String = row.try_get("email")?;
    let name: String = row.try_get("name")?;
    
    User::new(
        UserId::from(id),
        Email::from(email)?,  // Validates email
        UserName::from(name)?,  // Validates name
    )
    .map_err(|e| RepositoryError::MappingError(e.to_string()))
}

// ❌ Bad: Bypassing value object validation
fn row_to_entity(&self, row: &PgRow) -> Result<User, RepositoryError> {
    User {
        id: row.try_get("id")?,  // ❌ Bypassing UserId validation
        email: row.try_get("email")?,  // ❌ Bypassing Email validation
        name: row.try_get("name")?,  // ❌ Bypassing UserName validation
    }
}
```

### 5. Keep Repository Focused

Each repository should manage a single aggregate root:

```go
// ✅ Good: Focused repository
type GormUserRepository struct {
    db *gorm.DB
}

func (r *GormUserRepository) Save(ctx context.Context, user *entities.User) error {
    // Only manages User aggregate
}

// ❌ Bad: Repository managing multiple aggregates
type GormRepository struct {
    db *gorm.DB
}

func (r *GormRepository) SaveUser(ctx context.Context, user *entities.User) error {
    // ❌ Generic repository anti-pattern
}

func (r *GormRepository) SaveOrder(ctx context.Context, order *entities.Order) error {
    // ❌ Should be separate OrderRepository
}
```

## ORM-Specific Patterns

### Spring Data JPA (Kotlin/Java)

```kotlin
// Repository adapter
@Repository
@Transactional
class JpaUserRepositoryAdapter(
    private val springDataRepository: SpringDataUserRepository
) : UserRepository {
    override fun save(user: User): User {
        val jpaEntity = UserMapper.toJpaEntity(user)
        val saved = springDataRepository.save(jpaEntity)
        return UserMapper.toDomain(saved)
    }
}

// Spring Data interface
interface SpringDataUserRepository : JpaRepository<UserJpaEntity, String> {
    fun findByEmail(email: String): UserJpaEntity?
}
```

### TypeORM (TypeScript)

```typescript
@Injectable()
export class TypeOrmUserRepository implements UserRepository {
  constructor(
    @InjectRepository(UserEntity)
    private readonly repository: Repository<UserEntity>,
  ) {}
  
  async findByEmail(email: Email): Promise<User | null> {
    const entity = await this.repository.findOne({
      where: { email: email.value },
    });
    return entity ? UserMapper.toDomain(entity) : null;
  }
}
```

### SQLAlchemy (Python)

```python
class SQLAlchemyUserRepository(UserRepository):
    def __init__(self, session: AsyncSession):
        self._session = session
    
    async def find_by_email(self, email: Email) -> Optional[User]:
        stmt = select(UserModel).where(UserModel.email == email.value)
        result = await self._session.execute(stmt)
        model = result.scalar_one_or_none()
        return self._to_entity(model) if model else None
```

### SQLx (Rust)

```rust
impl SqlxUserRepository {
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, RepositoryError> {
        let row = sqlx::query("SELECT * FROM users WHERE email = $1")
            .bind(email.value())
            .fetch_optional(self.pool.as_ref())
            .await?;
        
        match row {
            Some(row) => Ok(Some(self.row_to_entity(&row)?)),
            None => Ok(None),
        }
    }
}
```

### GORM (Go)

```go
func (r *GormUserRepository) FindByEmail(ctx context.Context, email valueobjects.Email) (*entities.User, error) {
    var model UserModel
    
    err := r.db.WithContext(ctx).
        Where("email = ?", email.Value()).
        First(&model).Error
    
    if err != nil {
        if errors.Is(err, gorm.ErrRecordNotFound) {
            return nil, nil
        }
        return nil, fmt.Errorf("failed to find user by email: %w", err)
    }
    
    return r.toEntity(&model)
}
```

### Doctrine (PHP)

```php
public function findByEmail(Email $email): ?User
{
    try {
        return $this->repository->findOneBy(['email' => $email->value()]);
    } catch (\Exception $e) {
        throw new RepositoryException(
            sprintf('Failed to find user by email: %s', $e->getMessage()),
            0,
            $e
        );
    }
}
```

### Drift (Dart)

```dart
Future<User?> findByEmail(Email email) async {
  try {
    final data = await (_database.select(_database.users)
          ..where((t) => t.email.equals(email.value)))
        .getSingleOrNull();
    
    if (data == null) {
      return null;
    }
    
    return _toEntity(data);
  } catch (e) {
    throw RepositoryException('Failed to find user by email: $e');
  }
}
```

## Integration with Hexagonal Architecture

Repository implementations are **adapters** in hexagonal architecture:

```
┌─────────────────────────────────────┐
│         Domain Layer                │
│  ┌─────────────────────────────┐   │
│  │  UserRepository (interface) │   │  ← Port (defined in domain)
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
                 ↑
                 │ Implements
                 │
┌─────────────────────────────────────┐
│     Infrastructure Layer            │
│  ┌─────────────────────────────┐   │
│  │ TypeOrmUserRepository       │   │  ← Adapter (implements port)
│  │ (uses TypeORM)              │   │
│  └─────────────────────────────┘   │
│  ┌─────────────────────────────┐   │
│  │ UserEntity (database model) │   │  ← Database model
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
```

The domain layer defines the interface (port), and the infrastructure layer provides the implementation (adapter) using a specific ORM or database technology.

## Testing Repository Implementations

### Integration Tests

Test repository implementations with a real database:

```typescript
describe('TypeOrmUserRepository', () => {
  let repository: TypeOrmUserRepository;
  let connection: DataSource;
  
  beforeAll(async () => {
    connection = await createTestDatabase();
    repository = new TypeOrmUserRepository(
      connection.getRepository(UserEntity)
    );
  });
  
  afterAll(async () => {
    await connection.destroy();
  });
  
  it('should save and retrieve a user', async () => {
    const user = new User(
      new UserId('123'),
      new Email('test@example.com'),
      new UserName('Test User')
    );
    
    await repository.save(user);
    
    const retrieved = await repository.findById(user.id);
    expect(retrieved).toEqual(user);
  });
});
```

### Contract Tests

Ensure repository implementations satisfy the interface contract:

```python
class TestUserRepositoryContract:
    """Contract tests for UserRepository implementations."""
    
    @pytest.fixture
    def repository(self) -> UserRepository:
        """Override in subclasses to provide specific implementation."""
        raise NotImplementedError
    
    async def test_save_and_find_by_id(self, repository: UserRepository):
        """All implementations must support save and find_by_id."""
        user = User(
            user_id=UserId("123"),
            email=Email("test@example.com"),
            name=UserName("Test User")
        )
        
        saved = await repository.save(user)
        retrieved = await repository.find_by_id(saved.id)
        
        assert retrieved is not None
        assert retrieved.id == user.id
        assert retrieved.email == user.email

class TestSQLAlchemyUserRepository(TestUserRepositoryContract):
    @pytest.fixture
    def repository(self, db_session):
        return SQLAlchemyUserRepository(db_session)
```

## Common Mistakes

### 1. Exposing ORM Entities to Domain

❌ **Bad**: Returning ORM entities from repository

```typescript
interface UserRepository {
  findById(id: UserId): Promise<UserEntity>;  // ❌ ORM entity
}
```

✅ **Good**: Returning domain entities

```typescript
interface UserRepository {
  findById(id: UserId): Promise<User>;  // ✅ Domain entity
}
```

### 2. No Error Handling

❌ **Bad**: Letting database errors propagate

```python
async def save(self, user: User) -> User:
    model = self._to_model(user)
    self._session.add(model)
    await self._session.commit()  # ❌ Can throw SQLAlchemyError
    return self._to_entity(model)
```

✅ **Good**: Wrapping errors

```python
async def save(self, user: User) -> User:
    try:
        model = self._to_model(user)
        self._session.add(model)
        await self._session.commit()
        return self._to_entity(model)
    except SQLAlchemyError as e:
        await self._session.rollback()
        raise RepositoryException(f"Failed to save user: {str(e)}") from e
```

### 3. Business Logic in Repository

❌ **Bad**: Repository contains business logic

```kotlin
override fun activateUser(id: UserId): User {
    val user = findById(id) ?: throw UserNotFoundException()
    user.isActive = true  // ❌ Business logic in repository
    return save(user)
}
```

✅ **Good**: Business logic in entity/use case

```kotlin
// Repository only persists
override fun save(user: User): User {
    val jpaEntity = UserMapper.toJpaEntity(user)
    val saved = springDataRepository.save(jpaEntity)
    return UserMapper.toDomain(saved)
}

// Business logic in entity
class User {
    fun activate() {
        this.isActive = true
        this.addDomainEvent(UserActivated(this.id))
    }
}

// Use case orchestrates
class ActivateUserUseCase(private val repository: UserRepository) {
    fun execute(userId: UserId): User {
        val user = repository.findById(userId) ?: throw UserNotFoundException()
        user.activate()  // ✅ Business logic in entity
        return repository.save(user)
    }
}
```

### 4. Not Using Value Objects

❌ **Bad**: Using primitives in mapping

```go
func (r *GormUserRepository) toEntity(model *UserModel) (*entities.User, error) {
    return &entities.User{
        ID:    model.ID,  // ❌ Should be UserId value object
        Email: model.Email,  // ❌ Should be Email value object
    }, nil
}
```

✅ **Good**: Using value objects

```go
func (r *GormUserRepository) toEntity(model *UserModel) (*entities.User, error) {
    id, err := valueobjects.NewUserId(model.ID)
    if err != nil {
        return nil, err
    }
    
    email, err := valueobjects.NewEmail(model.Email)
    if err != nil {
        return nil, err
    }
    
    return entities.NewUser(id, email)
}
```

## Further Reading

- [Hexagonal Architecture](../../best-practices/architecture/hexagonal-architecture.md)
- [DDD Tactical Patterns](../../best-practices/architecture/ddd-tactical-patterns.md)
- [Repository Pattern](https://martinfowler.com/eaaCatalog/repository.html)
- [Domain Repository Interfaces](../domain/repository/README.md)
- [Testing Strategy](../../best-practices/testing/testing-strategy.md)

