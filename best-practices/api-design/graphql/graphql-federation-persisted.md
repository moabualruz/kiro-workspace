# GraphQL Federation with Persisted Queries

## Overview

GraphQL Federation allows multiple GraphQL services to be composed into a single unified schema. Persisted queries in federated architectures require coordination across services to ensure queries are registered and available on all relevant subgraphs.

## Federation Basics

### Architecture

```
┌─────────────────────────────────────┐
│      Apollo Gateway (Router)        │
│  (Composes subgraph schemas)        │
└──────────────┬──────────────────────┘
               │
       ┌───────┼───────┐
       │       │       │
   ┌───▼──┐ ┌──▼──┐ ┌──▼──┐
   │Users │ │Posts│ │Auth │
   │Service│ │Service│ │Service│
   └──────┘ └─────┘ └─────┘
```

### Key Concepts

- **Subgraph**: Individual GraphQL service
- **Supergraph**: Unified schema composed from subgraphs
- **Entity**: Type that can be referenced across subgraphs
- **Reference**: Link between entities in different subgraphs

## Persisted Queries in Federation

### Challenge

In federated architectures, persisted queries must be:

1. **Registered on Gateway**: Query hash stored in gateway cache
2. **Routed to Subgraphs**: Query fragments routed to correct services
3. **Coordinated**: Ensure consistency across services
4. **Versioned**: Handle schema changes across services

### Solution: Federated Query Registry

```
┌──────────────────────────────────────┐
│   Federated Query Registry           │
│  (Central persisted query store)     │
└──────────────┬───────────────────────┘
               │
       ┌───────┼───────┐
       │       │       │
   ┌───▼──┐ ┌──▼──┐ ┌──▼──┐
   │Users │ │Posts│ │Auth │
   │Service│ │Service│ │Service│
   └──────┘ └─────┘ └─────┘
```

## Implementation

### 1. Gateway Configuration

```kotlin
// Apollo Gateway with persisted queries
@Configuration
class ApolloGatewayConfiguration {
    
    @Bean
    fun apolloGateway(
        persistedQueryRegistry: PersistedQueryRegistry
    ): ApolloGateway {
        return ApolloGateway(
            supergraphSdl = loadSupergraphSdl(),
            buildServiceList = { buildServiceList() },
            persistedQueryCache = persistedQueryRegistry.getCache()
        )
    }
    
    private fun buildServiceList(): List<ServiceDefinition> {
        return listOf(
            ServiceDefinition(
                name = "users",
                url = "http://users-service:4001/graphql"
            ),
            ServiceDefinition(
                name = "posts",
                url = "http://posts-service:4002/graphql"
            ),
            ServiceDefinition(
                name = "auth",
                url = "http://auth-service:4003/graphql"
            )
        )
    }
}
```

### 2. Persisted Query Registry

```kotlin
@Component
class PersistedQueryRegistry(
    private val redisTemplate: RedisTemplate<String, PersistedQuery>
) {
    
    companion object {
        const val REGISTRY_KEY_PREFIX = "graphql:persisted-queries"
    }
    
    fun registerQuery(
        hash: String,
        query: String,
        operationName: String,
        subgraphs: Set<String>
    ): PersistedQuery {
        val persistedQuery = PersistedQuery(
            hash = hash,
            query = query,
            operationName = operationName,
            subgraphs = subgraphs,
            registeredAt = System.currentTimeMillis()
        )
        
        val key = "$REGISTRY_KEY_PREFIX:$hash"
        redisTemplate.opsForValue().set(key, persistedQuery, Duration.ofDays(30))
        
        logger.info("Registered persisted query: $hash for subgraphs: $subgraphs")
        
        return persistedQuery
    }
    
    fun getQuery(hash: String): PersistedQuery? {
        val key = "$REGISTRY_KEY_PREFIX:$hash"
        return redisTemplate.opsForValue().get(key)
    }
    
    fun getCache(): PersistedQueryCache {
        return FederatedPersistedQueryCache(this)
    }
}

data class PersistedQuery(
    val hash: String,
    val query: String,
    val operationName: String,
    val subgraphs: Set<String>,
    val registeredAt: Long
)
```

### 3. Query Routing

```kotlin
@Component
class FederatedQueryRouter(
    private val registry: PersistedQueryRegistry,
    private val schemaAnalyzer: SchemaAnalyzer
) {
    
    fun routeQuery(
        hash: String,
        query: String
    ): QueryRoutingPlan {
        val persistedQuery = registry.getQuery(hash)
            ?: throw PersistedQueryNotFound(hash)
        
        // Analyze which subgraphs are needed
        val requiredSubgraphs = schemaAnalyzer.analyzeQuery(query)
        
        // Verify all required subgraphs are registered
        if (!persistedQuery.subgraphs.containsAll(requiredSubgraphs)) {
            throw SubgraphMismatch(
                expected = requiredSubgraphs,
                registered = persistedQuery.subgraphs
            )
        }
        
        return QueryRoutingPlan(
            hash = hash,
            query = query,
            subgraphs = requiredSubgraphs,
            plan = createExecutionPlan(query, requiredSubgraphs)
        )
    }
    
    private fun createExecutionPlan(
        query: String,
        subgraphs: Set<String>
    ): ExecutionPlan {
        // Create plan for executing query across subgraphs
        return ExecutionPlan(
            steps = subgraphs.map { subgraph ->
                ExecutionStep(
                    subgraph = subgraph,
                    query = extractSubgraphQuery(query, subgraph)
                )
            }
        )
    }
    
    private fun extractSubgraphQuery(
        query: String,
        subgraph: String
    ): String {
        // Extract relevant parts of query for this subgraph
        // This is handled by Apollo Gateway's query planning
        return query
    }
}

data class QueryRoutingPlan(
    val hash: String,
    val query: String,
    val subgraphs: Set<String>,
    val plan: ExecutionPlan
)

data class ExecutionPlan(
    val steps: List<ExecutionStep>
)

data class ExecutionStep(
    val subgraph: String,
    val query: String
)
```

### 4. Gateway Handler

```kotlin
@RestController
@RequestMapping("/graphql")
class FederatedGraphQLController(
    private val gateway: ApolloGateway,
    private val router: FederatedQueryRouter,
    private val registry: PersistedQueryRegistry
) {
    
    @PostMapping
    fun executeQuery(
        @RequestBody request: GraphQLRequest,
        @RequestHeader("X-Client-ID") clientId: String
    ): ResponseEntity<GraphQLResponse> {
        return try {
            val hash = request.extensions?.persistedQuery?.sha256Hash
            
            val response = if (hash != null) {
                // Persisted query
                val persistedQuery = registry.getQuery(hash)
                    ?: return ResponseEntity.ok(
                        GraphQLResponse(
                            errors = listOf(
                                GraphQLError(
                                    message = "PersistedQueryNotFound",
                                    extensions = mapOf(
                                        "persistedQueryId" to hash,
                                        "classification" to "PersistedQueryNotFound"
                                    )
                                )
                            )
                        )
                    )
                
                // Route and execute
                val routingPlan = router.routeQuery(hash, persistedQuery.query)
                gateway.execute(routingPlan)
            } else if (request.query != null) {
                // Non-persisted query (development only)
                if (isDevelopmentMode()) {
                    gateway.execute(request)
                } else {
                    return ResponseEntity.ok(
                        GraphQLResponse(
                            errors = listOf(
                                GraphQLError("PersistedQueryOnly")
                            )
                        )
                    )
                }
            } else {
                return ResponseEntity.ok(
                    GraphQLResponse(
                        errors = listOf(
                            GraphQLError("No query provided")
                        )
                    )
                )
            }
            
            ResponseEntity.ok(response)
        } catch (e: Exception) {
            logger.error("Error executing federated query", e)
            ResponseEntity.ok(
                GraphQLResponse(
                    errors = listOf(
                        GraphQLError(e.message ?: "Unknown error")
                    )
                )
            )
        }
    }
}
```

### 5. Subgraph Configuration

Each subgraph should also support persisted queries:

```kotlin
// Users Service
@Configuration
class UsersGraphQLConfiguration {
    
    @Bean
    fun preparsedDocumentProvider(
        cache: AutomaticPersistedQueriesCache
    ): PreparsedDocumentProvider {
        return AutomaticPersistedQueriesProvider(cache)
    }
}

// Posts Service
@Configuration
class PostsGraphQLConfiguration {
    
    @Bean
    fun preparsedDocumentProvider(
        cache: AutomaticPersistedQueriesCache
    ): PreparsedDocumentProvider {
        return AutomaticPersistedQueriesProvider(cache)
    }
}
```

## Schema Coordination

### Versioning

```kotlin
@Component
class SchemaVersionManager {
    
    fun registerSchemaVersion(
        subgraph: String,
        schema: String,
        version: String
    ) {
        val key = "graphql:schema:$subgraph:$version"
        redisTemplate.opsForValue().set(key, schema, Duration.ofDays(30))
        
        // Update current version
        redisTemplate.opsForValue().set(
            "graphql:schema:$subgraph:current",
            version
        )
    }
    
    fun getSchemaVersion(subgraph: String): String? {
        return redisTemplate.opsForValue().get("graphql:schema:$subgraph:current")
    }
}
```

### Compatibility Checking

```kotlin
@Component
class SchemaCompatibilityChecker {
    
    fun checkCompatibility(
        oldSchema: String,
        newSchema: String
    ): CompatibilityResult {
        val oldDefs = parseSchema(oldSchema)
        val newDefs = parseSchema(newSchema)
        
        val breaking = findBreakingChanges(oldDefs, newDefs)
        val safe = findSafeChanges(oldDefs, newDefs)
        
        return CompatibilityResult(
            compatible = breaking.isEmpty(),
            breakingChanges = breaking,
            safeChanges = safe
        )
    }
    
    private fun findBreakingChanges(
        oldDefs: SchemaDefinitions,
        newDefs: SchemaDefinitions
    ): List<BreakingChange> {
        val breaking = mutableListOf<BreakingChange>()
        
        // Check for removed types
        for ((typeName, _) in oldDefs.types) {
            if (typeName !in newDefs.types) {
                breaking.add(
                    BreakingChange(
                        type = "RemovedType",
                        description = "Type $typeName was removed"
                    )
                )
            }
        }
        
        // Check for removed fields
        for ((typeName, oldType) in oldDefs.types) {
            val newType = newDefs.types[typeName] ?: continue
            
            for ((fieldName, _) in oldType.fields) {
                if (fieldName !in newType.fields) {
                    breaking.add(
                        BreakingChange(
                            type = "RemovedField",
                            description = "Field $typeName.$fieldName was removed"
                        )
                    )
                }
            }
        }
        
        return breaking
    }
}

data class CompatibilityResult(
    val compatible: Boolean,
    val breakingChanges: List<BreakingChange>,
    val safeChanges: List<SafeChange>
)

data class BreakingChange(
    val type: String,
    val description: String
)

data class SafeChange(
    val type: String,
    val description: String
)
```

## Monitoring

```kotlin
@Component
class FederatedQueryMetrics(
    private val meterRegistry: MeterRegistry
) {
    
    fun recordQueryExecution(
        hash: String,
        subgraphs: Set<String>,
        duration: Long
    ) {
        meterRegistry.timer("graphql.federated.query.duration")
            .record(duration, TimeUnit.MILLISECONDS)
        
        meterRegistry.gauge("graphql.federated.query.subgraphs", subgraphs.size)
        
        for (subgraph in subgraphs) {
            meterRegistry.counter("graphql.federated.subgraph.calls", "subgraph", subgraph)
                .increment()
        }
    }
    
    fun recordCacheHit(hash: String) {
        meterRegistry.counter("graphql.federated.cache.hits").increment()
    }
    
    fun recordCacheMiss(hash: String) {
        meterRegistry.counter("graphql.federated.cache.misses").increment()
    }
}
```

## Best Practices

### 1. Centralized Registry

Use a centralized registry for all persisted queries:

```kotlin
// All queries registered in one place
val registry = PersistedQueryRegistry(redisTemplate)
```

### 2. Schema Versioning

Version schemas to handle breaking changes:

```kotlin
// Track schema versions
schemaVersionManager.registerSchemaVersion(
    subgraph = "users",
    schema = userSchema,
    version = "1.0.0"
)
```

### 3. Gradual Rollout

Gradually migrate to federated persisted queries:

1. Deploy with hybrid mode (allow both)
2. Monitor query patterns
3. Update clients to use persisted queries
4. Enable persisted-only mode

### 4. Monitor Subgraph Health

```kotlin
@Component
class SubgraphHealthMonitor {
    
    fun checkSubgraphHealth(subgraph: String): HealthStatus {
        return try {
            val response = httpClient.get("$subgraph/health")
            if (response.statusCode == 200) {
                HealthStatus.HEALTHY
            } else {
                HealthStatus.UNHEALTHY
            }
        } catch (e: Exception) {
            HealthStatus.UNREACHABLE
        }
    }
}
```

### 5. Document Federation Setup

Document how persisted queries work in your federation:

```markdown
# Federated Persisted Queries

## Architecture

- Gateway: Apollo Gateway with persisted query support
- Registry: Redis-backed persisted query registry
- Subgraphs: Individual services with APQ support

## Query Flow

1. Client sends query hash to gateway
2. Gateway looks up query in registry
3. Gateway routes query to subgraphs
4. Subgraphs execute query fragments
5. Gateway composes results

## Adding New Queries

1. Write query in client code
2. Build tool extracts query and generates hash
3. Query automatically registered on first execution
4. Subsequent requests use hash only
```

## References

- [Apollo Federation Docs](https://www.apollographql.com/docs/federation/)
- [Apollo Gateway - Persisted Queries](https://www.apollographql.com/docs/apollo-server/performance/apq)
- [GraphQL Kotlin - Federation](https://expediagroup.github.io/graphql-kotlin/docs/server/federation/)
