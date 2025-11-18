# Monolith Mode Testing: Unit and Component Tests

## Overview

Monolith mode is ideal for unit and component testing because all modules run in a single JVM process. This document covers testing strategies, patterns, and best practices for monolith mode.

## Testing Pyramid in Monolith Mode

```
        E2E Tests (Microservices Mode)
       /                              \
      /  Integration Tests             \
     /   (Monolith Mode)                \
    /____________________________         \
   /                            \         \
  /  Component Tests             \        \
 /   (Monolith Mode)              \       \
/_________________________________ \      \
|                                   |      |
|  Unit Tests (Monolith Mode)       |      |
|___________________________________|______|

Speed:     Fast ←→ Slow
Coverage:  Low ←→ High
Isolation: High ←→ Low
```

## Unit Tests

### Definition

Unit tests verify a single class or method in isolation, with all dependencies mocked.

### Benefits in Monolith Mode

- **Fast execution**: <1ms per test
- **No startup overhead**: No Spring context needed
- **Easy to write**: Simple mocking with Mockito
- **Deterministic**: No external dependencies

### Example: Unit Test

```kotlin
class UserServiceUnitTest {
    
    private lateinit var userRepository: UserRepository
    private lateinit var emailService: EmailService
    private lateinit var userService: UserService
    
    @Before
    fun setup() {
        userRepository = mock()
        emailService = mock()
        userService = UserService(userRepository, emailService)
    }
    
    @Test
    fun testCreateUserWithValidData() {
        // Arrange
        val request = CreateUserRequest(
            email = "user@example.com",
            name = "John Doe"
        )
        val user = User(
            id = 1,
            email = request.email,
            name = request.name
        )
        whenever(userRepository.save(any())).thenReturn(user)
        
        // Act
        val result = userService.create(request)
        
        // Assert
        assertEquals(user.id, result.id)
        verify(userRepository).save(any())
        verify(emailService).sendWelcomeEmail(user.email)
    }
    
    @Test
    fun testCreateUserWithInvalidEmail() {
        // Arrange
        val request = CreateUserRequest(
            email = "invalid-email",
            name = "John Doe"
        )
        
        // Act & Assert
        assertThrows<InvalidEmailException> {
            userService.create(request)
        }
        verify(userRepository, never()).save(any())
    }
}
```

### Best Practices

1. **Test one thing per test**

   ```kotlin
   // Good
   @Test
   fun testCreateUserWithValidData() { }
   
   @Test
   fun testCreateUserWithInvalidEmail() { }
   
   // Bad
   @Test
   fun testCreateUser() {
       // Tests multiple scenarios
   }
   ```

2. **Use descriptive test names**

   ```kotlin
   // Good
   fun testCreateUserWithValidDataReturnsUserWithId() { }
   
   // Bad
   fun testCreate() { }
   ```

3. **Follow AAA pattern** (Arrange, Act, Assert)

   ```kotlin
   @Test
   fun testCreateUser() {
       // Arrange - setup test data
       val request = CreateUserRequest(...)
       
       // Act - execute the code
       val result = userService.create(request)
       
       // Assert - verify results
       assertEquals(expected, result)
   }
   ```

4. **Mock external dependencies**

   ```kotlin
   // Mock repository
   whenever(userRepository.save(any())).thenReturn(user)
   
   // Mock email service
   whenever(emailService.sendWelcomeEmail(any())).thenReturn(true)
   ```

## Component Tests

### Definition

Component tests verify a module or component with its real dependencies, but in isolation from other modules.

### Benefits in Monolith Mode

- **Real dependencies**: Use real database, real services
- **Fast execution**: 100-500ms per test
- **Spring context**: Load only necessary beans
- **Integration testing**: Test module boundaries

### Example: Component Test

```kotlin
@SpringBootTest(
    classes = [UserModule::class],
    webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT
)
@Testcontainers
class UserModuleComponentTest {
    
    @Container
    static PostgreSQLContainer<?> postgres = 
        PostgreSQLContainer("postgres:16")
    
    @Autowired
    private lateinit var userService: UserService
    
    @Autowired
    private lateinit var userRepository: UserRepository
    
    @Autowired
    private lateinit var testRestTemplate: TestRestTemplate
    
    @Test
    fun testCreateUserEndpoint() {
        // Arrange
        val request = CreateUserRequest(
            email = "user@example.com",
            name = "John Doe"
        )
        
        // Act
        val response = testRestTemplate.postForEntity(
            "/api/users",
            request,
            UserResponse::class.java
        )
        
        // Assert
        assertEquals(HttpStatus.CREATED, response.statusCode)
        assertEquals(request.email, response.body?.email)
        
        // Verify in database
        val saved = userRepository.findByEmail(request.email)
        assertNotNull(saved)
    }
    
    @Test
    fun testCreateUserWithDuplicateEmail() {
        // Arrange
        val request = CreateUserRequest(
            email = "user@example.com",
            name = "John Doe"
        )
        userService.create(request)
        
        // Act & Assert
        assertThrows<DuplicateEmailException> {
            userService.create(request)
        }
    }
}
```

### Best Practices

1. **Use Testcontainers for databases**

   ```kotlin
   @Testcontainers
   class UserModuleComponentTest {
       @Container
       static PostgreSQLContainer<?> postgres = 
           PostgreSQLContainer("postgres:16")
   }
   ```

2. **Load only necessary beans**

   ```kotlin
   @SpringBootTest(
       classes = [UserModule::class],  // Only load UserModule
       webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT
   )
   ```

3. **Use TestRestTemplate for HTTP testing**

   ```kotlin
   @Autowired
   private lateinit var testRestTemplate: TestRestTemplate
   
   val response = testRestTemplate.postForEntity(
       "/api/users",
       request,
       UserResponse::class.java
   )
   ```

4. **Test module boundaries**

   ```kotlin
   @Test
   fun testUserModuleCannotAccessOrdersModule() {
       // Verify UserModule doesn't depend on OrdersModule
       // Use ArchUnit to enforce this
   }
   ```

## Integration Tests in Monolith Mode

### Definition

Integration tests verify multiple modules working together in a single JVM process.

### Benefits in Monolith Mode

- **Full system testing**: All modules in single process
- **Fast execution**: 2-3 minutes for full suite
- **Real communication**: Spring Events between modules
- **No network overhead**: In-process communication

### Example: Integration Test

```kotlin
@SpringBootTest(
    webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT
)
@Testcontainers
class UserOrdersIntegrationTest {
    
    @Container
    static PostgreSQLContainer<?> postgres = 
        PostgreSQLContainer("postgres:16")
    
    @Autowired
    private lateinit var testRestTemplate: TestRestTemplate
    
    @Autowired
    private lateinit var userRepository: UserRepository
    
    @Autowired
    private lateinit var orderRepository: OrderRepository
    
    @Autowired
    private lateinit var applicationEventPublisher: ApplicationEventPublisher
    
    @Test
    fun testUserCreationTriggersOrderModuleInitialization() {
        // Arrange
        val userRequest = CreateUserRequest(
            email = "user@example.com",
            name = "John Doe"
        )
        
        // Act - Create user (triggers event)
        val userResponse = testRestTemplate.postForEntity(
            "/api/users",
            userRequest,
            UserResponse::class.java
        )
        
        // Assert - User created
        assertEquals(HttpStatus.CREATED, userResponse.statusCode)
        val user = userRepository.findByEmail(userRequest.email)
        assertNotNull(user)
        
        // Assert - Order module received event
        // (e.g., created default cart or order)
        val orders = orderRepository.findByUserId(user!!.id)
        assertNotNull(orders)
    }
    
    @Test
    fun testEventDrivenCommunicationBetweenModules() {
        // Arrange
        val user = userRepository.save(User(
            email = "user@example.com",
            name = "John Doe"
        ))
        
        // Act - Publish event
        val event = UserCreatedEvent(
            userId = user.id,
            email = user.email,
            timestamp = Instant.now()
        )
        applicationEventPublisher.publishEvent(event)
        
        // Assert - Other modules received event
        // (Verify side effects in other modules)
    }
}
```

### Best Practices

1. **Test module interactions**

   ```kotlin
   @Test
   fun testUserCreationTriggersAuditLogging() {
       // Create user in UserModule
       // Verify AuditModule received event
   }
   ```

2. **Use ApplicationEventPublisher for events**

   ```kotlin
   @Autowired
   private lateinit var applicationEventPublisher: ApplicationEventPublisher
   
   applicationEventPublisher.publishEvent(event)
   ```

3. **Verify side effects across modules**

   ```kotlin
   @Test
   fun testUserCreationSideEffects() {
       // Create user
       userService.create(request)
       
       // Verify audit log created
       val auditLog = auditRepository.findByUserId(user.id)
       assertNotNull(auditLog)
       
       // Verify notification sent
       val notification = notificationRepository.findByUserId(user.id)
       assertNotNull(notification)
   }
   ```

## Test Configuration

### Monolith Mode Test Profile

```yaml
# application-test.yml
spring:
  datasource:
    url: jdbc:postgresql://localhost:5432/test_db
    username: test
    password: test
  jpa:
    hibernate:
      ddl-auto: create-drop
  kafka:
    bootstrap-servers: localhost:9092
  redis:
    host: localhost
    port: 6379

# Disable external services
app:
  email:
    enabled: false
  sms:
    enabled: false
  external-api:
    enabled: false
```

### Test Containers Configuration

```kotlin
@TestConfiguration
class TestContainersConfiguration {
    
    @Bean
    @Primary
    fun postgresContainer(): PostgreSQLContainer<*> {
        return PostgreSQLContainer("postgres:16")
            .withDatabaseName("test_db")
            .withUsername("test")
            .withPassword("test")
    }
    
    @Bean
    @Primary
    fun kafkaContainer(): KafkaContainer {
        return KafkaContainer(DockerImageName.parse("confluentinc/cp-kafka:7.5.0"))
    }
    
    @Bean
    @Primary
    fun redisContainer(): GenericContainer<*> {
        return GenericContainer(DockerImageName.parse("redis:7"))
            .withExposedPorts(6379)
    }
}
```

## Test Execution

### Run All Tests

```bash
# Run all tests in monolith mode
./gradlew test

# Run specific test class
./gradlew test --tests UserServiceUnitTest

# Run specific test method
./gradlew test --tests UserServiceUnitTest.testCreateUser
```

### Run Tests by Type

```bash
# Unit tests only
./gradlew test -Dtest.type=unit

# Component tests only
./gradlew test -Dtest.type=component

# Integration tests only
./gradlew test -Dtest.type=integration
```

### Test Coverage

```bash
# Generate coverage report
./gradlew test jacocoTestReport

# View coverage report
open build/reports/jacoco/test/html/index.html
```

## Performance Optimization

### 1. Parallel Test Execution

```gradle
test {
    maxParallelForks = Runtime.runtime.availableProcessors()
}
```

### 2. Test Caching

```gradle
test {
    outputs.cacheIf { true }
}
```

### 3. Reuse Test Containers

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

1. **Unit tests are fastest** - Use for rapid feedback
2. **Component tests verify modules** - Test module boundaries
3. **Integration tests verify interactions** - Test module communication
4. **Use Testcontainers** - Real databases for realistic testing
5. **Test in monolith mode** - Fast execution, simple debugging
6. **Parallel execution** - Speed up test suite
7. **Monitor coverage** - Aim for 70-80% coverage

## Related Documentation

- [Microservices Mode Testing](microservices-mode-testing.md)
- [Module Boundary Enforcement](module-boundary-enforcement.md)
- [CI/CD Pipeline Examples](ci-cd-pipeline-examples.md)
