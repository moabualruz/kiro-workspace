# Standard: CQRS Pattern

## Description

Command Query Responsibility Segregation (CQRS) is a pattern that separates read and write operations into different models. Commands modify state, while queries retrieve state without side effects.

## Applicability

This standard applies to:

- Projects with read/write workload separation
- Systems with complex queries
- Applications requiring event sourcing
- Distributed systems with eventual consistency
- High-scale applications with different read/write patterns

## Requirements

1. **Separate Read and Write Models**
   - Commands modify the write model
   - Queries use the read model
   - Synchronize models asynchronously
   - Support eventual consistency

2. **Implement Command Handlers**
   - Handle state modifications
   - Validate commands
   - Publish events
   - Support transactions

3. **Implement Query Handlers**
   - Retrieve data from read model
   - Support complex queries
   - Optimize for read performance
   - Support caching

4. **Synchronize Models**
   - Use events to update read model
   - Handle eventual consistency
   - Support model rebuilding
   - Handle failures gracefully

## Implementation

### Step 1: Define Commands and Queries

```typescript
// Commands
interface Command {
  commandId: string;
  timestamp: Date;
}

interface CreateUserCommand extends Command {
  email: string;
  name: string;
}

// Queries
interface Query {
  queryId: string;
}

interface GetUserQuery extends Query {
  userId: string;
}
```

### Step 2: Implement Handlers

Create separate handlers for commands and queries.

### Step 3: Choose Synchronization Strategy

- Event-based synchronization
- Polling-based synchronization
- Message queue-based synchronization

### Step 4: Handle Eventual Consistency

- Document consistency guarantees
- Handle stale reads
- Support cache invalidation
- Monitor synchronization lag

## Examples

### TypeScript/NestJS CQRS

```typescript
// Command
export class CreateUserCommand {
  constructor(
    public readonly email: string,
    public readonly name: string,
  ) {}
}

// Command Handler
@CommandHandler(CreateUserCommand)
export class CreateUserHandler implements ICommandHandler<CreateUserCommand> {
  constructor(
    private userRepository: UserRepository,
    private eventBus: EventBus,
  ) {}

  async execute(command: CreateUserCommand): Promise<User> {
    const user = new User(command.email, command.name);
    await this.userRepository.save(user);
    
    this.eventBus.publish(new UserCreatedEvent(user.id, command.email, command.name));
    return user;
  }
}

// Query
export class GetUserQuery {
  constructor(public readonly userId: string) {}
}

// Query Handler
@QueryHandler(GetUserQuery)
export class GetUserHandler implements IQueryHandler<GetUserQuery> {
  constructor(private userReadModel: UserReadModel) {}

  async execute(query: GetUserQuery): Promise<UserDTO> {
    return this.userReadModel.findById(query.userId);
  }
}
```

## Related Standards

- [Event-Driven Architecture](./event-driven-architecture.md)
- [Event Sourcing](./event-sourcing.md)
- [Layered Architecture](./layered-architecture.md)

## Sources

- **Pattern**: CQRS Pattern by Greg Young
- **Extracted from**: 3 workspace documents
- **Industry Standard**: Widely adopted in complex systems
- **References**:
  - CQRS Pattern by Martin Fowler
  - Building Event-Driven Microservices by Adam Bellemare

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
