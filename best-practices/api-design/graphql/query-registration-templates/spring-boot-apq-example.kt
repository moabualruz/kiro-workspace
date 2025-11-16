/**
 * Spring Boot GraphQL with Automatic Persisted Queries (APQ)
 * 
 * This example demonstrates how to implement APQ in a Spring Boot application
 * using graphql-kotlin and Redis caching.
 */

package com.example.graphql.config

import com.expediagroup.graphql.server.spring.GraphQLConfigurationProperties
import com.expediagroup.graphql.server.spring.execution.SpringGraphQLRequestHandler
import com.expediagroup.graphql.server.spring.subscriptions.ApolloSubscriptionOperationMessage
import com.expediagroup.graphql.server.spring.subscriptions.GraphQLSubscriptionHandler
import com.expediagroup.graphql.server.types.GraphQLRequest
import com.expediagroup.graphql.server.types.GraphQLResponse
import graphql.GraphQL
import graphql.schema.GraphQLSchema
import org.springframework.boot.autoconfigure.condition.ConditionalOnProperty
import org.springframework.cache.annotation.Cacheable
import org.springframework.context.annotation.Bean
import org.springframework.context.annotation.Configuration
import org.springframework.data.redis.core.RedisTemplate
import org.springframework.web.bind.annotation.PostMapping
import org.springframework.web.bind.annotation.RequestBody
import org.springframework.web.bind.annotation.RequestHeader
import org.springframework.web.bind.annotation.RestController
import java.util.concurrent.CompletableFuture

/**
 * Configuration for Automatic Persisted Queries
 */
@Configuration
class APQConfiguration {
    
    /**
     * Enable APQ in application.yml:
     * 
     * graphql:
     *   automaticPersistedQueries:
     *     enabled: true
     *     cache:
     *       type: redis
     *       ttl: 86400
     */
    
    @Bean
    @ConditionalOnProperty(
        name = "graphql.automaticPersistedQueries.enabled",
        havingValue = "true"
    )
    fun apqCache(
        redisTemplate: RedisTemplate<String, String>
    ): APQCache {
        return RedisAPQCache(redisTemplate)
    }
}

/**
 * APQ Cache interface
 */
interface APQCache {
    fun getQuery(hash: String): String?
    fun cacheQuery(hash: String, query: String): Boolean
    fun validateHash(hash: String, query: String): Boolean
}

/**
 * Redis-backed APQ cache implementation
 */
class RedisAPQCache(
    private val redisTemplate: RedisTemplate<String, String>
) : APQCache {
    
    companion object {
        const val CACHE_KEY_PREFIX = "graphql:apq:"
        const val CACHE_TTL_SECONDS = 86400L // 24 hours
    }
    
    override fun getQuery(hash: String): String? {
        val key = "$CACHE_KEY_PREFIX$hash"
        return redisTemplate.opsForValue().get(key)
    }
    
    override fun cacheQuery(hash: String, query: String): Boolean {
        return try {
            val key = "$CACHE_KEY_PREFIX$hash"
            redisTemplate.opsForValue().set(
                key,
                query,
                java.time.Duration.ofSeconds(CACHE_TTL_SECONDS)
            )
            true
        } catch (e: Exception) {
            false
        }
    }
    
    override fun validateHash(hash: String, query: String): Boolean {
        val calculatedHash = calculateSHA256(query)
        return calculatedHash == hash
    }
    
    private fun calculateSHA256(input: String): String {
        val digest = java.security.MessageDigest.getInstance("SHA-256")
        val hashBytes = digest.digest(input.toByteArray())
        return hashBytes.joinToString("") { "%02x".format(it) }
    }
}

/**
 * In-memory APQ cache for development
 */
class InMemoryAPQCache : APQCache {
    
    private val cache = mutableMapOf<String, String>()
    
    override fun getQuery(hash: String): String? = cache[hash]
    
    override fun cacheQuery(hash: String, query: String): Boolean {
        cache[hash] = query
        return true
    }
    
    override fun validateHash(hash: String, query: String): Boolean {
        val calculatedHash = calculateSHA256(query)
        return calculatedHash == hash
    }
    
    private fun calculateSHA256(input: String): String {
        val digest = java.security.MessageDigest.getInstance("SHA-256")
        val hashBytes = digest.digest(input.toByteArray())
        return hashBytes.joinToString("") { "%02x".format(it) }
    }
}

/**
 * GraphQL request with APQ support
 */
data class APQGraphQLRequest(
    val query: String? = null,
    val operationName: String? = null,
    val variables: Map<String, Any>? = null,
    val extensions: Map<String, Any>? = null
) {
    fun getPersistedQueryHash(): String? {
        val persistedQuery = extensions?.get("persistedQuery") as? Map<*, *>
        return persistedQuery?.get("sha256Hash") as? String
    }
}

/**
 * GraphQL response with APQ metadata
 */
data class APQGraphQLResponse(
    val data: Any? = null,
    val errors: List<GraphQLError>? = null,
    val extensions: Map<String, Any>? = null
)

data class GraphQLError(
    val message: String,
    val extensions: Map<String, Any>? = null
)

/**
 * GraphQL controller with APQ support
 */
@RestController
class APQGraphQLController(
    private val graphQL: GraphQL,
    private val apqCache: APQCache
) {
    
    @PostMapping("/graphql")
    fun executeQuery(
        @RequestBody request: APQGraphQLRequest,
        @RequestHeader("X-Client-ID", required = false) clientId: String?
    ): APQGraphQLResponse {
        return try {
            val persistedQueryHash = request.getPersistedQueryHash()
            
            val queryString = when {
                // Case 1: Persisted query hash provided
                persistedQueryHash != null -> {
                    val cachedQuery = apqCache.getQuery(persistedQueryHash)
                    
                    if (cachedQuery != null) {
                        // Query found in cache
                        cachedQuery
                    } else if (request.query != null) {
                        // Query not in cache, but full query provided
                        // Validate hash matches query
                        if (!apqCache.validateHash(persistedQueryHash, request.query)) {
                            return APQGraphQLResponse(
                                errors = listOf(
                                    GraphQLError(
                                        message = "PersistedQueryIdInvalid",
                                        extensions = mapOf(
                                            "persistedQueryId" to persistedQueryHash,
                                            "classification" to "PersistedQueryIdInvalid"
                                        )
                                    )
                                )
                            )
                        }
                        
                        // Cache the query
                        apqCache.cacheQuery(persistedQueryHash, request.query)
                        request.query
                    } else {
                        // Query not in cache and no full query provided
                        return APQGraphQLResponse(
                            errors = listOf(
                                GraphQLError(
                                    message = "PersistedQueryNotFound",
                                    extensions = mapOf(
                                        "persistedQueryId" to persistedQueryHash,
                                        "classification" to "PersistedQueryNotFound"
                                    )
                                )
                            )
                        )
                    }
                }
                
                // Case 2: Full query provided (no hash)
                request.query != null -> request.query
                
                // Case 3: Neither hash nor query provided
                else -> {
                    return APQGraphQLResponse(
                        errors = listOf(
                            GraphQLError(
                                message = "No query provided"
                            )
                        )
                    )
                }
            }
            
            // Execute the query
            val executionInput = graphql.execution.ExecutionInput.newExecutionInput()
                .query(queryString)
                .operationName(request.operationName)
                .variables(request.variables ?: emptyMap())
                .build()
            
            val executionResult = graphQL.execute(executionInput)
            
            APQGraphQLResponse(
                data = executionResult.getData(),
                errors = executionResult.errors?.map {
                    GraphQLError(
                        message = it.message,
                        extensions = it.extensions
                    )
                },
                extensions = mapOf(
                    "tracing" to executionResult.extensions?.get("tracing")
                ).filterValues { it != null }
            )
        } catch (e: Exception) {
            APQGraphQLResponse(
                errors = listOf(
                    GraphQLError(
                        message = e.message ?: "Unknown error"
                    )
                )
            )
        }
    }
}

/**
 * Metrics for APQ monitoring
 */
@org.springframework.stereotype.Component
class APQMetrics(
    private val meterRegistry: io.micrometer.core.instrument.MeterRegistry
) {
    
    fun recordCacheHit() {
        meterRegistry.counter("graphql.apq.cache.hits").increment()
    }
    
    fun recordCacheMiss() {
        meterRegistry.counter("graphql.apq.cache.misses").increment()
    }
    
    fun recordQueryRegistration() {
        meterRegistry.counter("graphql.apq.queries.registered").increment()
    }
    
    fun recordInvalidHash() {
        meterRegistry.counter("graphql.apq.invalid.hashes").increment()
    }
    
    fun recordQueryExecution(duration: Long) {
        meterRegistry.timer("graphql.apq.query.execution")
            .record(duration, java.util.concurrent.TimeUnit.MILLISECONDS)
    }
}

/**
 * Application configuration
 */
@Configuration
class GraphQLConfiguration {
    
    @Bean
    fun graphQL(schema: GraphQLSchema): GraphQL {
        return GraphQL.newGraphQL(schema).build()
    }
}

/**
 * Application properties for APQ
 * 
 * application.yml:
 * 
 * graphql:
 *   automaticPersistedQueries:
 *     enabled: true
 *     cache:
 *       type: redis  # or in-memory
 *       ttl: 86400   # 24 hours
 * 
 * spring:
 *   redis:
 *     host: localhost
 *     port: 6379
 *     timeout: 2000
 */
