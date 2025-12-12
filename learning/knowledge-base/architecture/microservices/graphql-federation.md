# GraphQL Federation

## Overview

GraphQL Federation allows multiple GraphQL services to work together as a unified graph. Each service owns its domain and exposes a subgraph, while a gateway combines them into a single API.

## Architecture

### Components

1. **Subgraph Services**: Individual GraphQL services owning specific domains
2. **Apollo Gateway**: Combines subgraphs into a unified schema
3. **Clients**: Query the unified graph through the gateway

### Benefits

- Domain ownership: Each team owns their subgraph
- Independent deployment: Services deploy independently
- Unified API: Clients see a single GraphQL schema
- Type safety: Full type information across services
- Scalability: Each service scales independently

## Subgraph Implementation

### 1. Define Federated Schema

```graphql
# User Service Schema
extend schema
  @link(url: "https://specs.apollo.dev/federation/v2.0")

type Query {
  user(id: ID!): User
  users(limit: Int = 10): [User!]!
}

type User @key(fields: "id") {
  id: ID!
  email: String!
  name: String!
  createdAt: String!
}
```

### 2. Spring Boot GraphQL Subgraph

```kotlin
@Configuration
class GraphQLConfig {
    @Bean
    fun graphQlSource(
        @Value("classpath:graphql/schema.graphqls") schemaResource: Resource
    ): GraphQlSource {
        return GraphQlSource.schemaResource(schemaResource)
            .dataFetcher("Query", "user", userDataFetcher())
            .dataFetcher("Query", "users", usersDataFetcher())
            .build()
    }
    
    @Bean
    fun userDataFetcher(): DataFetcher<User> {
        return DataFetcher { environment ->
            val userId = environment.getArgument<String>("id")
            userService.findById(userId)
        }
    }
    
    @Bean
    fun usersDataFetcher(): DataFetcher<List<User>> {
        return DataFetcher { environment ->
            val limit = environment.getArgument<Int>("limit") ?: 10
            userService.findAll(limit)
        }
    }
}

@RestController
@RequestMapping("/graphql")
class GraphQLController(
    private val graphQlSource: GraphQlSource
) {
    @PostMapping
    fun graphql(@RequestBody request: GraphQLRequest): ResponseEntity<GraphQLResponse> {
        val graphQL = GraphQL.newGraphQL(graphQlSource.schema).build()
        val result = graphQL.execute(request.query)
        
        return ResponseEntity.ok(GraphQLResponse(
            data = result.getData(),
            errors = result.errors
        ))
    }
}
```

### 3. Entity Resolution

Implement `_entities` query for federation:

```kotlin
@Service
class EntityResolver(
    private val userService: UserService,
    private val orderService: OrderService
) {
    fun resolveEntity(typename: String, id: String): Any? {
        return when (typename) {
            "User" -> userService.findById(id)
            "Order" -> orderService.findById(id)
            else -> null
        }
    }
}

@RestController
@RequestMapping("/graphql")
class FederationController(
    private val entityResolver: EntityResolver
) {
    @PostMapping
    fun graphql(@RequestBody request: GraphQLRequest): ResponseEntity<GraphQLResponse> {
        // Handle _entities query
        if (request.query.contains("_entities")) {
            return handleEntityQuery(request)
        }
        
        // Handle regular queries
        return handleRegularQuery(request)
    }
    
    private fun handleEntityQuery(request: GraphQLRequest): ResponseEntity<GraphQLResponse> {
        val representations = request.variables["representations"] as List<Map<String, Any>>
        val entities = representations.map { rep ->
            entityResolver.resolveEntity(
                rep["__typename"] as String,
                rep["id"] as String
            )
        }
        
        return ResponseEntity.ok(GraphQLResponse(
            data = mapOf("_entities" to entities),
            errors = emptyList()
        ))
    }
}
```

## Apollo Gateway Setup

### 1. Gateway Configuration

```typescript
// gateway.ts
import { ApolloGateway, IntrospectAndCompose } from '@apollo/gateway';
import { ApolloServer } from 'apollo-server-express';
import express from 'express';

const gateway = new ApolloGateway({
  supergraphSdl: new IntrospectAndCompose({
    subgraphs: [
      { name: 'users', url: 'http://user-service:4001/graphql' },
      { name: 'orders', url: 'http://order-service:4002/graphql' },
      { name: 'payments', url: 'http://payment-service:4003/graphql' }
    ],
    pollIntervalInMs: 10000
  })
});

const server = new ApolloServer({
  gateway,
  context: ({ req }) => ({
    userId: req.headers['x-user-id'],
    tenantId: req.headers['x-tenant-id']
  })
});

const app = express();
server.start().then(() => {
  server.applyMiddleware({ app });
  app.listen(4000, () => {
    console.log('Gateway listening on port 4000');
  });
});
```

### 2. Reference Resolution

```graphql
# User Service
type User @key(fields: "id") {
  id: ID!
  email: String!
  name: String!
}

# Order Service
extend type User @key(fields: "id") {
  id: ID! @external
  orders: [Order!]!
}

type Order @key(fields: "id") {
  id: ID!
  userId: ID!
  total: Float!
  items: [OrderItem!]!
}

type OrderItem {
  productId: ID!
  quantity: Int!
  price: Float!
}
```

## Persisted Queries

Optimize federation with persisted queries:

```kotlin
@Service
class PersistedQueryService(
    private val queryRepository: QueryRepository
) {
    fun registerQuery(query: String): String {
        val hash = query.hashCode().toString()
        queryRepository.save(PersistedQuery(hash = hash, query = query))
        return hash
    }
    
    fun getQuery(hash: String): String? {
        return queryRepository.findByHash(hash)?.query
    }
}

@RestController
@RequestMapping("/graphql")
class PersistedQueryController(
    private val persistedQueryService: PersistedQueryService,
    private val graphQL: GraphQL
) {
    @PostMapping
    fun graphql(@RequestBody request: GraphQLRequest): ResponseEntity<GraphQLResponse> {
        val query = if (request.query == null && request.queryHash != null) {
            persistedQueryService.getQuery(request.queryHash)
                ?: throw QueryNotFoundException(request.queryHash)
        } else {
            request.query
        }
        
        val result = graphQL.execute(query)
        return ResponseEntity.ok(GraphQLResponse(
            data = result.getData(),
            errors = result.errors
        ))
    }
}
```

## Cross-Service Authentication

```kotlin
@Configuration
class FederationSecurityConfig {
    @Bean
    fun graphQLInterceptor(): GraphQLInterceptor {
        return object : GraphQLInterceptor {
            override fun onRequest(request: GraphQLRequest): GraphQLRequest {
                val userId = request.headers["x-user-id"]
                val tenantId = request.headers["x-tenant-id"]
                
                // Validate token
                if (userId == null || tenantId == null) {
                    throw UnauthorizedException("Missing required headers")
                }
                
                // Store in context
                request.context["userId"] = userId
                request.context["tenantId"] = tenantId
                
                return request
            }
        }
    }
}
```

## Error Handling

```kotlin
@Service
class FederationErrorHandler {
    fun handleSubgraphError(error: GraphQLError): GraphQLError {
        return when {
            error.message?.contains("NOT_FOUND") == true -> 
                GraphQLError("Resource not found", error.locations, error.path)
            error.message?.contains("UNAUTHORIZED") == true -> 
                GraphQLError("Unauthorized access", error.locations, error.path)
            else -> error
        }
    }
}
```

## Performance Optimization

### 1. Query Complexity Analysis

```kotlin
@Service
class QueryComplexityAnalyzer {
    fun analyze(query: String): Int {
        // Parse query and calculate complexity
        val document = parser.parse(query)
        return calculateComplexity(document)
    }
    
    private fun calculateComplexity(node: Node): Int {
        return when (node) {
            is Field -> 1 + node.selectionSet?.selections?.sumOf { calculateComplexity(it) } ?: 0
            is SelectionSet -> node.selections.sumOf { calculateComplexity(it) }
            else -> 0
        }
    }
}
```

### 2. Batching

```kotlin
@Service
class DataLoader {
    fun batchLoadUsers(userIds: List<String>): List<User> {
        return userService.findByIds(userIds)
    }
}

@Configuration
class DataLoaderConfig {
    @Bean
    fun dataLoaderRegistry(): DataLoaderRegistry {
        val registry = DataLoaderRegistry()
        registry.register("users", DataLoader { userIds ->
            CompletableFuture.supplyAsync {
                userService.findByIds(userIds)
            }
        })
        return registry
    }
}
```

## Monitoring

### Key Metrics

- Query latency (p50, p95, p99)
- Subgraph response times
- Error rate by subgraph
- Query complexity distribution
- Cache hit rate

### Example Monitoring

```kotlin
@Component
class GraphQLMetrics(
    private val meterRegistry: MeterRegistry
) {
    fun recordQuery(query: String, duration: Long, subgraphCount: Int) {
        Timer.builder("graphql.query")
            .tag("complexity", calculateComplexity(query).toString())
            .tag("subgraphs", subgraphCount.toString())
            .publishPercentiles(0.5, 0.95, 0.99)
            .register(meterRegistry)
            .record(duration, TimeUnit.MILLISECONDS)
    }
    
    fun recordSubgraphCall(subgraphName: String, duration: Long, success: Boolean) {
        Timer.builder("graphql.subgraph")
            .tag("name", subgraphName)
            .tag("success", success.toString())
            .register(meterRegistry)
            .record(duration, TimeUnit.MILLISECONDS)
    }
}
```

## Common Pitfalls

1. **Circular Dependencies**: Avoid circular references between subgraphs
2. **N+1 Queries**: Use DataLoader for batching
3. **No Query Limits**: Implement query complexity limits
4. **Missing Error Handling**: Handle subgraph errors gracefully
5. **No Caching**: Cache subgraph responses
6. **Tight Coupling**: Keep subgraphs loosely coupled
7. **No Monitoring**: Track subgraph performance

## Related Patterns

- [Synchronous REST Communication](./synchronous-rest-communication.md)
- [API Gateway Patterns](./api-gateway-patterns.md)
- [Distributed Tracing](./distributed-tracing-correlation.md)
- [API Design Best Practices](../../../best-practices/api-design/)
