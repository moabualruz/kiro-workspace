# Exception Handler Templates

This directory contains reusable exception handler templates for Spring Boot REST APIs.

## Overview

These templates follow exception handling best practices including:

- **Centralized Error Handling**: Global exception handlers
- **Consistent Error Format**: Standardized error responses
- **HTTP Status Codes**: Appropriate status codes for different errors
- **Error Details**: Helpful error information for debugging
- **Logging**: Proper error logging
- **Security**: No sensitive information in responses

## Templates

- `global-exception-handler.kt` - Global exception handler
- `error-response.kt` - Error response DTOs
- `custom-exceptions.kt` - Custom exception classes

## Exception Handler Pattern

Use `@RestControllerAdvice` for centralized error handling:

```kotlin
@RestControllerAdvice
class GlobalExceptionHandler {
  @ExceptionHandler(ResourceNotFoundException::class)
  fun handleResourceNotFound(e: ResourceNotFoundException): ResponseEntity<ErrorResponse> {
    return ResponseEntity.status(HttpStatus.NOT_FOUND)
      .body(ErrorResponse(code = "NOT_FOUND", message = e.message))
  }
}
```

## HTTP Status Codes

- **400 Bad Request**: Invalid input or validation error
- **401 Unauthorized**: Missing or invalid authentication
- **403 Forbidden**: Insufficient permissions
- **404 Not Found**: Resource not found
- **409 Conflict**: Resource conflict (e.g., duplicate)
- **422 Unprocessable Entity**: Validation error with details
- **429 Too Many Requests**: Rate limit exceeded
- **500 Internal Server Error**: Server error
- **503 Service Unavailable**: Service temporarily unavailable

## Error Response Format

```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Validation failed",
    "details": [
      {
        "field": "email",
        "message": "Invalid email format"
      }
    ]
  },
  "timestamp": "2024-01-15T10:30:00Z",
  "path": "/api/v1/users",
  "traceId": "abc123def456"
}
```

## Custom Exceptions

Define domain-specific exceptions:

```kotlin
sealed class DomainException(message: String) : Exception(message) {
  data class ResourceNotFound(val message: String) : DomainException(message)
  data class ValidationError(val message: String) : DomainException(message)
  data class ConflictError(val message: String) : DomainException(message)
}
```

## Validation Error Handling

Handle validation errors with field details:

```kotlin
@ExceptionHandler(MethodArgumentNotValidException::class)
fun handleValidationError(e: MethodArgumentNotValidException): ResponseEntity<ErrorResponse> {
  val errors = e.bindingResult.fieldErrors.map {
    ErrorDetail(field = it.field, message = it.defaultMessage)
  }
  return ResponseEntity.status(HttpStatus.BAD_REQUEST)
    .body(ErrorResponse(code = "VALIDATION_ERROR", message = "Validation failed", details = errors))
}
```

## Best Practices

### 1. Specific Exception Handlers

Handle specific exceptions before generic ones:

```kotlin
@ExceptionHandler(ResourceNotFoundException::class)
fun handleResourceNotFound(e: ResourceNotFoundException): ResponseEntity<ErrorResponse> { }

@ExceptionHandler(Exception::class)
fun handleGenericException(e: Exception): ResponseEntity<ErrorResponse> { }
```

### 2. Logging

Log errors appropriately:

```kotlin
@ExceptionHandler(Exception::class)
fun handleException(e: Exception): ResponseEntity<ErrorResponse> {
  logger.error("Unexpected error", e)
  return ResponseEntity.status(HttpStatus.INTERNAL_SERVER_ERROR)
    .body(ErrorResponse(code = "INTERNAL_ERROR", message = "An unexpected error occurred"))
}
```

### 3. Security

Don't expose sensitive information:

```kotlin
// ❌ Bad: Exposes stack trace
return ResponseEntity.status(HttpStatus.INTERNAL_SERVER_ERROR)
  .body(ErrorResponse(message = e.stackTraceToString()))

// ✅ Good: Generic message
return ResponseEntity.status(HttpStatus.INTERNAL_SERVER_ERROR)
  .body(ErrorResponse(message = "An unexpected error occurred"))
```

### 4. Correlation IDs

Include correlation IDs for tracing:

```kotlin
val traceId = MDC.get("traceId") ?: UUID.randomUUID().toString()
return ResponseEntity.status(HttpStatus.INTERNAL_SERVER_ERROR)
  .body(ErrorResponse(code = "ERROR", message = "Error occurred", traceId = traceId))
```

## Integration with Spring Boot

See `boilerplates/kotlin-spring-boot-enterprise/` for complete examples of:

- Global exception handler
- Custom exception classes
- Error response formatting
- Validation error handling
- Logging and tracing

## References

- [Spring Exception Handling](https://spring.io/blog/2013/11/01/exception-handling-in-spring-mvc)
- [REST API Error Handling](https://www.rfc-editor.org/rfc/rfc7807)
- [HTTP Status Codes](https://httpwg.org/specs/rfc7231.html#status.codes)
