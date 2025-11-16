# DTO and Mapper Templates

This directory contains reusable templates for Data Transfer Objects (DTOs) and MapStruct mappers.

## Overview

These templates follow DTO pattern best practices including:

- **Separation of Concerns**: DTOs separate API contracts from domain models
- **Validation**: Input validation at API boundary
- **Mapping**: Automated mapping with MapStruct
- **Immutability**: DTOs are immutable data containers
- **Documentation**: Clear field descriptions

## Templates

- `user-dto.kt` - User DTOs (request, response, update)
- `user-mapper.kt` - MapStruct mapper for User entity

## DTO Pattern

DTOs serve as contracts between layers:

```
API Request → DTO → Validation → Use Case → Domain Model
Domain Model → DTO → Serialization → API Response
```

## DTO Types

### Request DTO

Used for incoming API requests:

```kotlin
data class CreateUserRequest(
  val email: String,
  val firstName: String,
  val lastName: String,
  val password: String
)
```

### Response DTO

Used for outgoing API responses:

```kotlin
data class UserResponse(
  val id: String,
  val email: String,
  val firstName: String,
  val lastName: String,
  val createdAt: LocalDateTime
)
```

### Update DTO

Used for partial updates:

```kotlin
data class UpdateUserRequest(
  val firstName: String? = null,
  val lastName: String? = null,
  val email: String? = null
)
```

## MapStruct Mapper

Automated mapping between DTOs and entities:

```kotlin
@Mapper(componentModel = "spring")
interface UserMapper {
  fun toDto(user: User): UserResponse
  fun toEntity(dto: CreateUserRequest): User
  fun updateEntity(dto: UpdateUserRequest, @MappingTarget entity: User)
}
```

## Validation

Validate DTOs at API boundary:

```kotlin
@PostMapping
fun createUser(@Valid @RequestBody request: CreateUserRequest): ResponseEntity<UserResponse> {
  // Request is automatically validated by Spring
  // If validation fails, 400 Bad Request is returned
}
```

## Best Practices

### 1. Immutability

Use data classes for immutability:

```kotlin
// ✅ Good: Immutable
data class UserResponse(
  val id: String,
  val email: String
)

// ❌ Avoid: Mutable
class UserResponse {
  var id: String = ""
  var email: String = ""
}
```

### 2. Validation Annotations

Use Bean Validation annotations:

```kotlin
data class CreateUserRequest(
  @field:Email
  val email: String,

  @field:NotBlank
  @field:Size(min = 2, max = 50)
  val firstName: String,

  @field:NotBlank
  @field:Size(min = 8)
  val password: String
)
```

### 3. Mapping Configuration

Configure MapStruct for complex mappings:

```kotlin
@Mapper(componentModel = "spring")
interface UserMapper {
  @Mapping(source = "passwordHash", target = "password", ignore = true)
  @Mapping(source = "createdAt", target = "createdAt", dateFormat = "yyyy-MM-dd'T'HH:mm:ss")
  fun toDto(user: User): UserResponse
}
```

### 4. Nested DTOs

Use nested DTOs for complex structures:

```kotlin
data class OrderResponse(
  val id: String,
  val user: UserResponse,
  val items: List<OrderItemResponse>
)

data class OrderItemResponse(
  val id: String,
  val product: ProductResponse,
  val quantity: Int
)
```

## Integration with Spring Boot

See `boilerplates/kotlin-spring-boot-enterprise/` for complete examples of:

- DTO definition
- MapStruct mapper configuration
- Validation setup
- Error handling for validation failures

## Dependencies

Add to `build.gradle.kts`:

```kotlin
dependencies {
  // MapStruct
  implementation("org.mapstruct:mapstruct:1.5.5.Final")
  kapt("org.mapstruct:mapstruct-processor:1.5.5.Final")

  // Bean Validation
  implementation("jakarta.validation:jakarta.validation-api")
  implementation("org.hibernate.validator:hibernate-validator")
}
```

## References

- [MapStruct Documentation](https://mapstruct.org/)
- [Bean Validation](https://beanvalidation.org/)
- [DTO Pattern](https://martinfowler.com/eaaCatalog/dataTransferObject.html)
