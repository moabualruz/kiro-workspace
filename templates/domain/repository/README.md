# Repository Interface Templates

## Overview

Repository interfaces define the contract for persisting and retrieving domain entities. They act as a collection-like interface for accessing domain objects, abstracting away the details of data storage.

## Repository Pattern

A repository in Domain-Driven Design (DDD) has the following characteristics:

- **Collection-Like Interface**: Repositories provide methods similar to collections (add, remove, find)
- **Domain-Focused**: Repositories work with domain entities, not database records
- **Port in Hexagonal Architecture**: Repository interfaces are ports that infrastructure adapters implement
- **Persistence Ignorance**: Domain layer doesn't know about database details
- **Query Methods**: Repositories provide methods for finding entities based on criteria

## Template Structure

Each repository interface template includes:

1. **CRUD Operations**: Basic create, read, update, delete operations
2. **Find Methods**: Methods for querying entities by various criteria
3. **Specification Support**: Optional support for complex queries using the specification pattern
4. **Collection Methods**: Methods like `findAll`, `count`, `exists`
5. **Return Types**: Appropriate return types (entity, list, optional, etc.)

## Available Templates

- `repository.kt` - Kotlin repository interface template
- `repository.php` - PHP repository interface template
- `repository.rs` - Rust repository interface template (trait)
- `repository.go` - Go repository interface template
- `repository.ts` - TypeScript repository interface template
- `repository.py` - Python repository interface template (abstract base class)
- `repository.java` - Java repository interface template
- `repository.dart` - Dart repository interface template (abstract class)

## Placeholders

Each template uses the following placeholders that should be replaced:

- `{{EntityName}}` - The name of the entity (e.g., `User`, `Order`, `Product`)
- `{{entityName}}` - Camel case version (e.g., `user`, `order`, `product`)
- `{{entity_name}}` - Snake case version (e.g., `user`, `order`, `product`)
- `{{IdType}}` - The type of the entity ID (e.g., `UserId`, `OrderId`, `ProductId`)
- `{{Property1}}`, `{{Property2}}`, etc. - Properties to query by

## Usage Instructions

### 1. Choose the Template

Select the template for your target language:

```bash
# For TypeScript
cp templates/domain/repository/repository.ts src/domain/repositories/user-repository.ts

# For Python
cp templates/domain/repository/repository.py src/domain/repositories/user_repository.py

# For Kotlin
cp templates/domain/repository/repository.kt src/main/kotlin/domain/repositories/UserRepository.kt
```

### 2. Replace Placeholders

Replace all placeholders with your specific repository details:

**Example for a User repository:**

- `{{EntityName}}` → `User`
- `{{entityName}}` → `user`
- `{{IdType}}` → `UserId`
- `{{Property1}}` → `email`
- `{{property1Type}}` → `Email`

### 3. Add Custom Query Methods

Add domain-specific query methods:

```typescript
// Example: Custom query methods for User repository
interface UserRepository {
  // Standard CRUD
  save(user: User): Promise<void>;
  findById(id: UserId): Promise<User | null>;
  delete(id: UserId): Promise<void>;
  
  // Custom queries
  findByEmail(email: Email): Promise<User | null>;
  findActiveUsers(): Promise<User[]>;
  findByRole(role: UserRole): Promise<User[]>;
  searchByName(name: string): Promise<User[]>;
}
```

### 4. Implement in Infrastructure Layer

Create the concrete implementation in the infrastructure layer:

```typescript
// Infrastructure layer implementation
class PostgresUserRepository implements UserRepository {
  constructor(private db: Database) {}
  
  async save(user: User): Promise<void> {
    // Database-specific implementation
    await this.db.query('INSERT INTO users ...');
  }
  
  async findById(id: UserId): Promise<User | null> {
    // Database-specific implementation
    const row = await this.db.query('SELECT * FROM users WHERE id = $1', [id]);
    return row ? this.mapToEntity(row) : null;
  }
}
```

## Best Practices

### 1. Keep Repositories Focused

Each repository should manage a single aggregate root:

```typescript
// ✅ Good: One repository per aggregate
interface UserRepository {
  save(user: User): Promise<void>;
  findById(id: UserId): Promise<User | null>;
}

interface OrderRepository {
  save(order: Order): Promise<void>;
  findById(id: OrderId): Promise<Order | null>;
}

// ❌ Bad: Generic repository for everything
interface GenericRepository<T> {
  save(entity: T): Promise<void>;
  findById(id: string): Promise<T | null>;
}
```

### 2. Use Domain Types

Repository methods should use domain types, not primitives:

```typescript
// ✅ Good: Using domain types
interface UserRepository {
  findById(id: UserId): Promise<User | null>;
  findByEmail(email: Email): Promise<User | null>;
}

// ❌ Bad: Using primitives
interface UserRepository {
  findById(id: string): Promise<User | null>;
  findByEmail(email: string): Promise<User | null>;
}
```

### 3. Return Domain Entities

Repositories should return domain entities, not DTOs or database records:

```typescript
// ✅ Good: Returning domain entity
interface UserRepository {
  findById(id: UserId): Promise<User | null>;
}

// ❌ Bad: Returning database record
interface UserRepository {
  findById(id: string): Promise<UserRecord | null>;
}
```

### 4. Define in Domain Layer

Repository interfaces belong in the domain layer:

```
src/
  domain/
    entities/
      User.ts
    repositories/
      UserRepository.ts  ← Interface defined here
  infrastructure/
    persistence/
      PostgresUserRepository.ts  ← Implementation here
```

### 5. Use Specification Pattern for Complex Queries

For complex queries, use the specification pattern:

```typescript
interface Specification<T> {
  isSatisfiedBy(entity: T): boolean;
}

interface UserRepository {
  findBySpecification(spec: Specification<User>): Promise<User[]>;
}

// Usage
class ActiveUserSpecification implements Specification<User> {
  isSatisfiedBy(user: User): boolean {
    return user.isActive;
  }
}
```

## Examples

### Simple Repository

```typescript
// User repository with basic CRUD
interface UserRepository {
  save(user: User): Promise<void>;
  findById(id: UserId): Promise<User | null>;
  findAll(): Promise<User[]>;
  delete(id: UserId): Promise<void>;
  exists(id: UserId): Promise<boolean>;
}
```

### Repository with Custom Queries

```typescript
// Order repository with domain-specific queries
interface OrderRepository {
  // CRUD operations
  save(order: Order): Promise<void>;
  findById(id: OrderId): Promise<Order | null>;
  delete(id: OrderId): Promise<void>;
  
  // Custom queries
  findByCustomerId(customerId: CustomerId): Promise<Order[]>;
  findPendingOrders(): Promise<Order[]>;
  findOrdersInDateRange(start: Date, end: Date): Promise<Order[]>;
  findOrdersByStatus(status: OrderStatus): Promise<Order[]>;
  
  // Aggregations
  countByStatus(status: OrderStatus): Promise<number>;
  getTotalRevenue(start: Date, end: Date): Promise<Money>;
}
```

### Repository with Specification Pattern

```typescript
// Product repository with specification support
interface ProductRepository {
  save(product: Product): Promise<void>;
  findById(id: ProductId): Promise<Product | null>;
  findAll(): Promise<Product[]>;
  delete(id: ProductId): Promise<void>;
  
  // Specification pattern
  findBySpecification(spec: Specification<Product>): Promise<Product[]>;
  countBySpecification(spec: Specification<Product>): Promise<number>;
}

// Specifications
class InStockSpecification implements Specification<Product> {
  isSatisfiedBy(product: Product): boolean {
    return product.stockQuantity > 0;
  }
}

class PriceRangeSpecification implements Specification<Product> {
  constructor(private min: Money, private max: Money) {}
  
  isSatisfiedBy(product: Product): boolean {
    return product.price.isGreaterThanOrEqual(this.min) &&
           product.price.isLessThanOrEqual(this.max);
  }
}
```

## Integration with Hexagonal Architecture

Repository interfaces are **ports** in hexagonal architecture:

```
┌─────────────────────────────────────┐
│         Domain Layer                │
│  ┌─────────────────────────────┐   │
│  │  UserRepository (interface) │   │  ← Port
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
                 ↑
                 │ Implements
                 │
┌─────────────────────────────────────┐
│     Infrastructure Layer            │
│  ┌─────────────────────────────┐   │
│  │ PostgresUserRepository      │   │  ← Adapter
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
```

The domain layer defines the interface (port), and the infrastructure layer provides the implementation (adapter).

## Common Mistakes

### 1. Exposing Infrastructure Details

❌ **Bad**: Repository interface exposes database details

```typescript
interface UserRepository {
  executeQuery(sql: string): Promise<any>;
  getConnection(): DatabaseConnection;
}
```

✅ **Good**: Repository interface is domain-focused

```typescript
interface UserRepository {
  findById(id: UserId): Promise<User | null>;
  findByEmail(email: Email): Promise<User | null>;
}
```

### 2. Generic Repositories

❌ **Bad**: One generic repository for all entities

```typescript
interface Repository<T, ID> {
  save(entity: T): Promise<void>;
  findById(id: ID): Promise<T | null>;
}
```

✅ **Good**: Specific repository per aggregate

```typescript
interface UserRepository {
  save(user: User): Promise<void>;
  findById(id: UserId): Promise<User | null>;
  findByEmail(email: Email): Promise<User | null>;
}
```

### 3. Returning DTOs

❌ **Bad**: Repository returns DTOs

```typescript
interface UserRepository {
  findById(id: string): Promise<UserDTO | null>;
}
```

✅ **Good**: Repository returns domain entities

```typescript
interface UserRepository {
  findById(id: UserId): Promise<User | null>;
}
```

### 4. Business Logic in Repository

❌ **Bad**: Repository contains business logic

```typescript
interface UserRepository {
  activateUser(id: UserId): Promise<void>;
  deactivateUser(id: UserId): Promise<void>;
}
```

✅ **Good**: Business logic in entity, repository only persists

```typescript
interface UserRepository {
  save(user: User): Promise<void>;
  findById(id: UserId): Promise<User | null>;
}

// Business logic in entity
class User {
  activate(): void {
    this.isActive = true;
    this.addDomainEvent(new UserActivated(this.id));
  }
}

// Usage in application layer
const user = await userRepository.findById(userId);
user.activate();
await userRepository.save(user);
```

## Repository vs DAO

**Repository** (Domain-Driven Design):

- Works with domain entities
- Collection-like interface
- Domain-focused methods
- Part of domain layer

**DAO** (Data Access Object):

- Works with database records
- CRUD-focused
- Database-focused methods
- Part of infrastructure layer

Use repositories in DDD projects, not DAOs.

## Further Reading

- [Domain-Driven Design by Eric Evans](https://www.domainlanguage.com/ddd/)
- [Implementing Domain-Driven Design by Vaughn Vernon](https://vaughnvernon.com/)
- [Repository Pattern](https://martinfowler.com/eaaCatalog/repository.html)
- [Hexagonal Architecture](../../best-practices/architecture/hexagonal-architecture.md)
- [DDD Tactical Patterns](../../best-practices/architecture/ddd-tactical-patterns.md)
