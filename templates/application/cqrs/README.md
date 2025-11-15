# CQRS Command and Query Templates

## Overview

CQRS (Command Query Responsibility Segregation) is a pattern that separates read operations (queries) from write operations (commands). This separation allows for optimized data models, better scalability, and clearer code organization.

## CQRS Pattern

### Commands

Commands represent **write operations** that change the system's state:

- **Intent-based**: Named after user intentions (e.g., `CreateUser`, `UpdateOrder`, `DeleteProduct`)
- **Immutable**: Command objects are immutable data structures
- **Validated**: Commands are validated before execution
- **Event-emitting**: Successful commands emit domain events
- **No return value**: Commands typically return void or a simple acknowledgment (command ID)

### Queries

Queries represent **read operations** that retrieve data without side effects:

- **Read-only**: Never modify system state
- **Optimized**: Can use different data models optimized for reading
- **DTO-based**: Return DTOs, not domain entities
- **No domain events**: Queries don't emit events
- **Cacheable**: Query results can be cached

## Template Structure

### Command Templates

Each command template includes:

1. **Command Object**: Immutable data structure representing the command
2. **Command Handler**: Executes the command logic
3. **Validation**: Validates command data
4. **Domain Event Emission**: Emits events after successful execution
5. **Transaction Management**: Ensures atomicity

### Query Templates

Each query template includes:

1. **Query Object**: Immutable data structure representing the query
2. **Query Handler**: Executes the query logic
3. **DTO Mapping**: Maps data to output DTOs
4. **Read-only Operations**: No state modifications
5. **Optimization**: Can use read-optimized data models

## Available Templates

### Command Templates

- `command.kt` - Kotlin command template
- `command.php` - PHP command template
- `command.rs` - Rust command template
- `command.go` - Go command template
- `command.ts` - TypeScript command template
- `command.py` - Python command template
- `command.java` - Java command template
- `command.dart` - Dart command template

### Query Templates

- `query.kt` - Kotlin query template
- `query.php` - PHP query template
- `query.rs` - Rust query template
- `query.go` - Go query template
- `query.ts` - TypeScript query template
- `query.py` - Python query template
- `query.java` - Java query template
- `query.dart` - Dart query template

## Placeholders

### Command Placeholders

- `{{CommandName}}` - The name of the command (e.g., `CreateUser`, `UpdateOrder`)
- `{{commandName}}` - Camel case version (e.g., `createUser`, `updateOrder`)
- `{{command_name}}` - Snake case version (e.g., `create_user`, `update_order`)
- `{{EntityName}}` - The entity being operated on (e.g., `User`, `Order`)
- `{{entityName}}` - Camel case version (e.g., `user`, `order`)
- `{{Field1}}`, `{{Field2}}`, etc. - Command fields

### Query Placeholders

- `{{QueryName}}` - The name of the query (e.g., `GetUser`, `ListOrders`)
- `{{queryName}}` - Camel case version (e.g., `getUser`, `listOrders`)
- `{{query_name}}` - Snake case version (e.g., `get_user`, `list_orders`)
- `{{ResultType}}` - The result type (e.g., `UserDto`, `OrderListDto`)
- `{{Parameter1}}`, `{{Parameter2}}`, etc. - Query parameters

## Usage Instructions

### Commands

#### 1. Choose the Template

```bash
# For TypeScript
cp templates/application/cqrs/command.ts src/application/commands/create-user.command.ts

# For Python
cp templates/application/cqrs/command.py src/application/commands/create_user_command.py

# For Kotlin
cp templates/application/cqrs/command.kt src/main/kotlin/application/commands/CreateUserCommand.kt
```

#### 2. Replace Placeholders

**Example for CreateUser command:**

- `{{CommandName}}` → `CreateUser`
- `{{commandName}}` → `createUser`
- `{{EntityName}}` → `User`
- `{{Field1}}` → `email`
- `{{Field2}}` → `name`

#### 3. Implement Command Logic

```typescript
// Example: CreateUser command
export class CreateUserCommandHandler {
  async handle(command: CreateUserCommand): Promise<void> {
    // Validate command
    this.validate(command);

    // Create entity
    const user = new User(
      UserId.generate(),
      new Email(command.email),
      command.name
    );

    // Save entity
    await this.userRepository.save(user);

    // Publish events
    await this.publishEvents(user);
  }
}
```

### Queries

#### 1. Choose the Template

```bash
# For TypeScript
cp templates/application/cqrs/query.ts src/application/queries/get-user.query.ts

# For Python
cp templates/application/cqrs/query.py src/application/queries/get_user_query.py

# For Kotlin
cp templates/application/cqrs/query.kt src/main/kotlin/application/queries/GetUserQuery.kt
```

#### 2. Replace Placeholders

**Example for GetUser query:**

- `{{QueryName}}` → `GetUser`
- `{{queryName}}` → `getUser`
- `{{ResultType}}` → `UserDto`
- `{{Parameter1}}` → `userId`

#### 3. Implement Query Logic

```typescript
// Example: GetUser query
export class GetUserQueryHandler {
  async handle(query: GetUserQuery): Promise<UserDto> {
    // Fetch data (can use read-optimized model)
    const user = await this.userRepository.findById(query.userId);
    
    if (!user) {
      throw new NotFoundException(`User ${query.userId} not found`);
    }

    // Map to DTO
    return this.toDto(user);
  }
}
```

## Best Practices

### Commands

#### 1. Commands Should Be Intent-Based

```typescript
// ✅ Good: Intent-based command names
class CreateUserCommand { /* ... */ }
class UpdateUserEmailCommand { /* ... */ }
class DeactivateUserCommand { /* ... */ }

// ❌ Bad: CRUD-based names
class SaveUserCommand { /* ... */ }
class ModifyUserCommand { /* ... */ }
```

#### 2. Commands Should Be Immutable

```typescript
// ✅ Good: Immutable command
class CreateUserCommand {
  constructor(
    public readonly email: string,
    public readonly name: string
  ) {}
}

// ❌ Bad: Mutable command
class CreateUserCommand {
  public email: string;
  public name: string;
}
```

#### 3. Validate Commands Before Execution

```typescript
// ✅ Good: Validation in handler
class CreateUserCommandHandler {
  async handle(command: CreateUserCommand): Promise<void> {
    this.validate(command);
    // ... rest of logic
  }

  private validate(command: CreateUserCommand): void {
    if (!command.email) {
      throw new ValidationError('Email is required');
    }
  }
}

// ❌ Bad: No validation
class CreateUserCommandHandler {
  async handle(command: CreateUserCommand): Promise<void> {
    // Directly using command without validation
    const user = new User(command.email, command.name);
  }
}
```

#### 4. Emit Domain Events

```typescript
// ✅ Good: Emitting events
class CreateUserCommandHandler {
  async handle(command: CreateUserCommand): Promise<void> {
    const user = new User(/* ... */);
    await this.userRepository.save(user);
    
    // Emit events
    const events = user.getDomainEvents();
    for (const event of events) {
      await this.eventBus.publish(event);
    }
  }
}

// ❌ Bad: Not emitting events
class CreateUserCommandHandler {
  async handle(command: CreateUserCommand): Promise<void> {
    const user = new User(/* ... */);
    await this.userRepository.save(user);
    // Events are lost!
  }
}
```

### Queries

#### 1. Queries Should Be Read-Only

```typescript
// ✅ Good: Read-only query
class GetUserQueryHandler {
  async handle(query: GetUserQuery): Promise<UserDto> {
    const user = await this.userRepository.findById(query.userId);
    return this.toDto(user);
  }
}

// ❌ Bad: Query modifying state
class GetUserQueryHandler {
  async handle(query: GetUserQuery): Promise<UserDto> {
    const user = await this.userRepository.findById(query.userId);
    user.lastAccessedAt = new Date(); // Modifying state!
    await this.userRepository.save(user);
    return this.toDto(user);
  }
}
```

#### 2. Return DTOs, Not Domain Entities

```typescript
// ✅ Good: Returning DTO
class GetUserQueryHandler {
  async handle(query: GetUserQuery): Promise<UserDto> {
    const user = await this.userRepository.findById(query.userId);
    return {
      id: user.id.value,
      email: user.email.value,
      name: user.name
    };
  }
}

// ❌ Bad: Returning domain entity
class GetUserQueryHandler {
  async handle(query: GetUserQuery): Promise<User> {
    return await this.userRepository.findById(query.userId);
  }
}
```

#### 3. Optimize for Reading

```typescript
// ✅ Good: Using read-optimized model
class ListUsersQueryHandler {
  async handle(query: ListUsersQuery): Promise<UserListDto> {
    // Use read model or database view
    const users = await this.userReadModel.list(
      query.page,
      query.pageSize
    );
    return this.toDto(users);
  }
}

// ❌ Bad: Using write model for reading
class ListUsersQueryHandler {
  async handle(query: ListUsersQuery): Promise<UserListDto> {
    // Loading full domain entities for listing
    const users = await this.userRepository.findAll();
    return this.toDto(users);
  }
}
```

#### 4. Queries Can Be Cached

```typescript
// ✅ Good: Caching query results
class GetUserQueryHandler {
  async handle(query: GetUserQuery): Promise<UserDto> {
    // Check cache first
    const cached = await this.cache.get(`user:${query.userId}`);
    if (cached) {
      return cached;
    }

    // Fetch from database
    const user = await this.userRepository.findById(query.userId);
    const dto = this.toDto(user);

    // Cache result
    await this.cache.set(`user:${query.userId}`, dto, 300);

    return dto;
  }
}
```

## When to Use Commands vs Queries

### Use Commands When:

- Changing system state
- Creating, updating, or deleting entities
- Executing business logic
- Emitting domain events
- Requiring transactions

### Use Queries When:

- Reading data without side effects
- Displaying information to users
- Generating reports
- Searching or filtering data
- No state changes needed

## CQRS-Lite vs Full CQRS

### CQRS-Lite (Recommended for Most Projects)

- Same database for reads and writes
- Separate command and query models in code
- Simpler to implement and maintain
- Good for most applications

```
Commands → Domain Model → Database
Queries → Read Model (same DB) → DTOs
```

### Full CQRS (For Complex Systems)

- Separate databases for reads and writes
- Event sourcing for write side
- Eventual consistency
- More complex but highly scalable

```
Commands → Domain Model → Event Store
Events → Projections → Read Database
Queries → Read Database → DTOs
```

## Integration with Hexagonal Architecture

```
Interfaces Layer (Controllers)
    ↓ Dispatches
Application Layer (Commands/Queries) ← You are here
    ↓ Uses
Domain Layer (Entities, Value Objects)
    ↓ Persisted via
Infrastructure Layer (Repositories)
```

## Examples

### Simple Command

```typescript
// CreateUser command
export class CreateUserCommand {
  constructor(
    public readonly email: string,
    public readonly name: string
  ) {}
}

export class CreateUserCommandHandler {
  constructor(
    private readonly userRepository: UserRepository,
    private readonly eventBus: EventBus
  ) {}

  async handle(command: CreateUserCommand): Promise<void> {
    // Validate
    if (!command.email || !command.name) {
      throw new ValidationError('Email and name are required');
    }

    // Create entity
    const user = new User(
      UserId.generate(),
      new Email(command.email),
      command.name
    );

    // Save
    await this.userRepository.save(user);

    // Publish events
    const events = user.getDomainEvents();
    for (const event of events) {
      await this.eventBus.publish(event);
    }
    user.clearDomainEvents();
  }
}
```

### Simple Query

```typescript
// GetUser query
export class GetUserQuery {
  constructor(public readonly userId: string) {}
}

export class GetUserQueryHandler {
  constructor(private readonly userRepository: UserRepository) {}

  async handle(query: GetUserQuery): Promise<UserDto> {
    const user = await this.userRepository.findById(query.userId);
    
    if (!user) {
      throw new NotFoundException(`User ${query.userId} not found`);
    }

    return {
      id: user.id.value,
      email: user.email.value,
      name: user.name,
      createdAt: user.createdAt
    };
  }
}
```

### Complex Command with Transaction

```typescript
// PlaceOrder command
export class PlaceOrderCommand {
  constructor(
    public readonly customerId: string,
    public readonly items: OrderItemData[],
    public readonly discountCode?: string
  ) {}
}

export class PlaceOrderCommandHandler {
  constructor(
    private readonly orderRepository: OrderRepository,
    private readonly productRepository: ProductRepository,
    private readonly transactionManager: TransactionManager,
    private readonly eventBus: EventBus
  ) {}

  async handle(command: PlaceOrderCommand): Promise<void> {
    await this.transactionManager.runInTransaction(async () => {
      // Create order
      const order = new Order(OrderId.generate(), command.customerId);

      // Add items
      for (const item of command.items) {
        const product = await this.productRepository.findById(item.productId);
        if (!product) {
          throw new NotFoundError(`Product ${item.productId} not found`);
        }
        order.addItem(product, item.quantity);
      }

      // Apply discount
      if (command.discountCode) {
        order.applyDiscount(command.discountCode);
      }

      // Submit order
      order.submit();

      // Save
      await this.orderRepository.save(order);

      // Publish events
      const events = order.getDomainEvents();
      for (const event of events) {
        await this.eventBus.publish(event);
      }
      order.clearDomainEvents();
    });
  }
}
```

### Complex Query with Pagination

```typescript
// ListOrders query
export class ListOrdersQuery {
  constructor(
    public readonly customerId?: string,
    public readonly status?: OrderStatus,
    public readonly page: number = 1,
    public readonly pageSize: number = 20
  ) {}
}

export class ListOrdersQueryHandler {
  constructor(private readonly orderReadModel: OrderReadModel) {}

  async handle(query: ListOrdersQuery): Promise<OrderListDto> {
    // Use read model for optimized querying
    const result = await this.orderReadModel.list({
      customerId: query.customerId,
      status: query.status,
      page: query.page,
      pageSize: query.pageSize
    });

    return {
      orders: result.items.map(order => ({
        id: order.id,
        customerId: order.customerId,
        totalAmount: order.totalAmount,
        status: order.status,
        createdAt: order.createdAt
      })),
      totalCount: result.totalCount,
      page: query.page,
      pageSize: query.pageSize
    };
  }
}
```

## Common Mistakes

### 1. Returning Data from Commands

❌ **Bad**: Command returning data

```typescript
class CreateUserCommandHandler {
  async handle(command: CreateUserCommand): Promise<User> {
    const user = new User(/* ... */);
    await this.userRepository.save(user);
    return user; // Commands shouldn't return data!
  }
}
```

✅ **Good**: Command returns void, use query to get data

```typescript
class CreateUserCommandHandler {
  async handle(command: CreateUserCommand): Promise<void> {
    const user = new User(/* ... */);
    await this.userRepository.save(user);
  }
}

// Separate query to get user data
class GetUserQueryHandler {
  async handle(query: GetUserQuery): Promise<UserDto> {
    // ... query logic
  }
}
```

### 2. Queries Modifying State

❌ **Bad**: Query with side effects

```typescript
class GetUserQueryHandler {
  async handle(query: GetUserQuery): Promise<UserDto> {
    const user = await this.userRepository.findById(query.userId);
    user.incrementViewCount(); // Side effect!
    await this.userRepository.save(user);
    return this.toDto(user);
  }
}
```

✅ **Good**: Query is read-only

```typescript
class GetUserQueryHandler {
  async handle(query: GetUserQuery): Promise<UserDto> {
    const user = await this.userRepository.findById(query.userId);
    return this.toDto(user); // No side effects
  }
}
```

### 3. Not Validating Commands

❌ **Bad**: No validation

```typescript
class CreateUserCommandHandler {
  async handle(command: CreateUserCommand): Promise<void> {
    const user = new User(command.email, command.name);
    await this.userRepository.save(user);
  }
}
```

✅ **Good**: Validate before execution

```typescript
class CreateUserCommandHandler {
  async handle(command: CreateUserCommand): Promise<void> {
    this.validate(command);
    const user = new User(command.email, command.name);
    await this.userRepository.save(user);
  }

  private validate(command: CreateUserCommand): void {
    if (!command.email) throw new ValidationError('Email required');
    if (!command.name) throw new ValidationError('Name required');
  }
}
```

## Further Reading

- [CQRS and Event-Driven Architecture](../../best-practices/architecture/cqrs-event-driven.md)
- [Hexagonal Architecture](../../best-practices/architecture/hexagonal-architecture.md)
- [DDD Tactical Patterns](../../best-practices/architecture/ddd-tactical-patterns.md)
- [Testing Strategy](../../best-practices/testing/testing-strategy.md)
