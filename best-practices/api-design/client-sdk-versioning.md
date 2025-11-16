# Client SDK Versioning Strategies

## Overview

Client SDKs are libraries that help developers integrate with your API. SDK versioning should align with API versioning while accounting for SDK-specific features and improvements.

## SDK Versioning Principles

### Principle 1: SDK Version ≠ API Version

SDK versions are independent from API versions. An SDK can support multiple API versions.

```
SDK v2.1.0 supports:
- API v1.x (legacy)
- API v2.x (current)
- API v3.x (beta)
```

### Principle 2: Semantic Versioning for SDKs

Use semantic versioning for SDKs: MAJOR.MINOR.PATCH

```
2.1.3
│ │ └─ Patch: Bug fixes, no breaking changes
│ └─── Minor: New features, backward compatible
└───── Major: Breaking changes
```

### Principle 3: Support Multiple API Versions

SDKs should support multiple API versions simultaneously.

```kotlin
// SDK v2.0 supports API v1 and v2
val client = ApiClient(apiVersion = "2")  // Use API v2
val client = ApiClient(apiVersion = "1")  // Use API v1
```

## SDK Versioning Strategy

### Strategy 1: API Version Alignment

SDK major version matches API major version.

```
API v1 → SDK v1.x
API v2 → SDK v2.x
API v3 → SDK v3.x
```

**Pros**: Clear relationship between SDK and API
**Cons**: SDK must increment major version when API does

### Strategy 2: Independent Versioning

SDK versions are independent from API versions.

```
SDK v1.0 supports API v1
SDK v2.0 supports API v1 and v2
SDK v3.0 supports API v1, v2, and v3
```

**Pros**: More flexibility, can add features without API changes
**Cons**: Less obvious which API versions are supported

### Strategy 3: Hybrid Approach

SDK major version matches API major version, but SDK can have multiple minor versions per API version.

```
API v1 → SDK v1.0, v1.1, v1.2, v1.3
API v2 → SDK v2.0, v2.1, v2.2
API v3 → SDK v3.0
```

**Pros**: Clear relationship with flexibility
**Cons**: More complex versioning scheme

## Kotlin/Spring Boot SDK Implementation

### SDK Version Configuration

```kotlin
object SdkVersion {
    const val VERSION = "2.1.0"
    const val API_VERSION = "2"
    const val SUPPORTED_API_VERSIONS = listOf("1", "2", "3")
}

class ApiClient(
    private val apiVersion: String = SdkVersion.API_VERSION,
    private val baseUrl: String = "https://api.example.com"
) {
    init {
        if (apiVersion !in SdkVersion.SUPPORTED_API_VERSIONS) {
            throw IllegalArgumentException(
                "API version $apiVersion not supported. " +
                "Supported versions: ${SdkVersion.SUPPORTED_API_VERSIONS}"
            )
        }
    }
    
    fun getVersion(): String = SdkVersion.VERSION
    fun getApiVersion(): String = apiVersion
}
```

### SDK with Multi-Version Support

```kotlin
class ApiClient(
    private val apiVersion: String = "2",
    private val baseUrl: String = "https://api.example.com",
    private val httpClient: HttpClient = HttpClient()
) {
    
    companion object {
        const val SDK_VERSION = "2.1.0"
        private val SUPPORTED_VERSIONS = mapOf(
            "1" to ApiV1Client::class,
            "2" to ApiV2Client::class,
            "3" to ApiV3Client::class
        )
    }
    
    private val versionedClient: VersionedApiClient = when (apiVersion) {
        "1" -> ApiV1Client(baseUrl, httpClient)
        "2" -> ApiV2Client(baseUrl, httpClient)
        "3" -> ApiV3Client(baseUrl, httpClient)
        else -> throw IllegalArgumentException("Unsupported API version: $apiVersion")
    }
    
    fun getUser(id: Long): User {
        return versionedClient.getUser(id)
    }
    
    fun listUsers(page: Int = 0, size: Int = 20): List<User> {
        return versionedClient.listUsers(page, size)
    }
}

interface VersionedApiClient {
    fun getUser(id: Long): User
    fun listUsers(page: Int, size: Int): List<User>
}

class ApiV1Client(
    private val baseUrl: String,
    private val httpClient: HttpClient
) : VersionedApiClient {
    
    override fun getUser(id: Long): User {
        // V1 implementation
        val response = httpClient.get("$baseUrl/api/v1/users/$id")
        return parseUserV1(response)
    }
    
    override fun listUsers(page: Int, size: Int): List<User> {
        // V1 doesn't support pagination
        val response = httpClient.get("$baseUrl/api/v1/users")
        return parseUsersV1(response)
    }
    
    private fun parseUserV1(response: String): User {
        // Parse V1 response format
        val json = Json.parseToJsonElement(response)
        return User(
            id = json.jsonObject["id"]?.jsonPrimitive?.long ?: 0,
            name = json.jsonObject["name"]?.jsonPrimitive?.content ?: "",
            email = json.jsonObject["email"]?.jsonPrimitive?.content ?: ""
        )
    }
    
    private fun parseUsersV1(response: String): List<User> {
        // Parse V1 response format
        val json = Json.parseToJsonElement(response)
        return json.jsonArray.map { element ->
            User(
                id = element.jsonObject["id"]?.jsonPrimitive?.long ?: 0,
                name = element.jsonObject["name"]?.jsonPrimitive?.content ?: "",
                email = element.jsonObject["email"]?.jsonPrimitive?.content ?: ""
            )
        }
    }
}

class ApiV2Client(
    private val baseUrl: String,
    private val httpClient: HttpClient
) : VersionedApiClient {
    
    override fun getUser(id: Long): User {
        // V2 implementation
        val response = httpClient.get(
            "$baseUrl/api/v2/users/$id",
            headers = mapOf("Accept-Version" to "2")
        )
        return parseUserV2(response)
    }
    
    override fun listUsers(page: Int, size: Int): List<User> {
        // V2 supports pagination
        val response = httpClient.get(
            "$baseUrl/api/v2/users?page=$page&size=$size",
            headers = mapOf("Accept-Version" to "2")
        )
        return parseUsersV2(response)
    }
    
    private fun parseUserV2(response: String): User {
        // Parse V2 response format
        val json = Json.parseToJsonElement(response)
        val data = json.jsonObject["data"]?.jsonObject ?: json.jsonObject
        return User(
            id = data["id"]?.jsonPrimitive?.long ?: 0,
            name = data["name"]?.jsonPrimitive?.content ?: "",
            email = data["email"]?.jsonPrimitive?.content ?: "",
            phone = data["phone"]?.jsonPrimitive?.content,
            createdAt = data["createdAt"]?.jsonPrimitive?.content?.let { 
                LocalDateTime.parse(it) 
            }
        )
    }
    
    private fun parseUsersV2(response: String): List<User> {
        // Parse V2 response format with pagination
        val json = Json.parseToJsonElement(response)
        val content = json.jsonObject["data"]?.jsonArray ?: json.jsonArray
        return content.map { element ->
            User(
                id = element.jsonObject["id"]?.jsonPrimitive?.long ?: 0,
                name = element.jsonObject["name"]?.jsonPrimitive?.content ?: "",
                email = element.jsonObject["email"]?.jsonPrimitive?.content ?: "",
                phone = element.jsonObject["phone"]?.jsonPrimitive?.content,
                createdAt = element.jsonObject["createdAt"]?.jsonPrimitive?.content?.let { 
                    LocalDateTime.parse(it) 
                }
            )
        }
    }
}

class ApiV3Client(
    private val baseUrl: String,
    private val httpClient: HttpClient
) : VersionedApiClient {
    
    override fun getUser(id: Long): User {
        // V3 implementation with additional features
        val response = httpClient.get(
            "$baseUrl/api/v3/users/$id",
            headers = mapOf("Accept-Version" to "3")
        )
        return parseUserV3(response)
    }
    
    override fun listUsers(page: Int, size: Int): List<User> {
        // V3 supports advanced filtering
        val response = httpClient.get(
            "$baseUrl/api/v3/users?page=$page&size=$size",
            headers = mapOf("Accept-Version" to "3")
        )
        return parseUsersV3(response)
    }
    
    private fun parseUserV3(response: String): User {
        // Parse V3 response format
        val json = Json.parseToJsonElement(response)
        val data = json.jsonObject["data"]?.jsonObject ?: json.jsonObject
        return User(
            id = data["id"]?.jsonPrimitive?.long ?: 0,
            name = data["name"]?.jsonPrimitive?.content ?: "",
            email = data["email"]?.jsonPrimitive?.content ?: "",
            phone = data["phone"]?.jsonPrimitive?.content,
            createdAt = data["createdAt"]?.jsonPrimitive?.content?.let { 
                LocalDateTime.parse(it) 
            },
            updatedAt = data["updatedAt"]?.jsonPrimitive?.content?.let { 
                LocalDateTime.parse(it) 
            },
            status = data["status"]?.jsonPrimitive?.content
        )
    }
    
    private fun parseUsersV3(response: String): List<User> {
        // Parse V3 response format
        val json = Json.parseToJsonElement(response)
        val content = json.jsonObject["data"]?.jsonArray ?: json.jsonArray
        return content.map { element ->
            User(
                id = element.jsonObject["id"]?.jsonPrimitive?.long ?: 0,
                name = element.jsonObject["name"]?.jsonPrimitive?.content ?: "",
                email = element.jsonObject["email"]?.jsonPrimitive?.content ?: "",
                phone = element.jsonObject["phone"]?.jsonPrimitive?.content,
                createdAt = element.jsonObject["createdAt"]?.jsonPrimitive?.content?.let { 
                    LocalDateTime.parse(it) 
                },
                updatedAt = element.jsonObject["updatedAt"]?.jsonPrimitive?.content?.let { 
                    LocalDateTime.parse(it) 
                },
                status = element.jsonObject["status"]?.jsonPrimitive?.content
            )
        }
    }
}

data class User(
    val id: Long,
    val name: String,
    val email: String,
    val phone: String? = null,
    val createdAt: LocalDateTime? = null,
    val updatedAt: LocalDateTime? = null,
    val status: String? = null
)
```

### SDK Deprecation Handling

```kotlin
@Deprecated(
    message = "Use ApiClient(apiVersion = \"2\") instead",
    replaceWith = ReplaceWith("ApiClient(apiVersion = \"2\")")
)
class ApiClientV1(baseUrl: String) : ApiClient(apiVersion = "1", baseUrl = baseUrl)

class ApiClient(
    private val apiVersion: String = "2",
    private val baseUrl: String = "https://api.example.com"
) {
    // Implementation
}
```

### SDK Version Info Endpoint

```kotlin
@RestController
@RequestMapping("/api/sdk")
class SdkInfoController {
    
    @GetMapping("/version")
    fun getSdkVersion(): ResponseEntity<SdkVersionInfo> {
        return ResponseEntity.ok(
            SdkVersionInfo(
                sdkVersion = "2.1.0",
                supportedApiVersions = listOf("1", "2", "3"),
                currentApiVersion = "2",
                releaseDate = LocalDate.of(2025, 1, 15),
                deprecatedSdkVersions = listOf("1.x"),
                sunsetDate = LocalDate.of(2025, 6, 15)
            )
        )
    }
}

data class SdkVersionInfo(
    val sdkVersion: String,
    val supportedApiVersions: List<String>,
    val currentApiVersion: String,
    val releaseDate: LocalDate,
    val deprecatedSdkVersions: List<String>,
    val sunsetDate: LocalDate?
)
```

## SDK Release Checklist

- [ ] Update version number in `build.gradle.kts` or `pom.xml`
- [ ] Update `CHANGELOG.md` with new features/fixes
- [ ] Update `README.md` with new features
- [ ] Update API version support documentation
- [ ] Run all tests
- [ ] Update code examples
- [ ] Tag release in Git
- [ ] Publish to Maven Central or package registry
- [ ] Update documentation website
- [ ] Announce release on blog/email
- [ ] Update SDK version in API documentation

## SDK Versioning Best Practices

1. **Follow Semantic Versioning**: Use MAJOR.MINOR.PATCH
2. **Support Multiple API Versions**: Allow clients to choose API version
3. **Deprecate Gradually**: Mark old versions as deprecated before removing
4. **Document Changes**: Maintain detailed changelog
5. **Provide Migration Guides**: Help users upgrade to new versions
6. **Test Compatibility**: Test SDK with all supported API versions
7. **Version Your Dependencies**: Pin dependency versions
8. **Publish to Package Registry**: Use Maven Central, npm, PyPI, etc.
9. **Provide Code Examples**: Show how to use each version
10. **Monitor Usage**: Track which SDK versions are used

## SDK Versioning Comparison

| Aspect | API Version Alignment | Independent Versioning |
|--------|----------------------|------------------------|
| Clarity | High | Medium |
| Flexibility | Low | High |
| Maintenance | Simple | Complex |
| User Understanding | Easy | Requires documentation |
| Best For | Simple APIs | Complex SDKs |

## Summary

SDK versioning should be independent from API versioning while maintaining clear support for multiple API versions. By following semantic versioning and providing clear documentation, you enable developers to choose the right SDK version for their needs while maintaining backward compatibility.
