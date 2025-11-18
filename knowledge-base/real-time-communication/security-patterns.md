# Security Patterns for Real-Time Communication

This guide covers authentication, authorization, encryption, rate limiting, and security best practices for real-time systems.

## Authentication

### JWT Authentication for WebSocket

```kotlin
// JwtWebSocketInterceptor.kt
import org.springframework.messaging.Message
import org.springframework.messaging.MessageChannel
import org.springframework.messaging.simp.stomp.StompCommand
import org.springframework.messaging.simp.stomp.StompHeaderAccessor
import org.springframework.messaging.support.ChannelInterceptor
import org.springframework.stereotype.Component

@Component
class JwtWebSocketInterceptor(
    private val jwtTokenProvider: JwtTokenProvider
) : ChannelInterceptor {
    
    override fun preSend(message: Message<*>, channel: MessageChannel): Message<*>? {
        val accessor = StompHeaderAccessor.wrap(message)
        
        if (accessor.command == StompCommand.CONNECT) {
            val token = accessor.getFirstNativeHeader("Authorization")
                ?.removePrefix("Bearer ")
            
            if (token == null) {
                throw SecurityException("Missing authentication token")
            }
            
            try {
                val claims = jwtTokenProvider.validateToken(token)
                val userId = claims.subject
                val tenantId = claims.get("tenantId", String::class.java)
                
                accessor.sessionAttributes?.put("userId", userId)
                accessor.sessionAttributes?.put("tenantId", tenantId)
            } catch (e: Exception) {
                throw SecurityException("Invalid token: ${e.message}")
            }
        }
        
        return message
    }
}

// JwtTokenProvider.kt
@Component
class JwtTokenProvider(
    @Value("\${jwt.secret}") private val secret: String,
    @Value("\${jwt.expiration}") private val expiration: Long
) {
    
    fun generateToken(userId: String, tenantId: String): String {
        val now = Date()
        val expiryDate = Date(now.time + expiration)
        
        return Jwts.builder()
            .setSubject(userId)
            .claim("tenantId", tenantId)
            .setIssuedAt(now)
            .setExpiration(expiryDate)
            .signWith(SignatureAlgorithm.HS512, secret)
            .compact()
    }
    
    fun validateToken(token: String): Claims {
        return Jwts.parser()
            .setSigningKey(secret)
            .parseClaimsJws(token)
            .body
    }
}
```

### OAuth2 for WebSocket

```kotlin
// OAuth2WebSocketConfig.kt
import org.springframework.context.annotation.Configuration
import org.springframework.security.oauth2.config.annotation.web.configuration.EnableResourceServer
import org.springframework.security.oauth2.config.annotation.web.configuration.ResourceServerConfigurerAdapter
import org.springframework.security.config.http.SessionCreationPolicy

@Configuration
@EnableResourceServer
class OAuth2WebSocketConfig : ResourceServerConfigurerAdapter() {
    
    override fun configure(http: HttpSecurity) {
        http
            .sessionManagement()
            .sessionCreationPolicy(SessionCreationPolicy.STATELESS)
            .and()
            .authorizeRequests()
            .antMatchers("/ws/**").authenticated()
            .anyRequest().permitAll()
    }
}
```

---

## Authorization

### Message-Level Authorization

```kotlin
// AuthorizedMessageController.kt
import org.springframework.messaging.handler.annotation.MessageMapping
import org.springframework.messaging.simp.SimpMessageHeaderAccessor
import org.springframework.stereotype.Controller

@Controller
class AuthorizedMessageController {
    
    @MessageMapping("/chat/send")
    fun sendMessage(
        @Payload message: ChatMessage,
        headerAccessor: SimpMessageHeaderAccessor
    ) {
        val userId = headerAccessor.getSessionAttributes()?.get("userId") as? String
        val tenantId = headerAccessor.getSessionAttributes()?.get("tenantId") as? String
        
        // Verify user has permission to send to this channel
        if (!hasPermission(userId, tenantId, message.channel)) {
            throw SecurityException("Unauthorized access to channel")
        }
        
        message.sender = userId
        message.tenantId = tenantId
        
        // Process message
    }
    
    private fun hasPermission(userId: String?, tenantId: String?, channel: String): Boolean {
        // Check user permissions
        return true
    }
}
```

### Role-Based Access Control

```kotlin
// RoleBasedAccessControl.kt
import org.springframework.security.access.prepost.PreAuthorize
import org.springframework.stereotype.Service

@Service
class RoleBasedAccessControl {
    
    @PreAuthorize("hasRole('ADMIN')")
    fun broadcastToAll(message: String) {
        // Only admins can broadcast to all
    }
    
    @PreAuthorize("hasRole('USER')")
    fun sendPrivateMessage(recipientId: String, message: String) {
        // Users can send private messages
    }
    
    @PreAuthorize("hasAnyRole('MODERATOR', 'ADMIN')")
    fun deleteMessage(messageId: String) {
        // Moderators and admins can delete messages
    }
}
```

---

## Encryption

### TLS/SSL Configuration

```kotlin
// TlsConfiguration.kt
import org.springframework.boot.web.embedded.tomcat.TomcatServletWebServerFactory
import org.springframework.boot.web.server.WebServerFactoryCustomizer
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration
import org.apache.catalina.connector.Connector
import org.apache.coyote.http11.Http11NioProtocol

@Configuration
class TlsConfiguration {
    
    @Bean
    fun webServerFactoryCustomizer(): WebServerFactoryCustomizer<TomcatServletWebServerFactory> {
        return WebServerFactoryCustomizer { factory ->
            val connector = Connector("org.apache.coyote.http11.Http11NioProtocol")
            val protocol = connector.protocolHandler as Http11NioProtocol
            
            protocol.scheme = "https"
            protocol.secure = true
            protocol.sslProtocol = "TLSv1.2"
            protocol.keystoreFile = "classpath:keystore.jks"
            protocol.keystorePass = "password"
            
            factory.addAdditionalTomcatConnectors(connector)
        }
    }
}
```

### Message Encryption

```kotlin
// MessageEncryption.kt
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import java.util.*

class MessageEncryption {
    
    private val cipher = Cipher.getInstance("AES")
    private val keyGenerator = KeyGenerator.getInstance("AES")
    
    init {
        keyGenerator.init(256)
    }
    
    fun encryptMessage(message: String, key: SecretKey): String {
        cipher.init(Cipher.ENCRYPT_MODE, key)
        val encryptedBytes = cipher.doFinal(message.toByteArray())
        return Base64.getEncoder().encodeToString(encryptedBytes)
    }
    
    fun decryptMessage(encryptedMessage: String, key: SecretKey): String {
        cipher.init(Cipher.DECRYPT_MODE, key)
        val decodedBytes = Base64.getDecoder().decode(encryptedMessage)
        val decryptedBytes = cipher.doFinal(decodedBytes)
        return String(decryptedBytes)
    }
    
    fun generateKey(): SecretKey {
        return keyGenerator.generateKey()
    }
}
```

---

## Rate Limiting

### Token Bucket Rate Limiter

```kotlin
// TokenBucketRateLimiter.kt
import java.util.concurrent.ConcurrentHashMap
import java.time.Instant

class TokenBucketRateLimiter(
    private val capacity: Int,
    private val refillRate: Int,  // tokens per second
    private val refillInterval: Long = 1000  // milliseconds
) {
    
    private val buckets = ConcurrentHashMap<String, TokenBucket>()
    
    fun allowRequest(clientId: String): Boolean {
        val bucket = buckets.computeIfAbsent(clientId) {
            TokenBucket(capacity, refillRate, refillInterval)
        }
        
        return bucket.tryConsume()
    }
    
    private class TokenBucket(
        private val capacity: Int,
        private val refillRate: Int,
        private val refillInterval: Long
    ) {
        private var tokens = capacity.toDouble()
        private var lastRefillTime = System.currentTimeMillis()
        
        fun tryConsume(): Boolean {
            refill()
            
            return if (tokens >= 1) {
                tokens--
                true
            } else {
                false
            }
        }
        
        private fun refill() {
            val now = System.currentTimeMillis()
            val timePassed = now - lastRefillTime
            val tokensToAdd = (timePassed / refillInterval) * refillRate
            
            tokens = minOf(capacity.toDouble(), tokens + tokensToAdd)
            lastRefillTime = now
        }
    }
}

// Rate Limiter Interceptor
@Component
class RateLimitingInterceptor(
    private val rateLimiter: TokenBucketRateLimiter
) : ChannelInterceptor {
    
    override fun preSend(message: Message<*>, channel: MessageChannel): Message<*>? {
        val accessor = StompHeaderAccessor.wrap(message)
        val clientId = accessor.sessionId ?: return message
        
        if (!rateLimiter.allowRequest(clientId)) {
            throw SecurityException("Rate limit exceeded")
        }
        
        return message
    }
}
```

---

## CORS Configuration

### WebSocket CORS

```kotlin
// CorsConfiguration.kt
import org.springframework.context.annotation.Configuration
import org.springframework.web.servlet.config.annotation.CorsRegistry
import org.springframework.web.servlet.config.annotation.WebMvcConfigurer

@Configuration
class CorsConfiguration : WebMvcConfigurer {
    
    override fun addCorsMappings(registry: CorsRegistry) {
        registry.addMapping("/ws/**")
            .allowedOrigins("https://example.com", "https://app.example.com")
            .allowedMethods("GET", "POST")
            .allowedHeaders("*")
            .allowCredentials(true)
            .maxAge(3600)
    }
}
```

---

## Input Validation

### Message Validation

```kotlin
// MessageValidator.kt
import javax.validation.constraints.*

data class ChatMessage(
    @NotBlank(message = "Sender cannot be blank")
    val sender: String,
    
    @NotBlank(message = "Content cannot be blank")
    @Size(min = 1, max = 1000, message = "Content must be between 1 and 1000 characters")
    val content: String,
    
    @NotBlank(message = "Channel cannot be blank")
    val channel: String,
    
    val timestamp: Long = System.currentTimeMillis()
)

// Validation in Controller
@Controller
class ValidatedChatController {
    
    @MessageMapping("/chat/send")
    fun sendMessage(
        @Payload @Valid message: ChatMessage,
        headerAccessor: SimpMessageHeaderAccessor
    ) {
        // Message is validated before reaching this method
    }
}
```

---

## Security Best Practices

### Checklist

```kotlin
/**
 * WebSocket Security Checklist:
 * 
 * ✓ Use WSS (WebSocket Secure) with TLS
 * ✓ Implement JWT or OAuth2 authentication
 * ✓ Validate all incoming messages
 * ✓ Implement rate limiting
 * ✓ Use CORS properly
 * ✓ Implement authorization checks
 * ✓ Sanitize user input
 * ✓ Log security events
 * ✓ Monitor for suspicious activity
 * ✓ Implement CSRF protection
 * ✓ Use secure session management
 * ✓ Implement message encryption if needed
 * ✓ Regular security audits
 * ✓ Keep dependencies updated
 */
```

---

## Related Guides

- [WebSocket Patterns](./websocket-patterns.md)
- [Multi-Tenant Real-Time](./multi-tenant-real-time.md)
- [Observability & Metrics](./observability-metrics.md)

---

**Last Updated**: November 2025
**Research Sources**:

- OWASP WebSocket Security
- Spring Security Documentation
- JWT Best Practices
- OAuth2 Specification
