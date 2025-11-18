# SMART on FHIR Authorization

## Overview

SMART (Substitutable Medical Applications, Reusable Technologies) on FHIR is an authorization framework that enables apps to securely access FHIR APIs. It builds on OAuth 2.0 and OpenID Connect.

## SMART App Launch Flows

### 1. EHR Launch (Launch from within EHR)

User launches app from within EHR context.

**Flow:**

1. EHR redirects to app with `launch` and `iss` parameters
2. App discovers authorization endpoints from `iss`
3. App redirects to authorization endpoint with `launch` parameter
4. User authorizes app
5. App receives authorization code
6. App exchanges code for access token
7. App accesses FHIR API with token

### 2. Standalone Launch (Launch from outside EHR)

User launches app independently.

**Flow:**

1. App discovers authorization endpoints from FHIR server
2. App redirects to authorization endpoint
3. User selects patient context (if needed)
4. User authorizes app
5. App receives authorization code
6. App exchanges code for access token
7. App accesses FHIR API with token

## Discovery

### Well-Known Configuration

```http
GET /.well-known/smart-configuration
```

Response:

```json
{
  "authorization_endpoint": "https://auth.example.org/authorize",
  "token_endpoint": "https://auth.example.org/token",
  "token_endpoint_auth_methods_supported": ["client_secret_basic", "private_key_jwt"],
  "grant_types_supported": ["authorization_code", "client_credentials"],
  "scopes_supported": [
    "openid", "fhirUser", "launch", "launch/patient",
    "patient/*.read", "user/*.read", "offline_access"
  ],
  "response_types_supported": ["code"],
  "capabilities": [
    "launch-ehr", "launch-standalone", "client-public",
    "client-confidential-symmetric", "context-ehr-patient",
    "sso-openid-connect", "permission-offline", "permission-patient"
  ]
}
```

## SMART Scopes

### Scope Syntax

`<context>/<resource>.<permission>`

**Context:**

- `patient`: Patient-specific resources
- `user`: User-specific resources
- `system`: System-level access (backend services)

**Resource:**

- Specific resource type (e.g., `Patient`, `Observation`)
- `*` for all resources

**Permission:**

- `read`: Read access
- `write`: Write access
- `*`: All permissions

### Common Scopes

```
openid                    # OpenID Connect
fhirUser                  # Get current user info
launch                    # EHR launch context
launch/patient            # Patient context in standalone launch
patient/*.read            # Read all patient resources
patient/Observation.read  # Read patient observations
user/*.read               # Read all user-accessible resources
offline_access            # Refresh token
```

## Kotlin Implementation

### SMART Client Configuration

```kotlin
import java.net.http.HttpClient
import java.net.http.HttpRequest
import java.net.http.HttpResponse
import java.net.URI
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class SmartConfiguration(
    val authorization_endpoint: String,
    val token_endpoint: String,
    val token_endpoint_auth_methods_supported: List<String>,
    val grant_types_supported: List<String>,
    val scopes_supported: List<String>,
    val response_types_supported: List<String>,
    val capabilities: List<String>
)

class SmartConfigurationService {
    private val client = HttpClient.newHttpClient()
    private val json = Json { ignoreUnknownKeys = true }

    fun discoverConfiguration(fhirBaseUrl: String): SmartConfiguration {
        val configUrl = "$fhirBaseUrl/.well-known/smart-configuration"

        val request = HttpRequest.newBuilder()
            .uri(URI.create(configUrl))
            .header("Accept", "application/json")
            .GET()
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        if (response.statusCode() != 200) {
            throw RuntimeException("Failed to discover SMART configuration: ${response.statusCode()}")
        }

        return json.decodeFromString<SmartConfiguration>(response.body())
    }
}
```

### Authorization Code Flow

```kotlin
import java.net.URLEncoder
import java.nio.charset.StandardCharsets
import java.security.SecureRandom
import java.util.Base64

class SmartAuthorizationClient(
    private val clientId: String,
    private val redirectUri: String,
    private val fhirBaseUrl: String
) {
    private val configService = SmartConfigurationService()
    private val client = HttpClient.newHttpClient()
    private val json = Json { ignoreUnknownKeys = true }

    fun buildAuthorizationUrl(
        scopes: List<String>,
        state: String? = null,
        launch: String? = null
    ): String {
        val config = configService.discoverConfiguration(fhirBaseUrl)

        val params = mutableMapOf(
            "response_type" to "code",
            "client_id" to clientId,
            "redirect_uri" to redirectUri,
            "scope" to scopes.joinToString(" "),
            "state" to (state ?: generateState()),
            "aud" to fhirBaseUrl
        )

        launch?.let {
            params["launch"] = it
        }

        val queryString = params.entries.joinToString("&") { (key, value) ->
            "$key=${URLEncoder.encode(value, StandardCharsets.UTF_8)}"
        }

        return "${config.authorization_endpoint}?$queryString"
    }

    fun exchangeCodeForToken(
        code: String,
        clientSecret: String? = null
    ): TokenResponse {
        val config = configService.discoverConfiguration(fhirBaseUrl)

        val params = mutableMapOf(
            "grant_type" to "authorization_code",
            "code" to code,
            "redirect_uri" to redirectUri,
            "client_id" to clientId
        )

        clientSecret?.let {
            params["client_secret"] = it
        }

        val formBody = params.entries.joinToString("&") { (key, value) ->
            "$key=${URLEncoder.encode(value, StandardCharsets.UTF_8)}"
        }

        val request = HttpRequest.newBuilder()
            .uri(URI.create(config.token_endpoint))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .POST(HttpRequest.BodyPublishers.ofString(formBody))
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        if (response.statusCode() != 200) {
            throw RuntimeException("Token exchange failed: ${response.statusCode()} - ${response.body()}")
        }

        return json.decodeFromString<TokenResponse>(response.body())
    }

    fun refreshToken(refreshToken: String, clientSecret: String? = null): TokenResponse {
        val config = configService.discoverConfiguration(fhirBaseUrl)

        val params = mutableMapOf(
            "grant_type" to "refresh_token",
            "refresh_token" to refreshToken,
            "client_id" to clientId
        )

        clientSecret?.let {
            params["client_secret"] = it
        }

        val formBody = params.entries.joinToString("&") { (key, value) ->
            "$key=${URLEncoder.encode(value, StandardCharsets.UTF_8)}"
        }

        val request = HttpRequest.newBuilder()
            .uri(URI.create(config.token_endpoint))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .POST(HttpRequest.BodyPublishers.ofString(formBody))
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        if (response.statusCode() != 200) {
            throw RuntimeException("Token refresh failed: ${response.statusCode()}")
        }

        return json.decodeFromString<TokenResponse>(response.body())
    }

    private fun generateState(): String {
        val random = SecureRandom()
        val bytes = ByteArray(32)
        random.nextBytes(bytes)
        return Base64.getUrlEncoder().withoutPadding().encodeToString(bytes)
    }
}

@Serializable
data class TokenResponse(
    val access_token: String,
    val token_type: String,
    val expires_in: Int,
    val scope: String,
    val refresh_token: String? = null,
    val patient: String? = null,
    val encounter: String? = null,
    val id_token: String? = null
)
```

### FHIR Client with SMART Authorization

```kotlin
import ca.uhn.fhir.context.FhirContext
import ca.uhn.fhir.rest.client.api.IGenericClient
import ca.uhn.fhir.rest.client.interceptor.BearerTokenAuthInterceptor

class SmartFhirClient(
    private val fhirBaseUrl: String,
    private val clientId: String,
    private val redirectUri: String
) {
    private val fhirContext = FhirContext.forR4()
    private val authClient = SmartAuthorizationClient(clientId, redirectUri, fhirBaseUrl)
    private var tokenResponse: TokenResponse? = null

    fun getAuthorizationUrl(scopes: List<String>, launch: String? = null): String {
        return authClient.buildAuthorizationUrl(scopes, launch = launch)
    }

    fun handleCallback(code: String, clientSecret: String? = null) {
        tokenResponse = authClient.exchangeCodeForToken(code, clientSecret)
    }

    fun getFhirClient(): IGenericClient {
        val token = tokenResponse?.access_token
            ?: throw IllegalStateException("Not authorized. Call handleCallback first.")

        return fhirContext.newRestfulGenericClient(fhirBaseUrl).apply {
            registerInterceptor(BearerTokenAuthInterceptor(token))
        }
    }

    fun getPatientContext(): String? {
        return tokenResponse?.patient
    }

    fun getEncounterContext(): String? {
        return tokenResponse?.encounter
    }

    fun refreshAccessToken(clientSecret: String? = null) {
        val refreshToken = tokenResponse?.refresh_token
            ?: throw IllegalStateException("No refresh token available")

        tokenResponse = authClient.refreshToken(refreshToken, clientSecret)
    }
}
```

### Complete Standalone Launch Example

```kotlin
// 1. Initialize SMART client
val smartClient = SmartFhirClient(
    fhirBaseUrl = "https://fhir.example.org/r4",
    clientId = "my-app-client-id",
    redirectUri = "https://myapp.example.com/callback"
)

// 2. Get authorization URL
val authUrl = smartClient.getAuthorizationUrl(
    scopes = listOf(
        "openid",
        "fhirUser",
        "launch/patient",
        "patient/*.read",
        "offline_access"
    )
)

println("Redirect user to: $authUrl")

// 3. Handle callback (after user authorizes)
// In your callback endpoint:
fun handleCallback(code: String) {
    smartClient.handleCallback(code)

    // Get patient context
    val patientId = smartClient.getPatientContext()
    println("Patient context: $patientId")

    // Get FHIR client
    val fhirClient = smartClient.getFhirClient()

    // Use FHIR client
    val patient = fhirClient.read()
        .resource(Patient::class.java)
        .withId(patientId)
        .execute()

    println("Patient: ${patient.nameFirstRep.nameAsSingleString}")
}
```

## Backend Services (System Scopes)

For server-to-server communication without user context.

### JWT Assertion

```kotlin
import io.jsonwebtoken.Jwts
import io.jsonwebtoken.SignatureAlgorithm
import java.security.PrivateKey
import java.util.*

class BackendServicesClient(
    private val fhirBaseUrl: String,
    private val clientId: String,
    private val privateKey: PrivateKey
) {
    private val configService = SmartConfigurationService()
    private val client = HttpClient.newHttpClient()
    private val json = Json { ignoreUnknownKeys = true }

    fun getAccessToken(scopes: List<String>): String {
        val config = configService.discoverConfiguration(fhirBaseUrl)

        // Create JWT assertion
        val jwtAssertion = createJwtAssertion(config.token_endpoint)

        // Request token
        val params = mapOf(
            "grant_type" to "client_credentials",
            "scope" to scopes.joinToString(" "),
            "client_assertion_type" to "urn:ietf:params:oauth:client-assertion-type:jwt-bearer",
            "client_assertion" to jwtAssertion
        )

        val formBody = params.entries.joinToString("&") { (key, value) ->
            "$key=${URLEncoder.encode(value, StandardCharsets.UTF_8)}"
        }

        val request = HttpRequest.newBuilder()
            .uri(URI.create(config.token_endpoint))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .POST(HttpRequest.BodyPublishers.ofString(formBody))
            .build()

        val response = client.send(request, HttpResponse.BodyHandlers.ofString())

        if (response.statusCode() != 200) {
            throw RuntimeException("Token request failed: ${response.statusCode()}")
        }

        val tokenResponse = json.decodeFromString<TokenResponse>(response.body())
        return tokenResponse.access_token
    }

    private fun createJwtAssertion(tokenEndpoint: String): String {
        val now = Date()
        val expiration = Date(now.time + 5 * 60 * 1000) // 5 minutes

        return Jwts.builder()
            .setIssuer(clientId)
            .setSubject(clientId)
            .setAudience(tokenEndpoint)
            .setIssuedAt(now)
            .setExpiration(expiration)
            .setId(UUID.randomUUID().toString())
            .signWith(privateKey, SignatureAlgorithm.RS384)
            .compact()
    }
}

// Usage
fun backendServiceExample() {
    val backendClient = BackendServicesClient(
        fhirBaseUrl = "https://fhir.example.org/r4",
        clientId = "backend-service-client-id",
        privateKey = loadPrivateKey()
    )

    val accessToken = backendClient.getAccessToken(
        scopes = listOf("system/*.read", "system/Patient.write")
    )

    // Use access token with FHIR client
    val fhirClient = FhirContext.forR4()
        .newRestfulGenericClient("https://fhir.example.org/r4")
        .apply {
            registerInterceptor(BearerTokenAuthInterceptor(accessToken))
        }
}
```

## Best Practices

### 1. Use Appropriate Scopes

Request only the scopes your app needs:

```kotlin
// Good - specific scopes
val scopes = listOf("patient/Observation.read", "patient/Condition.read")

// Avoid - overly broad
val scopes = listOf("patient/*.*")
```

### 2. Handle Token Expiration

```kotlin
class TokenManager(private val smartClient: SmartFhirClient) {
    private var tokenExpiresAt: Long = 0

    fun getValidToken(): String {
        if (System.currentTimeMillis() >= tokenExpiresAt) {
            smartClient.refreshAccessToken()
            // Update expiration time
            tokenExpiresAt = System.currentTimeMillis() + (3600 * 1000) // 1 hour
        }

        return smartClient.getFhirClient().toString() // Get current token
    }
}
```

### 3. Secure Token Storage

Never store tokens in plain text. Use secure storage mechanisms.

### 4. Validate State Parameter

```kotlin
fun validateCallback(code: String, state: String, expectedState: String) {
    if (state != expectedState) {
        throw SecurityException("Invalid state parameter - possible CSRF attack")
    }

    smartClient.handleCallback(code)
}
```

### 5. Use PKCE for Public Clients

For mobile and single-page apps, use PKCE (Proof Key for Code Exchange).

## References

- [SMART App Launch](http://hl7.org/fhir/smart-app-launch/)
- [SMART Backend Services](https://hl7.org/fhir/uv/bulkdata/authorization/index.html)
- [OAuth 2.0](https://oauth.net/2/)
- [OpenID Connect](https://openid.net/connect/)
