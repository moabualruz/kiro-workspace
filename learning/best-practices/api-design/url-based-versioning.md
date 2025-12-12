# URL-Based API Versioning

## Overview

URL-based versioning (also called URI path versioning) includes the API version directly in the URL path. This is the most visible and widely adopted versioning strategy for public APIs.

## URL Versioning Formats

### Format 1: Version Prefix

```
GET /api/v1/users
GET /api/v2/users
GET /api/v3/users
```

**Pros**: Simple, clear, widely recognized
**Cons**: URL becomes longer with each version

### Format 2: Version Subdomain

```
GET https://v1.api.example.com/users
GET https://v2.api.example.com/users
```

**Pros**: Clean URLs, easy to manage separate deployments
**Cons**: Requires DNS/infrastructure setup, more complex caching

### Format 3: Version in Path Segment

```
GET /api/users/v1
GET /api/users/v2
```

**Pros**: Flexible placement
**Cons**: Less conventional, harder to discover

### Format 4: Full Semantic Version

```
GET /api/v2.1.3/users
GET /api/v2.1.2/users
```

**Pros**: Explicit version tracking
**Cons**: Verbose, difficult to manage many patch versions

## Best Practices

### 1. Use MAJOR Version Only in URL

Include only the MAJOR version in the URL path:

```
✓ GET /api/v2/users
✗ GET /api/v2.1.3/users
```

**Rationale**: MINOR and PATCH versions should be backward-compatible, so clients don't need to change URLs for these updates.

### 2. Maintain Multiple Versions Simultaneously

Support at least 2 MAJOR versions:

```
Current:  /api/v2/users (active development)
Previous: /api/v1/users (maintenance mode)
```

### 3. Clear Version Naming

Use consistent naming conventions:

```
✓ /api/v1, /api/v2, /api/v3
✗ /api/version1, /api/latest, /api/stable
```

### 4. Document Version Support Timeline

Clearly communicate when versions will be sunset:

```
v2 - Current (Support until 2027-01-15)
v1 - Deprecated (Support until 2025-06-15)
v0 - Sunset (Removed 2024-01-15)
```

### 5. Provide Version Discovery

Help clients discover available versions:

```
GET /api/versions
{
  "versions": [
    {
      "version": "v2",
      "status": "current",
      "releaseDate": "2024-06-01",
      "sunsetDate": "2027-06-01",
      "baseUrl": "/api/v2"
    },
    {
      "version": "v1",
      "status": "deprecated",
      "releaseDate": "2023-01-01",
      "sunsetDate": "2025-06-01",
      "baseUrl": "/api/v1"
    }
  ]
}
```

### 6. Consistent Resource Paths

Keep resource paths consistent across versions:

```
✓ /api/v1/users and /api/v2/users (same resource path)
✗ /api/v1/users and /api/v2/people (different resource names)
```

### 7. Version-Specific Documentation

Maintain separate documentation for each version:

```
/docs/api/v1/
/docs/api/v2/
/docs/api/v3/
```

## Kotlin/Spring Boot Implementation

### Basic Version Routing

```kotlin
@RestController
@RequestMapping("/api/v{version}")
class VersionedUserController(
    private val userService: UserService
) {
    @GetMapping("/users")
    fun listUsers(
        @PathVariable version: String,
        @RequestParam(defaultValue = "0") page: Int,
        @RequestParam(defaultValue = "20") size: Int
    ): ResponseEntity<Any> {
        return when (version) {
            "1" -> ResponseEntity.ok(userService.listUsersV1(page, size))
            "2" -> ResponseEntity.ok(userService.listUsersV2(page, size))
            "3" -> ResponseEntity.ok(userService.listUsersV3(page, size))
            else -> ResponseEntity.status(HttpStatus.NOT_FOUND)
                .body(mapOf("error" to "API version $version not found"))
        }
    }
    
    @GetMapping("/users/{id}")
    fun getUser(
        @PathVariable version: String,
        @PathVariable id: Long
    ): ResponseEntity<Any> {
        return when (version) {
            "1" -> ResponseEntity.ok(userService.getUserV1(id))
            "2" -> ResponseEntity.ok(userService.getUserV2(id))
            "3" -> ResponseEntity.ok(userService.getUserV3(id))
            else -> ResponseEntity.status(HttpStatus.NOT_FOUND).build()
        }
    }
}
```

### Version-Specific Controllers

```kotlin
// V1 Controller - Legacy format
@RestController
@RequestMapping("/api/v1/users")
class UserControllerV1(private val userService: UserService) {
    
    @GetMapping
    fun listUsers(): ResponseEntity<List<UserDtoV1>> {
        return ResponseEntity.ok(userService.listUsersV1())
    }
    
    @GetMapping("/{id}")
    fun getUser(@PathVariable id: Long): ResponseEntity<UserDtoV1> {
        return ResponseEntity.ok(userService.getUserV1(id))
    }
}

// V2 Controller - Enhanced format
@RestController
@RequestMapping("/api/v2/users")
class UserControllerV2(private val userService: UserService) {
    
    @GetMapping
    fun listUsers(
        @RequestParam(defaultValue = "0") page: Int,
        @RequestParam(defaultValue = "20") size: Int
    ): ResponseEntity<PagedResponse<UserDtoV2>> {
        return ResponseEntity.ok(userService.listUsersV2(page, size))
    }
    
    @GetMapping("/{id}")
    fun getUser(@PathVariable id: Long): ResponseEntity<UserDtoV2> {
        return ResponseEntity.ok(userService.getUserV2(id))
    }
}

// V3 Controller - Latest format with additional features
@RestController
@RequestMapping("/api/v3/users")
class UserControllerV3(private val userService: UserService) {
    
    @GetMapping
    fun listUsers(
        @RequestParam(defaultValue = "0") page: Int,
        @RequestParam(defaultValue = "20") size: Int,
        @RequestParam(required = false) filter: String?
    ): ResponseEntity<PagedResponse<UserDtoV3>> {
        return ResponseEntity.ok(userService.listUsersV3(page, size, filter))
    }
    
    @GetMapping("/{id}")
    fun getUser(@PathVariable id: Long): ResponseEntity<UserDtoV3> {
        return ResponseEntity.ok(userService.getUserV3(id))
    }
}
```

### Version-Specific DTOs

```kotlin
// V1 DTO - Minimal fields
data class UserDtoV1(
    val id: Long,
    val name: String,
    val email: String
)

// V2 DTO - Added fields
data class UserDtoV2(
    val id: Long,
    val name: String,
    val email: String,
    val phoneNumber: String?,
    val createdAt: LocalDateTime
)

// V3 DTO - Enhanced with metadata
data class UserDtoV3(
    val id: Long,
    val name: String,
    val email: String,
    val phoneNumber: String?,
    val createdAt: LocalDateTime,
    val updatedAt: LocalDateTime,
    val status: String,
    val roles: List<String>,
    val metadata: Map<String, Any>?
)
```

### Version Adapter Pattern

```kotlin
@Service
class UserVersionAdapter(
    private val userRepository: UserRepository
) {
    fun getUserV1(id: Long): UserDtoV1 {
        val user = userRepository.findById(id)
        return UserDtoV1(
            id = user.id,
            name = user.name,
            email = user.email
        )
    }
    
    fun getUserV2(id: Long): UserDtoV2 {
        val user = userRepository.findById(id)
        return UserDtoV2(
            id = user.id,
            name = user.name,
            email = user.email,
            phoneNumber = user.phoneNumber,
            createdAt = user.createdAt
        )
    }
    
    fun getUserV3(id: Long): UserDtoV3 {
        val user = userRepository.findById(id)
        return UserDtoV3(
            id = user.id,
            name = user.name,
            email = user.email,
            phoneNumber = user.phoneNumber,
            createdAt = user.createdAt,
            updatedAt = user.updatedAt,
            status = user.status,
            roles = user.roles.map { it.name },
            metadata = user.metadata
        )
    }
}
```

### Version Discovery Endpoint

```kotlin
@RestController
@RequestMapping("/api")
class ApiVersionController {
    
    @GetMapping("/versions")
    fun getVersions(): ResponseEntity<VersionsResponse> {
        return ResponseEntity.ok(
            VersionsResponse(
                versions = listOf(
                    VersionInfo(
                        version = "v3",
                        status = "current",
                        releaseDate = LocalDate.of(2025, 1, 15),
                        sunsetDate = LocalDate.of(2027, 1, 15),
                        baseUrl = "/api/v3",
                        features = listOf("filtering", "pagination", "metadata")
                    ),
                    VersionInfo(
                        version = "v2",
                        status = "deprecated",
                        releaseDate = LocalDate.of(2024, 6, 1),
                        sunsetDate = LocalDate.of(2025, 6, 1),
                        baseUrl = "/api/v2",
                        features = listOf("pagination")
                    ),
                    VersionInfo(
                        version = "v1",
                        status = "sunset",
                        releaseDate = LocalDate.of(2023, 1, 1),
                        sunsetDate = LocalDate.of(2024, 1, 1),
                        baseUrl = "/api/v1",
                        features = listOf()
                    )
                )
            )
        )
    }
}

data class VersionsResponse(
    val versions: List<VersionInfo>
)

data class VersionInfo(
    val version: String,
    val status: String, // current, deprecated, sunset
    val releaseDate: LocalDate,
    val sunsetDate: LocalDate,
    val baseUrl: String,
    val features: List<String>
)
```

### Interceptor for Version Validation

```kotlin
@Component
class ApiVersionInterceptor : HandlerInterceptor {
    
    private val supportedVersions = setOf("1", "2", "3")
    
    override fun preHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any
    ): Boolean {
        val requestUri = request.requestURI
        
        // Extract version from URL
        val versionMatch = Regex("/api/v(\\d+)/").find(requestUri)
        if (versionMatch != null) {
            val version = versionMatch.groupValues[1]
            
            if (version !in supportedVersions) {
                response.status = HttpServletResponse.SC_NOT_FOUND
                response.contentType = "application/json"
                response.writer.write(
                    """{"error":"API version v$version not supported"}"""
                )
                return false
            }
            
            // Add version info to request attributes
            request.setAttribute("apiVersion", version)
        }
        
        return true
    }
}
```

## Migration Path Example

### From v1 to v2

```kotlin
// Step 1: Release v2 alongside v1
// Both endpoints available:
// GET /api/v1/users
// GET /api/v2/users

// Step 2: Announce deprecation of v1
// Add deprecation headers to v1 responses
response.addHeader("Deprecation", "true")
response.addHeader("Sunset", "Sun, 15 Jun 2025 00:00:00 GMT")

// Step 3: Provide migration guide
// Document differences and migration steps

// Step 4: Monitor v1 usage
// Track when clients have migrated

// Step 5: Sunset v1
// Remove v1 endpoints after sunset date
```

## Advantages

1. **Visibility**: Version is immediately visible in the URL
2. **Caching**: Easy to cache different versions separately
3. **Routing**: Simple to route requests to version-specific handlers
4. **Discovery**: Easy for clients to discover available versions
5. **Documentation**: Simple to maintain separate docs per version
6. **Monitoring**: Easy to track usage per version

## Disadvantages

1. **URL Proliferation**: Multiple versions create many endpoints
2. **Maintenance**: Must maintain code for multiple versions
3. **Complexity**: Version-specific logic can become complex
4. **Testing**: Need to test all version combinations

## Summary

URL-based versioning is the most straightforward and widely adopted approach for API versioning. By including only the MAJOR version in the URL and maintaining multiple versions simultaneously, you provide a clear, discoverable API that clients can easily understand and migrate through.
