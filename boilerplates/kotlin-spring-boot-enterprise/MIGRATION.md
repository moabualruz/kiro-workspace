# Monolith to Microservices Migration Guide

This guide explains how to migrate from monolith mode to microservices mode with minimal code changes.

## Overview

The boilerplate is designed to support both deployment modes with the same codebase. The key differences are:

| Aspect | Monolith Mode | Microservices Mode |
|--------|---------------|-------------------|
| **Deployment** | Single process | Multiple processes |
| **Communication** | Spring Events (in-process) | Kafka (distributed) |
| **Database** | Shared with schemas | Separate per service (optional) |
| **Scaling** | Vertical only | Horizontal per service |
| **Fault Isolation** | None | Per service |
| **Complexity** | Low | High |

## When to Migrate

Consider migrating when you experience:

1. **Scaling Bottlenecks**: One module needs more resources than others
2. **Team Growth**: Multiple teams working on different modules
3. **Deployment Frequency**: Need to deploy modules independently
4. **Technology Diversity**: Different modules need different tech stacks
5. **Fault Isolation**: Failures in one module shouldn't affect others

**Don't migrate if:**

- Application is small/medium size
- Single team maintains the codebase
- Vertical scaling is sufficient
- Deployment complexity is a concern

## Migration Steps

### Step 1: Verify Module Boundaries

Before migrating, ensure modules are properly isolated:

```bash
./gradlew :app:test --tests "ModulithTests"
```

This verifies:

- No cyclic dependencies
- Modules only communicate via events or APIs
- Clear module boundaries

### Step 2: Enable Kafka

1. Update `application-prod.yml`:

```yaml
spring:
  kafka:
    enabled: true
    bootstrap-servers: ${KAFKA_BOOTSTRAP_SERVERS:localhost:9092}

app:
  deployment-mode: microservices
  event-bus: kafka
```

2. Start Kafka:

```bash
docker-compose -f docker-compose.microservices.yml up -d kafka zookeeper
```

### Step 3: Implement Kafka Event Publishers

Create Kafka publishers for domain events:

```kotlin
@Configuration
@ConditionalOnProperty(name = "app.event-bus", havingValue = "kafka")
class KafkaEventPublisherConfig {

    @Bean
    fun kafkaEventPublisher(kafkaTemplate: KafkaTemplate<String, DomainEvent>): ApplicationEventPublisher {
        return object : ApplicationEventPublisher {
            override fun publishEvent(event: ApplicationEvent) {
                if (event is DomainEvent) {
                    val topic = "events.${event.aggregateType.lowercase()}"
                    kafkaTemplate.send(topic, event.tenantId ?: "default", event)
                }
            }

            override fun publishEvent(event: Any) {
                if (event is DomainEvent) {
                    val topic = "events.${event.aggregateType.lowercase()}"
                    kafkaTemplate.send(topic, event.tenantId ?: "default", event)
                }
            }
        }
    }
}
```

### Step 4: Implement Kafka Event Consumers

Create Kafka consumers for each module:

```kotlin
@Component
@ConditionalOnProperty(name = "app.event-bus", havingValue = "kafka")
class UserCreatedKafkaConsumer(
    private val userCreatedEventHandler: UserCreatedEventHandler
) {

    @KafkaListener(topics = ["events.user"], groupId = "orders-service")
    fun consumeUserCreated(event: UserCreatedEvent) {
        userCreatedEventHandler.handleUserCreated(event)
    }
}
```

### Step 5: Separate Databases (Optional)

For true data isolation, give each service its own database:

1. Create separate databases:

```sql
CREATE DATABASE identity_db;
CREATE DATABASE orders_db;
```

2. Update service configurations:

**Identity Service** (`application-identity.yml`):

```yaml
spring:
  datasource:
    url: jdbc:postgresql://localhost:5432/identity_db
```

**Orders Service** (`application-orders.yml`):

```yaml
spring:
  datasource:
    url: jdbc:postgresql://localhost:5432/orders_db
```

### Step 6: Build Service Images

Build Docker images for each service:

```bash
# Identity Service
docker build -f Dockerfile.service \
  --build-arg MODULE_NAME=identity \
  -t identity-service:1.0.0 .

# Orders Service
docker build -f Dockerfile.service \
  --build-arg MODULE_NAME=orders \
  -t orders-service:1.0.0 .
```

### Step 7: Deploy Services

Create Kubernetes manifests or Docker Compose for services:

**docker-compose.services.yml**:

```yaml
version: '3.8'

services:
  identity-service:
    image: identity-service:1.0.0
    ports:
      - "8081:8080"
    environment:
      SPRING_PROFILES_ACTIVE: prod
      SPRING_DATASOURCE_URL: jdbc:postgresql://postgres:5432/identity_db
      KAFKA_BOOTSTRAP_SERVERS: kafka:9092
    depends_on:
      - postgres
      - kafka

  orders-service:
    image: orders-service:1.0.0
    ports:
      - "8082:8080"
    environment:
      SPRING_PROFILES_ACTIVE: prod
      SPRING_DATASOURCE_URL: jdbc:postgresql://postgres:5432/orders_db
      KAFKA_BOOTSTRAP_SERVERS: kafka:9092
    depends_on:
      - postgres
      - kafka
```

### Step 8: Add API Gateway (Optional)

For unified API access, add an API gateway:

```yaml
services:
  api-gateway:
    image: nginx:alpine
    ports:
      - "8080:80"
    volumes:
      - ./nginx.conf:/etc/nginx/nginx.conf
    depends_on:
      - identity-service
      - orders-service
```

**nginx.conf**:

```nginx
http {
    upstream identity {
        server identity-service:8080;
    }

    upstream orders {
        server orders-service:8080;
    }

    server {
        listen 80;

        location /api/v1/users {
            proxy_pass http://identity;
        }

        location /api/v1/orders {
            proxy_pass http://orders;
        }
    }
}
```

### Step 9: Update Monitoring

Configure distributed tracing:

1. Ensure OpenTelemetry is enabled in all services
2. Configure trace context propagation
3. Update Grafana dashboards for multi-service view

### Step 10: Test End-to-End

1. Deploy all services
2. Test inter-service communication
3. Verify event flow through Kafka
4. Check distributed traces in Jaeger
5. Monitor service health

## Rollback Strategy

If issues arise, rollback to monolith mode:

1. Stop microservices
2. Update configuration:

```yaml
app:
  deployment-mode: monolith
  event-bus: spring-events
```

3. Deploy monolith
4. Verify functionality

## Best Practices

### During Migration

1. **Incremental Migration**: Migrate one module at a time
2. **Feature Flags**: Use flags to toggle between modes
3. **Parallel Running**: Run both modes temporarily
4. **Monitoring**: Watch metrics closely during migration
5. **Rollback Plan**: Always have a rollback strategy

### After Migration

1. **Service Mesh**: Consider Istio/Linkerd for advanced routing
2. **Circuit Breakers**: Implement Resilience4j patterns
3. **API Versioning**: Version APIs for backward compatibility
4. **Contract Testing**: Use Pact or Spring Cloud Contract
5. **Chaos Engineering**: Test failure scenarios

## Common Pitfalls

### 1. Distributed Transactions

**Problem**: Transactions don't span services

**Solution**: Use Saga pattern or eventual consistency

```kotlin
@Service
class OrderSaga(
    private val orderService: OrderService,
    private val paymentService: PaymentService,
    private val inventoryService: InventoryService
) {
    fun createOrder(command: CreateOrderCommand) {
        // Step 1: Create order
        val order = orderService.create(command)
        
        try {
            // Step 2: Reserve inventory
            inventoryService.reserve(order.items)
            
            // Step 3: Process payment
            paymentService.process(order.total)
            
            // Step 4: Confirm order
            orderService.confirm(order.id)
        } catch (e: Exception) {
            // Compensate: Cancel order, release inventory
            orderService.cancel(order.id)
            inventoryService.release(order.items)
        }
    }
}
```

### 2. Data Consistency

**Problem**: Eventual consistency is hard to reason about

**Solution**: Design for eventual consistency from the start

- Use event sourcing for audit trail
- Implement idempotent event handlers
- Add correlation IDs for tracing

### 3. Network Latency

**Problem**: Inter-service calls add latency

**Solution**:

- Use async communication (Kafka) where possible
- Implement caching
- Optimize database queries
- Use connection pooling

### 4. Debugging Complexity

**Problem**: Harder to debug across services

**Solution**:

- Implement distributed tracing (OpenTelemetry)
- Use correlation IDs
- Centralize logging (ELK stack)
- Add detailed error messages

## Testing Strategy

### Monolith Mode Tests

```kotlin
@SpringBootTest
@TestPropertySource(properties = [
    "app.deployment-mode=monolith",
    "app.event-bus=spring-events"
])
class MonolithModeTest {
    // Fast unit and component tests
}
```

### Microservices Mode Tests

```kotlin
@SpringBootTest
@Testcontainers
@TestPropertySource(properties = [
    "app.deployment-mode=microservices",
    "app.event-bus=kafka"
])
class MicroservicesModeTest {
    @Container
    val kafka = KafkaContainer(DockerImageName.parse("confluentinc/cp-kafka:latest"))
    
    // Integration and E2E tests
}
```

## Performance Comparison

| Metric | Monolith | Microservices |
|--------|----------|---------------|
| Startup Time | 5-10s | 30-60s (all services) |
| Memory | 500MB-1GB | 2-4GB (all services) |
| Request Latency | 10-50ms | 50-200ms |
| Deployment Time | 2-5 min | 10-20 min |
| Complexity | Low | High |

## Conclusion

Migration from monolith to microservices is a significant undertaking. This boilerplate makes it easier by:

1. Enforcing module boundaries from day one
2. Providing unified event interface
3. Supporting both modes with same codebase
4. Including comprehensive tests

Start with monolith mode for speed, migrate to microservices when needed.

## Additional Resources

- [Spring Modulith Documentation](https://spring.io/projects/spring-modulith)
- [Microservices Patterns](https://microservices.io/patterns/)
- [Saga Pattern](https://microservices.io/patterns/data/saga.html)
- [Event Sourcing](https://martinfowler.com/eaaDev/EventSourcing.html)
