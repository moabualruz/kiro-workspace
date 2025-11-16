# Validation Templates

This directory contains reusable validation templates using Bean Validation and custom validators.

## Overview

These templates follow validation best practices including:

- **Bean Validation Annotations**: Standard JSR-380 annotations
- **Custom Validators**: Domain-specific validation logic
- **Composition**: Combining multiple validators
- **Error Messages**: Clear, actionable error messages
- **Localization**: Support for multiple languages

## Templates

- `validation-annotations.kt` - Custom validation annotations
- `custom-validators.kt` - Custom validator implementations
- `validation-config.kt` - Validation configuration

## Bean Validation Annotations

### Standard Annotations

```kotlin
data class CreateUserRequest(
  @field:Email
  val email: String,

  @field:NotBlank
  @field:Size(min = 2, max = 50)
  val firstName: String,

  @field:NotNull
  @field:Min(18)
  @field:Max(120)
  val age: Int,

  @field:Pattern(regexp = "^\\+?[1-9]\\d{1,14}$")
  val phone: String
)
```

### Common Annotations

- `@NotNull` - Value must not be null
- `@NotBlank` - String must not be blank
- `@NotEmpty` - Collection must not be empty
- `@Email` - Valid email format
- `@Size(min, max)` - String/collection size
- `@Min(value)` - Numeric minimum
- `@Max(value)` - Numeric maximum
- `@Pattern(regexp)` - Regex pattern match
- `@Positive` - Positive number
- `@Negative` - Negative number
- `@Past` - Date in the past
- `@Future` - Date in the future

## Custom Validators

### Custom Annotation

```kotlin
@Target(AnnotationTarget.FIELD)
@Retention(AnnotationRetention.RUNTIME)
@Constraint(validatedBy = [StrongPasswordValidator::class])
annotation class StrongPassword(
  val message: String = "Password must be strong",
  val groups: Array<KClass<*>> = [],
  val payload: Array<KClass<out Payload>> = []
)
```

### Custom Validator Implementation

```kotlin
class StrongPasswordValidator : ConstraintValidator<StrongPassword, String> {
  override fun isValid(value: String?, context: ConstraintValidatorContext): Boolean {
    if (value == null) return true
    return value.length >= 12
      && value.any { it.isUpperCase() }
      && value.any { it.isLowerCase() }
      && value.any { it.isDigit() }
      && value.any { !it.isLetterOrDigit() }
  }
}
```

## Validation in Controllers

### Automatic Validation

```kotlin
@PostMapping
fun createUser(@Valid @RequestBody request: CreateUserRequest): ResponseEntity<UserResponse> {
  // Spring automatically validates the request
  // If validation fails, 400 Bad Request is returned with error details
}
```

### Manual Validation

```kotlin
@PostMapping
fun createUser(@RequestBody request: CreateUserRequest): ResponseEntity<UserResponse> {
  val violations = validator.validate(request)
  if (violations.isNotEmpty()) {
    val errors = violations.map { it.message }
    return ResponseEntity.badRequest().body(ErrorResponse(errors))
  }
  // Continue with business logic
}
```

## Error Response Format

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Validation failed",
    "details": [
      {
        "field": "email",
        "message": "must be a valid email address"
      },
      {
        "field": "password",
        "message": "Password must be strong"
      }
    ]
  },
  "timestamp": "2024-01-15T10:30:00Z",
  "path": "/api/v1/users"
}
```

## Validation Groups

Use groups for conditional validation:

```kotlin
interface CreateGroup
interface UpdateGroup

data class UserRequest(
  @field:NotBlank(groups = [CreateGroup::class])
  val id: String,

  @field:Email(groups = [CreateGroup::class, UpdateGroup::class])
  val email: String
)

// Validate only for creation
validator.validate(request, CreateGroup::class.java)

// Validate only for update
validator.validate(request, UpdateGroup::class.java)
```

## Cascading Validation

Validate nested objects:

```kotlin
data class OrderRequest(
  @field:Valid
  val user: UserRequest,

  @field:Valid
  val items: List<OrderItemRequest>
)
```

## Integration with Spring Boot

See `boilerplates/kotlin-spring-boot-enterprise/` for complete examples of:

- Custom validators
- Validation configuration
- Error handling
- Localized error messages

## Dependencies

Add to `build.gradle.kts`:

```kotlin
dependencies {
  // Bean Validation
  implementation("jakarta.validation:jakarta.validation-api")
  implementation("org.hibernate.validator:hibernate-validator")
}
```

## References

- [Bean Validation Specification](https://beanvalidation.org/)
- [Hibernate Validator](https://hibernate.org/validator/)
- [Spring Validation](https://spring.io/guides/gs/validating-form-input/)
