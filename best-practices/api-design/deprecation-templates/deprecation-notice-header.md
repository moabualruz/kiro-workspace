# HTTP Header Deprecation Notice Template

## Overview

This template shows how to add deprecation notices to HTTP response headers to inform clients that they're using a deprecated API version.

## Standard Deprecation Headers

### Deprecation Header

Indicates that the API is deprecated:

```
Deprecation: true
```

### Sunset Header

Specifies when the API will be removed (RFC 8594):

```
Sunset: Sun, 15 Jun 2025 00:00:00 GMT
```

### Link Header

Provides a link to deprecation information:

```
Link: <https://docs.example.com/migration-v1-to-v2>; rel="deprecation"
```

### Warning Header

Provides a human-readable deprecation message:

```
Warning: 299 - "API v1 is deprecated. Migrate to v2 by 2025-06-15"
```

## Complete Example

### Response Headers

```
HTTP/1.1 200 OK
Content-Type: application/json
Deprecation: true
Sunset: Sun, 15 Jun 2025 00:00:00 GMT
Link: <https://docs.example.com/migration-v1-to-v2>; rel="deprecation"
Warning: 299 - "API v1 is deprecated. Migrate to v2 by 2025-06-15"
X-API-Version: 1
X-API-Warn: "This API version is deprecated and will be removed on 2025-06-15"
```

### Response Body

```json
{
  "id": 1,
  "name": "John Doe",
  "email": "john@example.com"
}
```

## Kotlin/Spring Boot Implementation

### Deprecation Interceptor

```kotlin
@Component
class DeprecationHeaderInterceptor : HandlerInterceptor {
    
    private val deprecatedVersions = mapOf(
        "1" to DeprecationConfig(
            deprecated = true,
            sunsetDate = LocalDate.of(2025, 6, 15),
            migrationUrl = "https://docs.example.com/migration-v1-to-v2",
            message = "API v1 is deprecated. Migrate to v2 by 2025-06-15"
        )
    )
    
    override fun postHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any,
        modelAndView: ModelAndView?
    ) {
        val version = request.getAttribute("apiVersion") as? String ?: return
        val config = deprecatedVersions[version] ?: return
        
        if (config.deprecated) {
            // Add Deprecation header
            response.addHeader("Deprecation", "true")
            
            // Add Sunset header (RFC 8594)
            response.addHeader(
                "Sunset",
                config.sunsetDate.atStartOfDay()
                    .atZone(ZoneId.of("UTC"))
                    .format(DateTimeFormatter.RFC_1123_DATE_TIME)
            )
            
            // Add Link header with migration guide
            response.addHeader(
                "Link",
                "<${config.migrationUrl}>; rel=\"deprecation\""
            )
            
            // Add Warning header (RFC 7234)
            response.addHeader(
                "Warning",
                "299 - \"${config.message}\""
            )
            
            // Add custom headers for additional info
            response.addHeader("X-API-Version", version)
            response.addHeader("X-API-Warn", config.message)
        }
    }
}

data class DeprecationConfig(
    val deprecated: Boolean,
    val sunsetDate: LocalDate,
    val migrationUrl: String,
    val message: String
)
```

### Deprecation Annotation

```kotlin
@Target(AnnotationTarget.FUNCTION, AnnotationTarget.CLASS)
@Retention(AnnotationRetention.RUNTIME)
annotation class Deprecated(
    val version: String,
    val sunsetDate: String, // YYYY-MM-DD
    val migrationUrl: String,
    val message: String = ""
)

@RestController
@RequestMapping("/api/v1/users")
@Deprecated(
    version = "1",
    sunsetDate = "2025-06-15",
    migrationUrl = "https://docs.example.com/migration-v1-to-v2",
    message = "API v1 is deprecated. Migrate to v2 by 2025-06-15"
)
class UserControllerV1 {
    
    @GetMapping
    fun listUsers(): ResponseEntity<List<UserDto>> {
        // Implementation
        return ResponseEntity.ok(emptyList())
    }
}
```

### Deprecation Aspect

```kotlin
@Aspect
@Component
class DeprecationAspect {
    
    @Around("@annotation(deprecated)")
    fun addDeprecationHeaders(
        joinPoint: ProceedingJoinPoint,
        deprecated: Deprecated
    ): Any? {
        val result = joinPoint.proceed()
        
        if (result is ResponseEntity<*>) {
            val headers = result.headers
            
            // Add Deprecation header
            headers.add("Deprecation", "true")
            
            // Add Sunset header
            val sunsetDate = LocalDate.parse(deprecated.sunsetDate)
            headers.add(
                "Sunset",
                sunsetDate.atStartOfDay()
                    .atZone(ZoneId.of("UTC"))
                    .format(DateTimeFormatter.RFC_1123_DATE_TIME)
            )
            
            // Add Link header
            headers.add(
                "Link",
                "<${deprecated.migrationUrl}>; rel=\"deprecation\""
            )
            
            // Add Warning header
            val message = deprecated.message.ifEmpty {
                "API v${deprecated.version} is deprecated. Migrate by ${deprecated.sunsetDate}"
            }
            headers.add("Warning", "299 - \"$message\"")
            
            return ResponseEntity(result.body, headers, result.statusCode)
        }
        
        return result
    }
}
```

### Response Entity Builder

```kotlin
@Service
class DeprecatedResponseBuilder {
    
    fun buildDeprecatedResponse(
        body: Any?,
        version: String,
        sunsetDate: LocalDate,
        migrationUrl: String
    ): ResponseEntity<Any?> {
        val headers = HttpHeaders()
        
        // Add deprecation headers
        headers.add("Deprecation", "true")
        headers.add(
            "Sunset",
            sunsetDate.atStartOfDay()
                .atZone(ZoneId.of("UTC"))
                .format(DateTimeFormatter.RFC_1123_DATE_TIME)
        )
        headers.add(
            "Link",
            "<$migrationUrl>; rel=\"deprecation\""
        )
        headers.add(
            "Warning",
            "299 - \"API v$version is deprecated. Migrate by $sunsetDate\""
        )
        headers.add("X-API-Version", version)
        
        return ResponseEntity(body, headers, HttpStatus.OK)
    }
}

@RestController
@RequestMapping("/api/v1/users")
class UserControllerV1(
    private val responseBuilder: DeprecatedResponseBuilder
) {
    
    @GetMapping("/{id}")
    fun getUser(@PathVariable id: Long): ResponseEntity<Any?> {
        val user = User(id = id, name = "John", email = "john@example.com\")
        
        return responseBuilder.buildDeprecatedResponse(
            body = user,
            version = "1",
            sunsetDate = LocalDate.of(2025, 6, 15),
            migrationUrl = "https://docs.example.com/migration-v1-to-v2"
        )
    }
}
```

## Client-Side Handling

### JavaScript

```javascript
// Check for deprecation headers
fetch('https://api.example.com/api/v1/users')
  .then(response => {
    // Check for deprecation header
    if (response.headers.get('Deprecation') === 'true') {
      const sunsetDate = response.headers.get('Sunset');
      const migrationUrl = response.headers.get('Link');
      
      console.warn(`API is deprecated. Sunset date: ${sunsetDate}`);
      console.warn(`Migration guide: ${migrationUrl}`);
    }
    
    return response.json();
  })
  .then(data => console.log(data));
```

### Python

```python
import requests
from datetime import datetime

response = requests.get('https://api.example.com/api/v1/users')

# Check for deprecation headers
if response.headers.get('Deprecation') == 'true':
    sunset_date = response.headers.get('Sunset')
    migration_url = response.headers.get('Link')
    
    print(f"Warning: API is deprecated. Sunset date: {sunset_date}")
    print(f"Migration guide: {migration_url}")

data = response.json()
```

### Kotlin

```kotlin
val client = HttpClient()
val response = client.get("https://api.example.com/api/v1/users")

// Check for deprecation headers
if (response.headers["Deprecation"] == "true") {
    val sunsetDate = response.headers["Sunset"]
    val migrationUrl = response.headers["Link"]
    
    println("Warning: API is deprecated. Sunset date: $sunsetDate")
    println("Migration guide: $migrationUrl")
}

val data = response.body<List<User>>()
```

## Header Format Reference

### Deprecation Header

```
Deprecation: true
```

**RFC:** Not standardized, but widely used  
**Values:** `true` (deprecated), omitted (not deprecated)

### Sunset Header

```
Sunset: Sun, 15 Jun 2025 00:00:00 GMT
```

**RFC:** RFC 8594  
**Format:** HTTP-date format (RFC 7231)  
**Meaning:** Date when the API will be removed

### Link Header

```
Link: <https://docs.example.com/migration>; rel="deprecation"
```

**RFC:** RFC 8288  
**Relation Types:** `deprecation`, `successor-version`  
**Meaning:** Link to deprecation information

### Warning Header

```
Warning: 299 - "API v1 is deprecated"
```

**RFC:** RFC 7234  
**Code:** 299 (Miscellaneous Persistent Warning)  
**Format:** `<code> - "<message>"`

## Best Practices

1. **Always include Deprecation header** - Make it obvious the API is deprecated
2. **Always include Sunset header** - Tell clients when it will be removed
3. **Include Link header** - Point to migration guide
4. **Include Warning header** - Provide human-readable message
5. **Add custom headers** - Include version and additional info
6. **Log deprecation usage** - Track which clients use deprecated APIs
7. **Monitor adoption** - Track migration progress
8. **Send reminders** - Email clients as sunset date approaches

## Testing

### Test Deprecation Headers

```kotlin
@SpringBootTest
class DeprecationHeaderTest {
    
    @Autowired
    private lateinit var mockMvc: MockMvc
    
    @Test
    fun `v1 endpoint should include deprecation headers`() {
        mockMvc.perform(get("/api/v1/users"))
            .andExpect(status().isOk)
            .andExpect(header().exists("Deprecation"))
            .andExpect(header().string("Deprecation", "true"))
            .andExpect(header().exists("Sunset"))
            .andExpect(header().exists("Link"))
            .andExpect(header().exists("Warning"))
    }
    
    @Test
    fun `v2 endpoint should not include deprecation headers`() {
        mockMvc.perform(get("/api/v2/users"))
            .andExpect(status().isOk)
            .andExpect(header().doesNotExist("Deprecation"))
            .andExpect(header().doesNotExist("Sunset"))
    }
}
```

## Summary

Using HTTP headers to communicate deprecation:

1. ✅ Informs clients automatically
2. ✅ Provides clear timeline
3. ✅ Links to migration resources
4. ✅ Follows HTTP standards
5. ✅ Easy to implement
6. ✅ Minimal performance impact

This approach ensures clients are aware of deprecation even if they don't read documentation.
