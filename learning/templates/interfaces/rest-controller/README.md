# REST API Controller Templates

This directory contains reusable Spring Boot REST controller templates with OpenAPI 3.1 annotations.

## Overview

These templates follow REST best practices including:

- **OpenAPI 3.1 Documentation**: Comprehensive API documentation with Springdoc
- **Error Handling**: Standardized error responses with proper HTTP status codes
- **Validation**: Input validation with Bean Validation annotations
- **Pagination**: Cursor-based and offset-based pagination support
- **Multi-Tenancy**: Tenant context propagation and validation
- **Security**: JWT authentication and authorization checks

## Templates

- `user-controller.kt` - User management endpoints
- `product-controller.kt` - Product management endpoints
- `generic-crud-controller.kt` - Generic CRUD operations template

## Usage

1. Copy the relevant template to your project
2. Replace `{{PACKAGE_NAME}}` with your package
3. Replace `{{ENTITY_NAME}}` with your entity class
4. Implement the service layer methods
5. Add proper error handling and validation

## OpenAPI Annotations

### Controller-Level Annotations

```kotlin
@RestController
@RequestMapping("/api/v1/users")
@Tag(
  name = "Users",
  description = "User management endpoints"
)
class UserController {
  // ...
}
```

### Method-Level Annotations

```kotlin
@GetMapping("/{id}")
@Operation(
  summary = "Get user by ID",
  description = "Retrieve a user by their unique identifier"
)
@ApiResponse(
  responseCode = "200",
  description = "User found",
  content = [Content(mediaType = "application/json", schema = Schema(implementation = UserResponse::class))]
)
@ApiResponse(
  responseCode = "404",
  description = "User not found"
)
fun getUser(@PathVariable id: String): ResponseEntity<UserResponse> {
  // ...
}
```

## HTTP Status Codes

- **200 OK**: Successful GET, PUT, PATCH
- **201 Created**: Successful POST
- **204 No Content**: Successful DELETE
- **400 Bad Request**: Invalid input
- **401 Unauthorized**: Missing or invalid authentication
- **403 Forbidden**: Insufficient permissions
- **404 Not Found**: Resource not found
- **409 Conflict**: Resource conflict (e.g., duplicate)
- **422 Unprocessable Entity**: Validation error
- **500 Internal Server Error**: Server error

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
  "path": "/api/v1/users"
}
```

## Pagination

### Offset-Based Pagination

```kotlin
@GetMapping
fun listUsers(
  @RequestParam(defaultValue = "0") page: Int,
  @RequestParam(defaultValue = "20") size: Int
): ResponseEntity<Page<UserResponse>> {
  // ...
}
```

### Cursor-Based Pagination

```kotlin
@GetMapping
fun listUsers(
  @RequestParam(required = false) cursor: String?,
  @RequestParam(defaultValue = "20") limit: Int
): ResponseEntity<CursorPage<UserResponse>> {
  // ...
}
```

## Multi-Tenancy

Controllers automatically validate tenant context:

```kotlin
@GetMapping("/{id}")
fun getUser(
  @PathVariable id: String,
  @RequestHeader("X-Tenant-ID") tenantId: String
): ResponseEntity<UserResponse> {
  // Tenant context is validated by interceptor
  // Service layer enforces tenant isolation
}
```

## Integration with Spring Boot

See `boilerplates/kotlin-spring-boot-enterprise/` for complete examples of:

- Controller implementation
- Error handling
- Validation
- Multi-tenant context propagation
- OpenAPI documentation generation

## References

- [Spring REST Documentation](https://spring.io/guides/gs/rest-service/)
- [Springdoc OpenAPI](https://springdoc.org/)
- [OpenAPI 3.1 Specification](https://spec.openapis.org/oas/v3.1.0)
- [REST API Best Practices](https://best-practices/api-design/README.md)
