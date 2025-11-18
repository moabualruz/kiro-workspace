# Common Issues Troubleshooting Guide

## Overview

This guide provides solutions to common issues encountered when implementing hexagonal architecture, offline-first applications, and event-driven systems across multiple technologies.

## Circular Dependencies

### Problem

Components depend on each other creating a cycle.

### Solution (Dependency Inversion)

**TypeScript:**

```typescript
// ❌ Wrong: Circular dependency
// OrderService depends on CustomerService
// CustomerService depends on OrderService

// ✅ Correct: Use interfaces
// domain/ports/CustomerRepository.ts
export interface CustomerRepository {
    findById(id: string): Promise<Customer | null>;
}

// application/services/OrderService.ts
export class OrderService {
    constructor(private readonly customerRepo: CustomerRepository) {}
}
```

## N+1 Query Problems

### Problem

Loading a collection triggers N additional queries.

### Solution (Eager Loading)

**TypeScript with TypeORM:**

```typescript
// ❌ Wrong: N+1 queries
const orders = await orderRepository.find();
for (const order of orders) {
    const customer = await customerRepository.findById(order.customerId); // N queries
}

// ✅ Correct: Eager loading
const orders = await orderRepository.find({
    relations: ['customer']
});
```

**SQL:**

```sql
-- ✅ Use JOIN
SELECT o.*, c.name as customer_name
FROM orders o
LEFT JOIN customers c ON o.customer_id = c.id;
```

## Memory Leaks

### Problem (JavaScript/TypeScript)

Event listeners not cleaned up.

### Solution

```typescript
// ❌ Wrong: Memory leak
class Component {
    constructor(private eventBus: EventBus) {
        this.eventBus.on('event', this.handler);
    }
}

// ✅ Correct: Cleanup
class Component {
    constructor(private eventBus: EventBus) {
        this.eventBus.on('event', this.handler);
    }
    
    destroy() {
        this.eventBus.off('event', this.handler);
    }
}
```

## Sync Conflicts

### Problem

Multiple devices modify same data offline.

### Solution (Conflict Resolution)

```typescript
// Use Last Write Wins with timestamps
class ConflictResolver {
    resolve(local: Task, remote: Task): Task {
        return local.updatedAt > remote.updatedAt ? local : remote;
    }
}
```

## Performance Bottlenecks

### Problem

Slow database queries.

### Solution (Indexing)

```sql
-- Add indexes for frequently queried columns
CREATE INDEX idx_tasks_status ON tasks(status);
CREATE INDEX idx_tasks_assignee ON tasks(assignee_id);
```

### Problem

Large payload transfers.

### Solution (Pagination)

```typescript
// Implement pagination
async function getTasks(page: number, pageSize: number) {
    const offset = page * pageSize;
    return await db.query(
        'SELECT * FROM tasks LIMIT $1 OFFSET $2',
        [pageSize, offset]
    );
}
```

## Testing Issues

### Problem

Tests fail intermittently.

### Solution (Proper Cleanup)

```typescript
// ✅ Clean up after each test
afterEach(async () => {
    await db.query('DELETE FROM tasks');
    jest.clearAllMocks();
});
```

### Problem

Tests are slow.

### Solution (Use In-Memory Database)

```typescript
// Use SQLite in-memory for tests
const testDb = new Database(':memory:');
```

## Summary

Common issues and solutions:

- **Circular Dependencies**: Use dependency inversion
- **N+1 Queries**: Use eager loading and joins
- **Memory Leaks**: Clean up event listeners
- **Sync Conflicts**: Implement conflict resolution
- **Performance**: Add indexes and pagination
- **Testing**: Proper cleanup and in-memory databases
