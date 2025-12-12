# Testing Strategy Best Practices

## Introduction

A comprehensive testing strategy is essential for building reliable, maintainable software. This document outlines best practices for testing across all layers of your application, with a focus on hexagonal architecture and modern testing approaches.

## The Test Pyramid

The test pyramid is a fundamental concept that guides how we distribute our testing efforts across different levels of granularity.

### Pyramid Structure

```
        /\
       /  \      E2E Tests (5%)
      /____\     - Slow, expensive, brittle
     /      \    - Test critical user journeys
    /        \   - Full system integration
   /__________\  
  /            \ Integration Tests (15%)
 /              \ - Medium speed, moderate cost
/________________\ - Test component interactions
|                | - Verify external integrations
|________________|
|                | Unit Tests (80%)
|                | - Fast, cheap, reliable
|                | - Test individual components
|________________| - Focus on business logic

```

### Key Principles

1. **Write tests with different granularity**: Cover your system from multiple perspectives
2. **More low-level tests, fewer high-level tests**: The pyramid shape is intentional
3. **Fast feedback loops**: Most tests should run in seconds, not minutes
4. **Avoid the ice cream cone**: Don't invert the pyramid with too many E2E tests

### Distribution Guidelines

- **80% Unit Tests**: Fast, isolated tests of individual components
- **15% Integration Tests**: Tests of component interactions and external systems
- **5% End-to-End Tests**: Full system tests of critical user journeys

## Test-Driven Development (TDD)

TDD is a development approach where tests are written before implementation code.

### The Red-Green-Refactor Cycle

```
1. RED: Write a failing test
   ↓
2. GREEN: Write minimal code to make it pass
   ↓
3. REFACTOR: Improve code while keeping tests green
   ↓
   (Repeat)
```

### TDD Workflow

1. **Write a failing test**
   - Start with the simplest test case
   - Test should fail for the right reason
   - Verify the test actually runs

2. **Make it pass**
   - Write the minimum code needed
   - Don't worry about perfection
   - Focus on making the test green

3. **Refactor**
   - Improve code structure
   - Remove duplication
   - Enhance readability
   - Tests should remain green

4. **Repeat**
   - Add the next test case
   - Build functionality incrementally

### Benefits of TDD

- **Better design**: Forces you to think about interfaces first
- **Living documentation**: Tests describe how code should behave
- **Confidence**: Refactor without fear of breaking things
- **Fewer bugs**: Catch issues early in development
- **Testable code**: Code is designed to be testable from the start

### When to Use TDD

**Good fit:**

- Complex business logic
- Critical algorithms
- New features with clear requirements
- Bug fixes (write test that reproduces bug first)

**Less suitable:**

- Exploratory prototyping
- UI layout and styling
- Simple CRUD operations
- Unclear requirements (spike first)

## Test Doubles

Test doubles are objects that stand in for real dependencies during testing.

### Types of Test Doubles

#### 1. Dummy

Objects passed around but never used. Satisfy parameter requirements.

```typescript
// Dummy - never actually used
const dummyLogger = {} as Logger;
const service = new UserService(repository, dummyLogger);
```

#### 2. Stub

Provides canned responses to calls. No logic, just returns predetermined values.

```typescript
// Stub - returns fixed data
const userRepositoryStub = {
  findById: (id: string) => Promise.resolve({
    id,
    name: 'John Doe',
    email: 'john@example.com'
  })
};
```

#### 3. Spy

Records information about how it was called. Can verify interactions.

```typescript
// Spy - tracks calls
const emailServiceSpy = {
  sendCalls: [] as any[],
  send: function(email: Email) {
    this.sendCalls.push(email);
    return Promise.resolve();
  }
};

// Later verify
expect(emailServiceSpy.sendCalls).toHaveLength(1);
```

#### 4. Mock

Pre-programmed with expectations. Verifies behavior, not just state.

```typescript
// Mock - expects specific calls
const paymentGatewayMock = mock<PaymentGateway>();
when(paymentGatewayMock.charge(anything())).thenResolve({ success: true });

// Execute
await service.processPayment(order);

// Verify expectations
verify(paymentGatewayMock.charge(deepEqual({ amount: 100 }))).once();
```

#### 5. Fake

Working implementation with shortcuts. Simpler than real thing.

```typescript
// Fake - in-memory implementation
class FakeUserRepository implements UserRepository {
  private users = new Map<string, User>();
  
  async save(user: User): Promise<void> {
    this.users.set(user.id, user);
  }
  
  async findById(id: string): Promise<User | null> {
    return this.users.get(id) || null;
  }
}
```

### Choosing the Right Test Double

| Use Case | Test Double | Reason |
|----------|-------------|--------|
| Verify method was called | Mock or Spy | Need to check interactions |
| Return fixed data | Stub | Simple, predictable responses |
| Avoid external dependencies | Fake | Need working implementation |
| Satisfy parameter list | Dummy | Not actually used in test |

### Best Practices

- **Prefer stubs over mocks**: Test state, not interactions when possible
- **Use fakes for complex dependencies**: Better than mocking entire APIs
- **Don't mock what you don't own**: Wrap external libraries in adapters
- **Keep test doubles simple**: Complex mocks indicate design problems
- **Avoid over-mocking**: Too many mocks make tests brittle

## Testing Hexagonal Architecture

Hexagonal architecture (ports and adapters) provides clear boundaries for testing.

### Architecture Layers

```
┌─────────────────────────────────────┐
│     Adapters (Driving/Primary)      │ ← REST, CLI, GraphQL
├─────────────────────────────────────┤
│        Application Layer            │ ← Use Cases, Commands
├─────────────────────────────────────┤
│          Domain Layer               │ ← Entities, Business Logic
├─────────────────────────────────────┤
│     Ports (Driven/Secondary)        │ ← Interfaces
├─────────────────────────────────────┤
│     Adapters (Driven/Secondary)     │ ← Database, External APIs
└─────────────────────────────────────┘
```

### Testing Strategy by Layer

#### Domain Layer (60% of tests)

**What to test:**

- Business logic and rules
- Entity behavior
- Value object validation
- Domain services
- Domain events

**How to test:**

- Pure unit tests
- No mocks needed (pure functions)
- Fast and reliable
- Test edge cases thoroughly

```typescript
// Domain test - no dependencies
describe('Order', () => {
  it('should calculate total with tax', () => {
    const order = new Order();
    order.addItem(new OrderItem('Product', 100, 2));
    
    expect(order.calculateTotal(0.1)).toBe(220); // 200 + 10% tax
  });
  
  it('should not allow negative quantities', () => {
    const order = new Order();
    
    expect(() => order.addItem(new OrderItem('Product', 100, -1)))
      .toThrow('Quantity must be positive');
  });
});
```

#### Application Layer (15% of tests)

**What to test:**

- Use case orchestration
- Command/query handlers
- Application services
- Transaction boundaries

**How to test:**

- Test through ports (interfaces)
- Use test doubles for dependencies
- Focus on orchestration logic
- Verify correct port usage

```typescript
// Application test - test through ports
describe('CreateUserUseCase', () => {
  it('should create user and send welcome email', async () => {
    const userRepository = new FakeUserRepository();
    const emailService = new SpyEmailService();
    const useCase = new CreateUserUseCase(userRepository, emailService);
    
    const result = await useCase.execute({
      name: 'John Doe',
      email: 'john@example.com'
    });
    
    expect(result.success).toBe(true);
    expect(await userRepository.findById(result.userId)).toBeDefined();
    expect(emailService.sentEmails).toHaveLength(1);
  });
});
```

#### Adapter Tests (20% of tests)

**What to test:**

- Adapter implementations
- Data mapping/transformation
- Protocol handling
- Error translation

**How to test:**

- Contract tests for ports
- Integration tests with real systems
- Narrow tests (mock external system)
- Broad tests (include external system)

```typescript
// Adapter test - verify contract
describe('PostgresUserRepository', () => {
  let repository: PostgresUserRepository;
  let db: Database;
  
  beforeEach(async () => {
    db = await setupTestDatabase();
    repository = new PostgresUserRepository(db);
  });
  
  it('should save and retrieve user', async () => {
    const user = new User('1', 'John Doe', 'john@example.com');
    
    await repository.save(user);
    const retrieved = await repository.findById('1');
    
    expect(retrieved).toEqual(user);
  });
  
  afterEach(async () => {
    await db.close();
  });
});
```

#### Journey Tests (4% of tests)

**What to test:**

- Critical user paths
- End-to-end workflows
- Integration of all layers

**How to test:**

- Test through driving adapters
- Use real implementations where possible
- Stub only external systems
- Focus on happy paths and critical errors

```typescript
// Journey test - full flow
describe('User Registration Journey', () => {
  it('should register user and send confirmation', async () => {
    const app = await createTestApp();
    
    const response = await request(app)
      .post('/api/users/register')
      .send({
        name: 'John Doe',
        email: 'john@example.com',
        password: 'SecurePass123!'
      });
    
    expect(response.status).toBe(201);
    expect(response.body.userId).toBeDefined();
    
    // Verify user can login
    const loginResponse = await request(app)
      .post('/api/auth/login')
      .send({
        email: 'john@example.com',
        password: 'SecurePass123!'
      });
    
    expect(loginResponse.status).toBe(200);
    expect(loginResponse.body.token).toBeDefined();
  });
});
```

### The 80/20 Rule for Hexagonal Architecture

1. **60% Domain Tests**: Fast, reliable, focused on business logic
2. **20% Contract Tests**: Ensure adapter compatibility with ports
3. **15% Application Tests**: Verify use case orchestration
4. **4% Journey Tests**: Validate critical user paths
5. **1% Mutation Tests**: Quality gates for important logic

## Contract Testing

Contract testing ensures that services can communicate correctly without requiring full integration tests.

### Consumer-Driven Contracts

The consumer defines the contract based on what they need from the provider.

#### Consumer Side

```typescript
// Consumer test - defines expectations
describe('User API Consumer', () => {
  const provider = new Pact({
    consumer: 'WebApp',
    provider: 'UserService'
  });
  
  beforeAll(() => provider.setup());
  afterAll(() => provider.finalize());
  
  it('should get user by id', async () => {
    await provider.addInteraction({
      state: 'user 123 exists',
      uponReceiving: 'a request for user 123',
      withRequest: {
        method: 'GET',
        path: '/users/123'
      },
      willRespondWith: {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
        body: {
          id: '123',
          name: 'John Doe',
          email: 'john@example.com'
        }
      }
    });
    
    const client = new UserApiClient(provider.mockService.baseUrl);
    const user = await client.getUser('123');
    
    expect(user.name).toBe('John Doe');
  });
});
```

#### Provider Side

```typescript
// Provider test - verifies contract
describe('User API Provider', () => {
  it('should honor contracts', async () => {
    const app = createApp();
    
    // Setup test data
    await setupProviderState('user 123 exists', async () => {
      await db.users.create({
        id: '123',
        name: 'John Doe',
        email: 'john@example.com'
      });
    });
    
    // Verify against pact files
    await new Verifier({
      provider: 'UserService',
      providerBaseUrl: 'http://localhost:3000',
      pactUrls: ['./pacts/webapp-userservice.json']
    }).verifyProvider();
  });
});
```

### Benefits of Contract Testing

- **Independent deployment**: Services can deploy without coordinating
- **Faster feedback**: No need for full integration environment
- **Clear contracts**: Explicit documentation of service interactions
- **Catch breaking changes**: Before they reach production

### Best Practices

- **Test from consumer perspective**: Focus on what consumer needs
- **Keep contracts minimal**: Only assert what affects the consumer
- **Version contracts**: Track changes over time
- **Automate verification**: Run on every provider change
- **Use a Pact Broker**: Centralize contract storage and verification

## Snapshot Testing

Snapshot testing captures the output of a component and compares it to a stored reference.

### When to Use Snapshots

**Good for:**

- Component rendering output
- API response structures
- Configuration files
- Generated code

**Not good for:**

- Dynamic data (timestamps, IDs)
- Large objects with frequent changes
- Business logic validation

### Example

```typescript
// Snapshot test
describe('UserProfile', () => {
  it('should render correctly', () => {
    const user = {
      name: 'John Doe',
      email: 'john@example.com',
      role: 'admin'
    };
    
    const { container } = render(<UserProfile user={user} />);
    
    expect(container).toMatchSnapshot();
  });
});
```

### Best Practices

- **Review snapshot changes**: Don't blindly update snapshots
- **Keep snapshots small**: Test specific components, not entire pages
- **Use inline snapshots**: For small, critical values
- **Commit snapshots**: They're part of your test suite
- **Update intentionally**: Only when changes are expected

## Golden Tests

Golden tests (also called characterization tests) compare output against a known-good "golden" file.

### Use Cases

- **Regression testing**: Ensure output doesn't change unexpectedly
- **Compiler output**: Verify generated code
- **Data transformations**: Complex mappings and conversions
- **Report generation**: PDF, CSV, or other formatted output

### Example

```typescript
// Golden test
describe('ReportGenerator', () => {
  it('should generate correct monthly report', async () => {
    const data = loadTestData('monthly-sales.json');
    const generator = new ReportGenerator();
    
    const report = await generator.generateMonthlyReport(data);
    const golden = await fs.readFile('test/golden/monthly-report.txt', 'utf-8');
    
    expect(report).toBe(golden);
  });
});
```

### Best Practices

- **Version golden files**: Track changes in version control
- **Normalize dynamic data**: Remove timestamps, IDs before comparison
- **Document golden file creation**: How to regenerate when needed
- **Use diff tools**: Make it easy to see what changed
- **Test golden file generation**: Ensure reproducibility

## Performance Testing

Performance testing ensures your application meets speed and scalability requirements.

### Types of Performance Tests

#### 1. Load Testing

Tests system behavior under expected load.

```typescript
// Load test example (using k6)
import http from 'k6/http';
import { check, sleep } from 'k6';

export const options = {
  vus: 100, // 100 virtual users
  duration: '5m'
};

export default function() {
  const response = http.get('https://api.example.com/users');
  
  check(response, {
    'status is 200': (r) => r.status === 200,
    'response time < 200ms': (r) => r.timings.duration < 200
  });
  
  sleep(1);
}
```

#### 2. Stress Testing

Tests system limits by increasing load beyond normal capacity.

#### 3. Spike Testing

Tests system response to sudden traffic increases.

#### 4. Endurance Testing

Tests system stability over extended periods.

### Performance Test Best Practices

- **Set clear benchmarks**: Define acceptable response times
- **Test realistic scenarios**: Use production-like data and patterns
- **Monitor resources**: CPU, memory, database connections
- **Test incrementally**: Start small, increase load gradually
- **Automate performance tests**: Run regularly, not just before release
- **Profile before optimizing**: Measure to find actual bottlenecks

### Unit-Level Performance Tests

```typescript
// Performance assertion in unit test
describe('DataProcessor', () => {
  it('should process 10000 records in under 1 second', () => {
    const processor = new DataProcessor();
    const records = generateTestRecords(10000);
    
    const start = performance.now();
    processor.process(records);
    const duration = performance.now() - start;
    
    expect(duration).toBeLessThan(1000);
  });
});
```

## Security Testing

Security testing identifies vulnerabilities and ensures secure coding practices.

### Types of Security Tests

#### 1. Input Validation Tests

```typescript
describe('UserInput Security', () => {
  it('should reject SQL injection attempts', async () => {
    const maliciousInput = "'; DROP TABLE users; --";
    
    await expect(userService.findByName(maliciousInput))
      .rejects.toThrow('Invalid input');
  });
  
  it('should sanitize XSS attempts', () => {
    const xssInput = '<script>alert("XSS")</script>';
    const sanitized = sanitizeInput(xssInput);
    
    expect(sanitized).not.toContain('<script>');
  });
});
```

#### 2. Authentication Tests

```typescript
describe('Authentication', () => {
  it('should reject weak passwords', async () => {
    await expect(authService.register({
      email: 'user@example.com',
      password: '123'
    })).rejects.toThrow('Password too weak');
  });
  
  it('should lock account after failed attempts', async () => {
    for (let i = 0; i < 5; i++) {
      await authService.login('user@example.com', 'wrong');
    }
    
    await expect(authService.login('user@example.com', 'correct'))
      .rejects.toThrow('Account locked');
  });
});
```

#### 3. Authorization Tests

```typescript
describe('Authorization', () => {
  it('should prevent unauthorized access', async () => {
    const regularUser = createUser({ role: 'user' });
    
    await expect(adminService.deleteUser('123', regularUser))
      .rejects.toThrow('Insufficient permissions');
  });
});
```

#### 4. Data Protection Tests

```typescript
describe('Data Protection', () => {
  it('should encrypt sensitive data', async () => {
    const user = await userRepository.save({
      email: 'user@example.com',
      ssn: '123-45-6789'
    });
    
    const raw = await db.query('SELECT ssn FROM users WHERE id = ?', [user.id]);
    expect(raw.ssn).not.toBe('123-45-6789'); // Should be encrypted
  });
});
```

### Security Testing Best Practices

- **Test common vulnerabilities**: OWASP Top 10
- **Validate all inputs**: Never trust user data
- **Test authentication flows**: Login, logout, session management
- **Verify authorization**: Test permission boundaries
- **Check data encryption**: Sensitive data at rest and in transit
- **Test rate limiting**: Prevent brute force attacks
- **Scan dependencies**: Use tools like npm audit, Snyk
- **Perform penetration testing**: Regular security audits

## Test Organization and Structure

### Test File Structure

```
src/
├── domain/
│   ├── entities/
│   │   ├── user.ts
│   │   └── user.test.ts          # Co-located with source
│   └── services/
│       ├── user-service.ts
│       └── user-service.test.ts
├── application/
│   └── use-cases/
│       ├── create-user.ts
│       └── create-user.test.ts
└── infrastructure/
    └── repositories/
        ├── postgres-user-repository.ts
        └── postgres-user-repository.test.ts

tests/
├── integration/                   # Integration tests
│   ├── api/
│   └── database/
├── e2e/                          # End-to-end tests
│   └── user-journey.test.ts
└── fixtures/                     # Test data
    └── users.json
```

### Test Naming Conventions

```typescript
// Pattern: describe what, it should behavior
describe('UserService', () => {
  describe('createUser', () => {
    it('should create user with valid data', () => {});
    it('should throw error for duplicate email', () => {});
    it('should hash password before saving', () => {});
  });
  
  describe('updateUser', () => {
    it('should update user fields', () => {});
    it('should not update email if already taken', () => {});
  });
});
```

### AAA Pattern (Arrange-Act-Assert)

```typescript
it('should calculate order total correctly', () => {
  // Arrange - setup test data
  const order = new Order();
  order.addItem(new OrderItem('Product A', 10, 2));
  order.addItem(new OrderItem('Product B', 15, 1));
  
  // Act - execute the behavior
  const total = order.calculateTotal();
  
  // Assert - verify the outcome
  expect(total).toBe(35);
});
```

## Test Data Management

### Test Fixtures

```typescript
// fixtures/users.ts
export const testUsers = {
  admin: {
    id: '1',
    name: 'Admin User',
    email: 'admin@example.com',
    role: 'admin'
  },
  regular: {
    id: '2',
    name: 'Regular User',
    email: 'user@example.com',
    role: 'user'
  }
};
```

### Factory Functions

```typescript
// test-helpers/factories.ts
export function createUser(overrides?: Partial<User>): User {
  return {
    id: randomUUID(),
    name: 'Test User',
    email: `test-${Date.now()}@example.com`,
    role: 'user',
    createdAt: new Date(),
    ...overrides
  };
}

// Usage
const admin = createUser({ role: 'admin' });
const user = createUser({ email: 'specific@example.com' });
```

### Test Database Management

```typescript
// test-helpers/database.ts
export async function setupTestDatabase() {
  const db = await createConnection({
    type: 'postgres',
    database: 'test_db',
    synchronize: true
  });
  
  return db;
}

export async function cleanDatabase(db: Connection) {
  const entities = db.entityMetadatas;
  for (const entity of entities) {
    const repository = db.getRepository(entity.name);
    await repository.clear();
  }
}

// Usage in tests
beforeEach(async () => {
  db = await setupTestDatabase();
});

afterEach(async () => {
  await cleanDatabase(db);
});
```

## Continuous Testing

### Test Automation in CI/CD

```yaml
# .github/workflows/test.yml
name: Test Suite

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    
    steps:
      - uses: actions/checkout@v2
      
      - name: Setup Node.js
        uses: actions/setup-node@v2
        with:
          node-version: '18'
      
      - name: Install dependencies
        run: npm ci
      
      - name: Run unit tests
        run: npm run test:unit
      
      - name: Run integration tests
        run: npm run test:integration
      
      - name: Run E2E tests
        run: npm run test:e2e
      
      - name: Upload coverage
        uses: codecov/codecov-action@v2
```

### Test Execution Strategy

1. **Pre-commit**: Fast unit tests (< 10 seconds)
2. **Pre-push**: Unit + integration tests (< 2 minutes)
3. **CI Pipeline**: Full test suite including E2E
4. **Nightly**: Extended tests, performance tests, security scans

## Common Testing Anti-Patterns

### 1. Testing Implementation Details

```typescript
// ❌ Bad - tests internal implementation
it('should call validateEmail method', () => {
  const spy = jest.spyOn(service, 'validateEmail');
  service.createUser({ email: 'test@example.com' });
  expect(spy).toHaveBeenCalled();
});

// ✅ Good - tests behavior
it('should reject invalid email', async () => {
  await expect(service.createUser({ email: 'invalid' }))
    .rejects.toThrow('Invalid email');
});
```

### 2. Fragile Tests

```typescript
// ❌ Bad - brittle, depends on exact order
it('should return users', async () => {
  const users = await service.getAllUsers();
  expect(users[0].name).toBe('Alice');
  expect(users[1].name).toBe('Bob');
});

// ✅ Good - tests what matters
it('should return all users', async () => {
  const users = await service.getAllUsers();
  expect(users).toHaveLength(2);
  expect(users.map(u => u.name)).toContain('Alice');
  expect(users.map(u => u.name)).toContain('Bob');
});
```

### 3. Test Interdependence

```typescript
// ❌ Bad - tests depend on each other
describe('UserService', () => {
  let userId: string;
  
  it('should create user', async () => {
    const user = await service.createUser({ name: 'Test' });
    userId = user.id; // Shared state!
  });
  
  it('should update user', async () => {
    await service.updateUser(userId, { name: 'Updated' }); // Depends on previous test
  });
});

// ✅ Good - independent tests
describe('UserService', () => {
  it('should create user', async () => {
    const user = await service.createUser({ name: 'Test' });
    expect(user.id).toBeDefined();
  });
  
  it('should update user', async () => {
    const user = await service.createUser({ name: 'Test' });
    await service.updateUser(user.id, { name: 'Updated' });
    const updated = await service.getUser(user.id);
    expect(updated.name).toBe('Updated');
  });
});
```

### 4. Excessive Mocking

```typescript
// ❌ Bad - mocking everything
it('should process order', async () => {
  const mockRepo = mock<OrderRepository>();
  const mockPayment = mock<PaymentService>();
  const mockEmail = mock<EmailService>();
  const mockInventory = mock<InventoryService>();
  const mockLogger = mock<Logger>();
  // ... too many mocks!
});

// ✅ Good - use real objects or fakes
it('should process order', async () => {
  const repo = new InMemoryOrderRepository();
  const payment = new FakePaymentService();
  const service = new OrderService(repo, payment);
  
  await service.processOrder(order);
  
  expect(await repo.findById(order.id)).toBeDefined();
});
```

## Rust Testing Pyramid

Rust's testing infrastructure supports the full testing pyramid with excellent tooling and patterns.

### Unit Testing in Rust

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_money_addition() {
        let m1 = Money::new(100, Currency::USD).unwrap();
        let m2 = Money::new(50, Currency::USD).unwrap();
        
        let result = m1.add(&m2).unwrap();
        
        assert_eq!(result.amount(), 150);
    }
    
    #[test]
    fn test_money_currency_mismatch() {
        let m1 = Money::new(100, Currency::USD).unwrap();
        let m2 = Money::new(50, Currency::EUR).unwrap();
        
        let result = m1.add(&m2);
        
        assert!(result.is_err());
    }
}
```

### Integration Testing with Tokio

```rust
#[tokio::test]
async fn test_user_creation_flow() {
    // Arrange
    let db = setup_test_database().await;
    let repository = Arc::new(PostgresUserRepository::new(db.clone()));
    let service = CreateUserService::new(repository.clone());
    
    // Act
    let result = service.execute(CreateUserCommand {
        email: "test@example.com".to_string(),
        name: "Test User".to_string(),
    }).await;
    
    // Assert
    assert!(result.is_ok());
    let user_id = result.unwrap();
    
    let user = repository.find_by_id(&user_id).await.unwrap();
    assert!(user.is_some());
}
```

### Property-Based Testing with Proptest

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_money_addition_commutative(
        a in 0i64..1_000_000,
        b in 0i64..1_000_000
    ) {
        let m1 = Money::new(a, Currency::USD).unwrap();
        let m2 = Money::new(b, Currency::USD).unwrap();
        
        let sum1 = m1.add(&m2).unwrap();
        let sum2 = m2.add(&m1).unwrap();
        
        prop_assert_eq!(sum1, sum2);
    }
}
```

### Snapshot Testing with Insta

```rust
#[test]
fn test_order_serialization() {
    let order = Order::create(
        OrderId::new("123"),
        CustomerId::new("456"),
    );
    
    insta::assert_json_snapshot!(order);
}
```

For comprehensive Rust testing patterns, see [testing/rust/](../../testing/rust/).

## Summary

A comprehensive testing strategy includes:

1. **Test Pyramid**: 80% unit, 15% integration, 5% E2E
2. **TDD**: Red-Green-Refactor cycle for quality code
3. **Test Doubles**: Use appropriate doubles (stubs, mocks, fakes)
4. **Hexagonal Testing**: 60% domain, 20% contracts, 15% application, 4% journey, 1% mutation
5. **Contract Testing**: Consumer-driven contracts for service integration
6. **Snapshot Testing**: Capture and compare component output
7. **Golden Tests**: Regression testing with known-good files
8. **Performance Testing**: Load, stress, and endurance testing
9. **Security Testing**: Input validation, authentication, authorization
10. **Clean Tests**: Independent, readable, maintainable

Remember: **Tests are code too**. Apply the same quality standards to your tests as you do to production code.
