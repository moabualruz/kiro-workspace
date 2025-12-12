# Standard: Integration Testing

## Description

Integration Testing verifies that different components work together correctly. Integration tests use real dependencies and test the interaction between components.

## Applicability

This standard applies to:

- All projects with external dependencies
- API endpoints and controllers
- Repository implementations
- Message handlers
- Service integrations

## Requirements

1. **Test Component Interactions**
   - Test multiple components together
   - Use real dependencies
   - Verify contracts
   - Test error handling

2. **Use Real Dependencies**
   - Use test databases
   - Use test message queues
   - Use test external services
   - Avoid mocking where possible

3. **Achieve 60%+ Coverage**
   - Cover integration points
   - Cover error scenarios
   - Cover edge cases
   - Focus on critical paths

4. **Support Test Databases**
   - Use isolated test databases
   - Support setup/teardown
   - Handle transactions
   - Support parallel execution

## Implementation

### Step 1: Set Up Test Environment

Create test databases, message queues, and external services.

### Step 2: Implement Test Fixtures

Create reusable test data and setup.

### Step 3: Handle Database Setup/Teardown

- Create schema
- Seed test data
- Clean up after tests
- Support transactions

### Step 4: Support Parallel Execution

- Use isolated databases
- Support concurrent tests
- Handle resource cleanup
- Avoid test interdependencies

## Examples

### TypeScript/NestJS Integration Test

```typescript
describe('UserController (Integration)', () => {
  let app: INestApplication;
  let userRepository: UserRepository;

  beforeAll(async () => {
    const moduleFixture: TestingModule = await Test.createTestingModule({
      imports: [UserModule, DatabaseModule],
    }).compile();

    app = moduleFixture.createNestApplication();
    await app.init();
    userRepository = moduleFixture.get<UserRepository>(UserRepository);
  });

  afterAll(async () => {
    await app.close();
  });

  beforeEach(async () => {
    await userRepository.clear();
  });

  it('should create a user via API', async () => {
    const response = await request(app.getHttpServer())
      .post('/users')
      .send({ email: 'user@example.com', name: 'John' })
      .expect(201);

    expect(response.body.email).toBe('user@example.com');
    
    const user = await userRepository.findById(response.body.id);
    expect(user).toBeDefined();
  });
});
```

## Related Standards

- [Unit Testing](./unit-testing-standard.md)
- [Contract Testing](./contract-testing-standard.md)

## Sources

- **Pattern**: Integration Testing
- **Extracted from**: 6 workspace documents
- **Industry Standard**: Essential for reliable systems
- **References**:
  - Test Driven Development by Kent Beck
  - Growing Object-Oriented Software, Guided by Tests by Steve Freeman

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
