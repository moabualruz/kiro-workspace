# Standard: Async Testing

## Description

Async Testing verifies that asynchronous code works correctly. It includes testing async/await functions, promises, callbacks, and concurrent behavior.

## Applicability

This standard applies to:

- Async/await code
- Promise-based code
- Callback-based code
- Concurrent operations
- Real-time communication

## Requirements

1. **Test Asynchronous Operations**
   - Test async functions
   - Test promise resolution
   - Test promise rejection
   - Test callback execution

2. **Handle Timeouts**
   - Set appropriate timeouts
   - Handle timeout errors
   - Test timeout scenarios
   - Verify timeout behavior

3. **Test Concurrent Behavior**
   - Test parallel operations
   - Test race conditions
   - Test concurrent access
   - Verify synchronization

4. **Verify Cancel-Safety**
   - Test cancellation
   - Test cleanup on cancel
   - Test partial completion
   - Verify resource cleanup

## Implementation

### Step 1: Use Async Test Frameworks

- Tokio for Rust
- Jest for JavaScript
- pytest for Python
- Go testing for Go

### Step 2: Implement Async Fixtures

Create async setup and teardown.

### Step 3: Handle Timeouts

Set appropriate timeouts for async operations.

### Step 4: Test Concurrency

Test concurrent behavior and race conditions.

## Examples

### Rust/Tokio Async Test

```rust
#[tokio::test]
async fn test_async_user_creation() {
    let user = create_user_async("user@example.com").await.unwrap();
    assert_eq!(user.email, "user@example.com");
}

#[tokio::test]
async fn test_timeout_handling() {
    let result = tokio::time::timeout(
        Duration::from_millis(100),
        slow_operation()
    ).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn test_concurrent_operations() {
    let futures = vec![
        create_user_async("user1@example.com"),
        create_user_async("user2@example.com"),
        create_user_async("user3@example.com"),
    ];

    let results = futures::future::join_all(futures).await;
    assert_eq!(results.len(), 3);
}
```

### JavaScript/Jest Async Test

```typescript
describe('Async Operations', () => {
  it('should handle async/await', async () => {
    const user = await createUser('user@example.com');
    expect(user.email).toBe('user@example.com');
  });

  it('should handle promise rejection', async () => {
    await expect(createUser('invalid')).rejects.toThrow();
  });

  it('should handle concurrent operations', async () => {
    const results = await Promise.all([
      createUser('user1@example.com'),
      createUser('user2@example.com'),
      createUser('user3@example.com'),
    ]);
    expect(results).toHaveLength(3);
  });

  it('should handle timeout', async () => {
    const promise = new Promise((resolve) => {
      setTimeout(() => resolve('done'), 1000);
    });

    await expect(
      Promise.race([
        promise,
        new Promise((_, reject) =>
          setTimeout(() => reject(new Error('timeout')), 100)
        ),
      ])
    ).rejects.toThrow('timeout');
  });
});
```

## Related Standards

- [Unit Testing](./unit-testing-standard.md)
- [Integration Testing](./integration-testing-standard.md)

## Sources

- **Pattern**: Async Testing
- **Extracted from**: 2 workspace documents
- **Industry Standard**: Essential for async code
- **References**:
  - Tokio Testing Documentation
  - Jest Async Testing

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
