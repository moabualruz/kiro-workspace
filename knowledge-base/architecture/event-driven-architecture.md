# Standard: Event-Driven Architecture

## Description

Event-Driven Architecture is a software design pattern that promotes the production, detection, consumption, and reaction to events. Events are significant changes in state or occurrences that are communicated throughout the system.

## Applicability

This standard applies to:

- Projects requiring loose coupling between components
- Systems with asynchronous workflows
- Applications needing real-time updates
- Distributed systems with multiple services
- Projects requiring audit trails and event sourcing

## Requirements

1. **Define Event Types**
   - Create clear event definitions
   - Include event metadata
   - Support event versioning
   - Document event schemas

2. **Implement Event Publishers**
   - Emit events when state changes
   - Support multiple event types
   - Handle event serialization
   - Support event routing

3. **Implement Event Subscribers**
   - React to events asynchronously
   - Support multiple subscribers per event
   - Handle event ordering
   - Support error handling and retries

4. **Handle Event Ordering**
   - Maintain causal ordering where needed
   - Support eventual consistency
   - Handle out-of-order events
   - Document ordering guarantees

## Implementation

### Step 1: Choose Event Bus/Broker

- In-process event bus (simple applications)
- Message queue (RabbitMQ, Kafka)
- Cloud event services (AWS SNS/SQS, Azure Service Bus)
- Event streaming (Kafka, Pulsar)

### Step 2: Define Event Schema

```typescript
interface DomainEvent {
  eventId: string;
  eventType: string;
  aggregateId: string;
  aggregateType: string;
  timestamp: Date;
  version: number;
  data: Record<string, unknown>;
}

interface UserCreatedEvent extends DomainEvent {
  eventType: 'UserCreated';
  data: {
    userId: string;
    email: string;
    name: string;
  };
}
```

### Step 3: Implement Handlers

Create event handlers that react to events.

### Step 4: Support Async Processing

- Use async/await patterns
- Support background processing
- Handle timeouts and retries
- Monitor event processing

## Examples

### TypeScript/NestJS Event-Driven

```typescript
// Define event
export class UserCreatedEvent {
  constructor(
    public readonly userId: string,
    public readonly email: string,
    public readonly name: string,
  ) {}
}

// Publish event
@Injectable()
export class UserService {
  constructor(private eventEmitter: EventEmitter2) {}

  async createUser(email: string, name: string): Promise<User> {
    const user = new User(email, name);
    await this.userRepository.save(user);
    
    this.eventEmitter.emit('user.created', new UserCreatedEvent(user.id, email, name));
    return user;
  }
}

// Subscribe to event
@Injectable()
export class UserNotificationService {
  @OnEvent('user.created')
  async handleUserCreated(event: UserCreatedEvent) {
    await this.sendWelcomeEmail(event.email);
  }
}
```

### Python/FastAPI Event-Driven

```python
from typing import Callable, List

class EventBus:
    def __init__(self):
        self.subscribers: dict[str, List[Callable]] = {}

    def subscribe(self, event_type: str, handler: Callable):
        if event_type not in self.subscribers:
            self.subscribers[event_type] = []
        self.subscribers[event_type].append(handler)

    async def publish(self, event_type: str, event: dict):
        if event_type in self.subscribers:
            for handler in self.subscribers[event_type]:
                await handler(event)

# Usage
event_bus = EventBus()

class UserService:
    def __init__(self, event_bus: EventBus):
        self.event_bus = event_bus

    async def create_user(self, email: str, name: str) -> User:
        user = User(email=email, name=name)
        await self.repository.save(user)
        
        await self.event_bus.publish('user.created', {
            'user_id': user.id,
            'email': email,
            'name': name,
        })
        return user

class UserNotificationService:
    def __init__(self, event_bus: EventBus):
        event_bus.subscribe('user.created', self.handle_user_created)

    async def handle_user_created(self, event: dict):
        await self.send_welcome_email(event['email'])
```

## Related Standards

- [CQRS Pattern](./cqrs-pattern.md)
- [Event Sourcing](./event-sourcing.md)
- [Microservices Architecture](./microservices-architecture.md)

## Sources

- **Pattern**: Event-Driven Architecture
- **Extracted from**: 5 workspace documents
- **Industry Standard**: Widely adopted in distributed systems
- **References**:
  - Building Event-Driven Microservices by Adam Bellemare
  - Event Sourcing Pattern by Martin Fowler

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
