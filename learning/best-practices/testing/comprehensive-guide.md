# Testing Comprehensive Guide

**Purpose**: Unified reference for testing strategies, frameworks, and best practices across the workspace.

**Last Updated**: November 24, 2025

---

## Quick Navigation

- [Testing Pyramid](#testing-pyramid)
- [Unit Testing](#unit-testing)
- [Integration Testing](#integration-testing)
- [End-to-End Testing](#end-to-end-testing)
- [Property-Based Testing](#property-based-testing)
- [Test Organization](#test-organization)
- [Mocking and Stubbing](#mocking-and-stubbing)
- [Test Coverage](#test-coverage)
- [Resources](#resources)

---

## Testing Pyramid

```
        /\
       /  \  E2E Tests (10%)
      /____\
     /      \
    /        \ Integration Tests (20%)
   /          \
  /____________\
 /              \
/                \ Unit Tests (70%)
/__________________\
```

### Unit Tests (70%)

**Purpose**: Test individual components in isolation

**Characteristics**:
- Fast execution (< 100ms per test)
- No external dependencies
- High code coverage (80%+)
- Test single responsibility

**When to Write**:
- ✅ Business logic
- ✅ Domain models
- ✅ Utility functions
- ✅ Validation logic
- ✅ Calculations and algorithms

### Integration Tests (20%)

**Purpose**: Test component interactions

**Characteristics**:
- Moderate execution time (< 5s per test)
- Real dependencies (database, message queue)
- Test integration points
- Verify contracts

**When to Write**:
- ✅ Repository implementations
- ✅ API endpoints
- ✅ Message handlers
- ✅ External service integrations
- ✅ Database queries

### End-to-End Tests (10%)

**Purpose**: Test complete user workflows

**Characteristics**:
- Slow execution (10s+ per test)
- Full system deployment
- User perspective
- Critical paths only

**When to Write**:
- ✅ Critical user journeys
- ✅ Payment flows
- ✅ Authentication flows
- ✅ Data migration paths

---

## Unit Testing

### Basic Unit Test Structure

**Arrange-Act-Assert (AAA)**:
```rust
#[test]
fn test_create_user_with_valid_email() {
    // Arrange
    let email = Email::new("user@example.com").unwrap();
    
    // Act
    let user = User::new(email, "John".to_string());
    
    // Assert
    assert_eq!(user.name(), "John");
}
```

### Language-Specific Examples

**Rust**:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_email_validation() {
        assert!(Email::new("user@example.com").is_ok());
        assert!(Email::new("invalid").is_err());
    }
}
```

**TypeScript**:
```typescript
describe('UserService', () => {
    it('should create user', () => {
        const user = new User('user@example.com', 'John');
        expect(user.email).toBe('user@example.com');
    });
});
```

**Python**:
```python
def test_create_user():
    user = User('user@example.com', 'John')
    assert user.email == 'user@example.com'
```

**Java**:
```java
@Test
void testCreateUser() {
    User user = new User("user@example.com", "John");
    assertEquals("user@example.com", user.getEmail());
}
```

---

## Integration Testing

### Integration Test Setup

```rust
#[tokio::test]
async fn test_user_creation_flow() {
    // Setup test database
    let db = setup_test_database().await;
    let user_service = UserService::new(db.clone());
    
    // Execute
    let user = user_service.create_user("user@example.com", "John").await.unwrap();
    
    // Verify
    assert_eq!(user.email(), "user@example.com");
    
    // Verify persistence
    let retrieved = db.get_user(user.id()).await.unwrap();
    assert_eq!(retrieved.id(), user.id());
    
    // Cleanup
    db.cleanup().await;
}
```

### Database Testing

```rust
#[tokio::test]
async fn test_user_repository() {
    let db = setup_test_database().await;
    let repo = PostgresUserRepository::new(db.pool());
    
    // Create
    let user = User::new("user@example.com", "John").unwrap();
    repo.save(&user).await.unwrap();
    
    // Read
    let found = repo.find_by_id(user.id()).await.unwrap();
    assert_eq!(found.email(), user.email());
    
    // Update
    let mut updated = found;
    updated.set_name("Jane".to_string());
    repo.save(&updated).await.unwrap();
    
    // Verify
    let final_user = repo.find_by_id(user.id()).await.unwrap();
    assert_eq!(final_user.name(), "Jane");
}
```

---

## End-to-End Testing

### E2E Test Example

```typescript
describe('User Registration Flow', () => {
    it('should complete full registration', async () => {
        // Navigate to registration page
        await page.goto('http://localhost:3000/register');
        
        // Fill form
        await page.fill('input[name="email"]', 'user@example.com');
        await page.fill('input[name="password"]', 'SecurePassword123');
        await page.fill('input[name="confirm"]', 'SecurePassword123');
        
        // Submit
        await page.click('button[type="submit"]');
        
        // Verify success
        await page.waitForNavigation();
        expect(page.url()).toContain('/dashboard');
        
        // Verify user created
        const response = await page.request.get('/api/users/me');
        const user = await response.json();
        expect(user.email).toBe('user@example.com');
    });
});
```

---

## Property-Based Testing

### Using proptest (Rust)

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_email_always_valid(email in "[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}") {
        let result = Email::new(&email);
        prop_assert!(result.is_ok());
    }
    
    #[test]
    fn test_user_name_length(name in "[a-zA-Z ]{1,100}") {
        let email = Email::new("test@example.com").unwrap();
        let user = User::new(email, name.clone());
        prop_assert_eq!(user.name(), name);
    }
}
```

### Using hypothesis (Python)

```python
from hypothesis import given, strategies as st

@given(st.emails())
def test_email_validation(email):
    result = Email.new(email)
    assert result is not None
```

---

## Test Organization

### Directory Structure

```
src/
├── domain/
│   ├── user.rs
│   └── user.rs (tests inline)
├── application/
│   ├── user_service.rs
│   └── user_service.rs (tests inline)
└── infrastructure/
    ├── user_repository.rs
    └── user_repository.rs (tests inline)

tests/
├── integration_tests.rs
├── fixtures/
│   └── users.json
└── helpers/
    └── test_database.rs
```

### Naming Conventions

- **Unit Tests**: `test_*` or `*_test.rs`
- **Integration Tests**: `*_integration_test.rs`
- **E2E Tests**: `*_e2e_test.rs`
- **Fixtures**: `*.fixtures.rs` or `*_fixtures.py`
- **Helpers**: `test_*.rs` or `test_*.py`

---

## Mocking and Stubbing

### When to Mock

- ✅ External APIs
- ✅ Third-party services
- ✅ Time-dependent operations
- ✅ Random number generation
- ✅ File system operations

### When NOT to Mock

- ❌ Domain logic (test the real thing)
- ❌ Database (use test database)
- ❌ Simple utilities
- ❌ Framework code

### Mocking Examples

**Rust with mockall**:
```rust
#[automock]
trait UserRepository {
    fn save(&self, user: &User) -> Result<()>;
    fn find_by_id(&self, id: &str) -> Result<Option<User>>;
}

#[test]
fn test_with_mock() {
    let mut mock = MockUserRepository::new();
    mock.expect_save()
        .times(1)
        .returning(|_| Ok(()));
    
    // Use mock in test
}
```

**TypeScript with Jest**:
```typescript
jest.mock('../services/payment-gateway', () => ({
    processPayment: jest.fn().mockResolvedValue({ success: true })
}));

test('should process payment', async () => {
    const result = await processPayment(100);
    expect(result.success).toBe(true);
});
```

---

## Test Coverage

### Coverage Goals

- **Unit Tests**: 80%+ coverage
- **Integration Tests**: 60%+ coverage
- **E2E Tests**: Critical paths only

### What to Cover

**High Priority**:
- ✅ Business logic
- ✅ Domain models
- ✅ Validation rules
- ✅ Error handling
- ✅ Security checks

**Low Priority**:
- ⚠️ Configuration files
- ⚠️ Simple DTOs
- ⚠️ Framework boilerplate
- ⚠️ Generated code

---

## Test Failure Handling

### Assertion Failures

**Always fix** - These indicate real bugs:
```rust
// Test fails because code is wrong
assert_eq!(user.name(), "John");  // But code returns "Jane"
```

### Structural Errors

**Attempt fixes, then quarantine** if persistent:
- API changes
- Missing mocks
- Timeout issues
- External service failures

### Quarantine Process

1. Identify error type
2. Attempt 3 meaningful fixes
3. If still failing, quarantine with expiration
4. Escalate if exceeds max cycles

---

## Resources

### Steering Guidance
- [Quality Standards](.ai/control-sack/quality-standards.md)

### Best Practices
- [Testing Framework Guides](./test-frameworks/)
- [Offline-First Testing](./offline-first-testing.md)
- [Contract Testing](./contract-testing.md)

### Checklists
- [Code Review Checklist](../../checklists/code-review.md)
- [Security Review Checklist](../../checklists/security-review.md)

### Knowledge Base
- [Testing Strategies](../../knowledge-base/testing/)
- [Rust Testing](../../knowledge-base/rust/testing/)

---

## Quick Reference

| Test Type | Speed | Dependencies | Coverage | When |
|-----------|-------|--------------|----------|------|
| Unit | Fast | None | 80%+ | Business logic |
| Integration | Medium | Real | 60%+ | Integration points |
| E2E | Slow | Full system | Critical | User journeys |
| Property | Fast | None | Logic | Complex algorithms |

---

## Getting Help

- **Testing Frameworks**: See language guides
- **Best Practices**: Check knowledge base
- **Troubleshooting**: See checklists
