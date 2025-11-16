# Service-to-Service Authentication

## Overview

Service-to-service authentication ensures that only authorized services can communicate with each other. This prevents unauthorized access and maintains security boundaries in microservices architectures.

## Patterns

### mTLS (Mutual TLS)

Both client and server authenticate each other using certificates:

```yaml
# Kubernetes PeerAuthentication for mTLS
apiVersion: security.istio.io/v1beta1
kind: PeerAuthentication
metadata:
  name: default
spec:
  mtls:
    mode: STRICT  # Enforce mTLS for all services
```

### JWT (JSON Web Tokens)

Services exchange JWT tokens for authentication:

```kotlin
@Service
class JwtTokenProvider(
    @Value("\${jwt.secret}") private val secret: String,
    @Value("\${jwt.expiration}") private val expiration: Long
) {
    fun generateToken(serviceName: String): String {
        val now = Date()
        val expiryDate = Date(now.time + expiration)
        
        return Jwts.builder()
            .setSubject(serviceName)
            .setIssuedAt(now)
            .setExpiration(expiryDate)
            .claim("service", serviceName)
            .signWith(SignatureAlgorithm.HS512, secret)
            .compact()
    }
    
    fun validateToken(token: String): String {
        return Jwts.parser()
            .setSigningKey(secret)
            .parseClaimsJws(token)
            .body
            .subject
    }
}
```

### API Keys

Simple key-based authentication:

```kotlin
@Component
class ApiKeyAuthenticationFilter : OncePerRequestFilter() {
    override fun doFilterInternal(
        request: HttpServletRequest,
        response: HttpServletResponse,
        filterChain: FilterChain
    ) {
        val apiKey = request.getHeader("X-API-Key")
        
        if (apiKey == null || !isValidApiKey(apiKey)) {
            response.sendError(HttpServletResponse.SC_UNAUTHORIZED, "Invalid API key")
            return
        }
        
        filterChain.doFilter(request, response)
    }
    
    private fun isValidApiKey(apiKey: String): Boolean {
        return apiKeyRepository.existsByKey(apiKey)
    }
}
```

## JWT Implementation

### Token Generation

```kotlin
@Service
class ServiceAuthenticationService(
    private val jwtTokenProvider: JwtTokenProvider
) {
    fun authenticateService(serviceName: String, secret: String): String {
        // Verify service credentials
        if (!isValidService(serviceName, secret)) {
            throw UnauthorizedException("Invalid service credentials")
        }
        
        // Generate JWT token
        return jwtTokenProvider.generateToken(serviceName)
    }
    
    private fun isValidService(serviceName: String, secret: String): Boolean {
        val service = serviceRepository.findByName(serviceName)
        return service != null && service.secret == hashSecret(secret)
    }
}
```

### Token Validation

```kotlin
@Component
class JwtAuthenticationFilter(
    private val jwtTokenProvider: JwtTokenProvider
) : OncePerRequestFilter() {
    override fun doFilterInternal(
        request: HttpServletRequest,
        response: HttpServletResponse,
        filterChain: FilterChain
    ) {
        val authHeader = request.getHeader("Authorization")
        
        if (authHeader == null || !authHeader.startsWith("Bearer ")) {
            filterChain.doFilter(request, response)
            return
        }
        
        val token = authHeader.substring(7)
        
        try {
            val serviceName = jwtTokenProvider.validateToken(token)
            request.setAttribute("serviceName", serviceName)
            filterChain.doFilter(request, response)
        } catch (ex: JwtException) {
            response.sendError(HttpServletResponse.SC_UNAUTHORIZED, "Invalid token")
        }
    }
}
```

### Token Refresh

```kotlin
@RestController
@RequestMapping("/api/v1/auth")
class AuthenticationController(
    private val serviceAuthenticationService: ServiceAuthenticationService
) {
    @PostMapping("/token")
    fun getToken(
        @RequestHeader("X-Service-Name") serviceName: String,
        @RequestHeader("X-Service-Secret") secret: String
    ): ResponseEntity<TokenResponse> {
        val token = serviceAuthenticationService.authenticateService(serviceName, secret)
        
        return ResponseEntity.ok(TokenResponse(
            token = token,
            expiresIn = 3600,
            tokenType = "Bearer"
        ))
    }
    
    @PostMapping("/refresh")
    fun refreshToken(
        @RequestHeader("Authorization") authHeader: String
    ): ResponseEntity<TokenResponse> {
        val token = authHeader.substring(7)
        val newToken = serviceAuthenticationService.refreshToken(token)
        
        return ResponseEntity.ok(TokenResponse(
            token = newToken,
            expiresIn = 3600,
            tokenType = "Bearer"
        ))
    }
}
```

## Client Implementation

### RestTemplate with JWT

```kotlin
@Configuration
class ServiceClientConfig(
    private val serviceAuthenticationService: ServiceAuthenticationService
) {
    @Bean
    fun restTemplate(): RestTemplate {
        val restTemplate = RestTemplate()
        restTemplate.interceptors.add(JwtInterceptor(serviceAuthenticationService))
        return restTemplate
    }
}

@Component
class JwtInterceptor(
    private val serviceAuthenticationService: ServiceAuthenticationService
) : ClientHttpRequestInterceptor {
    override fun intercept(
        request: HttpRequest,
        body: ByteArray,
        execution: ClientHttpRequestExecution
    ): ClientHttpResponse {
        val token = serviceAuthenticationService.getToken()
        request.headers.add("Authorization", "Bearer $token")
        
        return execution.execute(request, body)
    }
}

@Service
class UserServiceClient(
    private val restTemplate: RestTemplate
) {
    fun getUser(id: String): UserDto {
        return restTemplate.getForObject(
            "http://user-service/api/v1/users/$id",
            UserDto::class.java
        ) ?: throw UserNotFoundException(id)
    }
}
```

### WebClient with JWT

```kotlin
@Configuration
class WebClientConfig(
    private val serviceAuthenticationService: ServiceAuthenticationService
) {
    @Bean
    fun webClient(): WebClient {
        return WebClient.builder()
            .filter { request, next ->
                val token = serviceAuthenticationService.getToken()
                next.exchange(
                    request.header("Authorization", "Bearer $token").build()
                )
            }
            .build()
    }
}

@Service
class UserServiceClientReactive(
    private val webClient: WebClient
) {
    fun getUser(id: String): Mono<UserDto> {
        return webClient.get()
            .uri("http://user-service/api/v1/users/$id")
            .retrieve()
            .bodyToMono(UserDto::class.java)
    }
}
```

## OAuth2 for Service-to-Service

### Client Credentials Flow

```kotlin
@Configuration
class OAuth2Config {
    @Bean
    fun oauth2RestTemplate(
        oauth2ClientContext: OAuth2ClientContext,
        oauth2ProtectedResourceDetails: OAuth2ProtectedResourceDetails
    ): OAuth2RestTemplate {
        return OAuth2RestTemplate(oauth2ProtectedResourceDetails, oauth2ClientContext)
    }
}

@Configuration
class OAuth2ProtectedResourceDetailsConfig {
    @Bean
    fun oauth2ProtectedResourceDetails(
        @Value("\${oauth2.client-id}") clientId: String,
        @Value("\${oauth2.client-secret}") clientSecret: String,
        @Value("\${oauth2.token-uri}") tokenUri: String
    ): OAuth2ProtectedResourceDetails {
        val details = ClientCredentialsResourceDetails()
        details.clientId = clientId
        details.clientSecret = clientSecret
        details.accessTokenUri = tokenUri
        return details
    }
}

@Service
class OAuth2ServiceClient(
    private val oauth2RestTemplate: OAuth2RestTemplate
) {
    fun getUser(id: String): UserDto {
        return oauth2RestTemplate.getForObject(
            "http://user-service/api/v1/users/$id",
            UserDto::class.java
        ) ?: throw UserNotFoundException(id)
    }
}
```

## Kotlin Code Example: Complete Service-to-Service Auth

```kotlin
@Configuration
class ServiceAuthenticationConfig {
    @Bean
    fun jwtTokenProvider(
        @Value("\${jwt.secret}") secret: String,
        @Value("\${jwt.expiration}") expiration: Long
    ): JwtTokenProvider {
        return JwtTokenProvider(secret, expiration)
    }
    
    @Bean
    fun serviceAuthenticationService(
        jwtTokenProvider: JwtTokenProvider,
        serviceRepository: ServiceRepository
    ): ServiceAuthenticationService {
        return ServiceAuthenticationService(jwtTokenProvider, serviceRepository)
    }
}

@Service
class JwtTokenProvider(
    @Value("\${jwt.secret}") private val secret: String,
    @Value("\${jwt.expiration}") private val expiration: Long
) {
    fun generateToken(serviceName: String): String {
        val now = Date()
        val expiryDate = Date(now.time + expiration * 1000)
        
        return Jwts.builder()
            .setSubject(serviceName)
            .setIssuedAt(now)
            .setExpiration(expiryDate)
            .claim("service", serviceName)
            .signWith(SignatureAlgorithm.HS512, secret)
            .compact()
    }
    
    fun validateToken(token: String): String {
        return try {
            Jwts.parser()
                .setSigningKey(secret)
                .parseClaimsJws(token)
                .body
                .subject
        } catch (ex: JwtException) {
            throw UnauthorizedException("Invalid token", ex)
        }
    }
    
    fun refreshToken(token: String): String {
        val serviceName = validateToken(token)
        return generateToken(serviceName)
    }
}

@Service
class ServiceAuthenticationService(
    private val jwtTokenProvider: JwtTokenProvider,
    private val serviceRepository: ServiceRepository,
    private val tokenCache: ConcurrentHashMap<String, CachedToken> = ConcurrentHashMap()
) {
    fun authenticateService(serviceName: String, secret: String): String {
        // Verify service credentials
        val service = serviceRepository.findByName(serviceName)
            ?: throw UnauthorizedException("Service not found: $serviceName")
        
        if (!BCrypt.checkpw(secret, service.secretHash)) {
            throw UnauthorizedException("Invalid service credentials")
        }
        
        // Generate JWT token
        return jwtTokenProvider.generateToken(serviceName)
    }
    
    fun getToken(serviceName: String = "current-service"): String {
        // Check cache
        val cached = tokenCache[serviceName]
        if (cached != null && !cached.isExpired()) {
            return cached.token
        }
        
        // Generate new token
        val token = jwtTokenProvider.generateToken(serviceName)
        tokenCache[serviceName] = CachedToken(token, System.currentTimeMillis() + 3600000)
        
        return token
    }
}

data class CachedToken(
    val token: String,
    val expiresAt: Long
) {
    fun isExpired(): Boolean = System.currentTimeMillis() > expiresAt - 60000 // Refresh 1 min before expiry
}

@RestController
@RequestMapping("/api/v1/auth")
class AuthenticationController(
    private val serviceAuthenticationService: ServiceAuthenticationService
) {
    @PostMapping("/token")
    fun getToken(
        @RequestHeader("X-Service-Name") serviceName: String,
        @RequestHeader("X-Service-Secret") secret: String
    ): ResponseEntity<TokenResponse> {
        val token = serviceAuthenticationService.authenticateService(serviceName, secret)
        
        return ResponseEntity.ok(TokenResponse(
            token = token,
            expiresIn = 3600,
            tokenType = "Bearer"
        ))
    }
}

data class TokenResponse(
    val token: String,
    val expiresIn: Int,
    val tokenType: String
)

@Component
class JwtAuthenticationFilter(
    private val jwtTokenProvider: JwtTokenProvider
) : OncePerRequestFilter() {
    override fun doFilterInternal(
        request: HttpServletRequest,
        response: HttpServletResponse,
        filterChain: FilterChain
    ) {
        val authHeader = request.getHeader("Authorization")
        
        if (authHeader == null || !authHeader.startsWith("Bearer ")) {
            filterChain.doFilter(request, response)
            return
        }
        
        val token = authHeader.substring(7)
        
        try {
            val serviceName = jwtTokenProvider.validateToken(token)
            request.setAttribute("serviceName", serviceName)
            filterChain.doFilter(request, response)
        } catch (ex: UnauthorizedException) {
            response.sendError(HttpServletResponse.SC_UNAUTHORIZED, "Invalid token")
        }
    }
}

@Component
class JwtInterceptor(
    private val serviceAuthenticationService: ServiceAuthenticationService
) : ClientHttpRequestInterceptor {
    override fun intercept(
        request: HttpRequest,
        body: ByteArray,
        execution: ClientHttpRequestExecution
    ): ClientHttpResponse {
        val token = serviceAuthenticationService.getToken()
        request.headers.add("Authorization", "Bearer $token")
        
        return execution.execute(request, body)
    }
}

@Configuration
class ServiceClientConfig(
    private val jwtInterceptor: JwtInterceptor
) {
    @Bean
    fun restTemplate(): RestTemplate {
        val restTemplate = RestTemplate()
        restTemplate.interceptors.add(jwtInterceptor)
        return restTemplate
    }
}

@Service
class UserServiceClient(
    private val restTemplate: RestTemplate
) {
    fun getUser(id: String): UserDto {
        return restTemplate.getForObject(
            "http://user-service/api/v1/users/$id",
            UserDto::class.java
        ) ?: throw UserNotFoundException(id)
    }
}
```

## Monitoring Service Authentication

### Key Metrics

- Authentication success/failure rate
- Token generation rate
- Token validation latency
- Expired token rejections
- Service credential mismatches

### Example Monitoring

```kotlin
@Component
class AuthenticationMetrics(
    private val meterRegistry: MeterRegistry
) {
    fun recordAuthenticationSuccess(serviceName: String) {
        Counter.builder("auth.success")
            .tag("service", serviceName)
            .register(meterRegistry)
            .increment()
    }
    
    fun recordAuthenticationFailure(serviceName: String, reason: String) {
        Counter.builder("auth.failure")
            .tag("service", serviceName)
            .tag("reason", reason)
            .register(meterRegistry)
            .increment()
    }
    
    fun recordTokenValidation(duration: Long) {
        Timer.builder("auth.token.validation")
            .publishPercentiles(0.5, 0.95, 0.99)
            .register(meterRegistry)
            .record(duration, TimeUnit.MILLISECONDS)
    }
}
```

## Common Pitfalls

1. **Hardcoded Credentials**: Never hardcode service secrets
2. **No Token Expiration**: Tokens should expire
3. **No Token Refresh**: Implement token refresh mechanism
4. **Missing Validation**: Always validate tokens
5. **No Monitoring**: Can't detect authentication issues
6. **Weak Secrets**: Use strong, randomly generated secrets
7. **No Audit Logging**: Track authentication attempts

## Related Patterns

- [API Gateway Patterns](./api-gateway-patterns.md)
- [Synchronous REST Communication](./synchronous-rest-communication.md)
- [Service Mesh Integration](./service-mesh-integration.md)
- [Distributed Tracing](./distributed-tracing-correlation.md)
