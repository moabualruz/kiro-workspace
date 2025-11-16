# Use Case / Command Handler Templates

This directory contains reusable templates for implementing use cases and command handlers following clean architecture principles.

## Overview

These templates follow use case pattern best practices including:

- **Single Responsibility**: Each use case handles one business operation
- **Input/Output Ports**: Clear interfaces for dependencies and results
- **Error Handling**: Proper exception handling and validation
- **Transaction Management**: Proper transaction boundaries
- **Logging**: Comprehensive logging for debugging
- **Metrics**: Performance and business metrics

## Templates

- `generic-use-case.kt` - Generic use case base class
- `create-user-use-case.kt` - Create user use case example
- `update-user-use-case.kt` - Update user use case example

## Use Case Pattern

A use case represents a single business operation:

```kotlin
class CreateUserUseCase(
  private val userRepository: UserRepository,
  private val emailService: EmailService
) {
  fun execute(request: CreateUserRequest): CreateUserResponse {
    // 1. Validate input
    // 2. Check business rules
    // 3. Execute business logic
    // 4. Persist changes
    // 5. Return result
  }
}
```

## Structure

### Input (Request)

```kotlin
data class CreateUserRequest(
  val email: String,
  val firstName: String,
  val lastName: String,
  val password: String
)
```

### Output (Response)

```kotlin
data class CreateUserResponse(
  val userId: String,
  val email: String,
  val createdAt: LocalDateTime
)
```

### Exceptions

```kotlin
sealed class CreateUserException : Exception() {
  data class EmailAlreadyExists(val email: String) : CreateUserException()
  data class InvalidEmail(val email: String) : CreateUserException()
  data class PasswordTooWeak(val message: String) : CreateUserException()
}
```

## Best Practices

### 1. Single Responsibility

Each use case should do one thing:

```kotlin
// ✅ Good: Single responsibility
class CreateUserUseCase { }
class UpdateUserUseCase { }
class DeleteUserUseCase { }

// ❌ Avoid: Multiple responsibilities
class UserUseCase {
  fun create() { }
  fun update() { }
  fun delete() { }
}
```

### 2. Dependency Injection

Inject dependencies through constructor:

```kotlin
class CreateUserUseCase(
  private val userRepository: UserRepository,
  private val emailService: EmailService,
  private val passwordEncoder: PasswordEncoder
) {
  // ...
}
```

### 3. Error Handling

Use domain-specific exceptions:

```kotlin
try {
  execute(request)
} catch (e: CreateUserException.EmailAlreadyExists) {
  // Handle specific error
} catch (e: CreateUserException) {
  // Handle general error
}
```

### 4. Validation

Validate input early:

```kotlin
fun execute(request: CreateUserRequest): CreateUserResponse {
  // Validate input
  require(request.email.isNotBlank()) { "Email is required" }
  require(request.firstName.isNotBlank()) { "First name is required" }
  
  // Continue with business logic
}
```

### 5. Logging

Log important operations:

```kotlin
logger.info("Creating user with email: {}", request.email)
try {
  val user = userRepository.save(newUser)
  logger.info("User created successfully: {}", user.id)
  return CreateUserResponse(user.id, user.email, user.createdAt)
} catch (e: Exception) {
  logger.error("Failed to create user", e)
  throw CreateUserException.CreationFailed(e.message ?: "Unknown error")
}
```

## Integration with Spring Boot

See `boilerplates/kotlin-spring-boot-enterprise/` for complete examples of:

- Use case implementation
- Error handling
- Transaction management
- Dependency injection
- Logging and metrics

## References

- [Clean Architecture](https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html)
- [Use Cases](https://en.wikipedia.org/wiki/Use_case)
- [Domain-Driven Design](https://www.domainlanguage.com/ddd/)
