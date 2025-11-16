# Pact Consumer-Driven Contract Testing

This directory contains templates for implementing Pact consumer-driven contract testing for REST APIs and async messaging.

## Overview

Pact is a consumer-driven contract testing framework that enables:

- **Consumer-Driven Contracts**: Consumers define what they expect from providers
- **Mock Providers**: Consumers test against mock providers during development
- **Contract Verification**: Providers verify they implement the contracts
- **Pact Broker**: Central repository for contract management and verification

## Key Concepts

### Consumer-Driven Approach

```
1. Consumer Team
   ├─ Define expected API interactions
   ├─ Write consumer contract tests
   ├─ Generate contract file (pact.json)
   └─ Publish to Pact Broker

2. Provider Team
   ├─ Retrieve contracts from Pact Broker
   ├─ Write provider tests
   ├─ Verify provider against contracts
   └─ Publish verification results

3. CI/CD Pipeline
   ├─ Run consumer tests (mock provider)
   ├─ Run provider tests (verify contracts)
   ├─ Fail if contracts broken
   └─ Deploy only if all contracts verified
```

## Files

- `pact-consumer-rest.kt` - Consumer test for REST API
- `pact-provider-rest.kt` - Provider test for REST API
- `pact-consumer-async.kt` - Consumer test for async messaging
- `pact-provider-async.kt` - Provider test for async messaging

## Getting Started

### 1. Add Dependencies

```gradle
dependencies {
    testImplementation 'au.com.dius.pact.consumer:junit5:4.6.0'
    testImplementation 'au.com.dius.pact.provider:junit5:4.6.0'
}
```

### 2. Write Consumer Test

```kotlin
@ExtendWith(PactConsumerTestExt::class)
class UserServiceConsumerTest {
    @Pact(provider = "UserService", consumer = "OrderService")
    fun getUserByIdPact(builder: PactBuilder): RequestResponsePact {
        return builder
            .given("user with id 123 exists")
            .uponReceiving("a request to get user by id")
            .path("/api/users/123")
            .method("GET")
            .willRespondWith()
            .status(200)
            .body(mapOf("id" to 123, "name" to "John Doe"))
            .toPact()
    }

    @Test
    fun testGetUserById(mockProvider: MockProviderConfig) {
        val response = client.get("${mockProvider.url}/api/users/123")
        assert(response.status == 200)
    }
}
```

### 3. Run Consumer Test

```bash
./gradlew test -k ConsumerTest
```

This generates `target/pacts/OrderService-UserService.json`

### 4. Publish to Pact Broker

```bash
./gradlew pactPublish \
  -DPACT_BROKER_URL=http://localhost:8080 \
  -DPACT_BROKER_TOKEN=your-token
```

### 5. Write Provider Test

```kotlin
@SpringBootTest
@Provider("UserService")
@PactBroker(host = "localhost", port = "8080")
class UserServiceProviderTest {
    @BeforeEach
    fun setUp(context: PactVerificationContext) {
        context.target = HttpTestTarget("localhost", 8080, "http")
        setupTestData()
    }

    @TestTemplate
    @ExtendWith(PactVerificationInvocationContextProvider::class)
    fun verifyPact(context: PactVerificationContext) {
        context.verifyInteraction()
    }
}
```

### 6. Run Provider Test

```bash
./gradlew test -k ProviderTest
```

## Best Practices

### 1. Consumer Tests

- **Focus on interactions**: Test only what affects the consumer
- **Use realistic data**: Don't use mocks or fake data
- **Keep contracts simple**: One contract per interaction
- **Test error cases**: Include 404, 400, 500 scenarios

### 2. Provider Tests

- **Use real implementation**: Don't mock the service
- **Set up test data**: Create data matching contract expectations
- **Verify all interactions**: Test every contract interaction
- **Publish results**: Report verification to Pact Broker

### 3. CI/CD Integration

- **Run early**: Execute contract tests before integration tests
- **Fail fast**: Catch contract violations immediately
- **Publish results**: Track contract verification over time
- **Gate deployments**: Only deploy if contracts verified

## Multi-Tenant Considerations

When implementing Pact in multi-tenant systems:

1. **Include tenant context**: Add tenant ID to requests/responses
2. **Verify isolation**: Ensure tenant data is isolated
3. **Test per-tenant**: Create contracts for each tenant scenario
4. **Document tenant requirements**: Explain tenant context in contracts

Example:

```kotlin
@Pact(provider = "UserService", consumer = "OrderService")
fun getUserByIdWithTenantPact(builder: PactBuilder): RequestResponsePact {
    return builder
        .given("user with id 123 exists in tenant-123")
        .uponReceiving("a request to get user by id with tenant context")
        .path("/api/users/123")
        .method("GET")
        .headers(mapOf("X-Tenant-ID" to "tenant-123"))
        .willRespondWith()
        .status(200)
        .body(mapOf(
            "id" to 123,
            "name" to "John Doe",
            "tenantId" to "tenant-123"
        ))
        .toPact()
}
```

## Pact Broker Setup

### Docker Compose

```yaml
version: '3'
services:
  pact-broker:
    image: pactfoundation/pact-broker:latest
    ports:
      - "8080:8080"
    environment:
      PACT_BROKER_DATABASE_URL: postgresql://postgres:password@postgres/pact_broker
      PACT_BROKER_LOG_LEVEL: INFO

  postgres:
    image: postgres:15
    environment:
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: password
      POSTGRES_DB: pact_broker
    volumes:
      - postgres_data:/var/lib/postgresql/data

volumes:
  postgres_data:
```

### Run Pact Broker

```bash
docker-compose up -d
# Access at http://localhost:8080
```

## Troubleshooting

### Contract Verification Fails

1. Check test data setup matches contract expectations
2. Verify provider implements the contract
3. Check for tenant context mismatches
4. Review error messages in Pact Broker

### Consumer Tests Fail

1. Verify mock provider is running
2. Check request/response format matches contract
3. Verify headers and content types
4. Check for network issues

## Related Documentation

- [Pact Documentation](https://docs.pact.io/)
- [Pact Broker](https://docs.pactflow.io/)
- [Consumer-Driven Contract Testing](https://martinfowler.com/articles/consumerDrivenContracts.html)
