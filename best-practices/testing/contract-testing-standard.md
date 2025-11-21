# Standard: Contract Testing

## Description

Contract Testing verifies that the interactions between services conform to a shared contract. It enables independent testing of services without requiring the other service to be running.

## Applicability

This standard applies to:

- Microservices and API integrations
- Consumer-provider relationships
- External API integrations
- Service-to-service communication
- Multi-team development

## Requirements

1. **Verify API Contracts**
   - Define contract expectations
   - Verify request/response format
   - Test error scenarios
   - Support contract versioning

2. **Support Consumer-Driven Contracts**
   - Consumers define contracts
   - Providers verify contracts
   - Enable independent testing
   - Support contract evolution

3. **Enable Independent Testing**
   - Test consumers without provider
   - Test providers without consumer
   - Use mock implementations
   - Support parallel development

4. **Support Contract Versioning**
   - Version contracts
   - Support backward compatibility
   - Document breaking changes
   - Enable gradual migration

## Implementation

### Step 1: Choose Contract Framework

- Pact (consumer-driven)
- Spring Cloud Contract
- Postman Contract Testing

### Step 2: Define Contracts

Define expected interactions between services.

### Step 3: Implement Provider Tests

Verify provider implements contract.

### Step 4: Implement Consumer Tests

Verify consumer uses contract correctly.

## Examples

### Pact Contract Test

```typescript
// Consumer Test
describe('User Service Consumer', () => {
  const provider = new PactV3({
    consumer: 'OrderService',
    provider: 'UserService',
  });

  it('should get user by id', async () => {
    await provider
      .addInteraction({
        states: [{ description: 'user 123 exists' }],
        uponReceiving: 'a request for user 123',
        withRequest: {
          method: 'GET',
          path: '/users/123',
        },
        willRespondWith: {
          status: 200,
          body: {
            id: '123',
            name: 'John',
            email: 'john@example.com',
          },
        },
      })
      .executeTest(async (mockProvider) => {
        const client = new UserServiceClient(mockProvider.url);
        const user = await client.getUser('123');
        expect(user.name).toBe('John');
      });
  });
});

// Provider Test
describe('User Service Provider', () => {
  it('should fulfill contract', async () => {
    const verifier = new Verifier({
      provider: 'UserService',
      providerBaseUrl: 'http://localhost:3000',
      pactFiles: ['./pacts/OrderService-UserService.json'],
    });

    await verifier.verifyProvider();
  });
});
```

## Related Standards

- [Integration Testing](./integration-testing-standard.md)
- [API Design](../api-design/README.md)

## Sources

- **Pattern**: Contract Testing
- **Extracted from**: 2 workspace documents
- **Industry Standard**: Essential for microservices
- **References**:
  - Pact Documentation
  - Consumer-Driven Contracts by Ian Robinson

## Traceability

**Source Requirements**:
- Requirement 3.2: Generalize patterns into reusable standards
- Requirement 3.3: Convert specific requirements into best practices
- Requirement 3.4: Ensure standards are measurable and actionable

**Related Acceptance Criteria**:
- 3.2.1: Patterns identified and generalized
- 3.3.1: Standards converted to best practices
- 3.4.1: Standards are traceable to source requirements
