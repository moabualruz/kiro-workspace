# Persisted Queries Concept

## Overview

Persisted queries are GraphQL query documents that are cached on the server side with a unique identifier (typically a SHA-256 hash). Instead of sending the full query string with every request, clients send only the query identifier, dramatically reducing request payload size.

## Problem Statement

GraphQL queries can become arbitrarily large as schemas grow and clients request more fields. Large query strings result in:

- **Increased Network Latency**: Larger payloads take longer to transmit
- **Higher Bandwidth Usage**: Especially problematic for mobile clients
- **Reduced Cache Effectiveness**: HTTP caching becomes less effective with large URLs
- **Slower Client Performance**: Particularly noticeable on slow networks

### Example

A typical GraphQL query might be:

```graphql
query GetUserProfile($id: ID!) {
  user(id: $id) {
    id
    name
    email
    profile {
      bio
      avatar
      socialLinks {
        platform
        url
      }
    }
    posts(first: 10) {
      edges {
        node {
          id
          title
          content
          createdAt
          author {
            id
            name
          }
        }
      }
    }
  }
}
```

This query string can easily exceed 500+ bytes. With persisted queries, the client sends only:

```json
{
  "extensions": {
    "persistedQuery": {
      "version": 1,
      "sha256Hash": "a1b2c3d4e5f6..."
    }
  },
  "variables": {
    "id": "user-123"
  }
}
```

This reduces the request to ~100 bytes, an 80% reduction in payload size.

## How Persisted Queries Work

### Registration Phase

1. Client sends a GraphQL query with its SHA-256 hash
2. Server receives the query and hash
3. Server validates that the hash matches the query string
4. Server stores the query in cache with the hash as key
5. Server executes the query and returns results

### Execution Phase

1. Client sends only the query hash (and variables)
2. Server looks up the query in cache using the hash
3. Server executes the cached query
4. Server returns results

### Error Handling

If the server doesn't have the query cached:

```json
{
  "errors": [
    {
      "message": "PersistedQueryNotFound",
      "extensions": {
        "persistedQueryId": "a1b2c3d4e5f6...",
        "classification": "PersistedQueryNotFound"
      }
    }
  ]
}
```

Client responds by resending the query with the full query string, which the server then caches.

## Benefits

### Performance

- **Reduced Payload Size**: 80-90% reduction for typical queries
- **Faster Network Transfer**: Smaller payloads transmit faster
- **Lower Bandwidth Usage**: Significant savings for mobile clients
- **Improved Cache Hit Rates**: HTTP caching works better with smaller URLs

### Security

- **Query Whitelisting**: Only pre-approved queries can execute
- **Reduced Attack Surface**: Prevents arbitrary query injection
- **Introspection Control**: Can disable introspection while allowing persisted queries
- **Rate Limiting**: Easier to implement cost-based rate limiting

### Developer Experience

- **Zero Build-Time Configuration**: With APQ, no build step required
- **Automatic Registration**: Queries registered on first use
- **Transparent to Clients**: Works with existing GraphQL clients
- **Backward Compatible**: Servers can support both persisted and non-persisted queries

### Operational Benefits

- **Monitoring**: Easier to track which queries are executed
- **Debugging**: Query hashes provide stable identifiers for logging
- **Analytics**: Can analyze query patterns and performance
- **Cost Optimization**: Reduced bandwidth and compute costs

## Comparison: Persisted Queries vs APQ

### Persisted Queries (Manual)

- Queries registered at build time
- Requires build-time tooling
- Deterministic query IDs
- Suitable for production environments
- Requires query registration workflow

### Automatic Persisted Queries (APQ)

- Queries registered on first execution
- Zero build-time configuration
- Deterministic hashes (SHA-256)
- Suitable for development and production
- Automatic registration on first use

### Hybrid Approach

- Use APQ in development for flexibility
- Use persisted queries in production for security
- Same codebase, different configurations

## Use Cases

### Mobile Applications

Mobile clients benefit most from persisted queries due to:

- Limited bandwidth
- Slower networks
- Battery constraints
- Data plan limitations

### Web Applications

Web applications benefit from:

- HTTP caching with GET requests
- CDN integration
- Reduced initial load time
- Improved performance metrics

### Public APIs

Public APIs can use persisted queries to:

- Prevent arbitrary query execution
- Implement query whitelisting
- Reduce abuse potential
- Improve rate limiting

### Federated Architectures

Federated services can use persisted queries to:

- Coordinate queries across services
- Reduce inter-service communication
- Improve federation performance
- Simplify query routing

## Implementation Considerations

### Caching Strategy

Persisted queries require a cache to store query documents:

- **In-Memory Cache**: Fast but limited to single server
- **Redis Cache**: Distributed, suitable for multiple servers
- **Database Cache**: Persistent, suitable for long-term storage

### Query Registration

Two approaches to query registration:

1. **Automatic**: Client sends query on first use, server caches it
2. **Manual**: Build-time tool registers queries before deployment

### Error Handling

Servers must handle:

- **PersistedQueryNotFound**: Query not in cache, client should retry with full query
- **PersistedQueryIdInvalid**: Hash doesn't match query string
- **PersistedQueryOnly**: Server only accepts persisted queries

### Backward Compatibility

Servers can support both persisted and non-persisted queries:

- Accept full query strings for backward compatibility
- Accept query hashes for persisted queries
- Gradually migrate clients to persisted queries

## Security Considerations

### Query Whitelisting

Persisted queries enable strict query whitelisting:

```kotlin
// Only allow queries that are in the persisted query cache
if (request.hasPersistedQueryHash()) {
    // Check if hash is in whitelist
    if (!whitelist.contains(request.persistedQueryHash)) {
        throw PersistedQueryNotFound()
    }
} else if (allowNonPersistedQueries) {
    // Allow non-persisted queries (development only)
} else {
    // Reject non-persisted queries (production)
    throw PersistedQueryOnly()
}
```

### Introspection Control

Disable introspection in production while allowing persisted queries:

```kotlin
// Disable introspection for non-persisted queries
if (!request.hasPersistedQueryHash() && isIntrospectionQuery(query)) {
    throw IntrospectionDisabled()
}
```

### Rate Limiting

Implement cost-based rate limiting with persisted queries:

```kotlin
val queryCost = calculateQueryComplexity(query)
val remainingBudget = rateLimiter.getRemainingBudget(client)

if (queryCost > remainingBudget) {
    throw RateLimitExceeded()
}

rateLimiter.deductBudget(client, queryCost)
```

## Performance Metrics

### Typical Improvements

- **Payload Reduction**: 80-90% for typical queries
- **Network Time**: 50-70% reduction
- **Time to Interactive**: 20-40% improvement
- **Bandwidth Savings**: 80-90% reduction

### Measurement

Track these metrics:

- Average query payload size
- Network latency (time to first byte)
- Cache hit rate
- Query execution time
- Bandwidth usage

## Best Practices

1. **Use APQ in Development**: Automatic registration for flexibility
2. **Use Persisted Queries in Production**: Security and performance
3. **Implement Query Complexity Analysis**: Prevent expensive queries
4. **Monitor Query Patterns**: Track which queries are executed
5. **Gradually Migrate**: Support both persisted and non-persisted queries
6. **Cache Strategically**: Use Redis for distributed caching
7. **Handle Errors Gracefully**: Implement retry logic for cache misses
8. **Document Query Registration**: Provide clear guidelines for clients

## References

- [Apollo GraphQL - Persisted Queries](https://www.apollographql.com/docs/react/data/persisted-queries)
- [GraphQL Security - Trusted Documents](https://graphql.org/learn/security/#trusted-documents)
- [GraphQL Kotlin - APQ](https://expediagroup.github.io/graphql-kotlin/docs/server/automatic-persisted-queries/)
