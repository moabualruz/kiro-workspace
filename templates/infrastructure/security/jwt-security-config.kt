package {{PACKAGE_NAME}}.infrastructure.security

import io.jsonwebtoken.Claims
import io.jsonwebtoken.Jwts
import io.jsonwebtoken.SignatureAlgorithm
import io.jsonwebtoken.security.Keys
import jakarta.servlet.FilterChain
import jakarta.servlet.http.HttpServletRequest
import jakarta.servlet.http.HttpServletResponse
import org.springframework.beans.factory.annotation.Value
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration
import org.springframework.http.HttpHeaders
import org.springframework.security.authentication.UsernamePasswordAuthenticationToken
import org.springframework.security.config.annotation.method.configuration.EnableMethodSecurity
import org.springframework.security.config.annotation.web.builders.HttpSecurity
import org.springframework.security.config.annotation.web.configuration.EnableWebSecurity
import org.springframework.security.config.http.SessionCreationPolicy
import org.springframework.security.core.Authentication
import org.springframework.security.core.GrantedAuthority
import org.springframework.security.core.authority.SimpleGrantedAuthority
import org.springframework.security.core.context.SecurityContextHolder
import org.springframework.security.crypto.argon2.Argon2PasswordEncoder
import org.springframework.security.crypto.password.PasswordEncoder
import org.springframework.security.web.SecurityFilterChain
import org.springframework.security.web.authentication.UsernamePasswordAuthenticationFilter
import org.springframework.stereotype.Component
import org.springframework.web.filter.OncePerRequestFilter
import java.util.*

/**
 * JWT Security Configuration
 *
 * Configures Spring Security with JWT token-based authentication.
 */
@Configuration
@EnableWebSecurity
@EnableMethodSecurity(prePostEnabled = true)
class JwtSecurityConfig(
  private val jwtProvider: JwtProvider
) {

  @Bean
  fun securityFilterChain(http: HttpSecurity): SecurityFilterChain {
    http
      .csrf { it.disable() }
      .sessionManagement { it.sessionCreationPolicy(SessionCreationPolicy.STATELESS) }
      .authorizeHttpRequests { authz ->
        authz
          // Public endpoints
          .requestMatchers("/api/v1/auth/login").permitAll()
          .requestMatchers("/api/v1/auth/register").permitAll()
          .requestMatchers("/api/v1/auth/refresh").permitAll()
          .requestMatchers("/api/v1/health").permitAll()
          .requestMatchers("/swagger-ui/**").permitAll()
          .requestMatchers("/v3/api-docs/**").permitAll()
          // Protected endpoints
          .requestMatchers("/api/v1/**").authenticated()
          .anyRequest().authenticated()
      }
      .addFilterBefore(JwtAuthenticationFilter(jwtProvider), UsernamePasswordAuthenticationFilter::class.java)
      .exceptionHandling { exceptionHandling ->
        exceptionHandling
          .authenticationEntryPoint { request, response, authException ->
            response.sendError(HttpServletResponse.SC_UNAUTHORIZED, "Unauthorized")
          }
          .accessDeniedHandler { request, response, accessDeniedException ->
            response.sendError(HttpServletResponse.SC_FORBIDDEN, "Access Denied")
          }
      }

    return http.build()
  }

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

/**
 * JWT Provider
 *
 * Handles JWT token generation and validation
 */
@Component
class JwtProvider(
  @Value("\${jwt.secret:your-secret-key-change-in-production}")
  private val jwtSecret: String,

  @Value("\${jwt.expiration:86400000}")
  private val jwtExpiration: Long
) {

  private val key = Keys.hmacShaKeyFor(jwtSecret.toByteArray())

  /**
   * Generate JWT token
   */
  fun generateToken(userId: String, tenantId: String, roles: List<String>): String {
    val now = Date()
    val expiryDate = Date(now.time + jwtExpiration)

    return Jwts.builder()
      .setSubject(userId)
      .claim("tenantId", tenantId)
      .claim("roles", roles)
      .setIssuedAt(now)
      .setExpiration(expiryDate)
      .signWith(key, SignatureAlgorithm.HS512)
      .compact()
  }

  /**
   * Get user ID from token
   */
  fun getUserIdFromToken(token: String): String {
    return getClaimsFromToken(token).subject
  }

  /**
   * Get tenant ID from token
   */
  fun getTenantIdFromToken(token: String): String {
    return getClaimsFromToken(token).get("tenantId", String::class.java)
  }

  /**
   * Get roles from token
   */
  @Suppress("UNCHECKED_CAST")
  fun getRolesFromToken(token: String): List<String> {
    return getClaimsFromToken(token).get("roles", List::class.java) as List<String>
  }

  /**
   * Validate token
   */
  fun validateToken(token: String): Boolean {
    return try {
      Jwts.parserBuilder()
        .setSigningKey(key)
        .build()
        .parseClaimsJws(token)
      true
    } catch (e: Exception) {
      false
    }
  }

  /**
   * Get claims from token
   */
  private fun getClaimsFromToken(token: String): Claims {
    return Jwts.parserBuilder()
      .setSigningKey(key)
      .build()
      .parseClaimsJws(token)
      .body
  }
}

/**
 * JWT Authentication Filter
 *
 * Extracts JWT token from request and sets authentication context
 */
@Component
class JwtAuthenticationFilter(
  private val jwtProvider: JwtProvider
) : OncePerRequestFilter() {

  override fun doFilterInternal(
    request: HttpServletRequest,
    response: HttpServletResponse,
    filterChain: FilterChain
  ) {
    try {
      val token = extractTokenFromRequest(request)

      if (token != null && jwtProvider.validateToken(token)) {
        val userId = jwtProvider.getUserIdFromToken(token)
        val tenantId = jwtProvider.getTenantIdFromToken(token)
        val roles = jwtProvider.getRolesFromToken(token)

        val authorities: List<GrantedAuthority> = roles.map { SimpleGrantedAuthority("ROLE_$it") }
        val authentication = UsernamePasswordAuthenticationToken(userId, null, authorities)

        // Store tenant ID in request attribute for later use
        request.setAttribute("tenantId", tenantId)

        SecurityContextHolder.getContext().authentication = authentication
      }
    } catch (e: Exception) {
      logger.error("Could not set user authentication in security context", e)
    }

    filterChain.doFilter(request, response)
  }

  /**
   * Extract JWT token from Authorization header
   */
  private fun extractTokenFromRequest(request: HttpServletRequest): String? {
    val bearerToken = request.getHeader(HttpHeaders.AUTHORIZATION)
    return if (bearerToken != null && bearerToken.startsWith("Bearer ")) {
      bearerToken.substring(7)
    } else {
      null
    }
  }
}

/**
 * Tenant Context Holder
 *
 * Provides access to current tenant ID from security context
 */
@Component
class TenantContextHolder {

  fun getCurrentTenantId(): String {
    val authentication = SecurityContextHolder.getContext().authentication
    return authentication?.details?.toString() ?: throw IllegalStateException("No tenant context")
  }

  fun getCurrentUserId(): String {
    val authentication = SecurityContextHolder.getContext().authentication
    return authentication?.principal?.toString() ?: throw IllegalStateException("No user context")
  }

  fun getCurrentRoles(): List<String> {
    val authentication = SecurityContextHolder.getContext().authentication
    return authentication?.authorities?.map { it.authority.removePrefix("ROLE_") } ?: emptyList()
  }

  fun hasRole(role: String): Boolean {
    return getCurrentRoles().contains(role)
  }

  fun hasAnyRole(vararg roles: String): Boolean {
    return getCurrentRoles().any { it in roles }
  }
}
