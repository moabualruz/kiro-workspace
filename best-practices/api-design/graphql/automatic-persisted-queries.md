# Automatic Persisted Queries (APQ)

## Overview

Automatic Persisted Queries (APQ) is a protocol that enables clients to automatically register GraphQL queries with the server on first execution. Subsequent requests use only the query hash, reducing payload size without requiring build-time configuration.

APQ was created by Apollo and is now supported by most GraphQL servers and clients.

## How APQ Works

### Request Flow

#### First Request (Query Registration)

Client sends both query string and hash:

```json
{
  "query": "query GetUser($id: ID!) { user(id: $id) { id name email } }",
  "variables": { "id": "user-123" },
  "extensions": {
    "persistedQuery": {
      "version": 1,
      "sha256Hash": "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6"
    }
  }
}
```

Server validates hash matches query string, caches query, and returns result.

#### Subsequent Requests (Query Execution)

Client sends only hash:

```json
{
  "variables": { "id": "user-456" },
  "extensions": {
    "persistedQuery": {
      "version": 1,
      "sha256Hash": "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6"
    }
  }
}
```

Server looks up query by hash and executes it.

#### Cache Miss (Retry)

If server doesn't have query cached:

```json
{
  "errors": [
    {
      "message": "PersistedQueryNotFound",
      "extensions": {
        "persistedQueryId": "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6",
        "classification": "PersistedQueryNotFound"
      }
    }
  ]
}
```

Client retries with full query string.

## Server Implementation

### Spring Boot with GraphQL Kotlin

#### 1. Add Dependencies

```gradle
dependencies {
    implementation 'com.expediagroup:graphql-kotlin-spring-server:8.x.x'
    implementation 'com.expediagroup:graphql-kotlin-automatic-persisted-queries:8.x.x'
}
```

#### 2. Enable APQ in Configuration

```yaml
# application.yml
graphql:
  automaticPersistedQueries:
    enabled: true
    cache:
      type: redis  # or caffeine, in-memory
```

#### 3. Configure Cache

**In-Memory Cache (Development)**:

```kotlin
@Configuration
class GraphQLConfiguration {
    
    @Bean
    fun automaticPersistedQueriesCache(): AutomaticPersistedQueriesCache {
        return DefaultAutomaticPersistedQueriesCache()
    }
}
```

**Redis Cache (Production)**:

```kotlin
@Configuration
class GraphQLConfiguration {
    
    @Bean
    fun automaticPersistedQueriesCache(
        redisTemplate: RedisTemplate<String, PreparsedDocumentEntry>
    ): AutomaticPersistedQueriesCache {
        return RedisAutomaticPersistedQueriesCache(redisTemplate)
    }
}

class RedisAutomaticPersistedQueriesCache(
    private val redisTemplate: RedisTemplate<String, PreparsedDocumentEntry>
) : AutomaticPersistedQueriesCache {
    
    override fun getOrElse(
        key: String,
        supplier: () -> PreparsedDocumentEntry
    ): CompletableFuture<PreparsedDocumentEntry> {
        return CompletableFuture.supplyAsync {
            val cached = redisTemplate.opsForValue().get(key)
            if (cached != null) {
                cached
            } else {
                val entry = supplier()
                redisTemplate.opsForValue().set(key, entry, Duration.ofHours(24))
                entry
            }
        }
    }
}
```

**Caffeine Cache (Hybrid)**:

```kotlin
@Configuration
class GraphQLConfiguration {
    
    @Bean
    fun automaticPersistedQueriesCache(): AutomaticPersistedQueriesCache {
        val cache = Caffeine.newBuilder()
            .maximumSize(10000)
            .expireAfterWrite(24, TimeUnit.HOURS)
            .build<String, PreparsedDocumentEntry>()
        
        return CaffeineAutomaticPersistedQueriesCache(cache)
    }
}

class CaffeineAutomaticPersistedQueriesCache(
    private val cache: Cache<String, PreparsedDocumentEntry>
) : AutomaticPersistedQueriesCache {
    
    override fun getOrElse(
        key: String,
        supplier: () -> PreparsedDocumentEntry
    ): CompletableFuture<PreparsedDocumentEntry> {
        return CompletableFuture.completedFuture(
            cache.get(key) { supplier() }
        )
    }
}
```

#### 4. Handle APQ Errors

```kotlin
@ControllerAdvice
class GraphQLExceptionHandler {
    
    @ExceptionHandler(PersistedQueryNotFound::class)
    fun handlePersistedQueryNotFound(
        ex: PersistedQueryNotFound
    ): ResponseEntity<GraphQLResponse> {
        return ResponseEntity.ok(
            GraphQLResponse(
                errors = listOf(
                    GraphQLError(
                        message = "PersistedQueryNotFound",
                        extensions = mapOf(
                            "persistedQueryId" to ex.persistedQueryId,
                            "classification" to "PersistedQueryNotFound"
                        )
                    )
                )
            )
        )
    }
}
```

### Apollo Server

```javascript
import { ApolloServer } from '@apollo/server';
import { startStandaloneServer } from '@apollo/server/standalone';

const server = new ApolloServer({
  typeDefs,
  resolvers,
  plugins: {
    // APQ is enabled by default
  }
});

const { url } = await startStandaloneServer(server, {
  listen: { port: 4000 }
});

console.log(`Server ready at ${url}`);
```

## Client Implementation

### Apollo Client (TypeScript/JavaScript)

```typescript
import { ApolloClient, InMemoryCache, HttpLink } from '@apollo/client';
import { createPersistedQueryLink } from '@apollo/client/link/persisted-queries';
import { sha256 } from 'crypto-hash';

const linkChain = createPersistedQueryLink({ sha256 }).concat(
  new HttpLink({ uri: 'http://localhost:4000/graphql' })
);

const client = new ApolloClient({
  cache: new InMemoryCache(),
  link: linkChain
});
```

### Flutter/Dart

```dart
import 'package:graphql/client.dart';
import 'package:crypto/crypto.dart';

final httpLink = HttpLink(
  'http://localhost:4000/graphql',
);

final persistedQueryLink = PersistedQueryLink(
  hashAlgorithm: (query) => sha256.convert(utf8.encode(query)).toString(),
);

final link = Link.chain([
  persistedQueryLink,
  httpLink,
]);

final client = GraphQLClient(
  cache: GraphQLCache(),
  link: link,
);
```

## Performance Optimization

### GET Requests

APQ enables HTTP GET requests for queries, improving caching:

```kotlin
@Configuration
class GraphQLConfiguration {
    
    @Bean
    fun graphQLHttpHandler(): GraphQLHttpHandler {
        return GraphQLHttpHandler(
            allowGetRequests = true,  // Enable GET for APQ
            allowPostRequests = true
        )
    }
}
```

Client-side:

```typescript
const linkChain = createPersistedQueryLink({
  sha256,
  useGETForHashedQueries: true  // Use GET for hashed queries
}).concat(
  new HttpLink({ uri: 'http://localhost:4000/graphql' })
);
```

### Cache Strategy

Implement multi-level caching:

```kotlin
@Configuration
class CachingConfiguration {
    
    @Bean
    fun cacheManager(): CacheManager {
        return CaffeineCacheManager().apply {
            setCacheNames("graphql-queries", "graphql-results")
            setDefaultExpiration(3600)  // 1 hour
        }
    }
    
    @Bean
    fun automaticPersistedQueriesCache(
        cacheManager: CacheManager
    ): AutomaticPersistedQueriesCache {
        return CacheManagerAutomaticPersistedQueriesCache(cacheManager)
    }
}
```

### Monitoring

Track APQ metrics:

```kotlin
@Component
class APQMetrics(
    private val meterRegistry: MeterRegistry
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
    
    fun recordPayloadSize(size: Long) {
        meterRegistry.timer("graphql.apq.payload.size").record(size, TimeUnit.BYTES)
    }
}
```

## Error Handling

### PersistedQueryNotFound

Query not in cache, client should retry with full query:

```kotlin
fun handlePersistedQueryNotFound(
    hash: String,
    request: GraphQLRequest
): GraphQLResponse {
    logger.info("Persisted query not found: $hash")
    
    // Client will retry with full query string
    return GraphQLResponse(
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
}
```

### PersistedQueryIdInvalid

Hash doesn't match query string:

```kotlin
fun validatePersistedQuery(
    hash: String,
    query: String
): Boolean {
    val calculatedHash = sha256(query)
    
    if (calculatedHash != hash) {
        logger.warn("Invalid persisted query hash: expected $calculatedHash, got $hash")
        return false
    }
    
    return true
}
```

### Retry Logic

Implement automatic retry:

```typescript
const persistedQueryLink = createPersistedQueryLink({
  sha256,
  useGETForHashedQueries: true,
  disable: ({ result }) => {
    // Disable APQ if server doesn't support it
    return result?.errors?.some(
      error => error.extensions?.classification === 'PersistedQueryNotFound'
    );
  }
});
```

## Best Practices

### 1. Use Redis in Production

```yaml
graphql:
  automaticPersistedQueries:
    enabled: true
    cache:
      type: redis
      ttl: 86400  # 24 hours
```

### 2. Monitor Cache Performance

```kotlin
@Component
class APQMonitoring(
    private val metrics: APQMetrics
) {
    
    fun recordCacheMetrics(cacheStats: CacheStats) {
        metrics.recordCacheHitRate(cacheStats.hitRate())
        metrics.recordCacheSize(cacheStats.size())
        metrics.recordCacheEvictions(cacheStats.evictionCount())
    }
}
```

### 3. Implement Graceful Degradation

```kotlin
fun executeQuery(request: GraphQLRequest): GraphQLResponse {
    return try {
        if (request.hasPersistedQueryHash()) {
            executePersistedQuery(request)
        } else {
            executeDirectQuery(request)
        }
    } catch (e: PersistedQueryNotFound) {
        // Fallback to direct query execution
        executeDirectQuery(request)
    }
}
```

### 4. Set Appropriate TTL

```kotlin
// Short TTL for development
val devTtl = Duration.ofHours(1)

// Long TTL for production
val prodTtl = Duration.ofDays(7)

val ttl = if (isDevelopment()) devTtl else prodTtl
```

### 5. Log Query Registration

```kotlin
fun registerPersistedQuery(hash: String, query: String) {
    logger.info("Registered persisted query: $hash")
    logger.debug("Query: $query")
    metrics.recordQueryRegistration()
}
```

## Troubleshooting

### Cache Misses

If experiencing frequent cache misses:

1. Check cache TTL settings
2. Verify cache backend is running (Redis)
3. Monitor cache eviction rate
4. Increase cache size if needed

### Hash Mismatches

If getting PersistedQueryIdInvalid errors:

1. Verify SHA-256 hash calculation
2. Check for query normalization differences
3. Ensure client and server use same hash algorithm

### Performance Issues

If APQ isn't improving performance:

1. Verify GET requests are being used
2. Check HTTP caching headers
3. Monitor network payload sizes
4. Verify cache hit rate

## References

- [Apollo GraphQL - Automatic Persisted Queries](https://www.apollographql.com/docs/apollo-server/performance/apq)
- [GraphQL Kotlin - APQ](https://expediagroup.github.io/graphql-kotlin/docs/server/automatic-persisted-queries/)
- [Apollo Client - Persisted Queries](https://www.apollographql.com/docs/react/data/persisted-queries)
