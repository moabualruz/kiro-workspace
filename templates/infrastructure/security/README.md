# Security Configuration Templates

This directory contains reusable security configuration templates for Spring Boot applications.

## Overview

These templates follow security best practices including:

- **JWT Authentication**: Token-based authentication
- **OAuth2 Integration**: OAuth2 provider support
- **RBAC**: Role-based access control
- **Password Security**: Argon2id hashing
- **CORS Configuration**: Cross-origin resource sharing
- **HTTPS**: Secure communication
- **Rate Limiting**: Protection against abuse

## Templates

- `jwt-security-config.kt` - JWT authentication configuration
- `oauth2-security-config.kt` - OAuth2 configuration
- `password-encoder.kt` - Password encoding with Argon2id
- `cors-config.kt` - CORS configuration

## JWT Authentication

### Configuration

```kotlin
@Configuration
@EnableWebSecurity
class JwtSecurityConfig(
  private val jwtProvider: JwtProvider
) {
  @Bean
  fun securityFilterChain(http: HttpSecurity): SecurityFilterChain {
    http
      .csrf { it.disable() }
      .authorizeHttpRequests {
        it.requestMatchers("/api/v1/auth/**").permitAll()
          .requestMatchers("/api/v1/users/**").authenticated()
          .anyRequest().authenticated()
      }
      .addFilterBefore(JwtAuthenticationFilter(jwtProvider), UsernamePasswordAuthenticationFilter::class.java)
    return http.build()
  }
}
```

### Token Structure

```
eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.
eyJzdWIiOiJ1c2VyXzEyMyIsInRlbmFudElkIjoiYWNtZV9jb3JwIiwicm9sZXMiOlsiQURNSU4iXSwiaWF0IjoxNjczNzc2MDAwfQ.
signature
```

## OAuth2 Integration

### Configuration

```kotlin
@Configuration
@EnableOAuth2Client
class OAuth2Config {
  @Bean
  fun oauth2RestTemplate(oauth2ClientContext: OAuth2ClientContext): OAuth2RestTemplate {
    return OAuth2RestTemplate(googleClientResource(), oauth2ClientContext)
  }
}
```

## Password Security

### Argon2id Hashing

```kotlin
@Configuration
class PasswordEncoderConfig {
  @Bean
  fun passwordEncoder(): PasswordEncoder {
    return Argon2PasswordEncoder(
      saltLength = 16,
      hashLength = 32,
      parallelism = 1,
      memory = 4096,
      iterations = 3
    )
  }
}
```

## RBAC (Role-Based Access Control)

### Authorization

```kotlin
@GetMapping("/{id}")
@PreAuthorize("hasRole('ADMIN') or @userService.isOwner(#id)")
fun getUser(@PathVariable id: String): ResponseEntity<UserResponse> {
  // Only ADMIN or user owner can access
}
```

## CORS Configuration

### Setup

```kotlin
@Configuration
class CorsConfig {
  @Bean
  fun corsConfigurationSource(): CorsConfigurationSource {
    val config = CorsConfiguration()
    config.allowedOrigins = listOf("https://example.com")
    config.allowedMethods = listOf("GET", "POST", "PUT", "DELETE")
    config.allowedHeaders = listOf("*")
    config.allowCredentials = true

    val source = UrlBasedCorsConfigurationSource()
    source.registerCorsConfiguration("/api/**", config)
    return source
  }
}
```

## Best Practices

### 1. Use HTTPS

Always use HTTPS in production:

```yaml
server:
  ssl:
    key-store: classpath:keystore.p12
    key-store-password: ${SSL_KEYSTORE_PASSWORD}
    key-store-type: PKCS12
```

### 2. Secure Headers

Add security headers:

```kotlin
http.headers {
  contentSecurityPolicy { it.policyDirectives = "default-src 'self'" }
  xssProtection { }
  frameOptions { it.sameOrigin() }
}
```

### 3. Rate Limiting

Protect against brute force attacks:

```kotlin
@Component
class RateLimitingFilter : OncePerRequestFilter() {
  override fun doFilterInternal(
    request: HttpServletRequest,
    response: HttpServletResponse,
    filterChain: FilterChain
  ) {
    val key = request.remoteAddr
    if (rateLimiter.isAllowed(key)) {
      filterChain.doFilter(request, response)
    } else {
      response.status = HttpStatus.TOO_MANY_REQUESTS.value()
    }
  }
}
```

### 4. Secrets Management

Use environment variables for secrets:

```kotlin
@Configuration
class SecretsConfig {
  @Value("\${JWT_SECRET}")
  private lateinit var jwtSecret: String

  @Value("\${DB_PASSWORD}")
  private lateinit var dbPassword: String
}
```

## Integration with Spring Boot

See `boilerplates/kotlin-spring-boot-enterprise/` for complete examples of:

- JWT configuration
- OAuth2 setup
- Password encoding
- CORS configuration
- Authorization rules

## References

- [Spring Security Documentation](https://spring.io/projects/spring-security)
- [JWT Best Practices](https://tools.ietf.org/html/rfc8725)
- [OWASP Security Guidelines](https://owasp.org/www-project-top-ten/)
- [Argon2 Password Hashing](https://github.com/P-H-C/phc-winner-argon2)
