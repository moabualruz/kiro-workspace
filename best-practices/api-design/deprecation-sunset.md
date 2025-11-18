# API Deprecation and Sunset Policies

## Overview

API deprecation is the process of phasing out an API version or endpoint that is no longer recommended for use. A well-planned deprecation strategy ensures that clients have adequate time to migrate while minimizing disruption to their services.

## Deprecation Lifecycle

### Phase 1: Announcement (Month 1-2)

**Goal**: Inform users about the deprecation decision

- Publish deprecation notice on blog, email, and developer portal
- Include clear timeline and migration path
- Explain reasons for deprecation
- Provide migration guide and examples
- Announce in API documentation

**Actions**:

- Add deprecation headers to API responses
- Update API documentation
- Send email to active API users
- Post on developer blog

### Phase 2: Migration (Month 3-12)

**Goal**: Support users in migrating to new version

- Maintain both old and new versions
- Provide migration guides and examples
- Offer technical support for migration
- Monitor migration progress
- Extend timeline if needed

**Actions**:

- Maintain full functionality in deprecated version
- Provide migration assistance
- Track usage metrics
- Communicate progress milestones

### Phase 3: Sunset (Month 12+)

**Goal**: Gradually reduce support for deprecated version

- Reduce support level
- Increase communication frequency
- Prepare for removal
- Monitor remaining users

**Actions**:

- Reduce support response times
- Increase deprecation warnings
- Send final migration reminders
- Prepare removal plan

### Phase 4: Removal (Month 18+)

**Goal**: Remove deprecated endpoints

- Remove endpoints from production
- Maintain documentation for reference
- Provide removal notice
- Archive old documentation

**Actions**:

- Remove endpoints
- Return 410 Gone for removed endpoints
- Archive documentation
- Communicate removal completion

## Deprecation Timeline Example

```
2025-01-15: Announce deprecation of v1
            Support until: 2025-06-15
            Sunset date: 2025-06-01

2025-02-15: Release migration guide
            Provide code examples
            Offer migration support

2025-04-15: Milestone check
            Report migration progress
            Extend timeline if needed

2025-06-01: Sunset date
            Reduce support level
            Increase warning frequency

2025-06-15: Final removal date
            Remove endpoints
            Return 410 Gone
```

## HTTP Headers for Deprecation

### Deprecation Header

Indicates that an API is deprecated:

```
HTTP/1.1 200 OK
Deprecation: true
Content-Type: application/json
```

### Sunset Header

Specifies when the API will be removed:

```
HTTP/1.1 200 OK
Sunset: Sun, 15 Jun 2025 00:00:00 GMT
Content-Type: application/json
```

### Link Header

Provides link to migration guide:

```
HTTP/1.1 200 OK
Link: <https://docs.example.com/migration-v1-to-v2>; rel="deprecation"
Content-Type: application/json
```

### Combined Example

```
HTTP/1.1 200 OK
Deprecation: true
Sunset: Sun, 15 Jun 2025 00:00:00 GMT
Link: <https://docs.example.com/migration-v1-to-v2>; rel="deprecation"
Warning: 299 - "API v1 is deprecated. Migrate to v2 by 2025-06-15"
Content-Type: application/json
```

## Kotlin/Spring Boot Implementation

### Deprecation Interceptor

```kotlin
@Component
class DeprecationInterceptor : HandlerInterceptor {
    
    private val deprecatedVersions = mapOf(
        "1" to DeprecationInfo(
            deprecated = true,
            sunsetDate = LocalDate.of(2025, 6, 15),
            migrationUrl = "https://docs.example.com/migration-v1-to-v2"
        )
    )
    
    override fun postHandle(
        request: HttpServletRequest,
        response: HttpServletResponse,
        handler: Any,
        modelAndView: ModelAndView?
    ) {
        val version = request.getAttribute("apiVersion") as? String ?: return
        val deprecationInfo = deprecatedVersions[version] ?: return
        
        if (deprecationInfo.deprecated) {
            // Add deprecation headers
            response.addHeader("Deprecation", "true")
            response.addHeader(
                "Sunset",
                deprecationInfo.sunsetDate.atStartOfDay()
                    .atZone(ZoneId.of("UTC"))
                    .format(DateTimeFormatter.RFC_1123_DATE_TIME)
            )
            response.addHeader(
                "Link",
                "<${deprecationInfo.migrationUrl}>; rel=\"deprecation\""
            )
            response.addHeader(
                "Warning",
                "299 - \"API v$version is deprecated. Migrate to v2 by ${deprecationInfo.sunsetDate}\""
            )
        }
    }
}

data class DeprecationInfo(
    val deprecated: Boolean,
    val sunsetDate: LocalDate,
    val migrationUrl: String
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
    val reason: String = ""
)

@RestController
@RequestMapping("/api/v1/users")
@Deprecated(
    version = "1",
    sunsetDate = "2025-06-15",
    migrationUrl = "https://docs.example.com/migration-v1-to-v2",
    reason = "Use v2 API for enhanced features and better performance"
)
class UserControllerV1 {
    // ...
}
```

### Deprecation Aspect

```kotlin
@Aspect
@Component
class DeprecationAspect {
    
    @Around("@annotation(deprecated)")
    fun handleDeprecation(
        joinPoint: ProceedingJoinPoint,
        deprecated: Deprecated
    ): Any? {
        val response = joinPoint.proceed()
        
        // Add deprecation info to response
        if (response is ResponseEntity<*>) {
            val headers = response.headers
            headers.add("Deprecation", "true")
            headers.add(
                "Sunset",
                LocalDate.parse(deprecated.sunsetDate)
                    .atStartOfDay()
                    .atZone(ZoneId.of("UTC"))
                    .format(DateTimeFormatter.RFC_1123_DATE_TIME)
            )
            headers.add(
                "Link",
                "<${deprecated.migrationUrl}>; rel=\"deprecation\""
            )
            
            return ResponseEntity(response.body, headers, response.statusCode)
        }
        
        return response
    }
}
```

### Deprecation Service

```kotlin
@Service
class DeprecationService {
    
    private val deprecationPolicies = mapOf(
        "1" to DeprecationPolicy(
            version = "1",
            status = DeprecationStatus.DEPRECATED,
            announcedDate = LocalDate.of(2025, 1, 15),
            sunsetDate = LocalDate.of(2025, 6, 15),
            removalDate = LocalDate.of(2025, 6, 30),
            migrationUrl = "https://docs.example.com/migration-v1-to-v2",
            reason = "Use v2 API for enhanced features"
        ),
        "2" to DeprecationPolicy(
            version = "2",
            status = DeprecationStatus.CURRENT,
            announcedDate = LocalDate.of(2024, 6, 1),
            sunsetDate = null,
            removalDate = null,
            migrationUrl = null,
            reason = null
        )
    )
    
    fun getDeprecationInfo(version: String): DeprecationPolicy? {
        return deprecationPolicies[version]
    }
    
    fun isDeprecated(version: String): Boolean {
        return deprecationPolicies[version]?.status == DeprecationStatus.DEPRECATED
    }
    
    fun isSunset(version: String): Boolean {
        return deprecationPolicies[version]?.status == DeprecationStatus.SUNSET
    }
    
    fun getDaysUntilSunset(version: String): Long? {
        val policy = deprecationPolicies[version] ?: return null
        val sunsetDate = policy.sunsetDate ?: return null
        return ChronoUnit.DAYS.between(LocalDate.now(), sunsetDate)
    }
    
    fun getAllDeprecationPolicies(): List<DeprecationPolicy> {
        return deprecationPolicies.values.toList()
    }
}

enum class DeprecationStatus {
    CURRENT,
    DEPRECATED,
    SUNSET,
    REMOVED
}

data class DeprecationPolicy(
    val version: String,
    val status: DeprecationStatus,
    val announcedDate: LocalDate,
    val sunsetDate: LocalDate?,
    val removalDate: LocalDate?,
    val migrationUrl: String?,
    val reason: String?
)
```

### Deprecation Endpoint

```kotlin
@RestController
@RequestMapping("/api")
class DeprecationController(
    private val deprecationService: DeprecationService
) {
    
    @GetMapping("/deprecation-policy")
    fun getDeprecationPolicy(): ResponseEntity<List<DeprecationPolicyDto>> {
        return ResponseEntity.ok(
            deprecationService.getAllDeprecationPolicies().map { policy ->
                DeprecationPolicyDto(
                    version = policy.version,
                    status = policy.status.name,
                    announcedDate = policy.announcedDate,
                    sunsetDate = policy.sunsetDate,
                    removalDate = policy.removalDate,
                    migrationUrl = policy.migrationUrl,
                    reason = policy.reason,
                    daysUntilSunset = deprecationService.getDaysUntilSunset(policy.version)
                )
            }
        )
    }
    
    @GetMapping("/deprecation-policy/{version}")
    fun getVersionDeprecationPolicy(
        @PathVariable version: String
    ): ResponseEntity<DeprecationPolicyDto> {
        val policy = deprecationService.getDeprecationInfo(version)
            ?: return ResponseEntity.notFound().build()
        
        return ResponseEntity.ok(
            DeprecationPolicyDto(
                version = policy.version,
                status = policy.status.name,
                announcedDate = policy.announcedDate,
                sunsetDate = policy.sunsetDate,
                removalDate = policy.removalDate,
                migrationUrl = policy.migrationUrl,
                reason = policy.reason,
                daysUntilSunset = deprecationService.getDaysUntilSunset(version)
            )
        )
    }
}

data class DeprecationPolicyDto(
    val version: String,
    val status: String,
    val announcedDate: LocalDate,
    val sunsetDate: LocalDate?,
    val removalDate: LocalDate?,
    val migrationUrl: String?,
    val reason: String?,
    val daysUntilSunset: Long?
)
```

### Handling Removed Endpoints

```kotlin
@RestController
@RequestMapping("/api/v0")
class RemovedApiController {
    
    @RequestMapping("/**")
    fun handleRemovedApi(request: HttpServletRequest): ResponseEntity<ErrorResponse> {
        return ResponseEntity
            .status(HttpStatus.GONE) // 410 Gone
            .body(
                ErrorResponse(
                    error = "API v0 has been removed",
                    message = "This API version is no longer available. Please migrate to v2.",
                    migrationUrl = "https://docs.example.com/migration-v0-to-v2",
                    removedDate = LocalDate.of(2024, 1, 1)
                )
            )
    }
}

data class ErrorResponse(
    val error: String,
    val message: String,
    val migrationUrl: String,
    val removedDate: LocalDate
)
```

## Deprecation Communication

### Email Template

```
Subject: API v1 Deprecation Notice - Action Required

Dear API User,

We are writing to inform you that API v1 will be deprecated on June 15, 2025.

TIMELINE:
- Announcement: January 15, 2025
- Migration Period: January 15 - June 1, 2025
- Sunset Date: June 1, 2025
- Final Removal: June 15, 2025

WHAT YOU NEED TO DO:
1. Review the migration guide: https://docs.example.com/migration-v1-to-v2
2. Update your integration to use v2 API
3. Test your integration thoroughly
4. Deploy your changes before June 1, 2025

MIGRATION SUPPORT:
- Documentation: https://docs.example.com/migration-v1-to-v2
- Code Examples: https://github.com/example/api-examples
- Support Email: api-support@example.com

QUESTIONS?
Please contact our support team at api-support@example.com

Best regards,
API Team
```

### Blog Post Template

```markdown
# API v1 Deprecation Announcement

We are announcing the deprecation of API v1, effective June 15, 2025.

## Timeline

- **January 15, 2025**: Deprecation announced
- **June 1, 2025**: Sunset date (no new requests accepted)
- **June 15, 2025**: Final removal

## Why?

API v1 was designed for a different era of our platform. API v2 provides:
- Better performance
- Enhanced features
- Improved security
- Cleaner design

## Migration Path

Migrating from v1 to v2 is straightforward:

1. Update your API endpoint from `/api/v1/` to `/api/v2/`
2. Review the response format changes
3. Update your code to handle new fields
4. Test thoroughly

See our [migration guide](https://docs.example.com/migration-v1-to-v2) for details.

## Support

We're here to help! Contact us at api-support@example.com
```

## Best Practices

1. **Announce Early**: Give at least 6 months notice
2. **Provide Migration Guide**: Clear, step-by-step instructions
3. **Offer Support**: Dedicated support during migration period
4. **Use Headers**: Add deprecation headers to responses
5. **Monitor Usage**: Track which clients are still using old version
6. **Extend if Needed**: Be flexible if many clients need more time
7. **Communicate Frequently**: Send reminders as sunset date approaches
8. **Document Everything**: Keep comprehensive records

## Summary

A well-planned deprecation strategy ensures smooth transitions for API consumers. By providing clear timelines, migration guides, and ongoing support, you can deprecate APIs with minimal disruption while encouraging adoption of newer, better versions.
