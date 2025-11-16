# Spring Cloud Contract Provider-Driven Testing

This directory contains templates for implementing Spring Cloud Contract provider-driven contract testing for REST APIs and messaging.

## Overview

Spring Cloud Contract is a provider-driven contract testing framework that enables:

- **Provider-Driven Contracts**: Providers define contracts in Groovy DSL
- **Automatic Stub Generation**: Consumers use generated stubs for testing
- **Provider Tests**: Spring Cloud Contract generates tests from contracts
- **Artifact Repository**: Stubs published to Maven Central, Artifactory, etc.

## Key Concepts

### Provider-Driven Approach

```
1. Provider Team
   ├─ Define contracts (Groovy/YAML)
   ├─ Generate consumer stubs
   ├─ Write provider tests
   └─ Publish stubs to artifact repository

2. Consumer Team
   ├─ Download stubs from repository
   ├─ Write consumer tests using stubs
   ├─ Verify consumer against stubs
   └─ Deploy when tests pass

3. CI/CD Pipeline
   ├─ Generate stubs from contracts
   ├─ Run consumer tests with stubs
   ├─ Run provider tests
   └─ Deploy if all tests pass
```

## Files

- `rest-contract.groovy` - REST API contract definition
- `rest-provider-test.kt` - Provider test base class
- `messaging-contract.groovy` - Messaging contract definition
- `messaging-provider-test.kt` - Messaging provider test base class

## Getting Started

### 1. Add Dependencies

```gradle
plugins {
    id 'spring-cloud-contract'
}

dependencies {
    testImplementation 'org.springframework.cloud:spring-cloud-starter-contract-verifier'
}

contracts {
    testFramework = 'JUNIT5'
    baseClassForTests = 'com.example.contract.ContractTestBase'
    contractsDslDir = 'src/test/resources/contracts'
}
```

### 2. Define Contracts

Create contract files in `src/test/resources/contracts/rest/`:

```groovy
// get-user-by-id.groovy
Contract.make {
    description("Get user by ID")
    
    request {
        method GET()
        url("/api/users/123")
    }
    
    response {
        status OK()
        body(
            id: 123,
            name: "John Doe"
        )
    }
}
```

### 3. Generate Provider Tests

```bash
./gradlew generateContractTests
```

This generates test methods from contracts.

### 4. Implement Provider Tests

Create base class `ContractTestBase`:

```kotlin
@SpringBootTest
@AutoConfigureMockMvc
class ContractTestBase {
    @Autowired
    protected lateinit var mockMvc: MockMvc

    @BeforeEach
    fun setUp() {
        // Set up test data
    }
}
```

### 5. Run Provider Tests

```bash
./gradlew contractTest
```

### 6. Publish Stubs

```gradle
publishing {
    publications {
        stubs(MavenPublication) {
            artifact tasks.named('verifierStubsJar')
        }
    }
}
```

```bash
./gradlew publishStubs
```

## Contract File Structure

```
src/test/resources/contracts/
├── rest/
│   ├── get-user-by-id.groovy
│   ├── create-user.groovy
│   ├── update-user.groovy
│   ├── delete-user.groovy
│   └── list-users.groovy
└── messaging/
    ├── user-created-event.groovy
    └── user-deleted-event.groovy
```

## Best Practices

### 1. Contract Definition

- **Clear descriptions**: Explain what the contract does
- **Realistic data**: Use realistic values in examples
- **Error cases**: Include 404, 400, 500 scenarios
- **Consistent naming**: Use consistent naming conventions

### 2. Provider Tests

- **Use real implementation**: Don't mock the service
- **Set up test data**: Create data matching contract expectations
- **Verify all interactions**: Test every contract interaction
- **Clean up**: Clean up test data after each test

### 3. Stub Generation

- **Publish regularly**: Publish stubs with each release
- **Version stubs**: Use semantic versioning for stubs
- **Document stubs**: Explain stub usage in README
- **Test stubs**: Verify stubs work with consumers

## Multi-Tenant Considerations

When implementing Spring Cloud Contract in multi-tenant systems:

1. **Include tenant context**: Add tenant ID to requests/responses
2. **Verify isolation**: Ensure tenant data is isolated
3. **Test per-tenant**: Create contracts for each tenant scenario
4. **Document tenant requirements**: Explain tenant context in contracts

Example:

```groovy
Contract.make {
    description("Create user in tenant")
    
    request {
        method POST()
        url("/api/users")
        headers {
            header("X-Tenant-ID", "tenant-123")
        }
        body(
            name: "Jane Smith",
            email: "jane@example.com"
        )
    }
    
    response {
        status CREATED()
        body(
            id: 456,
            name: "Jane Smith",
            tenantId: "tenant-123"
        )
    }
}
```

## Consumer Usage

### 1. Add Stub Dependency

```gradle
dependencies {
    testImplementation 'com.example:user-service:1.0.0:stubs'
}
```

### 2. Use Stubs in Tests

```kotlin
@SpringBootTest
@AutoConfigureStubRunner(
    ids = ["com.example:user-service:+:stubs:8080"]
)
class OrderServiceConsumerTest {
    @Test
    fun testGetUser() {
        val response = client.get("http://localhost:8080/api/users/123")
        assert(response.status == 200)
    }
}
```

## Troubleshooting

### Contract Tests Fail

1. Check test data setup matches contract expectations
2. Verify provider implements the contract
3. Check for tenant context mismatches
4. Review error messages in test output

### Stub Generation Fails

1. Verify contract syntax is correct
2. Check contract file location
3. Verify base class is configured
4. Check for missing dependencies

### Consumer Tests Fail with Stubs

1. Verify stub version matches consumer expectations
2. Check stub endpoint configuration
3. Verify request/response format
4. Check for network issues

## CI/CD Integration

### GitHub Actions

```yaml
name: Contract Tests
on: [push, pull_request]

jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Generate contract tests
        run: ./gradlew generateContractTests
      - name: Run provider contract tests
        run: ./gradlew contractTest
      - name: Publish stubs
        run: ./gradlew publishStubs
```

## Related Documentation

- [Spring Cloud Contract](https://spring.io/projects/spring-cloud-contract)
- [Contract Testing](https://martinfowler.com/articles/consumerDrivenContracts.html)
- [Groovy DSL](https://docs.spring.io/spring-cloud-contract/docs/current/reference/html/project-features.html#features-dsl)
