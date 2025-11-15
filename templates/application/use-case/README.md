# Use Case Templates

## Overview

Use cases (also called application services or interactors) represent the application's business logic orchestration. They coordinate domain entities, value objects, and repositories to fulfill specific user intentions or system operations.

## Use Case Pattern

A use case in hexagonal architecture has the following characteristics:

- **Single Responsibility**: Each use case handles one specific business operation
- **Orchestration Logic**: Coordinates domain objects and repositories
- **Transaction Management**: Manages transaction boundaries
- **Input/Output DTOs**: Uses DTOs for data transfer across boundaries
- **Error Handling**: Handles and translates domain errors to application errors
- **Domain Event Publishing**: Publishes domain events after successful operations
- **No Business Logic**: Business rules belong in domain entities, not use cases

## Template Structure

Each use case template includes:

1. **Input DTO**: Data structure for use case input
2. **Output DTO**: Data structure for use case output
3. **Execute Method**: Main method that orchestrates the operation
4. **Repository Dependencies**: Injected repository interfaces
5. **Domain Service Dependencies**: Injected domain services (if needed)
6. **Transaction Management**: Ensures atomicity of operations
7. **Error Handling**: Catches and handles domain exceptions
8. **Domain Event Publishing**: Publishes events after successful operations

## Available Templates

- `use-case.kt` - Kotlin use case template
- `use-case.php` - PHP use case template
- `use-case.rs` - Rust use case template
- `use-case.go` - Go use case template
- `use-case.ts` - TypeScript use case template
- `use-case.py` - Python use case template
- `use-case.java` - Java use case template
- `use-case.dart` - Dart use case template

## Placeholders

Each template uses the following placeholders that should be replaced:

- `{{UseCaseName}}` - The name of the use case (e.g., `CreateUser`, `UpdateOrder`, `DeleteProduct`)
- `{{useCaseName}}` - Camel case version (e.g., `createUser`, `updateOrder`, `deleteProduct`)
- `{{use_case_name}}` - Snake case version (e.g., `create_user`, `update_order`, `delete_product`)
- `{{EntityName}}` - The primary entity being operated on (e.g., `User`, `Order`, `Product`)
- `{{entityName}}` - Camel case version (e.g., `user`, `order`, `product`)
- `{{RepositoryName}}` - The repository interface name (e.g., `UserRepository`, `OrderRepository`)
- `{{repositoryName}}` - Camel case version (e.g., `userRepository`, `orderRepository`)
- `{{InputField1}}`, `{{InputField2}}`, etc. - Input DTO fields
- `{{OutputField1}}`, `{{OutputField2}}`, etc. - Output DTO fields

## Usage Instructions

### 1. Choose the Template

Select the template for your target language:

```bash
# For TypeScript
cp templates/application/use-case/use-case.ts src/application/use-cases/create-user.use-case.ts

# For Python
cp templates/application/use-case/use-case.py src/application/use_cases/create_user.py

# For Kotlin
cp templates/application/use-case/use-case.kt src/main/kotlin/application/usecases/CreateUserUseCase.kt
```

### 2. Replace Placeholders

Replace all placeholders with your specific use case details:

**Example for a CreateUser use case:**

- `{{UseCaseName}}` → `CreateUser`
- `{{useCaseName}}` → `createUser`
- `{{EntityName}}` → `User`
- `{{entityName}}` → `user`
- `{{RepositoryName}}` → `UserRepository`
- `{{repositoryName}}` → `userRepository`
- `{{InputField1}}` → `email`
- `{{InputField2}}` → `name`
- `{{OutputField1}}` → `id`
- `{{OutputField2}}` → `email`

### 3. Implement Orchestration Logic

Add your specific orchestration logic:

```typescript
// Example: CreateUser use case
async execute(input: CreateUserInput): Promise<CreateUserOutput> {
  // 1. Validate input (basic validation, domain validation in entity)
  if (!input.email || !input.name) {
    throw new ValidationError('Email and name are required');
  }

  // 2. Check business rules (using domain service if needed)
  const existingUser = await this.userRepository.findByEmail(input.email);
  if (existingUser) {
    throw new ConflictError('User with this email already exists');
  }

  // 3. Create domain entity
  const user = new User(
    UserId.generate(),
    new Email(input.email),
    input.name
  );

  // 4. Persist entity
  await this.userRepository.save(user);

  // 5. Publish domain events
  const events = user.getDomainEvents();
  for (const event of events) {
    await this.eventPublisher.publish(event);
  }
  user.clearDomainEvents();

  // 6. Return output DTO
  return {
    id: user.id.value,
    email: user.email.value,
    name: user.name,
    createdAt: user.createdAt
  };
}
```

### 4. Add Transaction Management

Wrap operations in transactions when needed:

```typescript
// Example: Transaction management
async execute(input: CreateOrderInput): Promise<CreateOrderOutput> {
  return await this.transactionManager.runInTransaction(async () => {
    // Create order
    const order = new Order(OrderId.generate(), input.customerId);
    
    // Add items
    for (const item of input.items) {
      const product = await this.productRepository.findById(item.productId);
      if (!product) {
        throw new NotFoundError(`Product ${item.productId} not found`);
      }
      order.addItem(product, item.quantity);
    }
    
    // Save order
    await this.orderRepository.save(order);
    
    // Publish events
    await this.publishDomainEvents(order);
    
    return this.toOutput(order);
  });
}
```

### 5. Handle Errors

Catch and translate domain errors:

```typescript
// Example: Error handling
async execute(input: UpdateUserInput): Promise<UpdateUserOutput> {
  try {
    const user = await this.userRepository.findById(input.userId);
    if (!user) {
      throw new NotFoundError(`User ${input.userId} not found`);
    }

    user.updateEmail(new Email(input.email));
    await this.userRepository.save(user);
    
    return this.toOutput(user);
  } catch (error) {
    if (error instanceof DomainError) {
      throw new ApplicationError(error.message);
    }
    throw error;
  }
}
```

## Best Practices

### 1. Keep Use Cases Thin

Use cases should orchestrate, not implement business logic:

```typescript
// ✅ Good: Orchestration only
class CreateOrderUseCase {
  async execute(input: CreateOrderInput): Promise<CreateOrderOutput> {
    const order = new Order(OrderId.generate(), input.customerId);
    order.addItems(input.items); // Business logic in entity
    await this.orderRepository.save(order);
    return this.toOutput(order);
  }
}

// ❌ Bad: Business logic in use case
class CreateOrderUseCase {
  async execute(input: CreateOrderInput): Promise<CreateOrderOutput> {
    const order = new Order(OrderId.generate(), input.customerId);
    
    // Business logic should be in entity!
    let total = 0;
    for (const item of input.items) {
      if (item.quantity <= 0) {
        throw new Error('Invalid quantity');
      }
      total += item.price * item.quantity;
    }
    order.total = total;
    
    await this.orderRepository.save(order);
    return this.toOutput(order);
  }
}
```

### 2. Use DTOs for Input/Output

Don't expose domain entities directly:

```typescript
// ✅ Good: Using DTOs
interface CreateUserInput {
  email: string;
  name: string;
}

interface CreateUserOutput {
  id: string;
  email: string;
  name: string;
  createdAt: Date;
}

class CreateUserUseCase {
  async execute(input: CreateUserInput): Promise<CreateUserOutput> {
    const user = new User(/* ... */);
    await this.userRepository.save(user);
    return {
      id: user.id.value,
      email: user.email.value,
      name: user.name,
      createdAt: user.createdAt
    };
  }
}

// ❌ Bad: Exposing domain entities
class CreateUserUseCase {
  async execute(email: string, name: string): Promise<User> {
    const user = new User(/* ... */);
    await this.userRepository.save(user);
    return user; // Exposing domain entity!
  }
}
```

### 3. Manage Transactions

Use transactions for operations that modify multiple entities:

```typescript
// ✅ Good: Transaction management
class TransferMoneyUseCase {
  async execute(input: TransferMoneyInput): Promise<void> {
    await this.transactionManager.runInTransaction(async () => {
      const fromAccount = await this.accountRepository.findById(input.fromAccountId);
      const toAccount = await this.accountRepository.findById(input.toAccountId);
      
      fromAccount.withdraw(input.amount);
      toAccount.deposit(input.amount);
      
      await this.accountRepository.save(fromAccount);
      await this.accountRepository.save(toAccount);
    });
  }
}

// ❌ Bad: No transaction management
class TransferMoneyUseCase {
  async execute(input: TransferMoneyInput): Promise<void> {
    const fromAccount = await this.accountRepository.findById(input.fromAccountId);
    fromAccount.withdraw(input.amount);
    await this.accountRepository.save(fromAccount);
    
    // If this fails, money is lost!
    const toAccount = await this.accountRepository.findById(input.toAccountId);
    toAccount.deposit(input.amount);
    await this.accountRepository.save(toAccount);
  }
}
```

### 4. Publish Domain Events

Publish events after successful operations:

```typescript
// ✅ Good: Publishing domain events
class CreateUserUseCase {
  async execute(input: CreateUserInput): Promise<CreateUserOutput> {
    const user = new User(/* ... */);
    await this.userRepository.save(user);
    
    // Publish events
    const events = user.getDomainEvents();
    for (const event of events) {
      await this.eventPublisher.publish(event);
    }
    user.clearDomainEvents();
    
    return this.toOutput(user);
  }
}

// ❌ Bad: Not publishing events
class CreateUserUseCase {
  async execute(input: CreateUserInput): Promise<CreateUserOutput> {
    const user = new User(/* ... */);
    await this.userRepository.save(user);
    // Events are lost!
    return this.toOutput(user);
  }
}
```

### 5. Single Responsibility

Each use case should do one thing:

```typescript
// ✅ Good: Single responsibility
class CreateUserUseCase { /* ... */ }
class UpdateUserUseCase { /* ... */ }
class DeleteUserUseCase { /* ... */ }

// ❌ Bad: Multiple responsibilities
class UserUseCase {
  async createUser(input: CreateUserInput): Promise<User> { /* ... */ }
  async updateUser(input: UpdateUserInput): Promise<User> { /* ... */ }
  async deleteUser(userId: string): Promise<void> { /* ... */ }
}
```

## Application Layer Responsibilities

Use cases are part of the **Application Layer** and should:

- Orchestrate domain objects
- Manage transactions
- Handle application-level errors
- Publish domain events
- Transform between DTOs and domain objects
- Enforce application-level security (authorization)

Use cases should NOT:

- Contain business logic (belongs in domain)
- Access infrastructure directly (use repository interfaces)
- Handle HTTP concerns (belongs in interfaces layer)
- Format data for presentation (belongs in interfaces layer)

## Integration with Hexagonal Architecture

```
Interfaces Layer (Controllers)
    ↓ Calls
Application Layer (Use Cases) ← You are here
    ↓ Uses
Domain Layer (Entities, Value Objects)
    ↓ Persisted via
Infrastructure Layer (Repository Implementations)
```

## Examples

### Simple CRUD Use Case

```typescript
// CreateUser use case
export class CreateUserUseCase {
  constructor(private readonly userRepository: UserRepository) {}

  async execute(input: CreateUserInput): Promise<CreateUserOutput> {
    // Validate input
    if (!input.email || !input.name) {
      throw new ValidationError('Email and name are required');
    }

    // Check if user exists
    const existingUser = await this.userRepository.findByEmail(input.email);
    if (existingUser) {
      throw new ConflictError('User already exists');
    }

    // Create entity
    const user = new User(
      UserId.generate(),
      new Email(input.email),
      input.name
    );

    // Save entity
    await this.userRepository.save(user);

    // Return output
    return {
      id: user.id.value,
      email: user.email.value,
      name: user.name,
      createdAt: user.createdAt
    };
  }
}
```

### Complex Use Case with Domain Service

```typescript
// PlaceOrder use case
export class PlaceOrderUseCase {
  constructor(
    private readonly orderRepository: OrderRepository,
    private readonly productRepository: ProductRepository,
    private readonly pricingService: PricingService, // Domain service
    private readonly eventPublisher: EventPublisher,
    private readonly transactionManager: TransactionManager
  ) {}

  async execute(input: PlaceOrderInput): Promise<PlaceOrderOutput> {
    return await this.transactionManager.runInTransaction(async () => {
      // Create order
      const order = new Order(OrderId.generate(), input.customerId);

      // Add items
      for (const item of input.items) {
        const product = await this.productRepository.findById(item.productId);
        if (!product) {
          throw new NotFoundError(`Product ${item.productId} not found`);
        }
        
        // Use domain service for pricing
        const price = this.pricingService.calculatePrice(product, item.quantity);
        order.addItem(product, item.quantity, price);
      }

      // Apply discount (business logic in entity)
      if (input.discountCode) {
        order.applyDiscount(input.discountCode);
      }

      // Submit order
      order.submit();

      // Save order
      await this.orderRepository.save(order);

      // Publish events
      const events = order.getDomainEvents();
      for (const event of events) {
        await this.eventPublisher.publish(event);
      }
      order.clearDomainEvents();

      // Return output
      return {
        orderId: order.id.value,
        totalAmount: order.getTotalAmount().value,
        status: order.status,
        createdAt: order.createdAt
      };
    });
  }
}
```

## Common Mistakes

### 1. Business Logic in Use Case

❌ **Bad**: Implementing business rules in use case

```typescript
class CreateOrderUseCase {
  async execute(input: CreateOrderInput): Promise<CreateOrderOutput> {
    const order = new Order(/* ... */);
    
    // Business logic should be in entity!
    if (order.items.length === 0) {
      throw new Error('Order must have at least one item');
    }
    if (order.getTotalAmount() < 10) {
      throw new Error('Minimum order amount is $10');
    }
    
    await this.orderRepository.save(order);
    return this.toOutput(order);
  }
}
```

✅ **Good**: Business logic in entity

```typescript
class Order {
  submit(): void {
    if (this.items.length === 0) {
      throw new DomainError('Order must have at least one item');
    }
    if (this.getTotalAmount().isLessThan(Money.dollars(10))) {
      throw new DomainError('Minimum order amount is $10');
    }
    this.status = OrderStatus.Submitted;
  }
}

class CreateOrderUseCase {
  async execute(input: CreateOrderInput): Promise<CreateOrderOutput> {
    const order = new Order(/* ... */);
    order.submit(); // Business logic in entity
    await this.orderRepository.save(order);
    return this.toOutput(order);
  }
}
```

### 2. Not Using Transactions

❌ **Bad**: No transaction for multi-entity operations

```typescript
class TransferMoneyUseCase {
  async execute(input: TransferMoneyInput): Promise<void> {
    const fromAccount = await this.accountRepository.findById(input.fromAccountId);
    fromAccount.withdraw(input.amount);
    await this.accountRepository.save(fromAccount);
    
    // If this fails, money is lost!
    const toAccount = await this.accountRepository.findById(input.toAccountId);
    toAccount.deposit(input.amount);
    await this.accountRepository.save(toAccount);
  }
}
```

✅ **Good**: Using transactions

```typescript
class TransferMoneyUseCase {
  async execute(input: TransferMoneyInput): Promise<void> {
    await this.transactionManager.runInTransaction(async () => {
      const fromAccount = await this.accountRepository.findById(input.fromAccountId);
      const toAccount = await this.accountRepository.findById(input.toAccountId);
      
      fromAccount.withdraw(input.amount);
      toAccount.deposit(input.amount);
      
      await this.accountRepository.save(fromAccount);
      await this.accountRepository.save(toAccount);
    });
  }
}
```

### 3. Exposing Domain Entities

❌ **Bad**: Returning domain entities

```typescript
class GetUserUseCase {
  async execute(userId: string): Promise<User> {
    return await this.userRepository.findById(userId);
  }
}
```

✅ **Good**: Returning DTOs

```typescript
class GetUserUseCase {
  async execute(userId: string): Promise<UserOutput> {
    const user = await this.userRepository.findById(userId);
    if (!user) {
      throw new NotFoundError(`User ${userId} not found`);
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

## Further Reading

- [Hexagonal Architecture](../../best-practices/architecture/hexagonal-architecture.md)
- [DDD Tactical Patterns](../../best-practices/architecture/ddd-tactical-patterns.md)
- [CQRS and Event-Driven](../../best-practices/architecture/cqrs-event-driven.md)
- [Testing Strategy](../../best-practices/testing/testing-strategy.md)
