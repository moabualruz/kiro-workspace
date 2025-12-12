# GraphQL Persisted Queries Patterns

This directory contains comprehensive documentation on implementing GraphQL persisted queries, including Automatic Persisted Queries (APQ), query whitelisting, complexity analysis, and federation patterns.

## Contents

- **persisted-queries-concept.md** - Fundamentals of persisted queries and their benefits
- **query-whitelisting.md** - Security through query whitelisting and trusted documents
- **automatic-persisted-queries.md** - APQ implementation guide and best practices
- **query-complexity-analysis.md** - Query complexity analysis and cost calculation
- **graphql-federation-persisted.md** - Persisted queries in federated GraphQL architectures
- **query-registration-templates/** - Query registration workflow templates

## Key Concepts

### Persisted Queries

Persisted queries are GraphQL query documents that are cached on the server side with a unique identifier (typically SHA-256 hash). Clients send the identifier instead of the full query string, reducing request payload size and improving network performance.

### Automatic Persisted Queries (APQ)

APQ is a protocol that allows clients to automatically register queries with the server on first execution, then use the hash for subsequent requests. No build-time configuration required.

### Query Whitelisting

Query whitelisting creates an allowlist of approved operations that can be executed against a schema. Only operations in the allowlist are permitted, providing strong security guarantees.

### Query Complexity Analysis

Query complexity analysis evaluates the computational cost of a GraphQL query before execution, enabling rate limiting and denial-of-service protection based on query cost rather than request count.

## Use Cases

- **Performance Optimization**: Reduce network payload for mobile and low-bandwidth clients
- **Security**: Prevent arbitrary query execution through whitelisting
- **Rate Limiting**: Implement cost-based rate limiting instead of request-based
- **Caching**: Enable HTTP caching for GET requests with query hashes
- **Federation**: Coordinate persisted queries across federated services

## Implementation Approaches

1. **APQ (Automatic)**: Zero build-time configuration, queries registered on first use
2. **Persisted Queries (Manual)**: Build-time registration of approved queries
3. **Hybrid**: Combine APQ for development with persisted queries for production

## Technology Stack

- **Spring Boot GraphQL**: graphql-kotlin with APQ support
- **Apollo Server**: Built-in APQ support
- **Flutter/Dart**: graphql package with persisted query support
- **Query Complexity**: graphql-query-complexity, graphql-cost-analysis

## References

- [Apollo GraphQL - Automatic Persisted Queries](https://www.apollographql.com/docs/apollo-server/performance/apq)
- [GraphQL Kotlin - APQ](https://expediagroup.github.io/graphql-kotlin/docs/server/automatic-persisted-queries/)
- [GraphQL Security - Trusted Documents](https://graphql.org/learn/security/#trusted-documents)
- [Shopify - Rate Limiting GraphQL APIs](https://shopify.engineering/rate-limiting-graphql-apis-calculating-query-complexity)
