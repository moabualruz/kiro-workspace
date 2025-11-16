# Backward Compatibility Guidelines

## Overview

Backward compatibility ensures that existing API clients continue to work when you release new versions. By following these guidelines, you can add features and fix bugs without breaking existing integrations.

## What is a Breaking Change?

A breaking change is any modification that requires clients to update their code to continue using the API.

### Examples of Breaking Changes

**Removing Fields**
```json
// v1 Response
{ "id": 1, "name": "John", "email": "john@example.com" }

// v2 Response (BREAKING - email removed)
{ "id": 1, "name": "John" }
```

**Changing Field Types**
```json
// v1 Response
{ "id": 1, "age": 30 }

// v2 Response (BREAKING - age is now string)
{ "id": 1, "age": "30" }
```

**Changing Required Parameters**
```
// v1 Request
GET /api/users?page=1

// v2 Request (BREAKING - sort is now required)
GET /api/users?page=1&sort=name
```

**Removing Endpoints**
```
// v1 Endpoint
GET /api/users/{id}

// v2 (BREAKING - endpoint removed)
// No equivalent endpoint
```

**Changing HTTP Status Codes**
```
// v1 Response
GET /api/users/999
404 Not Found

// v2 Response (BREAKING - different status)
GET /api/users/999
410 Gone
```

**Changing Error Response Format**
```json
// v1 Error
{ "error": "User not found" }

// v2 Error (BREAKING - different format)
{ "message": "User not found", "code": "NOT_FOUND" }
```

## What is NOT a Breaking Change?

### Adding Optional Fields

```json
// v1 Response
{ "id": 1, "name": "John", "email": "john@example.com" }

// v2 Response (OK - new optional field)
{ "id": 1, "name": "John", "email": "john@example.com", "phone": null }
```

### Adding New Endpoints

```
// v1 Endpoints
GET /api/users
GET /api/users/{id}

// v2 Endpoints (OK - new endpoint)
GET /api/users
GET /api/users/{id}
GET /api/users/{id}/orders  // NEW
```

### Adding Optional Query Parameters

```
// v1 Request
GET /api/users?page=1

// v2 Request (OK - new optional parameter)
GET /api/users?page=1&sort=name  // sort is optional
```

### Adding New HTTP Methods

```
// v1 Methods
GET /api/users/{id}

// v2 Methods (OK - new method)
GET /api/users/{id}
PATCH /api/users/{id}  // NEW
```

### Adding New Error Codes

```json
// v1 Errors
{ "code": "INVALID_EMAIL" }

// v2 Errors (OK - new error code)
{ "code": "INVALID_EMAIL" }
{ "code": "EMAIL_ALREADY_EXISTS" }  // NEW
```

## Backward Compatibility Strategies

### Strategy 1: Additive Changes Only

Only add new fields, endpoints, and parameters. Never remove or change existing ones.

```kotlin
// v1 Response
data class UserV1(
    val id: Long,
    val name: String,
    val email: String
)

// v2 Response (OK - added fields)
data class UserV2(
    val id: Long,
    val name: String,
    val email: String,
    val phone: String? = null,  // NEW
    val createdAt: LocalDateTime? = null  // NEW
)
```

### Strategy 2: Deprecation Before Removal

Mark fields/endpoints as deprecated before removing them.

```kotlin
@Deprecated(
    message = "Use 'phone' instead",
    replaceWith = ReplaceWith("phone")
)
val phoneNumber: String? = null

// Later, in v2:
// Remove phoneNumber, keep phone
```

### Strategy 3: Versioned Response Objects

Maintain separate response objects for each version.

```kotlin
// v1 Response
data class UserResponseV1(
    val id: Long,
    val name: String,
    val email: String
)

// v2 Response
data class UserResponseV2(
    val id: Long,
    val name: String,
    val email: String,
    val phone: String?,
    val createdAt: LocalDateTime
)

// v3 Response
data class UserResponseV3(
    val id: Long,
    val name: String,
    val email: String,
    val phone: String?,
    val createdAt: LocalDateTime,
    val updatedAt: LocalDateTime,
    val status: String
)
```

### Strategy 4: Adapter Pattern

Use adapters to convert between versions.

```kotlin
@Service
class UserAdapter {
    
    fun toV1(user: User): UserResponseV1 {
        return UserResponseV1(
            id = user.id,
            name = user.name,
            email = user.email
        )
    }
    
    fun toV2(user: User): UserResponseV2 {
        return UserResponseV2(
            id = user.id,
            name = user.name,
            email = user.email,
            phone = user.phone,
            createdAt = user.createdAt
        )
    }
    
    fun toV3(user: User): UserResponseV3 {
        return UserResponseV3(
            id = user.id,
            name = user.name,
            email = user.email,
            phone = user.phone,
            createdAt = user.createdAt,
            updatedAt = user.updatedAt,
            status = user.status
        )
    }
}
```

## Kotlin/Spring Boot Implementation

### Backward Compatibility Validator

```kotlin
@Component
class BackwardCompatibilityValidator {
    
    fun validateResponseChange(
        oldResponse: Map<String, Any?>,
        newResponse: Map<String, Any?>
    ): ValidationResult {
        val issues = mutableListOf<CompatibilityIssue>()
        
        // Check for removed fields
        for ((key, value) in oldResponse) {
            if (key !in newResponse) {
                issues.add(
                    CompatibilityIssue(
                        type = IssueType.REMOVED_FIELD,
                        field = key,
                        severity = Severity.BREAKING
                    )
                )
            }
        }
        
        // Check for type changes
        for ((key, oldValue) in oldResponse) {
            val newValue = newResponse[key]
            if (newValue != null && oldValue != null) {
                if (oldValue::class != newValue::class) {
                    issues.add(
                        CompatibilityIssue(
                            type = IssueType.TYPE_CHANGE,
                            field = key,
                            oldType = oldValue::class.simpleName,
                            newType = newValue::class.simpleName,
                            severity = Severity.BREAKING
                        )
                    )
                }
            }
        }
        
        return ValidationResult(
            isCompatible = issues.none { it.severity == Severity.BREAKING },
            issues = issues
        )
    }
}

enum class IssueType {
    REMOVED_FIELD,
    TYPE_CHANGE,
    REQUIRED_PARAMETER_ADDED,
    ENDPOINT_REMOVED,
    STATUS_CODE_CHANGED
}

enum class Severity {
    BREAKING,
    WARNING,
    INFO
}

data class CompatibilityIssue(
    val type: IssueType,
    val field: String? = null,
    val oldType: String? = null,
    val newType: String? = null,
    val severity: Severity
)

data class ValidationResult(
    val isCompatible: Boolean,
    val issues: List<CompatibilityIssue>
)
```

### Graceful Field Handling

```kotlin
@RestController
@RequestMapping("/api/users")
class UserController(
    private val userService: UserService
) {
    
    @GetMapping("/{id}")
    fun getUser(
        @PathVariable id: Long,
        @RequestHeader(value = "Accept-Version", defaultValue = "1") version: String
    ): ResponseEntity<Any> {
        val user = userService.getUser(id)
        
        return when (version) {
            "1" -> ResponseEntity.ok(UserResponseV1(
                id = user.id,
                name = user.name,
                email = user.email
            ))
            "2" -> ResponseEntity.ok(UserResponseV2(
                id = user.id,
                name = user.name,
                email = user.email,
                phone = user.phone,
                createdAt = user.createdAt
            ))
            else -> ResponseEntity.ok(UserResponseV3(
                id = user.id,
                name = user.name,
                email = user.email,
                phone = user.phone,
                createdAt = user.createdAt,
                updatedAt = user.updatedAt,
                status = user.status
            ))
        }
    }
}
```

### Optional Parameter Handling

```kotlin
@RestController
@RequestMapping("/api/users")
class UserListController(
    private val userService: UserService
) {
    
    @GetMapping
    fun listUsers(
        @RequestParam(defaultValue = "0") page: Int,
        @RequestParam(defaultValue = "20") size: Int,
        @RequestParam(required = false) sort: String? = null,  // Optional in v2+
        @RequestParam(required = false) filter: String? = null  // Optional in v3+
    ): ResponseEntity<PagedResponse<UserResponse>> {
        val users = when {
            filter != null -> userService.listUsersWithFilter(page, size, filter)
            sort != null -> userService.listUsersSorted(page, size, sort)
            else -> userService.listUsers(page, size)
        }
        
        return ResponseEntity.ok(users)
    }
}
```

### Null-Safe Field Access

```kotlin
data class UserResponse(
    val id: Long,
    val name: String,
    val email: String,
    val phone: String? = null,  // Optional, defaults to null
    val createdAt: LocalDateTime? = null,  // Optional
    val updatedAt: LocalDateTime? = null,  // Optional
    val status: String? = null  // Optional
) {
    companion object {
        fun fromEntity(user: User, includeTimestamps: Boolean = false): UserResponse {
            return UserResponse(
                id = user.id,
                name = user.name,
                email = user.email,
                phone = user.phone,
                createdAt = if (includeTimestamps) user.createdAt else null,
                updatedAt = if (includeTimestamps) user.updatedAt else null,
                status = user.status
            )
        }
    }
}
```

### Enum Extension for Backward Compatibility

```kotlin
enum class UserStatus {
    ACTIVE,
    INACTIVE,
    SUSPENDED;
    
    companion object {
        fun fromLegacy(legacyStatus: String): UserStatus {
            return when (legacyStatus.uppercase()) {
                "ENABLED" -> ACTIVE
                "DISABLED" -> INACTIVE
                "BLOCKED" -> SUSPENDED
                else -> ACTIVE
            }
        }
    }
}
```

## Testing Backward Compatibility

### Unit Test Example

```kotlin
@SpringBootTest
class BackwardCompatibilityTest {
    
    @Autowired
    private lateinit var userController: UserController
    
    @Test
    fun `v1 response should not have new fields`() {
        val response = userController.getUser(1L, "1")
        val body = response.body as UserResponseV1
        
        // v1 should only have these fields
        assertThat(body).hasFieldsOrProperties("id", "name", "email")
    }
    
    @Test
    fun `v2 response should have new fields`() {
        val response = userController.getUser(1L, "2")
        val body = response.body as UserResponseV2
        
        // v2 should have additional fields
        assertThat(body).hasFieldsOrProperties("id", "name", "email", "phone", "createdAt")
    }
    
    @Test
    fun `optional parameters should not break v1 clients`() {
        // v1 clients don't send sort parameter
        val response = userController.listUsers(
            page = 0,
            size = 20,
            sort = null,
            filter = null
        )
        
        assertThat(response.statusCode).isEqualTo(HttpStatus.OK)
    }
}
```

## Best Practices

1. **Plan for Evolution**: Design APIs with future changes in mind
2. **Use Optional Fields**: Make new fields optional with sensible defaults
3. **Avoid Removing Fields**: Deprecate before removing
4. **Version Your Responses**: Maintain separate response objects per version
5. **Test Compatibility**: Automated tests for backward compatibility
6. **Document Changes**: Clearly document what changed between versions
7. **Support Multiple Versions**: Run at least 2 versions simultaneously
8. **Monitor Usage**: Track which clients use which versions
9. **Communicate Changes**: Notify clients of upcoming changes
10. **Provide Migration Path**: Clear upgrade path for clients

## Common Mistakes to Avoid

1. **Removing fields without deprecation**
   - ✗ Remove field in v2
   - ✓ Deprecate in v1, remove in v2

2. **Changing field types**
   - ✗ Change `age: Int` to `age: String`
   - ✓ Add new field `ageString`, keep `age`

3. **Making optional parameters required**
   - ✗ Add required parameter in v2
   - ✓ Add optional parameter, make required in v3

4. **Changing HTTP status codes**
   - ✗ Return 410 instead of 404
   - ✓ Keep same status codes, add new ones if needed

5. **Not supporting multiple versions**
   - ✗ Only support latest version
   - ✓ Support at least 2 versions

## Summary

Backward compatibility is essential for maintaining trust with API consumers. By following these guidelines and strategies, you can evolve your API while ensuring existing clients continue to work without modification. Always plan for change, test thoroughly, and communicate clearly with your users.
