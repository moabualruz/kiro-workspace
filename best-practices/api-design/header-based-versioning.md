# Header-Based API Versioning

## Overview

Header-based versioning specifies the API version in HTTP headers rather than in the URL path. This approach keeps URLs clean while providing flexibility in version management. Common headers include `Accept-Version`, `API-Version`, or custom headers.

## Header Versioning Formats

### Format 1: Accept-Version Header

```
GET /api/users
Accept-Version: 2.1.0
```

**Pros**: Follows HTTP standards, clean URLs
**Cons**: Version not visible in URL, requires documentation

### Format 2: Custom API-Version Header

```
GET /api/users
API-Version: 2
```

**Pros**: Explicit, clear intent
**Cons**: Non-standard header, requires client awareness

### Format 3: Accept Header with Media Type

```
GET /api/users
Accept: application/vnd.myapi.v2+json
```

**Pros**: Follows REST principles, granular control
**Cons**: Complex to implement, difficult for clients

### Format 4: X-API-Version Header

```
GET /api/users
X-API-Version: 2
```

**Pros**: Clear, widely recognized pattern
**Cons**: X- prefix is deprecated in HTTP standards

## Best Practices

### 1. Choose a Standard Header

Use one of these in order of preference:

1. `Accept-Version` (most standard)
2. `API-Version` (explicit)
3. `Accept` with media type (REST-compliant)

```
✓ Accept-Version: 2.1.0
✓ API-Version: 2
✗ X-API-Version: 2 (deprecated X- prefix)
```

### 2. Provide Default Version

Always specify a default version when header is missing:

```kotlin
val version = request.getHeader("Accept-Version") ?: "1"
```

**Rationale**: Ensures backward compatibility for clients that don't send version headers.

### 3. Document Version Header Requirements

Clearly document which header to use:

```markdown
## API Versioning

All requests should include the `Accept-Version` header:

```

GET /api/users
Accept-Version: 2.1.0

```

If no version is specified, the default version (v1) will be used.
```

### 4. Return Version in Response Headers

Echo the version back in response headers:

```
HTTP/1.1 200 OK
Accept-Version: 2.1.0
API-Version: 2.1.0
Content-Type: application/json
```

### 5. Validate Version Format

Validate that the version header matches expected format:

```kotlin
val versionRegex = Regex("""^\d+(\.\d+)?(\.\d+)?$""")
if (!versionRegex.matches(version)) {
    throw InvalidVersionException("Invalid version format: $version")
}
```

### 6. Support Version Ranges

Allow clients to request version ranges:

```
Accept-Version: 2.x    # Any v2.x version
Accept-Version: 2.1.x  # Any v2.1.x version
Accept-Version: >=2.0  # v2.0 or higher
```

### 7. Provide Version Negotiation

Implement content negotiation for versions:

```kotlin
// Client requests v5, but only v1-v3 are available
// Server responds with v3 and indicates in header
Accept-Version: 5
API-Version: 3 (closest available)
```

## Kotlin/Spring Boot Implementation

### Version Extraction Interceptor

```kotlin
@Component
class ApiVersionInterceptor : HandlerInterceptor {
    
    companion object {
        const val VERSION_HEADER = "Accept-Version"
        const val DEFAULT_VERSION = "1"
        const val VERSION_ATTRIBUTE = "apiVersion"
    }
    
    override fun preHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any
    ): Boolean {
        val version = request.getHeader(VERSION_HEADER) ?: DEFAULT_VERSION
        
        // Validate version format
        if (!isValidVersion(version)) {
            response.status = HttpServletResponse.SC_BAD_REQUEST
            response.contentType = "application/json"
            response.writer.write(
                """{"error":"Invalid version format: $version"}"""
            )
            return false
        }
        
        // Store version in request attributes
        request.setAttribute(VERSION_ATTRIBUTE, version)
        
        return true
    }
    
    override fun postHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any,
        modelAndView: ModelAndView?
    ) {
        // Add version to response headers
        val version = request.getAttribute(VERSION_ATTRIBUTE) as? String
        if (version != null) {
            response.addHeader("Accept-Version", version)
            response.addHeader("API-Version", version)
        }
    }
    
    private fun isValidVersion(version: String): Boolean {
        val regex = Regex("""^\d+(\.\d+)?(\.\d+)?$""")
        return regex.matches(version)
    }
}
```

### Version-Aware Controller

```kotlin
@RestController
@RequestMapping("/api/users")
class UserController(
    private val userService: UserService,
    private val versionResolver: VersionResolver
) {
    
    @GetMapping
    fun listUsers(
        request: HttpServletRequest,
        @RequestParam(defaultValue = "0") page: Int,
        @RequestParam(defaultValue = "20") size: Int
    ): ResponseEntity<Any> {
        val version = versionResolver.getVersion(request)
        
        return when {
            version.major >= 3 -> {
                ResponseEntity.ok(userService.listUsersV3(page, size))
            }
            version.major >= 2 -> {
                ResponseEntity.ok(userService.listUsersV2(page, size))
            }
            else -> {
                ResponseEntity.ok(userService.listUsersV1())
            }
        }
    }
    
    @GetMapping("/{id}")
    fun getUser(
        request: HttpServletRequest,
        @PathVariable id: Long
    ): ResponseEntity<Any> {
        val version = versionResolver.getVersion(request)
        
        return when {
            version.major >= 3 -> {
                ResponseEntity.ok(userService.getUserV3(id))
            }
            version.major >= 2 -> {
                ResponseEntity.ok(userService.getUserV2(id))
            }
            else -> {
                ResponseEntity.ok(userService.getUserV1(id))
            }
        }
    }
}
```

### Version Resolver

```kotlin
@Component
class VersionResolver {
    
    companion object {
        const val VERSION_HEADER = "Accept-Version"
        const val DEFAULT_VERSION = "1.0.0"
        const val VERSION_ATTRIBUTE = "apiVersion"
    }
    
    fun getVersion(request: HttpServletRequest): ApiVersion {
        val versionString = request.getAttribute(VERSION_ATTRIBUTE) as? String
            ?: request.getHeader(VERSION_HEADER)
            ?: DEFAULT_VERSION
        
        return ApiVersion.parse(versionString)
    }
    
    fun getVersionOrDefault(request: HttpServletRequest, default: String): ApiVersion {
        return try {
            getVersion(request)
        } catch (e: Exception) {
            ApiVersion.parse(default)
        }
    }
}

data class ApiVersion(
    val major: Int,
    val minor: Int = 0,
    val patch: Int = 0
) {
    companion object {
        fun parse(version: String): ApiVersion {
            val parts = version.split(".")
            return ApiVersion(
                major = parts.getOrNull(0)?.toIntOrNull() ?: 1,
                minor = parts.getOrNull(1)?.toIntOrNull() ?: 0,
                patch = parts.getOrNull(2)?.toIntOrNull() ?: 0
            )
        }
    }
    
    override fun toString(): String = "$major.$minor.$patch"
}
```

### Version-Specific Response Mapping

```kotlin
@Service
class UserService(
    private val userRepository: UserRepository,
    private val versionResolver: VersionResolver
) {
    
    fun listUsersV1(): List<UserDtoV1> {
        return userRepository.findAll().map { user ->
            UserDtoV1(
                id = user.id,
                name = user.name,
                email = user.email
            )
        }
    }
    
    fun listUsersV2(page: Int, size: Int): PagedResponse<UserDtoV2> {
        val pageable = PageRequest.of(page, size)
        val users = userRepository.findAll(pageable)
        
        return PagedResponse(
            content = users.content.map { user ->
                UserDtoV2(
                    id = user.id,
                    name = user.name,
                    email = user.email,
                    phoneNumber = user.phoneNumber,
                    createdAt = user.createdAt
                )
            },
            page = page,
            size = size,
            total = users.totalElements
        )
    }
    
    fun listUsersV3(page: Int, size: Int): PagedResponse<UserDtoV3> {
        val pageable = PageRequest.of(page, size)
        val users = userRepository.findAll(pageable)
        
        return PagedResponse(
            content = users.content.map { user ->
                UserDtoV3(
                    id = user.id,
                    name = user.name,
                    email = user.email,
                    phoneNumber = user.phoneNumber,
                    createdAt = user.createdAt,
                    updatedAt = user.updatedAt,
                    status = user.status,
                    roles = user.roles.map { it.name }
                )
            },
            page = page,
            size = size,
            total = users.totalElements
        )
    }
}
```

### Version Negotiation

```kotlin
@Component
class VersionNegotiator {
    
    private val supportedVersions = listOf(
        ApiVersion(3, 0, 0),
        ApiVersion(2, 1, 0),
        ApiVersion(2, 0, 0),
        ApiVersion(1, 0, 0)
    )
    
    fun negotiate(requestedVersion: ApiVersion): ApiVersion {
        // Find exact match
        supportedVersions.find { it.major == requestedVersion.major }?.let {
            return it
        }
        
        // Find closest lower version
        return supportedVersions
            .filter { it.major <= requestedVersion.major }
            .maxByOrNull { it.major }
            ?: supportedVersions.last() // Fallback to oldest
    }
    
    fun isSupported(version: ApiVersion): Boolean {
        return supportedVersions.any { it.major == version.major }
    }
}
```

### Exception Handler for Version Errors

```kotlin
@RestControllerAdvice
class VersionExceptionHandler {
    
    @ExceptionHandler(InvalidVersionException::class)
    fun handleInvalidVersion(
        ex: InvalidVersionException,
        request: HttpServletRequest
    ): ResponseEntity<ErrorResponse> {
        return ResponseEntity
            .status(HttpStatus.BAD_REQUEST)
            .body(
                ErrorResponse(
                    error = "Invalid API Version",
                    message = ex.message,
                    supportedVersions = listOf("1", "2", "3")
                )
            )
    }
    
    @ExceptionHandler(UnsupportedVersionException::class)
    fun handleUnsupportedVersion(
        ex: UnsupportedVersionException,
        request: HttpServletRequest
    ): ResponseEntity<ErrorResponse> {
        return ResponseEntity
            .status(HttpStatus.NOT_FOUND)
            .body(
                ErrorResponse(
                    error = "Unsupported API Version",
                    message = ex.message,
                    supportedVersions = listOf("1", "2", "3")
                )
            )
    }
}

data class ErrorResponse(
    val error: String,
    val message: String?,
    val supportedVersions: List<String>
)

class InvalidVersionException(message: String) : RuntimeException(message)
class UnsupportedVersionException(message: String) : RuntimeException(message)
```

## Client Usage Examples

### Using Accept-Version Header

```kotlin
// Kotlin HTTP Client
val client = HttpClient()
val response = client.get("https://api.example.com/users") {
    header("Accept-Version", "2.1.0")
}

// Spring RestTemplate
val headers = HttpHeaders()
headers.set("Accept-Version", "2.1.0")
val entity = HttpEntity<String>(headers)
val response = restTemplate.exchange(
    "https://api.example.com/users",
    HttpMethod.GET,
    entity,
    String::class.java
)

// Spring WebClient
val response = webClient
    .get()
    .uri("/api/users")
    .header("Accept-Version", "2.1.0")
    .retrieve()
    .bodyToMono(String::class.java)
```

## Advantages

1. **Clean URLs**: No version clutter in URL paths
2. **Flexibility**: Easy to change versioning strategy
3. **Standards-Based**: Follows HTTP header conventions
4. **Granular Control**: Can version individual resources
5. **Caching**: Can use standard HTTP caching mechanisms

## Disadvantages

1. **Visibility**: Version not visible in URL
2. **Discovery**: Harder for clients to discover versions
3. **Complexity**: Requires more sophisticated routing logic
4. **Testing**: Harder to test different versions manually
5. **Documentation**: Version not obvious in API documentation

## Comparison with URL-Based Versioning

| Aspect | Header-Based | URL-Based |
|--------|-------------|----------|
| URL Clarity | Clean | Verbose |
| Discoverability | Lower | Higher |
| Caching | Standard | Easy |
| Implementation | Complex | Simple |
| Client Awareness | Lower | Higher |
| Best For | Enterprise APIs | Public APIs |

## Summary

Header-based versioning provides a clean, flexible approach to API versioning that keeps URLs simple while maintaining backward compatibility. It's particularly useful for enterprise APIs where clients are more sophisticated and can handle header-based versioning. However, it requires clear documentation and client awareness to be effective.
