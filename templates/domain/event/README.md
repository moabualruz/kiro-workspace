# Domain Event Templates

## Overview

Domain Events represent something significant that happened in the domain. They capture state changes and important occurrences that other parts of the system may need to react to.

## Domain Event Pattern

A domain event in Domain-Driven Design (DDD) has the following characteristics:

- **Immutable**: Once created, events cannot be changed
- **Past Tense**: Event names describe what happened (e.g., `OrderPlaced`, `UserRegistered`)
- **Timestamp**: Events include when they occurred
- **Event Data**: Events contain relevant data about what happened
- **Serializable**: Events can be serialized for storage or transmission
- **No Behavior**: Events are pure data, no business logic

## Template Structure

Each domain event template includes:

1. **Immutable Event Data**: All properties are read-only
2. **Timestamp**: When the event occurred
3. **Event Type**: Identifier for the event type
4. **Serialization Support**: Ability to convert to/from JSON or other formats
5. **Relevant Context**: Data needed by event handlers

## Available Templates

- `domain-event.kt` - Kotlin domain event template
- `domain-event.php` - PHP domain event template
- `domain-event.rs` - Rust domain event template
- `domain-event.go` - Go domain event template
- `domain-event.ts` - TypeScript domain event template
- `domain-event.py` - Python domain event template
- `domain-event.java` - Java domain event template
- `domain-event.dart` - Dart domain event template

## Placeholders

Each template uses the following placeholders that should be replaced:

- `{{EventName}}` - The name of the event (e.g., `OrderPlaced`, `UserRegistered`)
- `{{eventName}}` - Camel case version (e.g., `orderPlaced`, `userRegistered`)
- `{{event_name}}` - Snake case version (e.g., `order_placed`, `user_registered`)
- `{{Property1}}`, `{{Property2}}`, etc. - Event data properties
- `{{property1Type}}`, `{{property2Type}}`, etc. - Types of properties

## Usage Instructions

### 1. Choose the Template

Select the template for your target language:

```bash
# For TypeScript
cp templates/domain/event/domain-event.ts src/domain/events/order-placed.ts

# For Python
cp templates/domain/event/domain-event.py src/domain/events/order_placed.py

# For Kotlin
cp templates/domain/event/domain-event.kt src/main/kotlin/domain/events/OrderPlaced.kt
```

### 2. Replace Placeholders

Replace all placeholders with your specific event details:

**Example for an OrderPlaced event:**

- `{{EventName}}` → `OrderPlaced`
- `{{eventName}}` → `orderPlaced`
- `{{Property1}}` → `orderId`
- `{{property1Type}}` → `OrderId`
- `{{Property2}}` → `customerId`
- `{{property2Type}}` → `CustomerId`

### 3. Add Event Data

Include all relevant data that event handlers might need:

```typescript
// Example: OrderPlaced event
class OrderPlaced implements DomainEvent {
  readonly eventType = 'OrderPlaced';

  constructor(
    public readonly orderId: OrderId,
    public readonly customerId: CustomerId,
    public readonly items: OrderItem[],
    public readonly totalAmount: Money,
    public readonly occurredAt: Date
  ) {}
}
```

### 4. Emit Events from Entities

Entities should emit events when significant state changes occur:

```typescript
// Example: Entity emitting events
class Order {
  private domainEvents: DomainEvent[] = [];

  place(): void {
    if (this.status !== OrderStatus.Draft) {
      throw new Error('Can only place draft orders');
    }
    
    this.status = OrderStatus.Placed;
    this.placedAt = new Date();
    
    // Emit domain event
    this.addDomainEvent(
      new OrderPlaced(
        this.id,
        this.customerId,
        this.items,
        this.getTotalAmount(),
        this.placedAt
      )
    );
  }
}
```

## Best Practices

### 1. Use Past Tense

Event names should describe what happened:

```typescript
// ✅ Good: Past tense
class OrderPlaced { }
class UserRegistered { }
class PaymentProcessed { }

// ❌ Bad: Present tense or commands
class PlaceOrder { }
class RegisterUser { }
class ProcessPayment { }
```

### 2. Make Events Immutable

Events should never change after creation:

```typescript
// ✅ Good: Immutable event
class OrderPlaced {
  constructor(
    public readonly orderId: OrderId,
    public readonly occurredAt: Date
  ) {}
}

// ❌ Bad: Mutable event
class OrderPlaced {
  constructor(
    public orderId: OrderId,
    public occurredAt: Date
  ) {}
  
  setOrderId(id: OrderId) {
    this.orderId = id; // Violates immutability!
  }
}
```

### 3. Include Relevant Context

Events should contain all data that handlers might need:

```typescript
// ✅ Good: Complete context
class OrderPlaced {
  constructor(
    public readonly orderId: OrderId,
    public readonly customerId: CustomerId,
    public readonly items: OrderItem[],
    public readonly totalAmount: Money,
    public readonly shippingAddress: Address,
    public readonly occurredAt: Date
  ) {}
}

// ❌ Bad: Insufficient context
class OrderPlaced {
  constructor(
    public readonly orderId: OrderId,
    public readonly occurredAt: Date
  ) {}
  // Handlers would need to query for more data
}
```

### 4. Keep Events Serializable

Events should be easy to serialize for storage or transmission:

```typescript
// ✅ Good: Simple, serializable data
class OrderPlaced {
  constructor(
    public readonly orderId: string,
    public readonly customerId: string,
    public readonly totalAmount: number,
    public readonly currency: string,
    public readonly occurredAt: string // ISO date string
  ) {}
}

// ❌ Bad: Complex, non-serializable objects
class OrderPlaced {
  constructor(
    public readonly order: Order, // Full entity!
    public readonly customer: Customer, // Full entity!
    public readonly occurredAt: Date
  ) {}
}
```

### 5. Don't Include Behavior

Events are pure data, no business logic:

```typescript
// ✅ Good: Pure data
class OrderPlaced {
  constructor(
    public readonly orderId: OrderId,
    public readonly occurredAt: Date
  ) {}
}

// ❌ Bad: Contains behavior
class OrderPlaced {
  constructor(
    public readonly orderId: OrderId,
    public readonly occurredAt: Date
  ) {}
  
  sendNotification() {
    // Business logic doesn't belong in events!
  }
}
```

## Examples

### Simple Domain Event

```typescript
// User registered event
class UserRegistered implements DomainEvent {
  readonly eventType = 'UserRegistered';

  constructor(
    public readonly userId: UserId,
    public readonly email: Email,
    public readonly occurredAt: Date
  ) {}
}
```

### Event with Rich Data

```typescript
// Order placed event with complete context
class OrderPlaced implements DomainEvent {
  readonly eventType = 'OrderPlaced';

  constructor(
    public readonly orderId: OrderId,
    public readonly customerId: CustomerId,
    public readonly items: OrderItem[],
    public readonly totalAmount: Money,
    public readonly shippingAddress: Address,
    public readonly billingAddress: Address,
    public readonly paymentMethod: PaymentMethod,
    public readonly occurredAt: Date
  ) {}
}
```

### Event with Serialization

```typescript
// Payment processed event with serialization
class PaymentProcessed implements DomainEvent {
  readonly eventType = 'PaymentProcessed';

  constructor(
    public readonly paymentId: string,
    public readonly orderId: string,
    public readonly amount: number,
    public readonly currency: string,
    public readonly paymentMethod: string,
    public readonly transactionId: string,
    public readonly occurredAt: Date
  ) {}

  toJSON(): object {
    return {
      eventType: this.eventType,
      paymentId: this.paymentId,
      orderId: this.orderId,
      amount: this.amount,
      currency: this.currency,
      paymentMethod: this.paymentMethod,
      transactionId: this.transactionId,
      occurredAt: this.occurredAt.toISOString(),
    };
  }

  static fromJSON(data: any): PaymentProcessed {
    return new PaymentProcessed(
      data.paymentId,
      data.orderId,
      data.amount,
      data.currency,
      data.paymentMethod,
      data.transactionId,
      new Date(data.occurredAt)
    );
  }
}
```

## Event Handling

### Publishing Events

Events are typically published after entities are persisted:

```typescript
// Application service publishing events
class PlaceOrderUseCase {
  constructor(
    private orderRepository: OrderRepository,
    private eventBus: EventBus
  ) {}

  async execute(command: PlaceOrderCommand): Promise<void> {
    // Load order
    const order = await this.orderRepository.findById(command.orderId);
    
    // Execute domain logic (emits events)
    order.place();
    
    // Persist order
    await this.orderRepository.save(order);
    
    // Publish domain events
    const events = order.getDomainEvents();
    for (const event of events) {
      await this.eventBus.publish(event);
    }
    
    // Clear events
    order.clearDomainEvents();
  }
}
```

### Handling Events

Event handlers react to domain events:

```typescript
// Event handler
class SendOrderConfirmationEmailHandler {
  constructor(private emailService: EmailService) {}

  async handle(event: OrderPlaced): Promise<void> {
    await this.emailService.sendOrderConfirmation(
      event.customerId,
      event.orderId,
      event.items,
      event.totalAmount
    );
  }
}
```

## Integration with Event-Driven Architecture

Domain events enable event-driven architecture:

```
┌─────────────────────────────────────┐
│         Domain Layer                │
│  ┌─────────────────────────────┐   │
│  │  Entity emits event         │   │
│  │  OrderPlaced                │   │
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
                 ↓
┌─────────────────────────────────────┐
│     Application Layer               │
│  ┌─────────────────────────────┐   │
│  │  Event Bus publishes        │   │
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
                 ↓
┌─────────────────────────────────────┐
│     Event Handlers                  │
│  ┌─────────────────────────────┐   │
│  │  Send Email                 │   │
│  │  Update Inventory           │   │
│  │  Notify Warehouse           │   │
│  └─────────────────────────────┘   │
└─────────────────────────────────────┘
```

## Common Mistakes

### 1. Mutable Events

❌ **Bad**: Event can be modified

```typescript
class OrderPlaced {
  constructor(
    public orderId: OrderId,
    public occurredAt: Date
  ) {}
}

// Can be modified!
event.orderId = newId;
```

✅ **Good**: Event is immutable

```typescript
class OrderPlaced {
  constructor(
    public readonly orderId: OrderId,
    public readonly occurredAt: Date
  ) {}
}
```

### 2. Present Tense Names

❌ **Bad**: Present tense or command names

```typescript
class PlaceOrder { }
class ProcessPayment { }
```

✅ **Good**: Past tense names

```typescript
class OrderPlaced { }
class PaymentProcessed { }
```

### 3. Including Full Entities

❌ **Bad**: Event contains full entities

```typescript
class OrderPlaced {
  constructor(
    public readonly order: Order, // Full entity!
    public readonly customer: Customer // Full entity!
  ) {}
}
```

✅ **Good**: Event contains only necessary data

```typescript
class OrderPlaced {
  constructor(
    public readonly orderId: OrderId,
    public readonly customerId: CustomerId,
    public readonly totalAmount: Money
  ) {}
}
```

### 4. Business Logic in Events

❌ **Bad**: Event contains business logic

```typescript
class OrderPlaced {
  sendConfirmationEmail() {
    // Business logic!
  }
}
```

✅ **Good**: Event is pure data, handlers contain logic

```typescript
class OrderPlaced {
  constructor(
    public readonly orderId: OrderId,
    public readonly occurredAt: Date
  ) {}
}

// Handler contains logic
class OrderPlacedHandler {
  handle(event: OrderPlaced) {
    this.emailService.sendConfirmation(event.orderId);
  }
}
```

## Domain Events vs Integration Events

**Domain Events** (Internal):

- Used within a bounded context
- Can contain domain objects
- Handled synchronously or asynchronously
- Part of domain layer

**Integration Events** (External):

- Used between bounded contexts or services
- Contain only primitive data (serializable)
- Always handled asynchronously
- Part of infrastructure layer

## Further Reading

- [Domain-Driven Design by Eric Evans](https://www.domainlanguage.com/ddd/)
- [Implementing Domain-Driven Design by Vaughn Vernon](https://vaughnvernon.com/)
- [Domain Events Pattern](https://martinfowler.com/eaaDev/DomainEvent.html)
- [Event-Driven Architecture](../../best-practices/architecture/cqrs-event-driven.md)
- [Hexagonal Architecture](../../best-practices/architecture/hexagonal-architecture.md)
