# Contract Testing Templates

This directory contains templates for implementing contract testing across different communication protocols and frameworks. Contract testing ensures that services maintain compatible interfaces and contracts with their consumers and providers.

## Overview

Contract testing is a software testing methodology that validates the interactions between services in isolation, without requiring full integration testing. It focuses on verifying that:

- **Consumers** can successfully call provider APIs with expected request/response formats
- **Providers** correctly implement the contracts expected by consumers
- **Schema changes** don't break existing integrations
- **Event messages** conform to expected schemas

## Supported Contract Testing Approaches

### 1. Pact (Consumer-Driven Contract Testing)

**Best for**: REST APIs, asynchronous messaging, microservices

**Key Features**:

- Consumer-driven approach (consumers define contracts)
- Generates mock providers for consumer testing
- Publishes contracts to Pact Broker for provider verification
- Supports REST, GraphQL, and async messaging
- Language-agnostic (Java, Kotlin, JavaScript, Python, Go, Rust, etc.)

**When to Use**:

- Multiple independent consumer teams
- Frequent API changes
- Need for consumer-driven design
- Distributed teams

**Files**:

- `pact/pact-consumer-rest.kt` - Pact consumer test for REST API
- `pact/pact-provider-rest.kt` - Pact provider test for REST API
- `pact/pact-consumer-async.kt` - Pact consumer test for async messaging
- `pact/pact-provider-async.kt` - Pact provider test for async messaging

### 2. Spring Cloud Contract

**Best for**: Spring Boot microservices, provider-driven contracts

**Key Features**:

- Provider-driven approach (providers define contracts)
- Generates consumer stubs automatically
- Supports REST, messaging, and gRPC
- Integrates with Spring Boot testing
- Contract-as-code in Groovy or YAML

**When to Use**:

- Provider-centric architecture
- Spring Boot ecosystem
- Need for automatic stub generation
- Centralized contract management

**Files**:

- `spring-cloud-contract/rest-contract.groovy` - REST API contract
- `spring-cloud-contract/rest-provider-test.kt` - Provider test
- `spring-cloud-contract/messaging-contract.groovy` - Messaging contract
- `spring-cloud-contract/messaging-provider-test.kt` - Messaging provider test

### 3. GraphQL Schema Validation

**Best for**: GraphQL APIs, schema compatibility testing

**Key Features**:

- Schema-based contract testing
- Detects breaking changes (removed fields, type changes)
- Validates query/mutation compatibility
- Supports schema composition and federation

**Tools**:

- GraphQL Inspector - Schema comparison and validation
- Apollo Schema Validation - Apollo-specific validation
- Specmatic - GraphQL contract testing

**When to Use**:

- GraphQL APIs with multiple consumers
- Need to detect breaking schema changes
- Schema federation scenarios
- API versioning and deprecation

**Files**:

- `graphql/graphql-schema-validation.kt` - Schema validation test
- `graphql/graphql-schema-contract.graphql` - Example schema
- `graphql/graphql-breaking-changes-test.kt` - Breaking change detection

### 4. Kafka Message Contract Testing

**Best for**: Event-driven architectures, async messaging

**Key Features**:

- Schema Registry integration (Avro, Protobuf, JSON Schema)
- Message format validation
- Schema evolution compatibility checking
- Topic-level contracts

**Tools**:

- Confluent Schema Registry - Schema management and validation
- Pact for Kafka - Consumer-driven contract testing for Kafka
- Specmatic - AsyncAPI-based contract testing

**When to Use**:

- Kafka-based event-driven systems
- Multiple event consumers
- Need for schema evolution tracking
- Data contract enforcement

**Files**:

- `kafka/kafka-message-contract.kt` - Kafka message contract test
- `kafka/kafka-schema-registry-test.kt` - Schema Registry validation
- `kafka/kafka-avro-schema.avsc` - Example Avro schema
- `kafka/kafka-json-schema.json` - Example JSON schema

### 5. FHIR Resource Validation

**Best for**: Healthcare applications, FHIR API contracts

**Key Features**:

- FHIR resource profile validation
- Conformance statement verification
- CapabilityStatement validation
- Resource-level contracts

**When to Use**:

- Healthcare applications using FHIR
- Multi-provider FHIR ecosystems
- SMART on FHIR implementations
- Interoperability testing

**Files**:

- `fhir/fhir-resource-validation.kt` - FHIR resource validation
- `fhir/fhir-profile-contract.kt` - FHIR profile contract test
- `fhir/fhir-capability-statement-test.kt` - CapabilityStatement validation

## Contract Testing Workflow

### Consumer-Driven Approach (Pact)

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

### Provider-Driven Approach (Spring Cloud Contract)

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

## CI/CD Integration

### GitHub Actions Example

```yaml
name: Contract Testing

on: [push, pull_request]

jobs:
  consumer-tests:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Run consumer contract tests
        run: ./gradlew consumerContractTest
      - name: Publish contracts to Pact Broker
        run: ./gradlew pactPublish
        env:
          PACT_BROKER_URL: ${{ secrets.PACT_BROKER_URL }}
          PACT_BROKER_TOKEN: ${{ secrets.PACT_BROKER_TOKEN }}

  provider-tests:
    runs-on: ubuntu-latest
    needs: consumer-tests
    steps:
      - uses: actions/checkout@v3
      - name: Run provider contract tests
        run: ./gradlew providerContractTest
      - name: Publish verification results
        run: ./gradlew pactPublishResults
        env:
          PACT_BROKER_URL: ${{ secrets.PACT_BROKER_URL }}
          PACT_BROKER_TOKEN: ${{ secrets.PACT_BROKER_TOKEN }}
```

## Best Practices

### 1. Contract Scope

- **Focus on interactions**: Test only what affects the consumer
- **Avoid implementation details**: Don't test internal logic
- **Test behavior**: Verify request/response contracts, not implementation

### 2. Contract Maintenance

- **Keep contracts simple**: One contract per interaction
- **Version contracts**: Track contract changes over time
- **Document contracts**: Explain the business context

### 3. CI/CD Integration

- **Run early**: Execute contract tests before integration tests
- **Fail fast**: Catch contract violations immediately
- **Publish results**: Track contract verification over time

### 4. Multi-Tenant Considerations

- **Tenant isolation**: Ensure contracts don't leak tenant data
- **Tenant context**: Include tenant ID in contract definitions
- **Tenant-specific contracts**: Support per-tenant contract variations

### 5. Schema Evolution

- **Backward compatibility**: Ensure new schemas work with old consumers
- **Forward compatibility**: Ensure old schemas work with new consumers
- **Breaking changes**: Detect and document breaking changes

## Getting Started

### 1. Choose Your Approach

- **Consumer-driven (Pact)**: Use if you have multiple independent consumers
- **Provider-driven (Spring Cloud Contract)**: Use if you have centralized provider
- **Schema-based (GraphQL/Kafka)**: Use for schema-centric contracts

### 2. Set Up Your Project

```bash
# For Pact
dependencies {
    testImplementation 'au.com.dius.pact.consumer:junit5:4.6.0'
}

# For Spring Cloud Contract
dependencies {
    testImplementation 'org.springframework.cloud:spring-cloud-starter-contract-verifier'
}

# For GraphQL validation
dependencies {
    testImplementation 'com.graphql-java:graphql-java:21.0'
}

# For Kafka Schema Registry
dependencies {
    implementation 'io.confluent:kafka-avro-serializer:7.5.0'
}
```

### 3. Write Your First Contract Test

See the specific template files for language and framework examples.

### 4. Integrate with CI/CD

Add contract testing to your pipeline before deployment.

## Related Documentation

- [Pact Documentation](https://docs.pact.io/)
- [Spring Cloud Contract](https://spring.io/projects/spring-cloud-contract)
- [GraphQL Inspector](https://www.graphql-inspector.com/)
- [Confluent Schema Registry](https://docs.confluent.io/platform/current/schema-registry/)
- [FHIR Validation](https://www.hl7.org/fhir/validation.html)

## Examples

Each subdirectory contains complete, runnable examples:

- `pact/` - Pact consumer and provider tests
- `spring-cloud-contract/` - Spring Cloud Contract examples
- `graphql/` - GraphQL schema validation
- `kafka/` - Kafka message contract tests
- `fhir/` - FHIR resource validation

## Support

For questions or issues with contract testing:

1. Review the specific template documentation
2. Check the official tool documentation
3. Consult the examples in each subdirectory
4. Review CI/CD integration patterns
