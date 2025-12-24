# Unified Event-Driven Architecture Standards

**Purpose**: Comprehensive guidance for implementing event-driven systems across all supported technologies in the workspace.

**Applies To**: All projects using event sourcing, CQRS, pub/sub messaging, or event-driven workflows.

---

## Core Principles

### 1. Event as Source of Truth
- Events are immutable records of what happened
- Events are the primary source of state
- State is derived from events
- Events enable audit trails and time-travel debugging

### 2. Eventual Consistency
- Systems don't require immediate consistency
- Consistency achieved through event propagation
- Conflicts resolved through domain logic
- Monitoring for consistency gaps

### 3. Loose Coupling
- Services communicate through events, not direct calls
- Services don't know about each other
- Event schema versioning enables evolution
- Services can be deployed independently

### 4. Multi-Tenant Awareness
- Tenant ID in all events
- Event routing by tenant
- Tenant-specific event handlers
- Cross-tenant event isolation

---

## Event Design

### Event Structure
```json
{
  "id": "evt-123456",
  "type": "user.created",
  "version": "1.0",
  "tenant_id": "tenant-123",
  "aggregate_id": "user-789",
  "aggregate_type": "User",
  "timestamp": "2024-11-24T15:30:00Z",
  "correlation_id": "req-123456",
  "causation_id": "cmd-123456",
  "data": {
    "user_id": "user-789",
    "email": "user@example.com",
    "name": "John Doe"
  },
  "metadata": {
    "source": "user-service",
    "user_id": "admin-123",
    "ip_address": "192.168.1.100"
  }
}
```

### Event Naming
- **Pattern**: `{aggregate}.{action}` (e.g., `user.created`, `order.shipped`)
- **Tense**: Past tense (created, updated, deleted, shipped)
- **Specificity**: Specific enough to be actionable
- **Versioning**: Include version for schema evolution

### Event Types

**Domain Events**: Business-significant events
```json
{
  "type": "order.placed",
  "data": {
    "order_id": "order-123",
    "customer_id": "customer-456",
    "total_amount": 99.99
  }
}
```

**Integration Events**: Cross-service communication
```json
{
  "type": "payment.processed",
  "data": {
    "payment_id": "payment-789",
    "order_id": "order-123",
    "amount": 99.99
  }
}
```

**System Events**: Infrastructure events
```json
{
  "type": "system.backup_completed",
  "data": {
    "backup_id": "backup-123",
    "duration_ms": 5000
  }
}
```

---

## Event Sourcing

### Event Store Design
```sql
CREATE TABLE events (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  tenant_id UUID NOT NULL,
  aggregate_id UUID NOT NULL,
  aggregate_type VARCHAR(255) NOT NULL,
  event_type VARCHAR(255) NOT NULL,
  event_version VARCHAR(10) NOT NULL,
  data JSONB NOT NULL,
  metadata JSONB NOT NULL,
  timestamp TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
  correlation_id UUID,
  causation_id UUID,
  FOREIGN KEY (tenant_id) REFERENCES tenants(id)
);

CREATE INDEX idx_events_tenant_aggregate ON events(tenant_id, aggregate_id);
CREATE INDEX idx_events_type ON events(event_type);
CREATE INDEX idx_events_timestamp ON events(timestamp);
CREATE INDEX idx_events_correlation ON events(correlation_id);
```

### Event Replay
```typescript
class EventStore {
  async getEvents(aggregateId: string, fromVersion: number = 0): Promise<Event[]> {
    return db.query(
      'SELECT * FROM events WHERE aggregate_id = ? AND version > ? ORDER BY version ASC',
      [aggregateId, fromVersion]
    );
  }

  async replayAggregate(aggregateId: string): Promise<Aggregate> {
    const events = await this.getEvents(aggregateId);
    let aggregate = new Aggregate(aggregateId);
    
    for (const event of events) {
      aggregate.applyEvent(event);
    }
    
    return aggregate;
  }

  async replayToTimestamp(aggregateId: string, timestamp: Date): Promise<Aggregate> {
    const events = await db.query(
      'SELECT * FROM events WHERE aggregate_id = ? AND timestamp <= ? ORDER BY timestamp ASC',
      [aggregateId, timestamp]
    );
    
    let aggregate = new Aggregate(aggregateId);
    for (const event of events) {
      aggregate.applyEvent(event);
    }
    
    return aggregate;
  }
}
```

### Snapshots
```typescript
class SnapshotStore {
  async saveSnapshot(aggregateId: string, version: number, state: any): Promise<void> {
    await db.query(
      'INSERT INTO snapshots (aggregate_id, version, state) VALUES (?, ?, ?)',
      [aggregateId, version, JSON.stringify(state)]
    );
  }

  async getLatestSnapshot(aggregateId: string): Promise<Snapshot | null> {
    return db.queryOne(
      'SELECT * FROM snapshots WHERE aggregate_id = ? ORDER BY version DESC LIMIT 1',
      [aggregateId]
    );
  }

  async replayFromSnapshot(aggregateId: string): Promise<Aggregate> {
    const snapshot = await this.getLatestSnapshot(aggregateId);
    
    let aggregate = snapshot 
      ? Aggregate.fromSnapshot(snapshot)
      : new Aggregate(aggregateId);
    
    const events = await eventStore.getEvents(aggregateId, snapshot?.version || 0);
    for (const event of events) {
      aggregate.applyEvent(event);
    }
    
    return aggregate;
  }
}
```

---

## CQRS Pattern

### Command Side
```typescript
// Commands
interface CreateUserCommand {
  type: 'CreateUser';
  userId: string;
  email: string;
  name: string;
}

// Command Handler
class CreateUserCommandHandler {
  async handle(command: CreateUserCommand): Promise<void> {
    const user = new User(command.userId);
    user.create(command.email, command.name);
    
    // Save events
    await eventStore.saveEvents(user.id, user.uncommittedEvents);
    
    // Publish events
    await eventBus.publish(user.uncommittedEvents);
  }
}

// Aggregate
class User {
  private id: string;
  private email: string;
  private name: string;
  private uncommittedEvents: Event[] = [];

  create(email: string, name: string): void {
    this.applyEvent({
      type: 'UserCreated',
      data: { email, name }
    });
  }

  private applyEvent(event: Event): void {
    switch (event.type) {
      case 'UserCreated':
        this.email = event.data.email;
        this.name = event.data.name;
        break;
    }
    this.uncommittedEvents.push(event);
  }
}
```

### Query Side
```typescript
// Read Model
interface UserReadModel {
  id: string;
  email: string;
  name: string;
  createdAt: Date;
}

// Event Handler (updates read model)
class UserEventHandler {
  async onUserCreated(event: UserCreatedEvent): Promise<void> {
    await readModelDb.query(
      'INSERT INTO user_read_model (id, email, name, created_at) VALUES (?, ?, ?, ?)',
      [event.data.userId, event.data.email, event.data.name, event.timestamp]
    );
  }

  async onUserUpdated(event: UserUpdatedEvent): Promise<void> {
    await readModelDb.query(
      'UPDATE user_read_model SET email = ?, name = ? WHERE id = ?',
      [event.data.email, event.data.name, event.data.userId]
    );
  }
}

// Query
class UserQueries {
  async getUserById(userId: string): Promise<UserReadModel> {
    return readModelDb.queryOne(
      'SELECT * FROM user_read_model WHERE id = ?',
      [userId]
    );
  }

  async getUsersByTenant(tenantId: string): Promise<UserReadModel[]> {
    return readModelDb.query(
      'SELECT * FROM user_read_model WHERE tenant_id = ? ORDER BY created_at DESC',
      [tenantId]
    );
  }
}
```

---

## Message Broker Patterns

### Pub/Sub with RabbitMQ
```typescript
class EventBus {
  private channel: Channel;

  async publish(event: Event): Promise<void> {
    const exchange = `events.${event.type.split('.')[0]}`;
    const routingKey = event.type;
    
    await this.channel.assertExchange(exchange, 'topic', { durable: true });
    await this.channel.publish(
      exchange,
      routingKey,
      Buffer.from(JSON.stringify(event)),
      { persistent: true, contentType: 'application/json' }
    );
  }

  async subscribe(eventType: string, handler: (event: Event) => Promise<void>): Promise<void> {
    const exchange = `events.${eventType.split('.')[0]}`;
    const queue = `${this.serviceName}.${eventType}`;
    
    await this.channel.assertExchange(exchange, 'topic', { durable: true });
    await this.channel.assertQueue(queue, { durable: true });
    await this.channel.bindQueue(queue, exchange, eventType);
    
    await this.channel.consume(queue, async (msg) => {
      if (msg) {
        const event = JSON.parse(msg.content.toString());
        try {
          await handler(event);
          this.channel.ack(msg);
        } catch (error) {
          console.error('Error handling event:', error);
          this.channel.nack(msg, false, true); // Requeue
        }
      }
    });
  }
}
```

### Pub/Sub with Kafka
```typescript
class KafkaEventBus {
  private producer: Producer;
  private consumer: Consumer;

  async publish(event: Event): Promise<void> {
    const topic = `events.${event.type.split('.')[0]}`;
    
    await this.producer.send({
      topic,
      messages: [
        {
          key: event.aggregate_id,
          value: JSON.stringify(event),
          headers: {
            'correlation-id': event.correlation_id,
            'tenant-id': event.tenant_id
          }
        }
      ]
    });
  }

  async subscribe(eventType: string, handler: (event: Event) => Promise<void>): Promise<void> {
    const topic = `events.${eventType.split('.')[0]}`;
    
    await this.consumer.subscribe({ topic, fromBeginning: false });
    
    await this.consumer.run({
      eachMessage: async ({ topic, partition, message }) => {
        const event = JSON.parse(message.value.toString());
        
        if (event.type === eventType) {
          try {
            await handler(event);
          } catch (error) {
            console.error('Error handling event:', error);
            throw error; // Will trigger retry
          }
        }
      }
    });
  }
}
```

---

## Event Versioning

### Schema Evolution
```typescript
// Version 1.0
interface UserCreatedEventV1 {
  type: 'UserCreated';
  version: '1.0';
  data: {
    userId: string;
    email: string;
  };
}

// Version 2.0 (added name field)
interface UserCreatedEventV2 {
  type: 'UserCreated';
  version: '2.0';
  data: {
    userId: string;
    email: string;
    name: string;
  };
}

// Upcasting
class EventUpcaster {
  upcast(event: Event): Event {
    if (event.type === 'UserCreated' && event.version === '1.0') {
      return {
        ...event,
        version: '2.0',
        data: {
          ...event.data,
          name: event.data.email.split('@')[0] // Default name
        }
      };
    }
    return event;
  }
}
```

### Backward Compatibility
```typescript
// Always support old versions
class EventHandler {
  async handle(event: Event): Promise<void> {
    const upcasted = this.upcast(event);
    
    switch (upcasted.type) {
      case 'UserCreated':
        await this.handleUserCreated(upcasted);
        break;
    }
  }

  private upcast(event: Event): Event {
    // Upcast old versions to current version
    if (event.version === '1.0') {
      return this.upcastV1ToV2(event);
    }
    return event;
  }
}
```

---

## Consistency and Idempotency

### Idempotent Event Handling
```typescript
class IdempotentEventHandler {
  async handle(event: Event): Promise<void> {
    // Check if already processed
    const processed = await db.queryOne(
      'SELECT * FROM processed_events WHERE event_id = ?',
      [event.id]
    );
    
    if (processed) {
      return; // Already processed
    }
    
    try {
      // Process event
      await this.processEvent(event);
      
      // Mark as processed
      await db.query(
        'INSERT INTO processed_events (event_id, processed_at) VALUES (?, ?)',
        [event.id, new Date()]
      );
    } catch (error) {
      console.error('Error processing event:', error);
      throw error;
    }
  }
}
```

### Eventual Consistency Monitoring
```typescript
class ConsistencyMonitor {
  async checkConsistency(): Promise<void> {
    // Compare event store with read models
    const eventCount = await eventStore.count();
    const readModelCount = await readModel.count();
    
    if (eventCount !== readModelCount) {
      console.warn(`Consistency gap detected: ${eventCount} events, ${readModelCount} read models`);
      
      // Trigger rebuild
      await this.rebuildReadModels();
    }
  }

  async rebuildReadModels(): Promise<void> {
    // Clear read models
    await readModel.clear();
    
    // Replay all events
    const events = await eventStore.getAllEvents();
    for (const event of events) {
      await this.handleEvent(event);
    }
  }
}
```

---

## Language-Specific Implementation Patterns

### TypeScript/Node.js (NestJS)
```typescript
@Injectable()
export class EventBusService {
  constructor(private amqp: AmqpService) {}

  async publishEvent(event: DomainEvent): Promise<void> {
    const exchange = `events.${event.constructor.name}`;
    await this.amqp.publish(exchange, event.type, event);
  }

  async subscribeToEvent(
    eventType: string,
    handler: (event: DomainEvent) => Promise<void>
  ): Promise<void> {
    const queue = `${process.env.SERVICE_NAME}.${eventType}`;
    await this.amqp.subscribe(queue, handler);
  }
}

@EventsHandler(UserCreatedEvent)
export class UserCreatedEventHandler implements IEventHandler<UserCreatedEvent> {
  constructor(private readModelService: UserReadModelService) {}

  async handle(event: UserCreatedEvent): Promise<void> {
    await this.readModelService.createUser(event);
  }
}
```

### Python (FastAPI + Pydantic)
```python
from pydantic import BaseModel
from typing import Generic, TypeVar
from datetime import datetime
from uuid import UUID

class DomainEvent(BaseModel):
    id: UUID
    type: str
    version: str
    tenant_id: UUID
    aggregate_id: UUID
    timestamp: datetime
    data: dict

class EventBus:
    async def publish(self, event: DomainEvent) -> None:
        exchange = f"events.{event.type.split('.')[0]}"
        await self.amqp.publish(exchange, event.type, event.dict())
    
    async def subscribe(self, event_type: str, handler: Callable) -> None:
        queue = f"{os.getenv('SERVICE_NAME')}.{event_type}"
        await self.amqp.subscribe(queue, handler)

class UserCreatedEventHandler:
    async def handle(self, event: DomainEvent) -> None:
        await self.read_model_service.create_user(event)
```

### Rust (Tokio + Serde)
```rust
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Serialize, Deserialize, Clone)]
pub struct DomainEvent {
    pub id: Uuid,
    pub event_type: String,
    pub version: String,
    pub tenant_id: Uuid,
    pub aggregate_id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub data: serde_json::Value,
}

pub struct EventBus {
    publisher: Publisher,
}

impl EventBus {
    pub async fn publish(&self, event: DomainEvent) -> Result<()> {
        let topic = format!("events.{}", event.event_type.split('.').next().unwrap());
        self.publisher.publish(&topic, &event).await
    }

    pub async fn subscribe<F>(&self, event_type: &str, handler: F) -> Result<()>
    where
        F: Fn(DomainEvent) + Send + 'static,
    {
        let topic = format!("events.{}", event_type.split('.').next().unwrap());
        self.publisher.subscribe(&topic, handler).await
    }
}
```

### Kotlin (Spring Boot)
```kotlin
@Service
class EventBusService(
    private val rabbitTemplate: RabbitTemplate
) {
    fun publishEvent(event: DomainEvent) {
        val exchange = "events.${event.type.split('.')[0]}"
        rabbitTemplate.convertAndSend(exchange, event.type, event)
    }
}

@Component
class UserCreatedEventHandler(
    private val readModelService: UserReadModelService
) {
    @RabbitListener(queues = ["user.created"])
    suspend fun handle(event: UserCreatedEvent) {
        readModelService.createUser(event)
    }
}
```

---

## Related Documents

- [Architecture Standards](../../.ai/control-sack/architecture-standards.md) - Architectural guidance
- [API Design Standards](./unified-standards.md) - REST API patterns
- [Database Standards](../databases/unified-standards.md) - Database patterns
- [Observability Standards](../../.ai/control-sack/observability.md) - Monitoring guidance
- [Quality Standards](../../.ai/control-sack/quality-standards.md) - Testing and quality approaches
