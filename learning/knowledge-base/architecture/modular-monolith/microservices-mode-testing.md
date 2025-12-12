# Microservices Mode Testing: Integration and E2E Tests

## Overview

Microservices mode runs each module as a separate process/container, enabling integration and end-to-end testing. This document covers testing strategies, patterns, and best practices for microservices mode.

## Testing Pyramid in Microservices Mode

```
        E2E Tests
       /          \
      /  Full System \
     /________________\
    /                  \
   /  Integration Tests \
  /   (Service-to-Service)\
 /____________________________\
|                            |
|  Contract Tests            |
|  (Service Boundaries)      |
|____________________________|

Speed:     Slow ←→ Fast
Coverage:  High ←→ Low
Isolation: Low ←→ High
```

## Contract Tests

### Definition

Contract tests verify that services honor their contracts (API contracts, message contracts, etc.) without requiring the full system to run.

### Benefits

- **Fast execution**: 1-2 minutes
- **Independent**: Test service boundaries
- **Catch breaking changes**: Detect incompatibilities early
- **Parallel execution**: Run independently

### Example: REST Contract Test (Pact)

```kotlin
@ExtendWith(PactConsumerTestExt::class)
@PactTestFor(providerName = "UserService", port = "8080")
class UserServiceContractTest {
    
    @Pact(consumer = "OrderService")
    fun createUserPact(builder: PactBuilder): RequestResponsePact {
        return builder
            .given("user exists")
            .uponReceiving("a request to get user")
            .path("/api/users/1")
            .method("GET")
            .willRespondWith()
            .status(200)
            .body(mapOf(
                "id" to 1,
                "email" to "user@example.com",
                "name" to "John Doe"
            ))
            .toPact()
    }
    
    @Test
    fun testGetUserContract(mockServer: MockServer) {
        // Arrange
        val client = UserServiceClient(mockServer.getUrl())
        
        // Act
        val user = client.getUser(1)
        
        // Assert
        assertEquals(1, user.id)
        assertEquals("user@example.com", user.email)
    }
}
```

### Example: Kafka Message Contract Test

```kotlin
class UserCreatedEventContractTest {
    
    @Test
    fun testUserCreatedEventSchema() {
        // Arrange
        val event = UserCreatedEvent(
            userId = 1,
            email = "user@example.com",
            timestamp = Instant.now()
        )
        
        // Act
        val json = objectMapper.writeValueAsString(event)
        
        // Assert - Verify schema
        val parsed = objectMapper.readTree(json)
        assertTrue(parsed.has("userId"))
        assertTrue(parsed.has("email"))
        assertTrue(parsed.has("timestamp"))
        assertEquals(1, parsed.get("userId").asInt())
    }
    
    @Test
    fun testUserCreatedEventBackwardCompatibility() {
        // Arrange - Old event format
        val oldJson = """
        {
            "userId": 1,
            "email": "user@example.com"
        }
        """
        
        // Act - Deserialize with new schema
        val event = objectMapper.readValue(oldJson, UserCreatedEvent::class.java)
        
        // Assert - Should handle missing fields gracefully
        assertEquals(1, event.userId)
        assertEquals("user@example.com", event.email)
    }
}
```

### Best Practices

1. **Define clear contracts**

   ```kotlin
   // Document API contract
   /**
    * GET /api/users/{id}
    * 
    * Response:
    * {
    *   "id": number,
    *   "email": string,
    *   "name": string
    * }
    */
   ```

2. **Test both directions**

   ```kotlin
   // Consumer test (OrderService consuming UserService)
   @PactTestFor(providerName = "UserService")
   
   // Provider test (UserService providing to OrderService)
   @Provider("UserService")
   ```

3. **Use Pact Broker for contract sharing**

   ```bash
   # Publish consumer contract
   ./gradlew pactPublish
   
   # Verify provider against contracts
   ./gradlew pactVerify
   ```

## Integration Tests

### Definition

Integration tests verify multiple services working together with real communication (REST, Kafka, etc.).

### Benefits

- **Real communication**: Test actual service-to-service calls
- **Async testing**: Test Kafka-based communication
- **Resilience testing**: Test circuit breakers, retries
- **Comprehensive**: Test full request flow

### Example: REST Integration Test

```kotlin
@SpringBootTest(
    webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT
)
@Testcontainers
class UserOrdersIntegrationTest {
    
    @Container
    static PostgreSQLContainer<?> userDb = 
        PostgreSQLContainer("postgres:16")
    
    @Container
    static PostgreSQLContainer<?> orderDb = 
        PostgreSQLContainer("postgres:16")
    
    @Autowired
    private lateinit var userServiceClient: UserServiceClient
    
    @Autowired
    private lateinit var orderServiceClient: OrderServiceClient
    
    @Test
    fun testCreateUserAndOrder() {
        // Arrange
        val userRequest = CreateUserRequest(
            email = "user@example.com",
            name = "John Doe"
        )
        
        // Act - Create user
        val user = userServiceClient.createUser(userRequest)
        
        // Act - Create order for user
        val orderRequest = CreateOrderRequest(
            userId = user.id,
            items = listOf(OrderItem(productId = 1, quantity = 2))
        )
        val order = orderServiceClient.createOrder(orderRequest)
        
        // Assert
        assertEquals(user.id, order.userId)
        assertEquals(1, order.items.size)
    }
    
    @Test
    fun testUserServiceCircuitBreaker() {
        // Arrange - UserService is down
        userServiceClient.simulateServiceDown()
        
        // Act & Assert - Should fail gracefully
        assertThrows<ServiceUnavailableException> {
            userServiceClient.getUser(1)
        }
    }
}
```

### Example: Kafka Integration Test

```kotlin
@SpringBootTest
@Testcontainers
class UserAuditKafkaIntegrationTest {
    
    @Container
    static KafkaContainer kafka = 
        KafkaContainer(DockerImageName.parse("confluentinc/cp-kafka:7.5.0"))
    
    @Autowired
    private lateinit var userService: UserService
    
    @Autowired
    private lateinit var auditService: AuditService
    
    @Autowired
    private lateinit var kafkaTemplate: KafkaTemplate<String, UserCreatedEvent>
    
    @Test
    fun testUserCreatedEventTriggersAudit() {
        // Arrange
        val event = UserCreatedEvent(
            userId = 1,
            email = "user@example.com",
            timestamp = Instant.now()
        )
        
        // Act - Publish event
        kafkaTemplate.send("user-events", event)
        
        // Assert - Wait for audit service to process
        Thread.sleep(1000)  // Wait for async processing
        val auditLog = auditService.getLog(1)
        assertNotNull(auditLog)
        assertEquals("USER_CREATED", auditLog.eventType)
    }
    
    @Test
    fun testKafkaMessageRetry() {
        // Arrange - AuditService will fail first time
        auditService.simulateFailure(1)
        
        val event = UserCreatedEvent(
            userId = 1,
            email = "user@example.com",
            timestamp = Instant.now()
        )
        
        // Act - Publish event
        kafkaTemplate.send("user-events", event)
        
        // Assert - Should retry and eventually succeed
        Thread.sleep(3000)  // Wait for retries
        val auditLog = auditService.getLog(1)
        assertNotNull(auditLog)
    }
}
```

### Best Practices

1. **Use TestContainers for services**

   ```kotlin
   @Container
   static PostgreSQLContainer<?> postgres = 
       PostgreSQLContainer("postgres:16")
   
   @Container
   static KafkaContainer kafka = 
       KafkaContainer(DockerImageName.parse("confluentinc/cp-kafka:7.5.0"))
   ```

2. **Test async communication**

   ```kotlin
   // Publish event
   kafkaTemplate.send("topic", event)
   
   // Wait for processing
   Thread.sleep(1000)
   
   // Verify side effects
   val result = repository.findById(id)
   assertNotNull(result)
   ```

3. **Test resilience patterns**

   ```kotlin
   @Test
   fun testCircuitBreaker() {
       // Simulate service failure
       service.simulateFailure()
       
       // Should fail gracefully
       assertThrows<ServiceUnavailableException> {
           client.call()
       }
   }
   ```

4. **Use WireMock for HTTP mocking**

   ```kotlin
   @RegisterExtension
   static WireMockExtension wireMock = 
       WireMockExtension.newInstance().build()
   
   @Test
   fun testWithMockedService() {
       wireMock.stubFor(
           get(urlEqualTo("/api/users/1"))
               .willReturn(ok().withBody("""{"id": 1}"""))
       )
   }
   ```

## End-to-End Tests

### Definition

E2E tests verify the entire system working together, typically through the API gateway or UI.

### Benefits

- **Full system testing**: All services working together
- **Real-world scenarios**: Test actual user workflows
- **Comprehensive validation**: Test all layers
- **Regression detection**: Catch breaking changes

### Example: E2E Test

```kotlin
@SpringBootTest(
    webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT
)
@Testcontainers
class UserOrderWorkflowE2ETest {
    
    @Container
    static PostgreSQLContainer<?> postgres = 
        PostgreSQLContainer("postgres:16")
    
    @Container
    static KafkaContainer kafka = 
        KafkaContainer(DockerImageName.parse("confluentinc/cp-kafka:7.5.0"))
    
    @Autowired
    private lateinit var testRestTemplate: TestRestTemplate
    
    @Test
    fun testCompleteUserOrderWorkflow() {
        // Step 1: Create user
        val userRequest = CreateUserRequest(
            email = "user@example.com",
            name = "John Doe"
        )
        val userResponse = testRestTemplate.postForEntity(
            "/api/users",
            userRequest,
            UserResponse::class.java
        )
        assertEquals(HttpStatus.CREATED, userResponse.statusCode)
        val userId = userResponse.body?.id
        
        // Step 2: Get user
        val getResponse = testRestTemplate.getForEntity(
            "/api/users/$userId",
            UserResponse::class.java
        )
        assertEquals(HttpStatus.OK, getResponse.statusCode)
        assertEquals(userRequest.email, getResponse.body?.email)
        
        // Step 3: Create order
        val orderRequest = CreateOrderRequest(
            userId = userId!!,
            items = listOf(OrderItem(productId = 1, quantity = 2))
        )
        val orderResponse = testRestTemplate.postForEntity(
            "/api/orders",
            orderRequest,
            OrderResponse::class.java
        )
        assertEquals(HttpStatus.CREATED, orderResponse.statusCode)
        
        // Step 4: Get order
        val orderId = orderResponse.body?.id
        val getOrderResponse = testRestTemplate.getForEntity(
            "/api/orders/$orderId",
            OrderResponse::class.java
        )
        assertEquals(HttpStatus.OK, getOrderResponse.statusCode)
        assertEquals(userId, getOrderResponse.body?.userId)
        
        // Step 5: Verify audit log
        Thread.sleep(1000)  // Wait for async audit
        val auditResponse = testRestTemplate.getForEntity(
            "/api/audit/users/$userId",
            AuditLogResponse::class.java
        )
        assertEquals(HttpStatus.OK, auditResponse.statusCode)
        assertTrue(auditResponse.body?.events?.isNotEmpty() ?: false)
    }
    
    @Test
    fun testErrorHandlingAcrossServices() {
        // Try to create order for non-existent user
        val orderRequest = CreateOrderRequest(
            userId = 999,
            items = listOf(OrderItem(productId = 1, quantity = 2))
        )
        
        val response = testRestTemplate.postForEntity(
            "/api/orders",
            orderRequest,
            ErrorResponse::class.java
        )
        
        assertEquals(HttpStatus.NOT_FOUND, response.statusCode)
        assertEquals("User not found", response.body?.message)
    }
}
```

### Best Practices

1. **Test complete workflows**

   ```kotlin
   // Create user → Create order → Verify audit
   // Test entire user journey
   ```

2. **Test error scenarios**

   ```kotlin
   @Test
   fun testErrorHandling() {
       // Invalid input
       // Service unavailable
       // Timeout
       // Concurrent requests
   }
   ```

3. **Use realistic data**

   ```kotlin
   // Use actual business scenarios
   // Test with production-like data volumes
   ```

4. **Test performance**

   ```kotlin
   @Test
   fun testPerformanceUnderLoad() {
       // Create 1000 users
       // Measure response time
       // Verify SLA compliance
   }
   ```

## Test Execution

### Run Tests by Type

```bash
# Contract tests
./gradlew contractTest

# Integration tests
./gradlew integrationTest

# E2E tests
./gradlew e2eTest

# All tests
./gradlew test
```

### Run Tests in Docker

```bash
# Start services
docker-compose -f docker-compose.microservices.yml up

# Run tests
./gradlew integrationTest

# Stop services
docker-compose -f docker-compose.microservices.yml down
```

### Parallel Test Execution

```gradle
test {
    maxParallelForks = Runtime.runtime.availableProcessors()
}
```

## Test Data Management

### Database Seeding

```kotlin
@BeforeEach
fun setupTestData() {
    // Create test users
    userRepository.save(User(id = 1, email = "user1@example.com"))
    userRepository.save(User(id = 2, email = "user2@example.com"))
    
    // Create test orders
    orderRepository.save(Order(id = 1, userId = 1))
    orderRepository.save(Order(id = 2, userId = 2))
}

@AfterEach
fun cleanupTestData() {
    orderRepository.deleteAll()
    userRepository.deleteAll()
}
```

### Test Fixtures

```kotlin
object TestFixtures {
    fun createUser(id: Long = 1, email: String = "user@example.com"): User {
        return User(id = id, email = email, name = "Test User")
    }
    
    fun createOrder(id: Long = 1, userId: Long = 1): Order {
        return Order(id = id, userId = userId)
    }
}
```

## Performance Optimization

### 1. Parallel Execution

```gradle
test {
    maxParallelForks = Runtime.runtime.availableProcessors()
}
```

### 2. Test Categorization

```gradle
test {
    useJUnitPlatform {
        includeTags 'fast'
    }
}

integrationTest {
    useJUnitPlatform {
        includeTags 'integration'
    }
}
```

### 3. Reuse Containers

```kotlin
@Testcontainers(disabledWithoutDocker = true)
class SharedContainerTest {
    @Container
    companion object {
        val postgres = PostgreSQLContainer("postgres:16")
    }
}
```

## Key Takeaways

1. **Contract tests verify boundaries** - Fast, independent
2. **Integration tests verify communication** - Test service-to-service
3. **E2E tests verify workflows** - Test complete user journeys
4. **Use Testcontainers** - Real services for realistic testing
5. **Test resilience** - Circuit breakers, retries, timeouts
6. **Parallel execution** - Speed up test suite
7. **Monitor performance** - Track test execution time

## Related Documentation

- [Monolith Mode Testing](monolith-mode-testing.md)
- [Module Boundary Enforcement](module-boundary-enforcement.md)
- [Communication Patterns](communication-patterns-both-modes.md)
- [CI/CD Pipeline Examples](ci-cd-pipeline-examples.md)
