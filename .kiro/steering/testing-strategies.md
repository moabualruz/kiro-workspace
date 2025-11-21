---
inclusion: always
title: Testing Strategies and Quality Assurance
description: Comprehensive testing guidelines and quality assurance practices
version: 1.0.0
---

# Testing Strategies and Quality Assurance

## Overview

This workspace provides comprehensive testing strategies and quality assurance practices. Follow these guidelines to ensure code quality, reliability, and maintainability.

## Testing Strategy Documentation

**Primary Guide**: [knowledge-base/testing/testing-strategies.md](../../knowledge-base/testing/testing-strategies.md)

**Best Practices**: [best-practices/testing/testing-strategy.md](../../best-practices/testing/testing-strategy.md)

## Testing Pyramid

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

**When to Skip**:

- ❌ Simple getters/setters
- ❌ Framework code
- ❌ Configuration files
- ❌ Trivial mappings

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

## Specialized Testing Strategies

### Offline-First Testing

**Guide**: [best-practices/testing/offline-first-testing.md](../../best-practices/testing/offline-first-testing.md)

**Key Scenarios**:

- Network disconnection during operation
- Sync conflict resolution
- Local storage persistence
- Queue management
- Reconnection handling

**Test Cases**:

```typescript
// Test offline operation
test('should queue command when offline', async () => {
  await goOffline();
  await createUser({ name: 'John' });
  expect(commandQueue).toHaveLength(1);
});

// Test sync conflict
test('should resolve conflict with last-write-wins', async () => {
  const user = await createUser({ name: 'John' });
  await goOffline();
  await updateUser(user.id, { name: 'Jane' });
  await goOnline();
  await updateUser(user.id, { name: 'Bob' }); // Server update
  await sync();
  expect(await getUser(user.id)).toHaveProperty('name', 'Bob');
});
```

### Contract Testing

**Template**: [templates/infrastructure/contract-testing/](../../templates/infrastructure/contract-testing/)

**Purpose**: Verify API contracts between services

**When to Use**:

- Microservices architecture
- Multiple teams
- External API integrations
- Consumer-driven contracts

**Tools**:

- Pact (consumer-driven)
- Spring Cloud Contract
- Postman Contract Testing

### Real-Time Communication Testing

**Guide**: [knowledge-base/real-time-communication/testing-strategies.md](../../knowledge-base/real-time-communication/testing-strategies.md)

**Key Scenarios**:

- WebSocket connection lifecycle
- Message delivery guarantees
- Reconnection logic
- Backpressure handling
- Multi-client synchronization

## Testing by Technology

### Automation Tool

**Run All Tests**:

```bash
wst test
```

**Filter by Project**:

```bash
wst test --filter my-api
```

**Verbose Output**:

```bash
wst test --verbose
```

**Stop on Failure**:

```bash
wst test --stop-on-failure
```

See [automation/README.md](../../automation/README.md) for complete documentation.

### Supported Technologies

The workspace automation tool automatically detects and runs tests for:

- **Node.js**: `npm test`, `yarn test`, `pnpm test`
- **Rust**: `cargo test`
- **Go**: `go test ./...`
- **Python**: `pytest`, `unittest`
- **Kotlin/Java (Gradle)**: `./gradlew test`
- **Java (Maven)**: `mvn test`
- **PHP**: `phpunit`
- **Flutter/Dart**: `flutter test`

## Code Quality Tools

### Linting

**Run All Linters**:

```bash
wst lint
```

**Auto-Fix Issues**:

```bash
wst lint --fix
```

**Supported Linters**:

- **Node.js**: ESLint
- **Rust**: Clippy
- **Go**: golangci-lint, go vet
- **Python**: pylint, flake8, mypy
- **Kotlin**: ktlint
- **Java**: checkstyle
- **PHP**: php-cs-fixer, phpcs
- **Flutter/Dart**: dart analyze

### Type Checking

Use Kiro's built-in diagnostics tool:

```typescript
// Check specific files for type errors
getDiagnostics(['src/services/user.service.ts'])
```

**Supported Languages**:

- TypeScript: `tsc --noEmit`
- Python: `mypy`
- Kotlin: Built into compiler
- Rust: Built into compiler

## Test Organization

### Directory Structure

```
projects/my-api/
├── src/
│   ├── domain/
│   │   ├── entities/
│   │   │   ├── user.entity.ts
│   │   │   └── user.entity.spec.ts      # Unit tests
│   │   └── services/
│   │       ├── user.service.ts
│   │       └── user.service.spec.ts
│   └── infrastructure/
│       ├── repositories/
│       │   ├── user.repository.ts
│       │   └── user.repository.integration.spec.ts  # Integration tests
│       └── api/
│           ├── user.controller.ts
│           └── user.controller.integration.spec.ts
└── tests/
    ├── e2e/
    │   └── user-registration.e2e.spec.ts  # E2E tests
    ├── fixtures/
    │   └── user.fixtures.ts
    └── helpers/
        └── test-database.ts
```

### Naming Conventions

- **Unit Tests**: `*.spec.ts`, `*_test.go`, `*_test.py`
- **Integration Tests**: `*.integration.spec.ts`, `*_integration_test.go`
- **E2E Tests**: `*.e2e.spec.ts`, `*_e2e_test.go`
- **Fixtures**: `*.fixtures.ts`, `*_fixtures.py`
- **Helpers**: `test-*.ts`, `test_*.py`

## Test Data Management

### Fixtures

Create reusable test data:

```typescript
// tests/fixtures/user.fixtures.ts
export const validUser = {
  name: 'John Doe',
  email: 'john@example.com',
  age: 30
};

export const invalidUser = {
  name: '',
  email: 'invalid-email',
  age: -5
};
```

### Factories

Use factories for complex object creation:

```typescript
// tests/factories/user.factory.ts
export class UserFactory {
  static create(overrides?: Partial<User>): User {
    return {
      id: uuid(),
      name: 'Test User',
      email: `test-${uuid()}@example.com`,
      createdAt: new Date(),
      ...overrides
    };
  }
}
```

### Database Seeding

For integration tests:

```typescript
// tests/helpers/test-database.ts
export async function seedDatabase() {
  await db.users.createMany([
    UserFactory.create({ role: 'admin' }),
    UserFactory.create({ role: 'user' })
  ]);
}

export async function cleanDatabase() {
  await db.users.deleteMany();
}
```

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

```typescript
// Mock external API
jest.mock('../services/payment-gateway', () => ({
  processPayment: jest.fn().mockResolvedValue({ success: true })
}));

// Mock time
jest.useFakeTimers();
jest.setSystemTime(new Date('2024-01-01'));

// Mock random
jest.spyOn(Math, 'random').mockReturnValue(0.5);
```

## Test Coverage

### Coverage Goals

- **Unit Tests**: 80%+ coverage
- **Integration Tests**: 60%+ coverage
- **E2E Tests**: Critical paths only

### Coverage Reports

```bash
# Node.js
npm test -- --coverage

# Rust
cargo tarpaulin

# Go
go test -cover ./...

# Python
pytest --cov=src
```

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

## Continuous Integration

### CI/CD Integration

```yaml
# .github/workflows/test.yml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Install Rust
        uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      
      - name: Build workspace tools
        run: |
          cd automation
          cargo build --release
      
      - name: Run Tests
        run: ./automation/target/release/wst test
      
      - name: Run Linters
        run: ./automation/target/release/wst lint
      
      - name: Upload Coverage
        uses: codecov/codecov-action@v3
```

## Testing Checklists

### Code Review Checklist

**Checklist**: [checklists/code-review.md](../../checklists/code-review.md)

**Key Points**:

- [ ] All new code has tests
- [ ] Tests follow naming conventions
- [ ] No flaky tests
- [ ] Mocks are appropriate
- [ ] Test data is realistic
- [ ] Edge cases covered

### Security Review Checklist

**Checklist**: [checklists/security-review.md](../../checklists/security-review.md)

**Key Points**:

- [ ] Authentication tested
- [ ] Authorization tested
- [ ] Input validation tested
- [ ] SQL injection prevented
- [ ] XSS prevented
- [ ] CSRF protection tested

## Common Testing Patterns

### Arrange-Act-Assert (AAA)

```typescript
test('should create user with valid data', async () => {
  // Arrange
  const userData = { name: 'John', email: 'john@example.com' };
  
  // Act
  const user = await createUser(userData);
  
  // Assert
  expect(user).toHaveProperty('id');
  expect(user.name).toBe('John');
  expect(user.email).toBe('john@example.com');
});
```

### Given-When-Then (BDD)

```typescript
describe('User Registration', () => {
  describe('Given valid user data', () => {
    describe('When creating a user', () => {
      it('Then should return created user with ID', async () => {
        const user = await createUser({ name: 'John' });
        expect(user).toHaveProperty('id');
      });
    });
  });
});
```

### Test Doubles

```typescript
// Stub: Returns predefined data
const userRepositoryStub = {
  findById: () => Promise.resolve({ id: '1', name: 'John' })
};

// Mock: Verifies interactions
const userRepositoryMock = {
  save: jest.fn()
};
await createUser({ name: 'John' });
expect(userRepositoryMock.save).toHaveBeenCalledTimes(1);

// Spy: Wraps real object
const userRepository = new UserRepository();
const saveSpy = jest.spyOn(userRepository, 'save');
```

## Performance Testing

### Load Testing

**Tools**:

- k6 (JavaScript)
- Gatling (Scala)
- JMeter (Java)
- Locust (Python)

**Example (k6)**:

```javascript
import http from 'k6/http';
import { check } from 'k6';

export const options = {
  vus: 100,
  duration: '30s',
};

export default function () {
  const res = http.get('http://localhost:3000/api/users');
  check(res, {
    'status is 200': (r) => r.status === 200,
    'response time < 200ms': (r) => r.timings.duration < 200,
  });
}
```

### Benchmarking

```rust
// Rust benchmark
#[bench]
fn bench_user_creation(b: &mut Bencher) {
    b.iter(|| {
        create_user("John", "john@example.com")
    });
}
```

## Rust Testing Strategies

### Unit Testing in Rust

**Guide**: [testing/rust/unit-testing.md](../../testing/rust/unit-testing.md)

**Key Patterns**:

- Use `#[test]` attribute for unit tests
- Co-locate tests with source code
- Use `assert!`, `assert_eq!`, `assert_ne!` macros
- Test organization with modules

**Example**:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_user_with_valid_email() {
        let user = create_user("user@example.com", "John").unwrap();
        assert_eq!(user.email, "user@example.com");
    }

    #[test]
    fn test_create_user_with_invalid_email() {
        let result = create_user("invalid", "John");
        assert!(result.is_err());
    }
}
```

### Integration Testing in Rust

**Guide**: [testing/rust/integration-testing.md](../../testing/rust/integration-testing.md)

**Key Patterns**:

- Place tests in `tests/` directory
- Test multiple components together
- Use real dependencies (databases, services)
- Test public API

**Example**:

```rust
// tests/integration_test.rs
#[tokio::test]
async fn test_user_creation_flow() {
    let db = setup_test_database().await;
    let user = create_user_in_db(&db, "user@example.com").await.unwrap();
    assert!(user.id > 0);
}
```

### Property-Based Testing in Rust

**Guide**: [testing/rust/property-based-testing.md](../../testing/rust/property-based-testing.md)

**Tools**:

- `proptest` - Property-based testing framework
- `quickcheck` - Alternative PBT framework

**Example**:

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_user_email_always_valid(email in ".*@.*\\..*") {
        let result = create_user(&email, "John");
        prop_assert!(result.is_ok());
    }
}
```

### Snapshot Testing in Rust

**Guide**: [testing/rust/snapshot-testing.md](../../testing/rust/snapshot-testing.md)

**Tools**:

- `insta` - Snapshot testing framework
- `snapbox` - Alternative snapshot testing

**Example**:

```rust
#[test]
fn test_user_serialization() {
    let user = User { id: 1, name: "John".to_string() };
    insta::assert_json_snapshot!(user);
}
```

### Async Testing in Rust

**Guide**: [testing/rust/async-testing.md](../../testing/rust/async-testing.md)

**Key Patterns**:

- Use `#[tokio::test]` for async tests
- Handle timeouts with `tokio::time::timeout`
- Test concurrent behavior
- Verify cancel-safety

**Example**:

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
```

### CLI Testing in Rust

**Guide**: [testing/rust/cli-testing.md](../../testing/rust/cli-testing.md)

**Tools**:

- `assert_cmd` - Command execution testing
- `predicates` - Output assertions

**Example**:

```rust
#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("myapp").unwrap();
    cmd.arg("--help")
        .assert().success()
        .stdout(predicate::str::contains("Usage:"));
}
```

### Test Organization in Rust

**Guide**: [testing/rust/test-organization.md](../../testing/rust/test-organization.md)

**Directory Structure**:

```
src/
├── lib.rs
├── user.rs
│   └── #[cfg(test)] mod tests
└── tests/
    ├── integration_test.rs
    └── fixtures/
        └── users.json
```

## Troubleshooting

**Common Issues**: [knowledge-base/troubleshooting/common-issues.md](../../knowledge-base/troubleshooting/common-issues.md)

### Flaky Tests

**Causes**:

- Time-dependent logic
- Race conditions
- External dependencies
- Shared state

**Solutions**:

- Use fake timers
- Add proper synchronization
- Mock external dependencies
- Isolate test data

### Slow Tests

**Causes**:

- Too many E2E tests
- No test database optimization
- Unnecessary setup/teardown
- Real external calls

**Solutions**:

- Move to unit/integration tests
- Use in-memory database
- Share setup across tests
- Mock external services

## Related Documentation

- **Architecture Patterns**: [.kiro/steering/architecture-patterns.md](./architecture-patterns.md)
- **Code Quality (Rust)**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)
- **Security & Compliance**: [.kiro/steering/security-compliance.md](./security-compliance.md)
- **Command Logging**: [.kiro/steering/command-logging.md](./command-logging.md)

## Quick Reference

| Test Type | Speed | Dependencies | Coverage Goal | When to Use |
|-----------|-------|--------------|---------------|-------------|
| Unit | Fast (< 100ms) | None | 80%+ | Business logic, domain models |
| Integration | Medium (< 5s) | Real (DB, Queue) | 60%+ | Repositories, API endpoints |
| E2E | Slow (10s+) | Full system | Critical paths | User journeys, payment flows |
| Contract | Fast | Schema | 100% of contracts | Microservices, external APIs |
| Performance | Varies | Production-like | N/A | Load testing, benchmarking |
