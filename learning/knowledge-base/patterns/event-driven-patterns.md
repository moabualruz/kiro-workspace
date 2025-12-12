# Event-Driven Patterns Guide

## Overview

This guide covers event-driven architecture patterns including domain events vs integration events, event bus patterns, event versioning, event replay, eventual consistency, and event sourcing with implementation examples across multiple technologies.

## Domain Events vs Integration Events

### Domain Events

**Purpose**: Communicate changes within a bounded context

**Characteristics**:

- Internal to the application
- Rich domain language
- Can be changed freely
- Synchronous or asynchronous

**TypeScript Example:**

```typescript
// domain/events/TaskCompletedEvent.ts
export class TaskCompletedEvent implements DomainEvent {
    constructor(
        public readonly taskId: TaskId,
        public readonly completedBy: UserId,
        public readonly completedAt: Date,
        public readonly eventId: string = uuid()
    ) {}
}
```

### Integration Events

**Purpose**: Communicate between bounded contexts or systems

**Characteristics**:

- Cross-boundary communication
- Versioned and stable
- Backward compatible
- Always asynchronous

**TypeScript Example:**

```typescript
// integration/events/OrderPlacedIntegrationEvent.ts
export interface OrderPlacedIntegrationEvent {
    eventId: string;
    eventType: 'OrderPlaced';
    version: '1.0';
    timestamp: string;
    data: {
        orderId: string;
        customerId: string;
        totalAmount: number;
        currency: string;
    };
}
```

## Event Bus Patterns

### In-Memory Event Bus

```typescript
// infrastructure/events/InMemoryEventBus.ts
export class InMemoryEventBus {
    private handlers: Map<string, Array<(event: any) => Promise<void>>> = new Map();
    
    subscribe<T>(eventType: new (...args: any[]) => T, handler: (event: T) => Promise<void>): void {
        const eventName = eventType.name;
        if (!this.handlers.has(eventName)) {
            this.handlers.set(eventName, []);
        }
        this.handlers.get(eventName)!.push(handler);
    }
    
    async publish(event: any): Promise<void> {
        const eventName = event.constructor.name;
        const handlers = this.handlers.get(eventName) || [];
        
        await Promise.all(handlers.map(handler => handler(event)));
    }
}
```

### Message Broker Event Bus (RabbitMQ)

```typescript
// infrastructure/events/RabbitMQEventBus.ts
import amqp from 'amqplib';

export class RabbitMQEventBus {
    private connection: amqp.Connection | null = null;
    private channel: amqp.Channel | null = null;
    
    async connect(url: string): Promise<void> {
        this.connection = await amqp.connect(url);
        this.channel = await this.connection.createChannel();
        await this.channel.assertExchange('events', 'topic', { durable: true });
    }
    
    async publish(event: IntegrationEvent): Promise<void> {
        const routingKey = `${event.eventType}.${event.version}`;
        const message = JSON.stringify(event);
        
        this.channel!.publish(
            'events',
            routingKey,
            Buffer.from(message),
            { persistent: true }
        );
    }
    
    async subscribe(pattern: string, handler: (event: any) => Promise<void>): Promise<void> {
        const queue = await this.channel!.assertQueue('', { exclusive: true });
        await this.channel!.bindQueue(queue.queue, 'events', pattern);
        
        this.channel!.consume(queue.queue, async (msg) => {
            if (msg) {
                const event = JSON.parse(msg.content.toString());
                await handler(event);
                this.channel!.ack(msg);
            }
        });
    }
}
```

## Event Versioning

### Versioning Strategy

```typescript
// integration/events/OrderPlacedEvent.ts
export interface OrderPlacedEventV1 {
    eventType: 'OrderPlaced';
    version: '1.0';
    data: {
        orderId: string;
        customerId: string;
        totalAmount: number;
    };
}

export interface OrderPlacedEventV2 {
    eventType: 'OrderPlaced';
    version: '2.0';
    data: {
        orderId: string;
        customerId: string;
        items: Array<{ productId: string; quantity: number; price: number }>;
        totalAmount: number;
        currency: string; // New field
    };
}

// Upcaster: Convert old version to new
export class OrderPlacedEventUpcaster {
    upcast(event: OrderPlacedEventV1): OrderPlacedEventV2 {
        return {
            eventType: 'OrderPlaced',
            version: '2.0',
            data: {
                ...event.data,
                items: [], // Default value for new field
                currency: 'USD' // Default value
            }
        };
    }
}
```

## Event Replay

```typescript
// infrastructure/event-store/EventReplayer.ts
export class EventReplayer {
    constructor(
        private readonly eventStore: EventStore,
        private readonly eventBus: EventBus
    ) {}
    
    async replayAll(): Promise<void> {
        const events = await this.eventStore.getAllEvents();
        
        for (const event of events) {
            await this.eventBus.publish(event);
        }
    }
    
    async replayForAggregate(aggregateId: string): Promise<void> {
        const events = await this.eventStore.getEvents(aggregateId);
        
        for (const event of events) {
            await this.eventBus.publish(event);
        }
    }
    
    async replayFromTimestamp(timestamp: Date): Promise<void> {
        const events = await this.eventStore.getEventsSince(timestamp);
        
        for (const event of events) {
            await this.eventBus.publish(event);
        }
    }
}
```

## Eventual Consistency

```typescript
// application/handlers/OrderEventHandlers.ts
export class OrderEventHandlers {
    constructor(
        private readonly inventoryService: InventoryService,
        private readonly notificationService: NotificationService
    ) {}
    
    @EventHandler(OrderPlacedEvent)
    async handleOrderPlaced(event: OrderPlacedEvent): Promise<void> {
        // Eventually consistent: Inventory updated asynchronously
        await this.inventoryService.reserveItems(event.orderId, event.items);
    }
    
    @EventHandler(OrderConfirmedEvent)
    async handleOrderConfirmed(event: OrderConfirmedEvent): Promise<void> {
        // Eventually consistent: Notification sent asynchronously
        await this.notificationService.sendOrderConfirmation(event.orderId);
    }
}
```

## Summary

Event-driven patterns enable:

- **Decoupling**: Services communicate through events
- **Scalability**: Asynchronous processing
- **Flexibility**: Easy to add new event handlers
- **Audit Trail**: Complete history of changes

Key takeaways:

1. Use domain events within bounded contexts
2. Use integration events between contexts
3. Version events for backward compatibility
4. Implement event replay for recovery
5. Embrace eventual consistency
6. Use event sourcing for complete audit trail
