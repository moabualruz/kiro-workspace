# Kafka Message Contract Testing

This directory contains templates for implementing Kafka message contract testing.

## Overview

Kafka message contract testing ensures:

- **Message Format**: Messages conform to expected schema
- **Schema Evolution**: Schema changes are backward compatible
- **Consumer Compatibility**: Consumers can deserialize messages
- **Event-Driven Communication**: Event contracts are verified

## Key Concepts

### Message as Contract

In event-driven systems, messages are contracts:

- **Message Schema**: Defines message structure and types
- **Schema Registry**: Central schema management
- **Schema Evolution**: Track schema changes over time
- **Compatibility**: Ensure consumers can handle messages

## Files

- `kafka-message-contract.kt` - Kafka message contract tests
- `kafka-schema-registry-test.kt` - Schema Registry validation
- `kafka-avro-schema.avsc` - Example Avro schema
- `kafka-json-schema.json` - Example JSON schema

## Getting Started

### 1. Add Dependencies

```gradle
dependencies {
    testImplementation 'au.com.dius.pact.consumer:junit5:4.6.0'
    testImplementation 'org.springframework.kafka:spring-kafka-test'
    implementation 'io.confluent:kafka-avro-serializer:7.5.0'
}
```

### 2. Define Message Schema

Create `src/main/resources/schemas/user-created-event.avsc`:

```json
{
  "type": "record",
  "name": "UserCreatedEvent",
  "namespace": "com.example.events",
  "fields": [
    {
      "name": "eventId",
      "type": "string"
    },
    {
      "name": "eventType",
      "type": "string"
    },
    {
      "name": "tenantId",
      "type": "string"
    },
    {
      "name": "aggregateId",
      "type": "string"
    },
    {
      "name": "occurredAt",
      "type": "string"
    },
    {
      "name": "data",
      "type": {
        "type": "record",
        "name": "UserData",
        "fields": [
          {
            "name": "userId",
            "type": "string"
          },
          {
            "name": "email",
            "type": "string"
          },
          {
            "name": "name",
            "type": "string"
          }
        ]
      }
    }
  ]
}
```

### 3. Write Message Contract Tests

```kotlin
@SpringJUnitConfig
@EmbeddedKafka
class KafkaMessageContractTest {
    @Test
    fun testUserCreatedEventPublishAndConsume() {
        val event = UserCreatedEvent(
            eventId = UUID.randomUUID().toString(),
            eventType = "UserCreated",
            tenantId = "tenant-123",
            aggregateId = "user-456",
            occurredAt = "2024-01-15T10:30:00Z",
            data = UserData(
                userId = "user-456",
                email = "john@example.com",
                name = "John Doe"
            )
        )

        kafkaTemplate.send("user-events", event.aggregateId, event.toJson())
    }
}
```

### 4. Run Tests

```bash
./gradlew test -k KafkaMessageContract
```

## Schema Registry Integration

### Setup Schema Registry

```yaml
version: '3'
services:
  kafka:
    image: confluentinc/cp-kafka:7.5.0
    environment:
      KAFKA_BROKER_ID: 1
      KAFKA_ZOOKEEPER_CONNECT: zookeeper:2181

  schema-registry:
    image: confluentinc/cp-schema-registry:7.5.0
    environment:
      SCHEMA_REGISTRY_HOST_NAME: schema-registry
      SCHEMA_REGISTRY_KAFKASTORE_BOOTSTRAP_SERVERS: kafka:9092
    ports:
      - "8081:8081"

  zookeeper:
    image: confluentinc/cp-zookeeper:7.5.0
    environment:
      ZOOKEEPER_CLIENT_PORT: 2181
```

### Register Schema

```bash
curl -X POST http://localhost:8081/subjects/user-events-value/versions \
  -H "Content-Type: application/vnd.schemaregistry.v1+json" \
  -d @user-created-event.avsc
```

### Validate Schema Compatibility

```bash
curl -X POST http://localhost:8081/compatibility/subjects/user-events-value/versions/1 \
  -H "Content-Type: application/vnd.schemaregistry.v1+json" \
  -d @user-created-event-v2.avsc
```

## Message Contract Patterns

### 1. Event Message

```json
{
  "eventId": "550e8400-e29b-41d4-a716-446655440000",
  "eventType": "UserCreated",
  "tenantId": "tenant-123",
  "aggregateId": "user-456",
  "aggregateType": "User",
  "occurredAt": "2024-01-15T10:30:00Z",
  "version": 1,
  "data": {
    "userId": "user-456",
    "email": "john@example.com",
    "name": "John Doe"
  }
}
```

### 2. Command Message

```json
{
  "commandId": "660e8400-e29b-41d4-a716-446655440001",
  "commandType": "CreateUser",
  "tenantId": "tenant-123",
  "aggregateId": "user-456",
  "aggregateType": "User",
  "issuedAt": "2024-01-15T10:30:00Z",
  "data": {
    "email": "john@example.com",
    "name": "John Doe"
  }
}
```

## Best Practices

### 1. Schema Design

- **Clear structure**: Define clear message structure
- **Versioning**: Include version in schema
- **Tenant context**: Include tenant ID in messages
- **Timestamps**: Include event timestamps

### 2. Schema Evolution

- **Backward compatibility**: New schema works with old consumers
- **Forward compatibility**: Old schema works with new consumers
- **Deprecation**: Mark deprecated fields
- **Migration**: Provide migration guides

### 3. Message Publishing

- **Idempotency**: Ensure messages are idempotent
- **Ordering**: Maintain message order per partition
- **Retry**: Implement retry logic for failures
- **DLQ**: Use dead letter queues for failed messages

### 4. Message Consumption

- **Deserialization**: Handle schema evolution
- **Error handling**: Handle deserialization errors
- **Tenant isolation**: Verify tenant context
- **Idempotency**: Handle duplicate messages

## Multi-Tenant Considerations

When implementing Kafka message contracts in multi-tenant systems:

1. **Tenant context**: Include tenant ID in messages
2. **Topic naming**: Use tenant-aware topic naming
3. **Partition key**: Use tenant ID as partition key
4. **Consumer groups**: Use tenant-specific consumer groups

Example:

```kotlin
// Publish with tenant context
kafkaTemplate.send(
    "user-events",
    "tenant-123:user-456",  // Partition key includes tenant
    event.toJson()
)

// Consumer configuration
@KafkaListener(
    topics = "user-events",
    groupId = "tenant-123-user-service"
)
fun handleUserEvent(event: UserCreatedEvent) {
    // Verify tenant context
    assert(event.tenantId == "tenant-123")
}
```

## Schema Compatibility Modes

### Backward Compatibility

New schema can read old messages:

```
Old Message: {id: 1, name: "John"}
New Schema: {id: 1, name: "John", email: "john@example.com"}
```

### Forward Compatibility

Old schema can read new messages:

```
New Message: {id: 1, name: "John", email: "john@example.com"}
Old Schema: {id: 1, name: "John"}
```

### Full Compatibility

Both backward and forward compatible:

```
Old Message: {id: 1, name: "John"}
New Message: {id: 1, name: "John", email: "john@example.com"}
Both schemas can read both messages
```

## CI/CD Integration

### GitHub Actions

```yaml
name: Kafka Message Contract Tests
on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    services:
      kafka:
        image: confluentinc/cp-kafka:7.5.0
        options: >-
          --health-cmd "kafka-broker-api-versions.sh --bootstrap-server localhost:9092"
          --health-interval 10s
          --health-timeout 5s
          --health-retries 5
    steps:
      - uses: actions/checkout@v3
      - name: Run Kafka message contract tests
        run: ./gradlew test -k KafkaMessageContract
```

## Troubleshooting

### Schema Validation Fails

1. Check schema syntax is valid
2. Verify schema is registered in Schema Registry
3. Check for compatibility issues
4. Review error messages

### Message Deserialization Fails

1. Verify message format matches schema
2. Check schema version
3. Verify tenant context
4. Check for encoding issues

### Consumer Tests Fail

1. Verify Kafka is running
2. Check topic exists
3. Verify consumer group configuration
4. Check for network issues

## Related Documentation

- [Confluent Schema Registry](https://docs.confluent.io/platform/current/schema-registry/)
- [Kafka Best Practices](https://kafka.apache.org/documentation/#bestpractices)
- [Avro Schema](https://avro.apache.org/docs/current/spec.html)
- [Event-Driven Architecture](https://martinfowler.com/articles/201701-event-driven.html)
