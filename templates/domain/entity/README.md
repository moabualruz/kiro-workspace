# Entity Templates

## Overview

Entities are domain objects with a unique identity that persists over time. Unlike value objects, two entities with the same attributes are still considered different if they have different identities.

## Entity Pattern

An entity in Domain-Driven Design (DDD) has the following characteristics:

- **Unique Identity**: Each entity has a unique identifier (ID) that distinguishes it from other entities
- **Mutable State**: Entities can change their attributes over time while maintaining their identity
- **Business Logic**: Entities encapsulate business rules and domain logic
- **Domain Events**: Entities can emit domain events when significant state changes occur
- **Validation**: Entities enforce invariants and validation rules
- **Equality by Identity**: Two entities are equal if they have the same ID, regardless of their attributes

## Template Structure

Each entity template includes:

1. **Unique Identifier**: A strongly-typed ID (often a value object)
2. **Value Objects as Properties**: Use value objects for complex attributes
3. **Business Logic Methods**: Methods that implement domain rules
4. **Domain Event Emission**: Emit events for significant state changes
5. **Validation Rules**: Enforce invariants in constructors and methods
6. **Equality Comparison**: Compare entities by their ID

## Available Templates

- `entity.kt` - Kotlin entity template
- `entity.php` - PHP entity template
- `entity.rs` - Rust entity template
- `entity.go` - Go entity template
- `entity.ts` - TypeScript entity template
- `entity.py` - Python entity template
- `entity.java` - Java entity template
- `entity.dart` - Dart entity template

## Placeholders

Each template uses the following placeholders that should be replaced:

- `{{EntityName}}` - The name of the entity (e.g., `User`, `Order`, `Product`)
- `{{entityName}}` - Camel case version (e.g., `user`, `order`, `product`)
- `{{entity_name}}` - Snake case version (e.g., `user`, `order`, `product`)
- `{{ENTITY_NAME}}` - Upper case version (e.g., `USER`, `ORDER`, `PRODUCT`)
- `{{IdType}}` - The type of the ID (e.g., `UserId`, `OrderId`, `ProductId`)
- `{{Property1}}`, `{{Property2}}`, etc. - Additional properties
- `{{property1Type}}`, `{{property2Type}}`, etc. - Types of additional properties

## Usage Instructions

### 1. Choose the Template

Select the template for your target language:

```bash
# For TypeScript
cp templates/domain/entity/entity.ts src/domain/entities/user.ts

# For Python
cp templates/domain/entity/entity.py src/domain/entities/user.py

# For Kotlin
cp templates/domain/entity/entity.kt src/main/kotlin/domain/entities/User.kt
```

### 2. Replace Placeholders

Replace all placeholders with your specific entity details:

**Example for a User entity:**

- `{{EntityName}}` → `User`
- `{{entityName}}` → `user`
- `{{entity_name}}` → `user`
- `{{IdType}}` → `UserId`
- `{{Property1}}` → `email`
- `{{property1Type}}` → `Email` (value object)
- `{{Property2}}` → `name`
- `{{property2Type}}` → `string`

### 3. Implement Business Logic

Add your specific business logic methods:

```typescript
// Example: User entity business logic
class User {
  changeEmail(newEmail: Email): void {
    if (!this.isActive) {
      throw new Error('Cannot change email for inactive user');
    }
    this.email = newEmail;
    this.addDomainEvent(new UserEmailChanged(this.id, newEmail));
  }

  deactivate(): void {
    if (!this.isActive) {
      throw new Error('User is already inactive');
    }
    this.isActive = false;
    this.addDomainEvent(new UserDeactivated(this.id));
  }
}
```

### 4. Add Validation Rules

Implement validation in constructors and methods:

```typescript
// Example: Validation in constructor
constructor(id: UserId, email: Email, name: string) {
  if (!name || name.trim().length === 0) {
    throw new Error('Name cannot be empty');
  }
  if (name.length > 100) {
    throw new Error('Name cannot exceed 100 characters');
  }
  this.id = id;
  this.email = email;
  this.name = name;
}
```

### 5. Emit Domain Events

Emit events for significant state changes:

```typescript
// Example: Domain event emission
changePassword(newPassword: Password): void {
  this.password = newPassword;
  this.addDomainEvent(new UserPasswordChanged(this.id, new Date()));
}
```

## Best Practices

### 1. Keep Entities Focused

Entities should focus on their core domain logic. Avoid:

- Infrastructure concerns (database, HTTP, etc.)
- Application logic (orchestration, use cases)
- Presentation logic (formatting, UI concerns)

### 2. Use Value Objects

Use value objects for complex attributes:

```typescript
// ✅ Good: Using value objects
class User {
  constructor(
    public id: UserId,
    public email: Email,
    public address: Address
  ) {}
}

// ❌ Bad: Using primitives
class User {
  constructor(
    public id: string,
    public email: string,
    public street: string,
    public city: string,
    public zipCode: string
  ) {}
}
```

### 3. Protect Invariants

Ensure entities are always in a valid state:

```typescript
// ✅ Good: Protecting invariants
class Order {
  addItem(item: OrderItem): void {
    if (this.status === OrderStatus.Shipped) {
      throw new Error('Cannot add items to shipped order');
    }
    this.items.push(item);
  }
}

// ❌ Bad: Allowing invalid state
class Order {
  items: OrderItem[] = [];
  // Anyone can modify items directly, breaking invariants
}
```

### 4. Emit Domain Events

Emit events for significant state changes that other parts of the system need to know about:

```typescript
class Order {
  ship(): void {
    if (this.status !== OrderStatus.Paid) {
      throw new Error('Can only ship paid orders');
    }
    this.status = OrderStatus.Shipped;
    this.shippedAt = new Date();
    this.addDomainEvent(new OrderShipped(this.id, this.shippedAt));
  }
}
```

### 5. Equality by Identity

Compare entities by their ID, not by their attributes:

```typescript
// ✅ Good: Equality by ID
class User {
  equals(other: User): boolean {
    return this.id.equals(other.id);
  }
}

// ❌ Bad: Equality by attributes
class User {
  equals(other: User): boolean {
    return this.email === other.email && this.name === other.name;
  }
}
```

## Examples

### Simple Entity

```typescript
// User entity with basic properties
class User {
  constructor(
    public readonly id: UserId,
    public email: Email,
    public name: string,
    public isActive: boolean = true
  ) {
    this.validate();
  }

  private validate(): void {
    if (!this.name || this.name.trim().length === 0) {
      throw new Error('Name is required');
    }
  }

  equals(other: User): boolean {
    return this.id.equals(other.id);
  }
}
```

### Entity with Business Logic

```typescript
// Order entity with business rules
class Order {
  private items: OrderItem[] = [];
  private status: OrderStatus = OrderStatus.Draft;
  private domainEvents: DomainEvent[] = [];

  constructor(public readonly id: OrderId, public customerId: CustomerId) {}

  addItem(product: Product, quantity: number): void {
    if (this.status !== OrderStatus.Draft) {
      throw new Error('Can only add items to draft orders');
    }
    const item = new OrderItem(product, quantity);
    this.items.push(item);
    this.addDomainEvent(new OrderItemAdded(this.id, item));
  }

  submit(): void {
    if (this.items.length === 0) {
      throw new Error('Cannot submit empty order');
    }
    if (this.status !== OrderStatus.Draft) {
      throw new Error('Can only submit draft orders');
    }
    this.status = OrderStatus.Submitted;
    this.addDomainEvent(new OrderSubmitted(this.id, new Date()));
  }

  getTotalAmount(): Money {
    return this.items.reduce(
      (total, item) => total.add(item.getSubtotal()),
      Money.zero()
    );
  }

  private addDomainEvent(event: DomainEvent): void {
    this.domainEvents.push(event);
  }

  getDomainEvents(): DomainEvent[] {
    return [...this.domainEvents];
  }

  clearDomainEvents(): void {
    this.domainEvents = [];
  }
}
```

## Integration with Hexagonal Architecture

Entities belong in the **Domain Layer** and should:

- Have no dependencies on infrastructure
- Have no dependencies on application layer
- Be used by application layer (use cases)
- Be persisted through repository interfaces (ports)

```
Domain Layer (Entities live here)
    ↑
    | Used by
    |
Application Layer (Use Cases)
    ↑
    | Orchestrates
    |
Infrastructure Layer (Repositories implement persistence)
```

## Common Mistakes

### 1. Anemic Domain Model

❌ **Bad**: Entity with only getters/setters, no business logic

```typescript
class User {
  constructor(public id: string, public email: string, public name: string) {}
  
  // Just getters and setters, no business logic
  setEmail(email: string) { this.email = email; }
  setName(name: string) { this.name = name; }
}
```

✅ **Good**: Entity with business logic

```typescript
class User {
  changeEmail(newEmail: Email): void {
    if (!this.isActive) {
      throw new Error('Cannot change email for inactive user');
    }
    this.email = newEmail;
    this.addDomainEvent(new UserEmailChanged(this.id, newEmail));
  }
}
```

### 2. Infrastructure Leakage

❌ **Bad**: Entity depends on infrastructure

```typescript
class User {
  async save(): Promise<void> {
    await database.save(this); // Infrastructure concern!
  }
}
```

✅ **Good**: Repository handles persistence

```typescript
// In application layer
class CreateUserUseCase {
  constructor(private userRepository: UserRepository) {}
  
  async execute(data: CreateUserData): Promise<User> {
    const user = new User(data.id, data.email, data.name);
    await this.userRepository.save(user);
    return user;
  }
}
```

### 3. Public Setters

❌ **Bad**: Public setters bypass business logic

```typescript
class Order {
  public status: OrderStatus; // Can be changed directly!
}

// Somewhere else
order.status = OrderStatus.Shipped; // Bypasses validation!
```

✅ **Good**: Business methods enforce rules

```typescript
class Order {
  private status: OrderStatus;
  
  ship(): void {
    if (this.status !== OrderStatus.Paid) {
      throw new Error('Can only ship paid orders');
    }
    this.status = OrderStatus.Shipped;
    this.addDomainEvent(new OrderShipped(this.id));
  }
}
```

## Further Reading

- [Domain-Driven Design by Eric Evans](https://www.domainlanguage.com/ddd/)
- [Implementing Domain-Driven Design by Vaughn Vernon](https://vaughnvernon.com/)
- [Hexagonal Architecture](../../best-practices/architecture/hexagonal-architecture.md)
- [DDD Tactical Patterns](../../best-practices/architecture/ddd-tactical-patterns.md)
