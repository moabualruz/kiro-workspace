# Semantic Versioning for APIs

## Overview

Semantic Versioning (SemVer) is a versioning scheme that uses a three-part version number: **MAJOR.MINOR.PATCH** (e.g., `2.1.3`). This format communicates the nature and severity of changes to API consumers, enabling them to make informed decisions about upgrades.

## Version Format

```
MAJOR.MINOR.PATCH[-prerelease][+build]

Example: 2.1.3-beta.1+20250115
```

### Components

- **MAJOR**: Incremented for breaking changes (incompatible API changes)
- **MINOR**: Incremented for backward-compatible new features
- **PATCH**: Incremented for backward-compatible bug fixes
- **Pre-release** (optional): Indicates unstable versions (alpha, beta, rc)
- **Build metadata** (optional): Build information, not used for version precedence

## When to Increment Each Component

### MAJOR Version (Breaking Changes)

Increment MAJOR when making changes that break backward compatibility:

- Removing endpoints or operations
- Changing response structure (removing fields, changing types)
- Changing request parameter requirements
- Changing HTTP status codes for existing scenarios
- Changing authentication/authorization mechanisms
- Changing error response format
- Removing or renaming query parameters
- Changing endpoint paths

**Example**: `1.5.2` → `2.0.0`

### MINOR Version (New Features)

Increment MINOR when adding backward-compatible functionality:

- Adding new endpoints
- Adding optional request parameters
- Adding new response fields
- Adding new HTTP methods to existing resources
- Adding new query parameters (optional)
- Extending error codes (new codes only)
- Adding new authentication methods (alongside existing ones)

**Example**: `1.5.2` → `1.6.0`

### PATCH Version (Bug Fixes)

Increment PATCH for backward-compatible bug fixes:

- Fixing incorrect behavior
- Fixing security vulnerabilities
- Improving performance
- Fixing documentation errors
- Fixing response formatting issues
- Fixing validation logic

**Example**: `1.5.2` → `1.5.3`

## Pre-release Versions

Use pre-release versions for unstable releases:

```
1.0.0-alpha      # Early development
1.0.0-alpha.1    # Numbered alpha releases
1.0.0-beta       # Feature complete, testing phase
1.0.0-rc.1       # Release candidate
```

**Rules**:

- Pre-release versions have lower precedence than release versions
- Pre-release versions should not be used in production
- Pre-release versions are useful for early adopters and testing

## Version Precedence

Versions are compared left-to-right:

```
1.0.0 < 1.1.0 < 1.1.1 < 2.0.0
1.0.0-alpha < 1.0.0-alpha.1 < 1.0.0-beta < 1.0.0-rc.1 < 1.0.0
```

## API Versioning Strategy with SemVer

### Approach 1: Full SemVer in URL

Include full semantic version in the URL path:

```
GET /api/v2.1.3/users
GET /api/v2.1.3/orders/{id}
```

**Pros**: Explicit version visibility, clear version tracking
**Cons**: URL becomes verbose, difficult to manage many patch versions

### Approach 2: MAJOR Version in URL + MINOR/PATCH in Headers

Use MAJOR version in URL, MINOR/PATCH in headers:

```
GET /api/v2/users
Accept-Version: 2.1.3
```

**Pros**: Clean URLs, flexible version management
**Cons**: Version less visible in URLs

### Approach 3: MAJOR Version in URL Only

Use only MAJOR version in URL, maintain backward compatibility within MAJOR:

```
GET /api/v2/users
```

**Pros**: Simplest URL structure, encourages backward compatibility
**Cons**: Requires careful API design to avoid breaking changes

## Best Practices

### 1. Start with 1.0.0

Begin public APIs at version `1.0.0`, not `0.1.0`:

```
0.x.x - Development/beta versions
1.0.0 - First stable release
```

### 2. Reset MINOR and PATCH on MAJOR Increment

When incrementing MAJOR, reset MINOR and PATCH to 0:

```
1.5.3 → 2.0.0  (not 2.5.3)
```

### 3. Maintain Multiple Versions

Support at least 2 versions simultaneously:

```
Current:  v2.x.x (active development)
Previous: v1.x.x (maintenance mode)
Deprecated: v0.x.x (sunset phase)
```

### 4. Document Version Support Timeline

Clearly communicate version support periods:

```
v2.0.0 - Released: 2025-01-15, Support until: 2027-01-15
v1.5.0 - Released: 2024-06-01, Support until: 2025-06-01 (deprecated)
v1.0.0 - Released: 2023-01-01, Support until: 2024-01-01 (sunset)
```

### 5. Use Consistent Versioning Across Products

If you have multiple APIs, use consistent versioning:

```
API A: v2.1.0
API B: v2.1.0
API C: v2.1.0
```

This makes it easier for clients to understand compatibility.

### 6. Avoid Skipping Versions

Release versions sequentially:

```
✓ 1.0.0 → 1.1.0 → 1.2.0 → 2.0.0
✗ 1.0.0 → 1.5.0 → 2.0.0 (skipped 1.1-1.4)
```

### 7. Pre-release Versions for Testing

Use pre-release versions for beta testing:

```
2.0.0-beta.1 → 2.0.0-beta.2 → 2.0.0-rc.1 → 2.0.0
```

## Kotlin/Spring Boot Implementation

### Version Detection

```kotlin
// Version detection from URL path
@RestController
@RequestMapping("/api/v{version}")
class VersionedUserController(
    private val userService: UserService
) {
    @GetMapping("/users/{id}")
    fun getUser(
        @PathVariable version: String,
        @PathVariable id: Long
    ): ResponseEntity<UserResponse> {
        val semVer = SemanticVersion.parse(version)
        
        return when {
            semVer.major >= 2 -> {
                // v2.x.x response format
                ResponseEntity.ok(userService.getUserV2(id))
            }
            semVer.major == 1 -> {
                // v1.x.x response format
                ResponseEntity.ok(userService.getUserV1(id))
            }
            else -> ResponseEntity.status(HttpStatus.NOT_FOUND).build()
        }
    }
}
```

### Semantic Version Parser

```kotlin
data class SemanticVersion(
    val major: Int,
    val minor: Int,
    val patch: Int,
    val prerelease: String? = null,
    val buildMetadata: String? = null
) {
    companion object {
        fun parse(version: String): SemanticVersion {
            val regex = """^(\d+)\.(\d+)\.(\d+)(?:-([a-zA-Z0-9.-]+))?(?:\+([a-zA-Z0-9.-]+))?$""".toRegex()
            val match = regex.matchEntire(version) 
                ?: throw IllegalArgumentException("Invalid semantic version: $version")
            
            return SemanticVersion(
                major = match.groupValues[1].toInt(),
                minor = match.groupValues[2].toInt(),
                patch = match.groupValues[3].toInt(),
                prerelease = match.groupValues[4].takeIf { it.isNotEmpty() },
                buildMetadata = match.groupValues[5].takeIf { it.isNotEmpty() }
            )
        }
    }
    
    fun isCompatibleWith(other: SemanticVersion): Boolean {
        return this.major == other.major
    }
    
    fun isGreaterThan(other: SemanticVersion): Boolean {
        return when {
            this.major != other.major -> this.major > other.major
            this.minor != other.minor -> this.minor > other.minor
            this.patch != other.patch -> this.patch > other.patch
            else -> false
        }
    }
}
```

### Version-Specific Response Mapping

```kotlin
sealed class UserResponse {
    data class V1(
        val id: Long,
        val name: String,
        val email: String
    ) : UserResponse()
    
    data class V2(
        val id: Long,
        val name: String,
        val email: String,
        val phoneNumber: String?,
        val createdAt: LocalDateTime,
        val updatedAt: LocalDateTime
    ) : UserResponse()
}

@Service
class UserService {
    fun getUserV1(id: Long): UserResponse.V1 {
        val user = userRepository.findById(id)
        return UserResponse.V1(
            id = user.id,
            name = user.name,
            email = user.email
        )
    }
    
    fun getUserV2(id: Long): UserResponse.V2 {
        val user = userRepository.findById(id)
        return UserResponse.V2(
            id = user.id,
            name = user.name,
            email = user.email,
            phoneNumber = user.phoneNumber,
            createdAt = user.createdAt,
            updatedAt = user.updatedAt
        )
    }
}
```

## Version Communication

### In API Documentation

```markdown
## API Version: 2.1.3

**Current Version**: 2.1.3 (Stable)
**Release Date**: 2025-01-15
**Support Until**: 2027-01-15

### Version History

- **2.1.3** (2025-01-15): Bug fix for user filtering
- **2.1.2** (2025-01-08): Performance improvements
- **2.1.1** (2024-12-20): Security patch
- **2.1.0** (2024-12-01): Added phone number field
- **2.0.0** (2024-06-01): Major redesign
```

### In HTTP Headers

```
HTTP/1.1 200 OK
API-Version: 2.1.3
Deprecation: false
Sunset: Sun, 15 Jan 2027 00:00:00 GMT
```

## Common Mistakes to Avoid

1. **Not resetting MINOR/PATCH on MAJOR increment**
   - ✗ 1.5.3 → 2.5.3
   - ✓ 1.5.3 → 2.0.0

2. **Using 0.x.x for production APIs**
   - ✗ Production API at 0.5.0
   - ✓ Production API at 1.0.0+

3. **Inconsistent versioning across APIs**
   - ✗ API A: v1.0, API B: v2.5
   - ✓ API A: v2.1, API B: v2.1

4. **Not communicating version changes**
   - ✗ Silently release v2.0.0
   - ✓ Announce v2.0.0 with migration guide

5. **Breaking changes in MINOR/PATCH versions**
   - ✗ Removing field in v1.5.0
   - ✓ Removing field only in v2.0.0

## Summary

Semantic Versioning provides a clear, predictable way to communicate API changes to consumers. By following the MAJOR.MINOR.PATCH convention and maintaining backward compatibility within MAJOR versions, you enable clients to make informed decisions about upgrades and maintain stable integrations.
