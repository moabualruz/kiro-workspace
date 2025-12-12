# Query Whitelisting for Security

## Overview

Query whitelisting creates an allowlist of approved GraphQL operations that can be executed against a schema. Only operations in the allowlist are permitted, providing strong security guarantees by preventing arbitrary query execution.

Query whitelisting is also known as "trusted documents" in the GraphQL specification.

## Problem Statement

Without query whitelisting, any client can send arbitrary GraphQL queries to your server:

- **Introspection Attacks**: Clients can discover your entire schema
- **Data Exfiltration**: Clients can query any data they can access
- **Denial of Service**: Clients can send expensive queries to overload the server
- **Injection Attacks**: Clients can craft malicious queries
- **Unauthorized Access**: Clients can bypass authorization checks through query manipulation

## How Query Whitelisting Works

### Build-Time Registration

1. During development, developers write GraphQL queries
2. Build tool extracts all queries and generates a manifest
3. Each query is assigned a unique ID (typically SHA-256 hash)
4. Manifest is deployed with the application
5. Server loads manifest and creates allowlist

### Runtime Enforcement

1. Client sends query ID instead of full query string
2. Server checks if query ID is in allowlist
3. If found, server executes the query
4. If not found, server rejects the request

### Error Response

```json
{
  "errors": [
    {
      "message": "PersistedQueryNotFound",
      "extensions": {
        "persistedQueryId": "unknown-hash",
        "classification": "PersistedQueryNotFound"
      }
    }
  ]
}
```

## Implementation Approaches

### Approach 1: Strict Whitelisting

Only allow queries that are in the whitelist. Reject all other queries.

```kotlin
// Spring Boot GraphQL with Kotlin
@Configuration
class PersistedQueryConfiguration {
    
    @Bean
    fun preparsedDocumentProvider(
        persistedQueryCache: PersistedQueryCache
    ): PreparsedDocumentProvider {
        return PersistedQueryProvider(persistedQueryCache)
    }
}

// In GraphQL execution
fun executeQuery(request: GraphQLRequest): GraphQLResponse {
    val persistedQueryHash = request.extensions?.persistedQuery?.sha256Hash
    
    if (persistedQueryHash == null) {
        // Reject non-persisted queries in production
        return GraphQLResponse(
            errors = listOf(
                GraphQLError(
                    message = "PersistedQueryOnly",
                    extensions = mapOf(
                        "classification" to "PersistedQueryOnly"
                    )
                )
            )
        )
    }
    
    // Execute persisted query
    return graphQL.execute(request)
}
```

### Approach 2: Hybrid Mode

Allow both persisted and non-persisted queries, but with different restrictions.

```kotlin
fun executeQuery(request: GraphQLRequest): GraphQLResponse {
    val persistedQueryHash = request.extensions?.persistedQuery?.sha256Hash
    val queryString = request.query
    
    return when {
        persistedQueryHash != null -> {
            // Persisted query - execute directly
            executePersistedQuery(persistedQueryHash, request)
        }
        queryString != null && isDevelopmentMode() -> {
            // Non-persisted query in development - allow with restrictions
            if (isIntrospectionQuery(queryString)) {
                return GraphQLResponse(
                    errors = listOf(
                        GraphQLError("Introspection disabled in production")
                    )
                )
            }
            executeQuery(queryString, request)
        }
        else -> {
            // Non-persisted query in production - reject
            GraphQLResponse(
                errors = listOf(
                    GraphQLError("PersistedQueryOnly")
                )
            )
        }
    }
}
```

### Approach 3: Gradual Migration

Start with allowing both, gradually migrate to persisted-only.

```kotlin
@Configuration
class PersistedQueryConfiguration(
    @Value("\${graphql.persisted-query-only:false}")
    val persistedQueryOnly: Boolean
) {
    
    fun executeQuery(request: GraphQLRequest): GraphQLResponse {
        val persistedQueryHash = request.extensions?.persistedQuery?.sha256Hash
        val queryString = request.query
        
        if (persistedQueryHash != null) {
            return executePersistedQuery(persistedQueryHash, request)
        }
        
        if (persistedQueryOnly) {
            return GraphQLResponse(
                errors = listOf(
                    GraphQLError("PersistedQueryOnly")
                )
            )
        }
        
        // Allow non-persisted queries (legacy mode)
        return executeQuery(queryString, request)
    }
}
```

## Query Registration Workflow

### Step 1: Extract Queries

Extract all GraphQL queries from client code:

```bash
# Using Apollo CLI
apollo client:download-schema --endpoint=http://localhost:4000/graphql
apollo client:codegen --target=typescript --outputTarget=typescript
```

### Step 2: Generate Manifest

Generate a manifest of all queries with their hashes:

```json
{
  "version": 1,
  "queries": {
    "a1b2c3d4e5f6...": {
      "query": "query GetUser($id: ID!) { user(id: $id) { id name email } }",
      "operationName": "GetUser"
    },
    "f6e5d4c3b2a1...": {
      "query": "query GetPosts { posts { id title content } }",
      "operationName": "GetPosts"
    }
  }
}
```

### Step 3: Deploy Manifest

Deploy the manifest with your application:

```kotlin
@Configuration
class PersistedQueryConfiguration {
    
    @Bean
    fun persistedQueryCache(): PersistedQueryCache {
        val manifest = loadManifest("classpath:persisted-queries.json")
        return InMemoryPersistedQueryCache(manifest)
    }
}
```

### Step 4: Validate Queries

Validate that all queries in the manifest are valid:

```kotlin
fun validateManifest(manifest: PersistedQueryManifest): List<ValidationError> {
    val errors = mutableListOf<ValidationError>()
    
    for ((hash, entry) in manifest.queries) {
        try {
            val document = graphQL.parseDocument(entry.query)
            val validationErrors = graphQL.validate(schema, document)
            
            if (validationErrors.isNotEmpty()) {
                errors.add(
                    ValidationError(
                        hash = hash,
                        query = entry.query,
                        errors = validationErrors
                    )
                )
            }
        } catch (e: Exception) {
            errors.add(
                ValidationError(
                    hash = hash,
                    query = entry.query,
                    errors = listOf(e.message ?: "Unknown error")
                )
            )
        }
    }
    
    return errors
}
```

## Security Benefits

### Prevents Introspection

Disable introspection for non-persisted queries:

```kotlin
fun isIntrospectionQuery(query: String): Boolean {
    return query.contains("__schema") || query.contains("__type")
}

fun executeQuery(request: GraphQLRequest): GraphQLResponse {
    if (request.query != null && isIntrospectionQuery(request.query)) {
        return GraphQLResponse(
            errors = listOf(
                GraphQLError("Introspection disabled")
            )
        )
    }
    
    return graphQL.execute(request)
}
```

### Prevents Data Exfiltration

Only approved queries can execute:

```kotlin
// Whitelist only allows specific queries
val whitelist = setOf(
    "a1b2c3d4e5f6...", // GetUser
    "f6e5d4c3b2a1..."  // GetPosts
)

fun executeQuery(request: GraphQLRequest): GraphQLResponse {
    val hash = request.extensions?.persistedQuery?.sha256Hash
    
    if (hash != null && hash !in whitelist) {
        return GraphQLResponse(
            errors = listOf(
                GraphQLError("PersistedQueryNotFound")
            )
        )
    }
    
    return graphQL.execute(request)
}
```

### Prevents Denial of Service

Only pre-approved queries can execute, preventing expensive queries:

```kotlin
// Manifest includes query complexity
data class PersistedQueryEntry(
    val query: String,
    val operationName: String,
    val complexity: Int  // Pre-calculated complexity
)

fun executeQuery(request: GraphQLRequest): GraphQLResponse {
    val hash = request.extensions?.persistedQuery?.sha256Hash
    val entry = manifest.queries[hash]
    
    if (entry != null && entry.complexity > MAX_COMPLEXITY) {
        return GraphQLResponse(
            errors = listOf(
                GraphQLError("Query too complex")
            )
        )
    }
    
    return graphQL.execute(request)
}
```

## Best Practices

### 1. Use in Production

Always use query whitelisting in production:

```kotlin
@Value("\${graphql.persisted-query-only:true}")
val persistedQueryOnly: Boolean
```

### 2. Validate Manifest

Validate the manifest before deployment:

```bash
# Validate persisted queries
./gradlew validatePersistedQueries
```

### 3. Monitor Rejected Queries

Log and monitor rejected queries:

```kotlin
fun executeQuery(request: GraphQLRequest): GraphQLResponse {
    val hash = request.extensions?.persistedQuery?.sha256Hash
    
    if (hash != null && hash !in whitelist) {
        logger.warn("Rejected persisted query: $hash")
        metrics.increment("graphql.rejected_queries")
    }
    
    return graphQL.execute(request)
}
```

### 4. Gradual Rollout

Gradually migrate to persisted-only mode:

1. Deploy with hybrid mode (allow both)
2. Monitor rejected queries
3. Update clients to use persisted queries
4. Enable persisted-only mode

### 5. Version Manifest

Version your persisted query manifest:

```json
{
  "version": 1,
  "timestamp": "2025-01-15T10:30:00Z",
  "queries": { ... }
}
```

### 6. Document Queries

Document all persisted queries:

```kotlin
data class PersistedQueryEntry(
    val query: String,
    val operationName: String,
    val description: String,  // Document the query
    val complexity: Int,
    val tags: List<String>    // For categorization
)
```

## Comparison with Other Security Measures

| Measure | Prevents Introspection | Prevents Data Exfiltration | Prevents DoS | Ease of Use |
|---------|------------------------|----------------------------|--------------|------------|
| Query Whitelisting | ✅ | ✅ | ✅ | Medium |
| Depth Limiting | ❌ | ❌ | ✅ | Easy |
| Complexity Analysis | ❌ | ❌ | ✅ | Medium |
| Rate Limiting | ❌ | ❌ | ✅ | Easy |
| Authorization | ❌ | ✅ | ❌ | Medium |

## References

- [GraphQL Security - Trusted Documents](https://graphql.org/learn/security/#trusted-documents)
- [Apollo GraphQL - Persisted Queries](https://www.apollographql.com/docs/react/data/persisted-queries)
- [GraphQL Kotlin - APQ](https://expediagroup.github.io/graphql-kotlin/docs/server/automatic-persisted-queries/)
