# Testing Strategies Guide

## Overview

This guide provides testing strategies across multiple technologies including unit testing patterns, integration testing patterns, contract testing for APIs, mocking strategies, and test doubles.

## Testing Strategies Per Technology

### TypeScript/JavaScript (Jest/Vitest)

**Unit Test:**

```typescript
// domain/entities/Task.test.ts
describe('Task', () => {
    it('should create task with pending status', () => {
        const task = Task.create('Buy milk', 'user-1');
        
        expect(task.status).toBe(TaskStatus.PENDING);
        expect(task.title).toBe('Buy milk');
    });
    
    it('should not allow completing cancelled task', () => {
        const task = Task.create('Buy milk', 'user-1');
        task.cancel();
        
        expect(() => task.complete()).toThrow('Cannot complete cancelled task');
    });
});
```

**Integration Test:**

```typescript
// infrastructure/persistence/TaskRepository.test.ts
describe('TaskRepository', () => {
    let repository: TaskRepository;
    let db: Database;
    
    beforeAll(async () => {
        db = await setupTestDatabase();
        repository = new TaskRepository(db);
    });
    
    afterAll(async () => {
        await db.close();
    });
    
    it('should save and retrieve task', async () => {
        const task = Task.create('Buy milk', 'user-1');
        await repository.save(task);
        
        const retrieved = await repository.findById(task.id);
        expect(retrieved).toEqual(task);
    });
});
```

### Python (pytest)

**Unit Test:**

```python
# tests/unit/domain/test_task.py
def test_create_task_with_pending_status():
    task = Task.create(title="Buy milk", assignee_id="user-1")
    
    assert task.status == TaskStatus.PENDING
    assert task.title == "Buy milk"

def test_cannot_complete_cancelled_task():
    task = Task.create(title="Buy milk", assignee_id="user-1")
    task.cancel()
    
    with pytest.raises(ValueError, match="Cannot complete cancelled task"):
        task.complete()
```

**Integration Test:**

```python
# tests/integration/test_task_repository.py
@pytest.fixture
async def repository(test_db):
    return TaskRepository(test_db)

async def test_save_and_retrieve_task(repository):
    task = Task.create(title="Buy milk", assignee_id="user-1")
    await repository.save(task)
    
    retrieved = await repository.find_by_id(task.id)
    assert retrieved == task
```

### Kotlin (JUnit)

**Unit Test:**

```kotlin
// domain/entities/TaskTest.kt
class TaskTest {
    @Test
    fun `should create task with pending status`() {
        val task = Task.create("Buy milk", UserId("user-1"))
        
        assertEquals(TaskStatus.PENDING, task.status)
        assertEquals("Buy milk", task.title)
    }
    
    @Test
    fun `should not allow completing cancelled task`() {
        val task = Task.create("Buy milk", UserId("user-1"))
        task.cancel()
        
        assertThrows<IllegalStateException> {
            task.complete()
        }
    }
}
```

## Contract Testing for APIs

### Consumer-Driven Contracts (Pact)

**Consumer Test:**

```typescript
// tests/contract/task-api.pact.test.ts
import { Pact } from '@pact-foundation/pact';

describe('Task API Contract', () => {
    const provider = new Pact({
        consumer: 'WebApp',
        provider: 'TaskAPI'
    });
    
    beforeAll(() => provider.setup());
    afterAll(() => provider.finalize());
    
    it('should get task by id', async () => {
        await provider.addInteraction({
            state: 'task exists',
            uponReceiving: 'a request for task',
            withRequest: {
                method: 'GET',
                path: '/api/tasks/task-1'
            },
            willRespondWith: {
                status: 200,
                body: {
                    id: 'task-1',
                    title: 'Buy milk',
                    status: 'pending'
                }
            }
        });
        
        const response = await fetch('http://localhost:1234/api/tasks/task-1');
        const task = await response.json();
        
        expect(task.id).toBe('task-1');
    });
});
```

## Mocking Strategies

### Test Doubles

**Stub:**

```typescript
class StubTaskRepository implements TaskRepository {
    async findById(id: string): Promise<Task | null> {
        return Task.create('Buy milk', 'user-1');
    }
    
    async save(task: Task): Promise<void> {
        // Do nothing
    }
}
```

**Mock:**

```typescript
const mockRepository = {
    findById: jest.fn(),
    save: jest.fn()
};

mockRepository.findById.mockResolvedValue(task);
await useCase.execute(command);
expect(mockRepository.save).toHaveBeenCalledWith(task);
```

**Spy:**

```typescript
const repository = new TaskRepository(db);
const spy = jest.spyOn(repository, 'save');

await useCase.execute(command);
expect(spy).toHaveBeenCalled();
```

## Summary

Testing strategies provide:

- **Unit Tests**: Fast, isolated tests of business logic
- **Integration Tests**: Test component interactions
- **Contract Tests**: Ensure API compatibility
- **Mocking**: Isolate units under test

Key takeaways:

1. Write unit tests for domain logic
2. Use integration tests for infrastructure
3. Implement contract tests for APIs
4. Use appropriate test doubles
5. Follow testing pyramid (more unit, fewer integration)
6. Test behavior, not implementation
