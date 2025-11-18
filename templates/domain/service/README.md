# Domain Service Templates

## Overview

Domain Services encapsulate domain logic that doesn't naturally fit within a single entity or value object. They represent operations or processes that involve multiple domain objects or require coordination between them.

## Domain Service Pattern

A domain service in Domain-Driven Design (DDD) has the following characteristics:

- **Stateless**: Domain services don't hold state; they operate on entities passed to them
- **Domain Logic**: They contain business logic that doesn't belong to a single entity
- **Coordination**: They coordinate operations across multiple entities or aggregates
- **Named After Domain Concepts**: Service names reflect domain operations (e.g., `TransferMoneyService`, `PricingService`)
- **No Infrastructure Concerns**: Domain services don't deal with databases, APIs, or other infrastructure

## Template Structure

Each domain service template includes:

1. **Stateless Operations**: Methods that don't maintain state between calls
2. **Domain Logic**: Business rules and calculations
3. **Repository Dependencies**: Dependencies on repository interfaces (not implementations)
4. **Entity Coordination**: Methods that work with multiple entities
5. **Return Domain Objects**: Methods return domain entities or value objects

## Available Templates

- `domain-service.kt` - Kotlin domain service template
- `domain-service.php` - PHP domain service template
- `domain-service.rs` - Rust domain service template
- `domain-service.go` - Go domain service template
- `domain-service.ts` - TypeScript domain service template
- `domain-service.py` - Python domain service template
- `domain-service.java` - Java domain service template
- `domain-service.dart` - Dart domain service template

## Placeholders

Each template uses the following placeholders that should be replaced:

- `{{ServiceName}}` - The name of the service (e.g., `PricingService`, `TransferService`)
- `{{serviceName}}` - Camel case version (e.g., `pricingService`, `transferService`)
- `{{service_name}}` - Snake case version (e.g., `pricing_service`, `transfer_service`)
- `{{Entity1}}`, `{{Entity2}}`, etc. - Entities the service works with
- `{{Repository1}}`, `{{Repository2}}`, etc. - Repository dependencies

## Usage Instructions

### 1. Choose the Template

Select the template for your target language:

```bash
# For TypeScript
cp templates/domain/service/domain-service.ts src/domain/services/pricing-service.ts

# For Python
cp templates/domain/service/domain-service.py src/domain/services/pricing_service.py

# For Kotlin
cp templates/domain/service/domain-service.kt src/main/kotlin/domain/services/PricingService.kt
```

### 2. Replace Placeholders

Replace all placeholders with your specific service details:

**Example for a Money Transfer service:**

- `{{ServiceName}}` → `MoneyTransferService`
- `{{serviceName}}` → `moneyTransferService`
- `{{Entity1}}` → `Account`
- `{{Repository1}}` → `AccountRepository`

### 3. Implement Domain Logic

Add your specific business logic:

```typescript
// Example: Money transfer service
class MoneyTransferService {
  constructor(private accountRepository: AccountRepository) {}

  async transfer(
    fromAccountId: AccountId,
    toAccountId: AccountId,
    amount: Money
  ): Promise<void> {
    // Load accounts
    const fromAccount = await this.accountRepository.findById(fromAccountId);
    const toAccount = await this.accountRepository.findById(toAccountId);

    if (!fromAccount || !toAccount) {
      throw new Error('Account not found');
    }

    // Domain logic: Validate and perform transfer
    if (!fromAccount.canWithdraw(amount)) {
      throw new Error('Insufficient funds');
    }

    fromAccount.withdraw(amount);
    toAccount.deposit(amount);

    // Persist changes
    await this.accountRepository.save(fromAccount);
    await this.accountRepository.save(toAccount);
  }
}
```

## Best Practices

### 1. Keep Services Stateless

Domain services should not maintain state:

```typescript
// ✅ Good: Stateless service
class PricingService {
  calculatePrice(product: Product, customer: Customer): Money {
    // Logic uses only the parameters passed in
    const basePrice = product.getPrice();
    const discount = this.calculateDiscount(customer);
    return basePrice.subtract(discount);
  }
}

// ❌ Bad: Stateful service
class PricingService {
  private currentCustomer: Customer; // State!
  
  setCustomer(customer: Customer) {
    this.currentCustomer = customer;
  }
  
  calculatePrice(product: Product): Money {
    // Uses stored state
    return product.getPrice().subtract(this.calculateDiscount(this.currentCustomer));
  }
}
```

### 2. Use Domain Services When Logic Doesn't Fit in Entities

Use domain services for operations that:

- Involve multiple entities
- Don't naturally belong to one entity
- Represent domain processes

```typescript
// ✅ Good: Multi-entity operation in service
class OrderFulfillmentService {
  fulfill(order: Order, inventory: Inventory): void {
    // Coordinates between Order and Inventory
    if (!inventory.hasStock(order.getItems())) {
      throw new Error('Insufficient stock');
    }
    
    inventory.reserve(order.getItems());
    order.markAsFulfilled();
  }
}

// ❌ Bad: Multi-entity operation in entity
class Order {
  fulfill(inventory: Inventory): void {
    // Order shouldn't know about Inventory
    inventory.reserve(this.items);
    this.status = OrderStatus.Fulfilled;
  }
}
```

### 3. Name Services After Domain Concepts

Service names should reflect domain operations:

```typescript
// ✅ Good: Domain-focused names
class PricingService { }
class ShippingCostCalculator { }
class InventoryAllocationService { }

// ❌ Bad: Technical names
class OrderManager { }
class ProductHelper { }
class DataProcessor { }
```

### 4. Depend on Repository Interfaces

Domain services should depend on repository interfaces, not implementations:

```typescript
// ✅ Good: Depends on interface
class TransferService {
  constructor(private accountRepository: AccountRepository) {}
}

// ❌ Bad: Depends on implementation
class TransferService {
  constructor(private accountRepository: PostgresAccountRepository) {}
}
```

### 5. Don't Confuse with Application Services

**Domain Service** (Domain Layer):

- Contains business logic
- Works with domain entities
- Stateless
- No infrastructure concerns

**Application Service** (Application Layer):

- Orchestrates use cases
- Coordinates domain services and repositories
- Handles transactions
- May have infrastructure concerns

```typescript
// Domain Service (Domain Layer)
class PricingService {
  calculatePrice(product: Product, customer: Customer): Money {
    // Business logic
  }
}

// Application Service (Application Layer)
class CreateOrderUseCase {
  constructor(
    private orderRepository: OrderRepository,
    private pricingService: PricingService
  ) {}

  async execute(data: CreateOrderData): Promise<Order> {
    // Orchestration
    const price = this.pricingService.calculatePrice(data.product, data.customer);
    const order = new Order(data.id, data.items, price);
    await this.orderRepository.save(order);
    return order;
  }
}
```

## Examples

### Simple Domain Service

```typescript
// Pricing service that calculates prices
class PricingService {
  calculatePrice(product: Product, customer: Customer): Money {
    const basePrice = product.getPrice();
    const discount = this.calculateDiscount(customer, product);
    return basePrice.subtract(discount);
  }

  private calculateDiscount(customer: Customer, product: Product): Money {
    if (customer.isPremium()) {
      return product.getPrice().multiply(0.1); // 10% discount
    }
    return Money.zero(product.getPrice().getCurrency());
  }
}
```

### Domain Service with Repository Dependencies

```typescript
// Transfer service that coordinates between accounts
class MoneyTransferService {
  constructor(
    private accountRepository: AccountRepository,
    private transactionRepository: TransactionRepository
  ) {}

  async transfer(
    fromAccountId: AccountId,
    toAccountId: AccountId,
    amount: Money
  ): Promise<Transaction> {
    // Load accounts
    const fromAccount = await this.accountRepository.findById(fromAccountId);
    const toAccount = await this.accountRepository.findById(toAccountId);

    if (!fromAccount || !toAccount) {
      throw new Error('Account not found');
    }

    // Validate
    if (!fromAccount.canWithdraw(amount)) {
      throw new Error('Insufficient funds');
    }

    // Perform transfer
    fromAccount.withdraw(amount);
    toAccount.deposit(amount);

    // Create transaction record
    const transaction = new Transaction(
      TransactionId.generate(),
      fromAccountId,
      toAccountId,
      amount,
      new Date()
    );

    // Persist
    await this.accountRepository.save(fromAccount);
    await this.accountRepository.save(toAccount);
    await this.transactionRepository.save(transaction);

    return transaction;
  }
}
```

### Complex Domain Service

```typescript
// Inventory allocation service
class InventoryAllocationService {
  constructor(
    private inventoryRepository: InventoryRepository,
    private warehouseRepository: WarehouseRepository
  ) {}

  async allocate(order: Order): Promise<AllocationResult> {
    const items = order.getItems();
    const allocations: Allocation[] = [];

    for (const item of items) {
      const allocation = await this.allocateItem(item);
      if (!allocation) {
        // Rollback previous allocations
        await this.rollbackAllocations(allocations);
        return AllocationResult.failed('Insufficient inventory');
      }
      allocations.push(allocation);
    }

    return AllocationResult.success(allocations);
  }

  private async allocateItem(item: OrderItem): Promise<Allocation | null> {
    // Find warehouses with stock
    const warehouses = await this.warehouseRepository.findWithStock(item.getProductId());
    
    for (const warehouse of warehouses) {
      const inventory = await this.inventoryRepository.findByWarehouseAndProduct(
        warehouse.getId(),
        item.getProductId()
      );

      if (inventory && inventory.canReserve(item.getQuantity())) {
        inventory.reserve(item.getQuantity());
        await this.inventoryRepository.save(inventory);
        
        return new Allocation(
          warehouse.getId(),
          item.getProductId(),
          item.getQuantity()
        );
      }
    }

    return null;
  }

  private async rollbackAllocations(allocations: Allocation[]): Promise<void> {
    for (const allocation of allocations) {
      const inventory = await this.inventoryRepository.findByWarehouseAndProduct(
        allocation.getWarehouseId(),
        allocation.getProductId()
      );

      if (inventory) {
        inventory.release(allocation.getQuantity());
        await this.inventoryRepository.save(inventory);
      }
    }
  }
}
```

## Integration with Hexagonal Architecture

Domain services belong in the **Domain Layer**:

```
┌─────────────────────────────────────┐
│         Domain Layer                │
│  ┌─────────────────────────────┐   │
│  │  Entities                   │   │
│  │  Value Objects              │   │
│  │  Domain Services  ← Here    │   │
│  │  Repository Interfaces      │   │
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
                 ↑
                 │ Used by
                 │
┌─────────────────────────────────────┐
│     Application Layer               │
│  ┌─────────────────────────────┐   │
│  │  Use Cases                  │   │
│  │  Application Services       │   │
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
```

## Common Mistakes

### 1. Stateful Domain Services

❌ **Bad**: Service maintains state

```typescript
class PricingService {
  private currentDiscount: number = 0;
  
  setDiscount(discount: number) {
    this.currentDiscount = discount;
  }
  
  calculatePrice(product: Product): Money {
    return product.getPrice().multiply(1 - this.currentDiscount);
  }
}
```

✅ **Good**: Service is stateless

```typescript
class PricingService {
  calculatePrice(product: Product, discount: number): Money {
    return product.getPrice().multiply(1 - discount);
  }
}
```

### 2. Infrastructure in Domain Services

❌ **Bad**: Domain service has infrastructure concerns

```typescript
class OrderService {
  async createOrder(data: any): Promise<void> {
    await database.query('INSERT INTO orders ...'); // Infrastructure!
  }
}
```

✅ **Good**: Domain service uses repository interface

```typescript
class OrderService {
  constructor(private orderRepository: OrderRepository) {}
  
  async createOrder(order: Order): Promise<void> {
    await this.orderRepository.save(order);
  }
}
```

### 3. Anemic Domain Services

❌ **Bad**: Service just delegates to entities

```typescript
class UserService {
  activateUser(user: User): void {
    user.activate(); // Just delegating
  }
}
```

✅ **Good**: Service contains actual domain logic

```typescript
class UserService {
  async activateUser(user: User, activationCode: string): Promise<void> {
    // Domain logic that doesn't fit in User entity
    if (!this.isValidActivationCode(activationCode, user)) {
      throw new Error('Invalid activation code');
    }
    
    user.activate();
    user.clearActivationCode();
  }
}
```

## When to Use Domain Services

Use domain services when:

- ✅ Logic involves multiple entities
- ✅ Logic doesn't naturally belong to one entity
- ✅ Operation represents a domain process
- ✅ Logic requires coordination between aggregates

Don't use domain services when:

- ❌ Logic belongs to a single entity
- ❌ Operation is just CRUD
- ❌ Logic is application orchestration (use application service)
- ❌ Logic is infrastructure-related

## Further Reading

- [Domain-Driven Design by Eric Evans](https://www.domainlanguage.com/ddd/)
- [Implementing Domain-Driven Design by Vaughn Vernon](https://vaughnvernon.com/)
- [Domain Services vs Application Services](https://enterprisecraftsmanship.com/posts/domain-vs-application-services/)
- [Hexagonal Architecture](../../best-practices/architecture/hexagonal-architecture.md)
- [DDD Tactical Patterns](../../best-practices/architecture/ddd-tactical-patterns.md)
