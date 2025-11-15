# CQRS Patterns Guide

## Overview

This guide provides practical patterns for implementing Command Query Responsibility Segregation (CQRS) in applications. It covers command patterns, query patterns, event sourcing basics, read models, projections, sagas for distributed transactions, and implementation examples across multiple technologies.

## Table of Contents

1. [CQRS Fundamentals](#cqrs-fundamentals)
2. [Command Patterns](#command-patterns)
3. [Query Patterns](#query-patterns)
4. [Event Sourcing Basics](#event-sourcing-basics)
5. [Read Models and Projections](#read-models-and-projections)
6. [Sagas for Distributed Transactions](#sagas-for-distributed-transactions)
7. [Implementation Examples](#implementation-examples)

## CQRS Fundamentals

### What is CQRS?

CQRS separates read and write operations into different models:

- **Commands**: Change state (writes)
- **Queries**: Return data (reads)

```
┌─────────────────────────────────────────┐
│           Client Application            │
└────────┬────────────────────┬───────────┘
         │                    │
    Commands              Queries
         │                    │
┌────────▼────────┐  ┌────────▼────────┐
│  Write Model    │  │   Read Model    │
│  (Commands)     │  │   (Queries)     │
│                 │  │                 │
│  - Validation   │  │  - Optimized    │
│  - Business     │  │    for reads    │
│    Logic        │  │  - Denormalized │
│  - Events       │  │  - Fast queries │
└────────┬────────┘  └────────▲────────┘
         │                    │
         │    Domain Events   │
         └────────────────────┘
```

### Benefits

- **Scalability**: Scale reads and writes independently
- **Performance**: Optimize each side separately
- **Flexibility**: Different models for different needs
- **Simplicity**: Focused responsibilities

### When to Use

✅ Use CQRS when:
- Read and write patterns differ significantly
- Need to scale reads and writes independently
- Complex business logic on writes
- Multiple read representations needed

❌ Avoid CQRS when:
- Simple CRUD operations
- Read and write patterns are similar
- Small applications
- Team unfamiliar with pattern


## Command Patterns

### Command Structure

**TypeScript:**

```typescript
// application/commands/CreateTaskCommand.ts
export class CreateTaskCommand {
    constructor(
        public readonly title: string,
        public readonly description: string,
        public readonly assigneeId: string
    ) {}
}

// application/handlers/CreateTaskCommandHandler.ts
export class CreateTaskCommandHandler {
    constructor(
        private readonly taskRepository: TaskRepository,
        private readonly eventBus: EventBus
    ) {}
    
    async handle(command: CreateTaskCommand): Promise<string> {
        // 1. Validate
        if (!command.title) {
            throw new ValidationError('Title is required');
        }
        
        // 2. Create aggregate
        const task = Task.create(
            command.title,
            command.description,
            command.assigneeId
        );
        
        // 3. Persist
        await this.taskRepository.save(task);
        
        // 4. Publish events
        for (const event of task.getDomainEvents()) {
            await this.eventBus.publish(event);
        }
        
        return task.id;
    }
}
```

**Kotlin:**

```kotlin
// application/commands/CreateTaskCommand.kt
data class CreateTaskCommand(
    val title: String,
    val description: String,
    val assigneeId: String
)

// application/handlers/CreateTaskCommandHandler.kt
class CreateTaskCommandHandler(
    private val taskRepository: TaskRepository,
    private val eventBus: EventBus
) {
    suspend fun handle(command: CreateTaskCommand): String {
        // Validate
        require(command.title.isNotBlank()) { "Title is required" }
        
        // Create aggregate
        val task = Task.create(
            title = command.title,
            description = command.description,
            assigneeId = command.assigneeId
        )
        
        // Persist
        taskRepository.save(task)
        
        // Publish events
        task.getDomainEvents().forEach { event ->
            eventBus.publish(event)
        }
        
        return task.id.value
    }
}
```

## Query Patterns

### Query Structure

**TypeScript:**

```typescript
// application/queries/GetTaskByIdQuery.ts
export class GetTaskByIdQuery {
    constructor(public readonly taskId: string) {}
}

// application/handlers/GetTaskByIdQueryHandler.ts
export class GetTaskByIdQueryHandler {
    constructor(private readonly readModel: TaskReadModel) {}
    
    async handle(query: GetTaskByIdQuery): Promise<TaskDTO | null> {
        return await this.readModel.findById(query.taskId);
    }
}

// application/queries/GetTasksByStatusQuery.ts
export class GetTasksByStatusQuery {
    constructor(
        public readonly status: string,
        public readonly page: number = 0,
        public readonly pageSize: number = 20
    ) {}
}

export class GetTasksByStatusQueryHandler {
    constructor(private readonly readModel: TaskReadModel) {}
    
    async handle(query: GetTasksByStatusQuery): Promise<TaskDTO[]> {
        return await this.readModel.findByStatus(
            query.status,
            query.page,
            query.pageSize
        );
    }
}
```

### Read Model

```typescript
// infrastructure/read-models/TaskReadModel.ts
export interface TaskDTO {
    id: string;
    title: string;
    description: string;
    status: string;
    assigneeName: string; // Denormalized
    createdAt: Date;
    updatedAt: Date;
}

export class TaskReadModel {
    constructor(private readonly db: Database) {}
    
    async findById(id: string): Promise<TaskDTO | null> {
        // Optimized read query with joins
        return await this.db.query(`
            SELECT t.id, t.title, t.description, t.status,
                   u.name as assignee_name, t.created_at, t.updated_at
            FROM tasks t
            LEFT JOIN users u ON t.assignee_id = u.id
            WHERE t.id = $1
        `, [id]);
    }
    
    async findByStatus(
        status: string,
        page: number,
        pageSize: number
    ): Promise<TaskDTO[]> {
        const offset = page * pageSize;
        return await this.db.query(`
            SELECT t.id, t.title, t.description, t.status,
                   u.name as assignee_name, t.created_at, t.updated_at
            FROM tasks t
            LEFT JOIN users u ON t.assignee_id = u.id
            WHERE t.status = $1
            ORDER BY t.created_at DESC
            LIMIT $2 OFFSET $3
        `, [status, pageSize, offset]);
    }
}
```

## Event Sourcing Basics

### Event Store

```typescript
// infrastructure/event-store/EventStore.ts
export interface StoredEvent {
    id: string;
    aggregateId: string;
    aggregateType: string;
    eventType: string;
    eventData: any;
    version: number;
    timestamp: Date;
}

export class EventStore {
    constructor(private readonly db: Database) {}
    
    async append(
        aggregateId: string,
        aggregateType: string,
        events: DomainEvent[],
        expectedVersion: number
    ): Promise<void> {
        // Check version for optimistic locking
        const currentVersion = await this.getVersion(aggregateId);
        if (currentVersion !== expectedVersion) {
            throw new ConcurrencyError('Aggregate has been modified');
        }
        
        // Store events
        for (let i = 0; i < events.length; i++) {
            const event = events[i];
            await this.db.query(`
                INSERT INTO events (id, aggregate_id, aggregate_type, event_type, event_data, version, timestamp)
                VALUES ($1, $2, $3, $4, $5, $6, $7)
            `, [
                event.id,
                aggregateId,
                aggregateType,
                event.constructor.name,
                JSON.stringify(event),
                expectedVersion + i + 1,
                event.timestamp
            ]);
        }
    }
    
    async getEvents(aggregateId: string): Promise<StoredEvent[]> {
        return await this.db.query(`
            SELECT * FROM events
            WHERE aggregate_id = $1
            ORDER BY version ASC
        `, [aggregateId]);
    }
    
    async getVersion(aggregateId: string): Promise<number> {
        const result = await this.db.query(`
            SELECT MAX(version) as version
            FROM events
            WHERE aggregate_id = $1
        `, [aggregateId]);
        
        return result[0]?.version || 0;
    }
}
```

### Aggregate Reconstruction

```typescript
// domain/aggregates/Task.ts
export class Task {
    private version: number = 0;
    
    static reconstitute(events: DomainEvent[]): Task {
        const task = new Task();
        
        for (const event of events) {
            task.apply(event);
            task.version++;
        }
        
        return task;
    }
    
    private apply(event: DomainEvent): void {
        if (event instanceof TaskCreatedEvent) {
            this.id = event.taskId;
            this.title = event.title;
            this.status = TaskStatus.PENDING;
        } else if (event instanceof TaskCompletedEvent) {
            this.status = TaskStatus.COMPLETED;
        }
        // ... handle other events
    }
}
```

## Read Models and Projections

### Projection Handler

```typescript
// infrastructure/projections/TaskProjection.ts
export class TaskProjection {
    constructor(
        private readonly readDb: Database,
        private readonly eventBus: EventBus
    ) {
        this.subscribeToEvents();
    }
    
    private subscribeToEvents(): void {
        this.eventBus.subscribe(TaskCreatedEvent, (event) => this.handleTaskCreated(event));
        this.eventBus.subscribe(TaskCompletedEvent, (event) => this.handleTaskCompleted(event));
        this.eventBus.subscribe(TaskAssignedEvent, (event) => this.handleTaskAssigned(event));
    }
    
    private async handleTaskCreated(event: TaskCreatedEvent): Promise<void> {
        await this.readDb.query(`
            INSERT INTO task_read_model (id, title, description, status, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6)
        `, [
            event.taskId,
            event.title,
            event.description,
            'pending',
            event.timestamp,
            event.timestamp
        ]);
    }
    
    private async handleTaskCompleted(event: TaskCompletedEvent): Promise<void> {
        await this.readDb.query(`
            UPDATE task_read_model
            SET status = 'completed', updated_at = $2
            WHERE id = $1
        `, [event.taskId, event.timestamp]);
    }
    
    private async handleTaskAssigned(event: TaskAssignedEvent): Promise<void> {
        // Denormalize assignee name
        const assignee = await this.getUserName(event.assigneeId);
        
        await this.readDb.query(`
            UPDATE task_read_model
            SET assignee_id = $2, assignee_name = $3, updated_at = $4
            WHERE id = $1
        `, [event.taskId, event.assigneeId, assignee, event.timestamp]);
    }
}
```

## Sagas for Distributed Transactions

### Saga Pattern

```typescript
// application/sagas/OrderSaga.ts
export class OrderSaga {
    constructor(
        private readonly orderService: OrderService,
        private readonly paymentService: PaymentService,
        private readonly inventoryService: InventoryService,
        private readonly eventBus: EventBus
    ) {
        this.subscribeToEvents();
    }
    
    private subscribeToEvents(): void {
        this.eventBus.subscribe(OrderPlacedEvent, (event) => this.handleOrderPlaced(event));
        this.eventBus.subscribe(PaymentProcessedEvent, (event) => this.handlePaymentProcessed(event));
        this.eventBus.subscribe(PaymentFailedEvent, (event) => this.handlePaymentFailed(event));
        this.eventBus.subscribe(InventoryReservedEvent, (event) => this.handleInventoryReserved(event));
        this.eventBus.subscribe(InventoryReservationFailedEvent, (event) => this.handleInventoryFailed(event));
    }
    
    private async handleOrderPlaced(event: OrderPlacedEvent): Promise<void> {
        try {
            // Step 1: Reserve inventory
            await this.inventoryService.reserve(event.orderId, event.items);
        } catch (error) {
            // Compensate: Cancel order
            await this.orderService.cancel(event.orderId, 'Inventory reservation failed');
        }
    }
    
    private async handleInventoryReserved(event: InventoryReservedEvent): Promise<void> {
        try {
            // Step 2: Process payment
            await this.paymentService.process(event.orderId, event.amount);
        } catch (error) {
            // Compensate: Release inventory and cancel order
            await this.inventoryService.release(event.orderId);
            await this.orderService.cancel(event.orderId, 'Payment failed');
        }
    }
    
    private async handlePaymentProcessed(event: PaymentProcessedEvent): Promise<void> {
        // Step 3: Confirm order
        await this.orderService.confirm(event.orderId);
    }
    
    private async handlePaymentFailed(event: PaymentFailedEvent): Promise<void> {
        // Compensate: Release inventory and cancel order
        await this.inventoryService.release(event.orderId);
        await this.orderService.cancel(event.orderId, 'Payment failed');
    }
    
    private async handleInventoryFailed(event: InventoryReservationFailedEvent): Promise<void> {
        // Compensate: Cancel order
        await this.orderService.cancel(event.orderId, 'Inventory not available');
    }
}
```

## Implementation Examples

### Complete CQRS System (TypeScript with NestJS)

```typescript
// app.module.ts
@Module({
    imports: [
        CqrsModule,
        TypeOrmModule.forFeature([TaskEntity, TaskReadModelEntity])
    ],
    controllers: [TaskController],
    providers: [
        // Command handlers
        CreateTaskCommandHandler,
        CompleteTaskCommandHandler,
        
        // Query handlers
        GetTaskByIdQueryHandler,
        GetTasksByStatusQueryHandler,
        
        // Repositories
        TaskRepository,
        TaskReadModel,
        
        // Projections
        TaskProjection,
        
        // Sagas
        TaskSaga
    ]
})
export class AppModule {}

// task.controller.ts
@Controller('tasks')
export class TaskController {
    constructor(
        private readonly commandBus: CommandBus,
        private readonly queryBus: QueryBus
    ) {}
    
    @Post()
    async createTask(@Body() dto: CreateTaskDto): Promise<{ id: string }> {
        const command = new CreateTaskCommand(dto.title, dto.description, dto.assigneeId);
        const id = await this.commandBus.execute(command);
        return { id };
    }
    
    @Get(':id')
    async getTask(@Param('id') id: string): Promise<TaskDTO> {
        const query = new GetTaskByIdQuery(id);
        return await this.queryBus.execute(query);
    }
    
    @Get()
    async getTasks(@Query('status') status: string): Promise<TaskDTO[]> {
        const query = new GetTasksByStatusQuery(status);
        return await this.queryBus.execute(query);
    }
    
    @Put(':id/complete')
    async completeTask(@Param('id') id: string): Promise<void> {
        const command = new CompleteTaskCommand(id);
        await this.commandBus.execute(command);
    }
}
```

## Summary

CQRS patterns provide:

- **Separation**: Different models for reads and writes
- **Scalability**: Independent scaling of read and write sides
- **Flexibility**: Optimized models for each operation
- **Event Sourcing**: Complete audit trail of changes
- **Sagas**: Coordination of distributed transactions

Key takeaways:

1. Separate commands (writes) from queries (reads)
2. Use command handlers for business logic
3. Use query handlers for optimized reads
4. Build read models from domain events
5. Use projections to denormalize data
6. Implement sagas for distributed transactions
7. Consider event sourcing for complete audit trail

