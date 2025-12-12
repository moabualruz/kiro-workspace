# CQRS and Event-Driven Architecture Best Practices

## Overview

This document provides best practices for implementing CQRS (Command Query Responsibility Segregation) and event-driven architecture patterns. These patterns help build scalable, maintainable systems by separating concerns and enabling loose coupling between components.

## CQRS Pattern

### Core Principles

CQRS separates read and write operations into distinct models:

- **Commands**: Operations that change state (writes)
- **Queries**: Operations that read state (reads)
- **Separation**: Different models, potentially different data stores

### CQRS-Lite Pattern

CQRS-Lite is a simplified approach that provides the benefits of CQRS without full event sourcing:

**Characteristics:**

- Separate command and query models in the same database
- Simpler than full CQRS with event sourcing
- Suitable for most applications
- Lower complexity and operational overhead

**When to Use CQRS-Lite:**

- Different read and write performance requirements
- Complex queries that don't map well to write models
- Need to optimize reads independently from writes
- Want CQRS benefits without event sourcing complexity

**When to Avoid:**

- Simple CRUD applications
- Tight coupling between reads and writes is acceptable
- Team lacks experience with CQRS patterns

### Command/Query Separation

**Commands:**

- Represent user intent (CreateOrder, UpdateProfile)
- Validate business rules
- Modify state
- Return success/failure, not data
- Should be idempotent when possible

**Queries:**

- Retrieve data without side effects
- Can be cached aggressively
- Optimized for specific use cases
- Return DTOs, not domain entities

**Example (TypeScript):**

```typescript
// Command
interface CreateOrderCommand {
  customerId: string;
  items: OrderItem[];
  shippingAddress: Address;
}

class OrderCommandHandler {
  async handle(command: CreateOrderCommand): Promise<void> {
    // Validate business rules
    if (command.items.length === 0) {
      throw new Error('Order must contain at least one item');
    }
    
    // Create and save order
    const order = Order.create(command);
    await this.orderRepository.save(order);
    
    // Publish domain event
    await this.eventBus.publish(new OrderCreatedEvent(order.id));
  }
}

// Query
interface OrderDetailsQuery {
  orderId: string;
}

class OrderQueryHandler {
  async handle(query: OrderDetailsQuery): Promise<OrderDetailsDto> {
    // Read from optimized read model
    return await this.orderReadRepository.getOrderDetails(query.orderId);
  }
}
```

**Example (Python):**

```python
# Command
@dataclass
class CreateOrderCommand:
    customer_id: str
    items: List[OrderItem]
    shipping_address: Address

class OrderCommandHandler:
    def handle(self, command: CreateOrderCommand) -> None:
        # Validate business rules
        if not command.items:
            raise ValueError("Order must contain at least one item")
        
        # Create and save order
        order = Order.create(command)
        self.order_repository.save(order)
        
        # Publish domain event
        self.event_bus.publish(OrderCreatedEvent(order.id))

# Query
@dataclass
class OrderDetailsQuery:
    order_id: str

class OrderQueryHandler:
    def handle(self, query: OrderDetailsQuery) -> OrderDetailsDto:
        # Read from optimized read model
        return self.order_read_repository.get_order_details(query.order_id)
```

**Example (C#):**

```csharp
// Command
public record CreateOrderCommand(
    string CustomerId,
    List<OrderItem> Items,
    Address ShippingAddress
);

public class OrderCommandHandler
{
    public async Task Handle(CreateOrderCommand command)
    {
        // Validate business rules
        if (command.Items.Count == 0)
            throw new InvalidOperationException("Order must contain at least one item");
        
        // Create and save order
        var order = Order.Create(command);
        await _orderRepository.SaveAsync(order);
        
        // Publish domain event
        await _eventBus.PublishAsync(new OrderCreatedEvent(order.Id));
    }
}

// Query
public record OrderDetailsQuery(string OrderId);

public class OrderQueryHandler
{
    public async Task<OrderDetailsDto> Handle(OrderDetailsQuery query)
    {
        // Read from optimized read model
        return await _orderReadRepository.GetOrderDetailsAsync(query.OrderId);
    }
}
```

**Example (Go):**

```go
// Command
type CreateOrderCommand struct {
    CustomerID      string
    Items           []OrderItem
    ShippingAddress Address
}

type OrderCommandHandler struct {
    orderRepo *OrderRepository
    eventBus  *EventBus
}

func (h *OrderCommandHandler) Handle(cmd CreateOrderCommand) error {
    // Validate business rules
    if len(cmd.Items) == 0 {
        return errors.New("order must contain at least one item")
    }
    
    // Create and save order
    order := NewOrder(cmd)
    if err := h.orderRepo.Save(order); err != nil {
        return err
    }
    
    // Publish domain event
    return h.eventBus.Publish(OrderCreatedEvent{OrderID: order.ID})
}

// Query
type OrderDetailsQuery struct {
    OrderID string
}

type OrderQueryHandler struct {
    orderReadRepo *OrderReadRepository
}

func (h *OrderQueryHandler) Handle(query OrderDetailsQuery) (*OrderDetailsDto, error) {
    // Read from optimized read model
    return h.orderReadRepo.GetOrderDetails(query.OrderID)
}
```

## Event Sourcing Basics

Event sourcing stores the state of an entity as a sequence of events rather than just the current state.

### Core Concepts

**Event Store:**

- Append-only log of events
- Source of truth for entity state
- Enables time travel and audit trails
- Events are immutable

**Event Replay:**

- Reconstruct entity state by replaying events
- Build projections for different views
- Recover from failures

**Snapshots:**

- Periodic state captures to optimize replay
- Trade-off between storage and performance
- Useful for entities with many events

### When to Use Event Sourcing

**Good Fit:**

- Audit requirements are critical
- Need to analyze historical data
- Complex business logic with state transitions
- Temporal queries (state at specific time)
- Event-driven architecture already in place

**Poor Fit:**

- Simple CRUD operations
- No audit or history requirements
- Team lacks event sourcing experience
- High operational complexity is unacceptable

### Event Sourcing Example (TypeScript)

```typescript
// Event
interface OrderEvent {
  eventId: string;
  aggregateId: string;
  timestamp: Date;
  version: number;
}

interface OrderCreatedEvent extends OrderEvent {
  type: 'OrderCreated';
  customerId: string;
  items: OrderItem[];
}

interface OrderShippedEvent extends OrderEvent {
  type: 'OrderShipped';
  trackingNumber: string;
}

// Aggregate
class Order {
  private id: string;
  private customerId: string;
  private items: OrderItem[] = [];
  private status: OrderStatus = 'pending';
  private version: number = 0;
  
  // Apply events to rebuild state
  apply(event: OrderEvent): void {
    switch (event.type) {
      case 'OrderCreated':
        this.id = event.aggregateId;
        this.customerId = event.customerId;
        this.items = event.items;
        this.status = 'created';
        break;
      case 'OrderShipped':
        this.status = 'shipped';
        break;
    }
    this.version = event.version;
  }
  
  // Load from event stream
  static fromEvents(events: OrderEvent[]): Order {
    const order = new Order();
    events.forEach(event => order.apply(event));
    return order;
  }
}
```

## Domain Events vs Integration Events

Understanding the distinction between domain and integration events is crucial for building maintainable event-driven systems.

### Domain Events

**Purpose:** Communicate changes within a bounded context

**Characteristics:**

- Internal to a service/bounded context
- Rich domain language
- Can contain domain objects
- Handled synchronously or asynchronously within the same process
- Not published to external systems

**Use Cases:**

- Trigger side effects within the same service
- Maintain consistency within a bounded context
- Implement domain logic reactions

**Example (TypeScript):**

```typescript
// Domain Event - Internal to Order service
class OrderCreatedDomainEvent {
  constructor(
    public readonly orderId: string,
    public readonly order: Order, // Rich domain object
    public readonly occurredAt: Date = new Date()
  ) {}
}

// Handler within the same service
class SendOrderConfirmationHandler {
  async handle(event: OrderCreatedDomainEvent): Promise<void> {
    // Access rich domain object
    const customer = event.order.customer;
    await this.emailService.sendConfirmation(customer.email, event.order);
  }
}
```

### Integration Events

**Purpose:** Communicate changes across bounded contexts/services

**Characteristics:**

- Published to external systems via message broker
- Simple DTOs (no domain objects)
- Versioned for backward compatibility
- Handled asynchronously
- Published after transaction commits (outbox pattern)

**Use Cases:**

- Notify other services of changes
- Trigger workflows across services
- Maintain eventual consistency

**Example (TypeScript):**

```typescript
// Integration Event - Published to other services
interface OrderCreatedIntegrationEvent {
  eventId: string;
  eventType: 'order.created';
  version: '1.0';
  timestamp: string;
  data: {
    orderId: string;
    customerId: string;
    totalAmount: number;
    currency: string;
  };
}

// Published via message broker
class OrderService {
  async createOrder(command: CreateOrderCommand): Promise<void> {
    // Create order
    const order = await this.orderRepository.save(Order.create(command));
    
    // Publish integration event
    const integrationEvent: OrderCreatedIntegrationEvent = {
      eventId: uuid(),
      eventType: 'order.created',
      version: '1.0',
      timestamp: new Date().toISOString(),
      data: {
        orderId: order.id,
        customerId: order.customerId,
        totalAmount: order.totalAmount,
        currency: order.currency
      }
    };
    
    await this.messageBroker.publish('orders', integrationEvent);
  }
}
```

**Example (Python):**

```python
# Domain Event
@dataclass
class OrderCreatedDomainEvent:
    order_id: str
    order: Order  # Rich domain object
    occurred_at: datetime = field(default_factory=datetime.now)

# Integration Event
@dataclass
class OrderCreatedIntegrationEvent:
    event_id: str
    event_type: str = "order.created"
    version: str = "1.0"
    timestamp: str = field(default_factory=lambda: datetime.now().isoformat())
    data: dict = field(default_factory=dict)

class OrderService:
    async def create_order(self, command: CreateOrderCommand) -> None:
        # Create order
        order = await self.order_repository.save(Order.create(command))
        
        # Publish integration event
        integration_event = OrderCreatedIntegrationEvent(
            event_id=str(uuid4()),
            data={
                "order_id": order.id,
                "customer_id": order.customer_id,
                "total_amount": order.total_amount,
                "currency": order.currency
            }
        )
        
        await self.message_broker.publish("orders", integration_event)
```

### Key Differences

| Aspect | Domain Events | Integration Events |
|--------|---------------|-------------------|
| Scope | Within bounded context | Across bounded contexts |
| Payload | Rich domain objects | Simple DTOs |
| Versioning | Not required | Required |
| Transport | In-memory or local | Message broker |
| Timing | Synchronous or async | Asynchronous |
| Consumers | Same service | Other services |

### Best Practices

1. **Use domain events for internal consistency**
   - Keep domain logic within the bounded context
   - Leverage rich domain models

2. **Use integration events for cross-service communication**
   - Publish only necessary data
   - Version events for backward compatibility
   - Use outbox pattern for reliability

3. **Transform domain events to integration events**
   - Don't expose internal domain structure
   - Map domain events to integration events at the boundary

4. **Keep integration events stable**
   - Avoid breaking changes
   - Add new fields, don't remove existing ones
   - Use semantic versioning

## Event Bus Patterns

Event buses facilitate communication between components in event-driven architectures.

### In-Memory Event Bus

**Use Case:** Domain events within a single service

**Characteristics:**

- Fast, low latency
- No external dependencies
- Lost on service restart
- Synchronous or asynchronous

**Example (TypeScript):**

```typescript
class InMemoryEventBus {
  private handlers = new Map<string, Array<(event: any) => Promise<void>>>();
  
  subscribe<T>(eventType: string, handler: (event: T) => Promise<void>): void {
    if (!this.handlers.has(eventType)) {
      this.handlers.set(eventType, []);
    }
    this.handlers.get(eventType)!.push(handler);
  }
  
  async publish<T>(eventType: string, event: T): Promise<void> {
    const handlers = this.handlers.get(eventType) || [];
    await Promise.all(handlers.map(handler => handler(event)));
  }
}

// Usage
const eventBus = new InMemoryEventBus();

eventBus.subscribe('OrderCreated', async (event: OrderCreatedEvent) => {
  await sendConfirmationEmail(event);
});

await eventBus.publish('OrderCreated', new OrderCreatedEvent(orderId));
```

### Message Broker Event Bus

**Use Case:** Integration events across services

**Characteristics:**

- Durable, persistent
- Supports multiple consumers
- Decouples producers and consumers
- Requires external infrastructure (RabbitMQ, Kafka, etc.)

**Example (TypeScript with RabbitMQ):**

```typescript
class RabbitMQEventBus {
  constructor(private connection: amqp.Connection) {}
  
  async publish(exchange: string, event: IntegrationEvent): Promise<void> {
    const channel = await this.connection.createChannel();
    await channel.assertExchange(exchange, 'topic', { durable: true });
    
    channel.publish(
      exchange,
      event.eventType,
      Buffer.from(JSON.stringify(event)),
      { persistent: true }
    );
  }
  
  async subscribe(
    exchange: string,
    routingKey: string,
    handler: (event: IntegrationEvent) => Promise<void>
  ): Promise<void> {
    const channel = await this.connection.createChannel();
    await channel.assertExchange(exchange, 'topic', { durable: true });
    
    const queue = await channel.assertQueue('', { exclusive: true });
    await channel.bindQueue(queue.queue, exchange, routingKey);
    
    channel.consume(queue.queue, async (msg) => {
      if (msg) {
        const event = JSON.parse(msg.content.toString());
        await handler(event);
        channel.ack(msg);
      }
    });
  }
}
```

**Example (Python with Kafka):**

```python
from kafka import KafkaProducer, KafkaConsumer
import json

class KafkaEventBus:
    def __init__(self, bootstrap_servers: List[str]):
        self.producer = KafkaProducer(
            bootstrap_servers=bootstrap_servers,
            value_serializer=lambda v: json.dumps(v).encode('utf-8')
        )
    
    async def publish(self, topic: str, event: IntegrationEvent) -> None:
        self.producer.send(topic, value=asdict(event))
        self.producer.flush()
    
    async def subscribe(
        self,
        topic: str,
        handler: Callable[[IntegrationEvent], Awaitable[None]]
    ) -> None:
        consumer = KafkaConsumer(
            topic,
            bootstrap_servers=self.bootstrap_servers,
            value_deserializer=lambda m: json.loads(m.decode('utf-8'))
        )
        
        for message in consumer:
            event = message.value
            await handler(event)
```

### Outbox Pattern

Ensures reliable event publishing by storing events in the database alongside business data.

**Problem:** Events can be lost if the service crashes after committing the transaction but before publishing the event.

**Solution:** Store events in an outbox table within the same transaction, then publish them asynchronously.

**Example (TypeScript):**

```typescript
class OrderService {
  async createOrder(command: CreateOrderCommand): Promise<void> {
    await this.db.transaction(async (trx) => {
      // Save order
      const order = await this.orderRepository.save(Order.create(command), trx);
      
      // Save event to outbox
      await this.outboxRepository.save({
        eventId: uuid(),
        eventType: 'order.created',
        aggregateId: order.id,
        payload: JSON.stringify({
          orderId: order.id,
          customerId: order.customerId,
          totalAmount: order.totalAmount
        }),
        createdAt: new Date()
      }, trx);
    });
  }
}

// Separate process publishes events from outbox
class OutboxPublisher {
  async publishPendingEvents(): Promise<void> {
    const events = await this.outboxRepository.getPending();
    
    for (const event of events) {
      await this.messageBroker.publish(event.eventType, JSON.parse(event.payload));
      await this.outboxRepository.markAsPublished(event.eventId);
    }
  }
}
```

### Event Bus Selection Guide

| Pattern | Use Case | Pros | Cons |
|---------|----------|------|------|
| In-Memory | Domain events, single service | Fast, simple | Not durable, single process |
| Message Broker | Integration events, microservices | Durable, scalable | Complex, external dependency |
| Outbox | Reliable integration events | Guaranteed delivery | Additional complexity |

## Saga Patterns

Sagas manage distributed transactions across multiple services by coordinating a sequence of local transactions.

### Choreography-Based Saga

**Approach:** Services react to events and publish new events, creating a chain of reactions.

**Characteristics:**

- Decentralized coordination
- Services are loosely coupled
- No single point of failure
- Harder to understand and debug

**When to Use:**

- Simple workflows with few steps
- Services are highly autonomous
- Prefer loose coupling over centralized control

**Example (TypeScript):**

```typescript
// Order Service
class OrderService {
  async createOrder(command: CreateOrderCommand): Promise<void> {
    const order = await this.orderRepository.save(Order.create(command));
    
    // Publish event
    await this.eventBus.publish('order.created', {
      orderId: order.id,
      customerId: order.customerId,
      totalAmount: order.totalAmount
    });
  }
  
  // Listen for payment events
  async onPaymentProcessed(event: PaymentProcessedEvent): Promise<void> {
    await this.orderRepository.markAsPaid(event.orderId);
    
    // Publish next event
    await this.eventBus.publish('order.paid', {
      orderId: event.orderId
    });
  }
  
  // Compensating transaction
  async onPaymentFailed(event: PaymentFailedEvent): Promise<void> {
    await this.orderRepository.cancel(event.orderId);
    
    await this.eventBus.publish('order.cancelled', {
      orderId: event.orderId,
      reason: 'Payment failed'
    });
  }
}

// Payment Service
class PaymentService {
  // Listen for order events
  async onOrderCreated(event: OrderCreatedEvent): Promise<void> {
    try {
      const payment = await this.processPayment(event.customerId, event.totalAmount);
      
      await this.eventBus.publish('payment.processed', {
        orderId: event.orderId,
        paymentId: payment.id
      });
    } catch (error) {
      await this.eventBus.publish('payment.failed', {
        orderId: event.orderId,
        reason: error.message
      });
    }
  }
}

// Inventory Service
class InventoryService {
  // Listen for order paid events
  async onOrderPaid(event: OrderPaidEvent): Promise<void> {
    try {
      await this.reserveInventory(event.orderId);
      
      await this.eventBus.publish('inventory.reserved', {
        orderId: event.orderId
      });
    } catch (error) {
      await this.eventBus.publish('inventory.reservation.failed', {
        orderId: event.orderId,
        reason: error.message
      });
    }
  }
}
```

### Orchestration-Based Saga

**Approach:** A central orchestrator coordinates the saga by sending commands to services and handling responses.

**Characteristics:**

- Centralized coordination
- Easier to understand and debug
- Single point of failure (orchestrator)
- Tighter coupling to orchestrator

**When to Use:**

- Complex workflows with many steps
- Need visibility into saga state
- Prefer centralized control over loose coupling

**Example (TypeScript):**

```typescript
// Saga Orchestrator
class OrderSagaOrchestrator {
  async executeOrderSaga(command: CreateOrderCommand): Promise<void> {
    const sagaId = uuid();
    let sagaState = await this.createSagaState(sagaId, command);
    
    try {
      // Step 1: Create order
      const order = await this.orderService.createOrder(command);
      sagaState = await this.updateSagaState(sagaId, 'ORDER_CREATED', { orderId: order.id });
      
      // Step 2: Process payment
      const payment = await this.paymentService.processPayment({
        orderId: order.id,
        amount: order.totalAmount,
        customerId: command.customerId
      });
      sagaState = await this.updateSagaState(sagaId, 'PAYMENT_PROCESSED', { paymentId: payment.id });
      
      // Step 3: Reserve inventory
      await this.inventoryService.reserveInventory({
        orderId: order.id,
        items: command.items
      });
      sagaState = await this.updateSagaState(sagaId, 'INVENTORY_RESERVED');
      
      // Step 4: Complete order
      await this.orderService.completeOrder(order.id);
      await this.updateSagaState(sagaId, 'COMPLETED');
      
    } catch (error) {
      // Execute compensating transactions in reverse order
      await this.compensate(sagaState);
    }
  }
  
  private async compensate(sagaState: SagaState): Promise<void> {
    // Compensate in reverse order
    if (sagaState.step >= 3) {
      await this.inventoryService.releaseInventory(sagaState.data.orderId);
    }
    
    if (sagaState.step >= 2) {
      await this.paymentService.refundPayment(sagaState.data.paymentId);
    }
    
    if (sagaState.step >= 1) {
      await this.orderService.cancelOrder(sagaState.data.orderId);
    }
    
    await this.updateSagaState(sagaState.sagaId, 'COMPENSATED');
  }
}

// Saga State
interface SagaState {
  sagaId: string;
  step: number;
  status: 'IN_PROGRESS' | 'COMPLETED' | 'COMPENSATED' | 'FAILED';
  data: Record<string, any>;
  createdAt: Date;
  updatedAt: Date;
}
```

**Example (Python):**

```python
class OrderSagaOrchestrator:
    async def execute_order_saga(self, command: CreateOrderCommand) -> None:
        saga_id = str(uuid4())
        saga_state = await self.create_saga_state(saga_id, command)
        
        try:
            # Step 1: Create order
            order = await self.order_service.create_order(command)
            saga_state = await self.update_saga_state(
                saga_id, "ORDER_CREATED", {"order_id": order.id}
            )
            
            # Step 2: Process payment
            payment = await self.payment_service.process_payment(
                ProcessPaymentCommand(
                    order_id=order.id,
                    amount=order.total_amount,
                    customer_id=command.customer_id
                )
            )
            saga_state = await self.update_saga_state(
                saga_id, "PAYMENT_PROCESSED", {"payment_id": payment.id}
            )
            
            # Step 3: Reserve inventory
            await self.inventory_service.reserve_inventory(
                ReserveInventoryCommand(order_id=order.id, items=command.items)
            )
            saga_state = await self.update_saga_state(saga_id, "INVENTORY_RESERVED")
            
            # Step 4: Complete order
            await self.order_service.complete_order(order.id)
            await self.update_saga_state(saga_id, "COMPLETED")
            
        except Exception as error:
            await self.compensate(saga_state)
    
    async def compensate(self, saga_state: SagaState) -> None:
        # Compensate in reverse order
        if saga_state.step >= 3:
            await self.inventory_service.release_inventory(saga_state.data["order_id"])
        
        if saga_state.step >= 2:
            await self.payment_service.refund_payment(saga_state.data["payment_id"])
        
        if saga_state.step >= 1:
            await self.order_service.cancel_order(saga_state.data["order_id"])
        
        await self.update_saga_state(saga_state.saga_id, "COMPENSATED")
```

**Example (Go):**

```go
type OrderSagaOrchestrator struct {
    orderService     *OrderService
    paymentService   *PaymentService
    inventoryService *InventoryService
    sagaRepo         *SagaRepository
}

func (o *OrderSagaOrchestrator) ExecuteOrderSaga(cmd CreateOrderCommand) error {
    sagaID := uuid.New().String()
    sagaState, err := o.createSagaState(sagaID, cmd)
    if err != nil {
        return err
    }
    
    // Step 1: Create order
    order, err := o.orderService.CreateOrder(cmd)
    if err != nil {
        return o.compensate(sagaState)
    }
    sagaState, _ = o.updateSagaState(sagaID, "ORDER_CREATED", map[string]interface{}{
        "order_id": order.ID,
    })
    
    // Step 2: Process payment
    payment, err := o.paymentService.ProcessPayment(ProcessPaymentCommand{
        OrderID:    order.ID,
        Amount:     order.TotalAmount,
        CustomerID: cmd.CustomerID,
    })
    if err != nil {
        return o.compensate(sagaState)
    }
    sagaState, _ = o.updateSagaState(sagaID, "PAYMENT_PROCESSED", map[string]interface{}{
        "payment_id": payment.ID,
    })
    
    // Step 3: Reserve inventory
    err = o.inventoryService.ReserveInventory(ReserveInventoryCommand{
        OrderID: order.ID,
        Items:   cmd.Items,
    })
    if err != nil {
        return o.compensate(sagaState)
    }
    sagaState, _ = o.updateSagaState(sagaID, "INVENTORY_RESERVED", nil)
    
    // Step 4: Complete order
    err = o.orderService.CompleteOrder(order.ID)
    if err != nil {
        return o.compensate(sagaState)
    }
    
    o.updateSagaState(sagaID, "COMPLETED", nil)
    return nil
}

func (o *OrderSagaOrchestrator) compensate(sagaState *SagaState) error {
    // Compensate in reverse order
    if sagaState.Step >= 3 {
        o.inventoryService.ReleaseInventory(sagaState.Data["order_id"].(string))
    }
    
    if sagaState.Step >= 2 {
        o.paymentService.RefundPayment(sagaState.Data["payment_id"].(string))
    }
    
    if sagaState.Step >= 1 {
        o.orderService.CancelOrder(sagaState.Data["order_id"].(string))
    }
    
    o.updateSagaState(sagaState.SagaID, "COMPENSATED", nil)
    return errors.New("saga compensated")
}
```

### Saga Pattern Comparison

| Aspect | Choreography | Orchestration |
|--------|--------------|---------------|
| Coordination | Decentralized | Centralized |
| Coupling | Loose | Tighter |
| Complexity | Distributed | Centralized |
| Debugging | Harder | Easier |
| Single Point of Failure | No | Yes (orchestrator) |
| Visibility | Limited | High |
| Best For | Simple workflows | Complex workflows |

## Best Practices Summary

### CQRS Best Practices

1. **Start with CQRS-Lite**
   - Use same database with separate models
   - Add event sourcing only when needed
   - Avoid premature complexity

2. **Separate concerns clearly**
   - Commands modify state, queries read state
   - Never return data from commands
   - Optimize read and write models independently

3. **Use appropriate consistency models**
   - Strong consistency for commands
   - Eventual consistency for queries is often acceptable
   - Consider stale reads trade-offs

4. **Design for idempotency**
   - Commands should be safely retryable
   - Use idempotency keys
   - Handle duplicate commands gracefully

### Event-Driven Best Practices

1. **Choose the right event type**
   - Domain events for internal consistency
   - Integration events for cross-service communication
   - Don't expose domain events externally

2. **Design events carefully**
   - Events are contracts, design them well
   - Include enough context for consumers
   - Version integration events
   - Use past tense naming (OrderCreated, not CreateOrder)

3. **Ensure reliable event delivery**
   - Use outbox pattern for critical events
   - Implement retry logic with exponential backoff
   - Handle duplicate events (idempotent consumers)
   - Monitor event processing

4. **Handle failures gracefully**
   - Implement compensating transactions
   - Use dead letter queues for poison messages
   - Log failures for investigation
   - Alert on repeated failures

### Saga Best Practices

1. **Choose the right saga pattern**
   - Choreography for simple workflows
   - Orchestration for complex workflows
   - Consider team experience and preferences

2. **Design compensating transactions**
   - Every step should have a compensation
   - Compensate in reverse order
   - Make compensations idempotent
   - Handle partial failures

3. **Maintain saga state**
   - Persist saga state for recovery
   - Include enough context for debugging
   - Set timeouts for long-running sagas
   - Monitor saga completion rates

4. **Handle timeouts and retries**
   - Set reasonable timeouts for each step
   - Implement retry logic with backoff
   - Decide when to compensate vs retry
   - Alert on saga failures

### Event Sourcing Best Practices

1. **Design events as facts**
   - Events represent what happened
   - Never modify past events
   - Include all necessary context
   - Use domain language

2. **Optimize event replay**
   - Use snapshots for aggregates with many events
   - Cache projections when possible
   - Consider event upcasting for schema evolution
   - Monitor replay performance

3. **Handle schema evolution**
   - Version events from the start
   - Support multiple event versions
   - Implement event upcasting
   - Never break backward compatibility

4. **Monitor and maintain**
   - Monitor event store size
   - Archive old events if needed
   - Test event replay regularly
   - Have a disaster recovery plan

## Rust Event-Driven Implementation

Rust's async/await and trait system make it excellent for event-driven architectures. The type system ensures type-safe event handling.

### Event-Driven with Tokio Channels

```rust
use tokio::sync::mpsc;

// Domain Event
#[derive(Debug, Clone)]
pub enum OrderEvent {
    Created { order_id: String, customer_id: String },
    Paid { order_id: String, amount: i64 },
    Shipped { order_id: String, tracking: String },
}

// Event Handler Trait
#[async_trait]
pub trait EventHandler {
    async fn handle(&self, event: OrderEvent) -> Result<(), Error>;
}

// Event Bus
pub struct EventBus {
    tx: mpsc::UnboundedSender<OrderEvent>,
}

impl EventBus {
    pub fn new(handlers: Vec<Arc<dyn EventHandler>>) -> Self {
        let (tx, mut rx) = mpsc::unbounded_channel();
        
        tokio::spawn(async move {
            while let Some(event) = rx.recv().await {
                for handler in &handlers {
                    let _ = handler.handle(event.clone()).await;
                }
            }
        });
        
        Self { tx }
    }
    
    pub fn publish(&self, event: OrderEvent) -> Result<(), Error> {
        self.tx.send(event)?;
        Ok(())
    }
}
```

### CQRS with Separate Models

```rust
// Command Model - optimized for writes
pub struct Order {
    id: OrderId,
    items: Vec<OrderItem>,
    status: OrderStatus,
}

impl Order {
    pub fn add_item(&mut self, item: OrderItem) -> Result<(), Error> {
        if self.status != OrderStatus::Draft {
            return Err(Error::OrderNotDraft);
        }
        self.items.push(item);
        Ok(())
    }
}

// Query Model - optimized for reads
#[derive(Debug, Clone)]
pub struct OrderSummary {
    pub id: String,
    pub customer_id: String,
    pub total: i64,
    pub item_count: usize,
    pub status: String,
}

// Command Handler
pub struct CreateOrderHandler {
    repository: Arc<dyn OrderRepository>,
    event_bus: Arc<EventBus>,
}

impl CreateOrderHandler {
    pub async fn handle(&self, cmd: CreateOrderCommand) -> Result<OrderId, Error> {
        let mut order = Order::new(cmd.customer_id);
        
        for item in cmd.items {
            order.add_item(item)?;
        }
        
        let order_id = order.id().clone();
        self.repository.save(&order).await?;
        
        self.event_bus.publish(OrderEvent::Created {
            order_id: order_id.to_string(),
            customer_id: cmd.customer_id,
        })?;
        
        Ok(order_id)
    }
}

// Query Handler
pub struct GetOrderSummaryHandler {
    query_repository: Arc<dyn OrderSummaryRepository>,
}

impl GetOrderSummaryHandler {
    pub async fn handle(&self, query: GetOrderSummaryQuery) -> Result<OrderSummary, Error> {
        self.query_repository.find_by_id(&query.order_id).await
    }
}
```

For comprehensive Rust event-driven patterns, see [best-practices/rust/async-concurrency.md](../../best-practices/rust/async-concurrency.md) and [architecture-patterns/rust/event-driven-architecture.md](../../architecture-patterns/rust/event-driven-architecture.md).

## Common Pitfalls

1. **Over-engineering**
   - Don't use CQRS/Event Sourcing for simple CRUD
   - Start simple, add complexity when needed
   - Measure before optimizing

2. **Ignoring eventual consistency**
   - Understand consistency trade-offs
   - Design UI for eventual consistency
   - Communicate delays to users

3. **Poor event design**
   - Events too granular or too coarse
   - Missing context in events
   - Breaking changes to event schemas

4. **Inadequate error handling**
   - Not handling duplicate events
   - Missing compensating transactions
   - No monitoring or alerting

5. **Tight coupling**
   - Exposing domain events externally
   - Services depending on event order
   - Shared event schemas without versioning

## Further Reading

- **CQRS**: Martin Fowler's CQRS article
- **Event Sourcing**: Greg Young's Event Sourcing resources
- **Sagas**: Chris Richardson's Microservices Patterns
- **Domain Events**: Vaughn Vernon's Domain-Driven Design Distilled
- **Integration Patterns**: Enterprise Integration Patterns by Hohpe and Woolf
