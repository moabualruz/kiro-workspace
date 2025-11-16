# Query Complexity Analysis

## Overview

Query complexity analysis evaluates the computational cost of a GraphQL query before execution. By assigning a cost to each field and calculating total query cost, servers can implement cost-based rate limiting and prevent denial-of-service attacks.

## Problem Statement

Without complexity analysis, rate limiting is based on request count:

- **Unfair Rate Limiting**: One expensive query counts same as one cheap query
- **Denial of Service**: Attackers can send expensive queries to overload server
- **Resource Waste**: Legitimate users hit rate limits while attackers waste resources
- **Unpredictable Performance**: Query cost varies widely based on selection set

### Example

Two queries with same request count but vastly different costs:

```graphql
# Query 1: Cheap (cost ~5)
query {
  user(id: "123") {
    id
    name
  }
}

# Query 2: Expensive (cost ~1000)
query {
  users(first: 1000) {
    id
    name
    posts(first: 100) {
      id
      title
      comments(first: 100) {
        id
        text
      }
    }
  }
}
```

With request-based rate limiting, both count as 1 request. With complexity analysis, Query 2 costs 1000x more.

## How Complexity Analysis Works

### Cost Calculation

Each field has a base cost, and list fields multiply by their size:

```
Cost = FieldCost × ListMultiplier × NestedCost
```

### Example Calculation

```graphql
query {
  users(first: 10) {           # Cost: 1 × 10 = 10
    id                         # Cost: 1
    name                       # Cost: 1
    posts(first: 5) {          # Cost: 1 × 5 = 5
      id                       # Cost: 1
      title                    # Cost: 1
      comments(first: 3) {     # Cost: 1 × 3 = 3
        id                     # Cost: 1
        text                   # Cost: 1
      }
    }
  }
}
```

Total cost: 10 × (1 + 1 + 5 × (1 + 1 + 3 × (1 + 1))) = 10 × (2 + 5 × (2 + 3 × 2)) = 10 × (2 + 5 × 8) = 10 × 42 = 420

## Implementation

### Spring Boot with GraphQL Kotlin

#### 1. Add Dependencies

```gradle
dependencies {
    implementation 'com.expediagroup:graphql-kotlin-spring-server:8.x.x'
    implementation 'com.apollographql:apollo-graphql-java-client:3.x.x'
}
```

#### 2. Define Cost Directives

```graphql
directive @cost(
  value: Int!
  multipliers: [String!]
) on FIELD_DEFINITION

type Query {
  users(first: Int!): [User!]! @cost(value: 1, multipliers: ["first"])
  user(id: ID!): User @cost(value: 1)
}

type User {
  id: ID!
  name: String! @cost(value: 1)
  email: String! @cost(value: 1)
  posts(first: Int!): [Post!]! @cost(value: 2, multipliers: ["first"])
}

type Post {
  id: ID!
  title: String! @cost(value: 1)
  content: String! @cost(value: 2)
  comments(first: Int!): [Comment!]! @cost(value: 1, multipliers: ["first"])
}

type Comment {
  id: ID!
  text: String! @cost(value: 1)
}
```

#### 3. Implement Cost Calculator

```kotlin
@Component
class QueryComplexityAnalyzer {
    
    fun calculateComplexity(
        query: String,
        schema: GraphQLSchema,
        variables: Map<String, Any> = emptyMap()
    ): Int {
        val document = GraphQLParser().parseDocument(query)
        val validator = GraphQLValidator()
        
        val errors = validator.validate(schema, document)
        if (errors.isNotEmpty()) {
            throw GraphQLException("Invalid query: ${errors.joinToString()}")
        }
        
        return calculateComplexityForDocument(document, schema, variables)
    }
    
    private fun calculateComplexityForDocument(
        document: Document,
        schema: GraphQLSchema,
        variables: Map<String, Any>
    ): Int {
        var totalComplexity = 0
        
        for (definition in document.definitions) {
            if (definition is OperationDefinition) {
                totalComplexity += calculateComplexityForOperation(
                    definition,
                    schema,
                    variables
                )
            }
        }
        
        return totalComplexity
    }
    
    private fun calculateComplexityForOperation(
        operation: OperationDefinition,
        schema: GraphQLSchema,
        variables: Map<String, Any>
    ): Int {
        val rootType = when (operation.operation) {
            OperationType.QUERY -> schema.queryType
            OperationType.MUTATION -> schema.mutationType
            OperationType.SUBSCRIPTION -> schema.subscriptionType
        }
        
        return calculateComplexityForSelectionSet(
            operation.selectionSet,
            rootType,
            schema,
            variables
        )
    }
    
    private fun calculateComplexityForSelectionSet(
        selectionSet: SelectionSet,
        parentType: GraphQLObjectType,
        schema: GraphQLSchema,
        variables: Map<String, Any>
    ): Int {
        var complexity = 0
        
        for (selection in selectionSet.selections) {
            when (selection) {
                is Field -> {
                    complexity += calculateComplexityForField(
                        selection,
                        parentType,
                        schema,
                        variables
                    )
                }
                is InlineFragment -> {
                    val type = selection.typeCondition?.name?.value?.let {
                        schema.getType(it) as? GraphQLObjectType
                    } ?: parentType
                    
                    complexity += calculateComplexityForSelectionSet(
                        selection.selectionSet,
                        type,
                        schema,
                        variables
                    )
                }
                is FragmentSpread -> {
                    // Handle fragment spreads
                }
            }
        }
        
        return complexity
    }
    
    private fun calculateComplexityForField(
        field: Field,
        parentType: GraphQLObjectType,
        schema: GraphQLSchema,
        variables: Map<String, Any>
    ): Int {
        val fieldDef = parentType.getField(field.name.value)
            ?: return 0
        
        val fieldType = fieldDef.type.unwrapType()
        
        // Get cost from directive
        val costDirective = fieldDef.getDirective("cost")
        val baseCost = costDirective?.getArgument("value")?.value as? Int ?: 1
        
        // Calculate multiplier for list fields
        var multiplier = 1
        val multipliers = costDirective?.getArgument("multipliers")?.value as? List<String>
        
        if (multipliers != null && fieldType is GraphQLList) {
            for (multiplierArg in multipliers) {
                val argValue = field.arguments
                    .find { it.name.value == multiplierArg }
                    ?.value
                
                if (argValue is IntValue) {
                    multiplier *= argValue.value.toInt()
                } else if (argValue is VariableReference) {
                    val varValue = variables[argValue.name.value]
                    if (varValue is Int) {
                        multiplier *= varValue
                    }
                }
            }
        }
        
        var fieldComplexity = baseCost * multiplier
        
        // Add complexity of nested fields
        if (field.selectionSet != null && fieldType is GraphQLObjectType) {
            val nestedComplexity = calculateComplexityForSelectionSet(
                field.selectionSet,
                fieldType,
                schema,
                variables
            )
            fieldComplexity += nestedComplexity * multiplier
        }
        
        return fieldComplexity
    }
}
```

#### 4. Integrate with Rate Limiting

```kotlin
@Component
class ComplexityBasedRateLimiter(
    private val analyzer: QueryComplexityAnalyzer,
    private val redisTemplate: RedisTemplate<String, Int>
) {
    
    companion object {
        const val MAX_COMPLEXITY_PER_MINUTE = 10000
    }
    
    fun checkComplexityLimit(
        clientId: String,
        query: String,
        schema: GraphQLSchema,
        variables: Map<String, Any>
    ): RateLimitResult {
        val complexity = analyzer.calculateComplexity(query, schema, variables)
        
        val key = "graphql:complexity:$clientId:${System.currentTimeMillis() / 60000}"
        val currentUsage = redisTemplate.opsForValue().get(key) ?: 0
        val newUsage = currentUsage + complexity
        
        return if (newUsage > MAX_COMPLEXITY_PER_MINUTE) {
            RateLimitResult(
                allowed = false,
                complexity = complexity,
                remaining = MAX_COMPLEXITY_PER_MINUTE - currentUsage,
                resetAt = System.currentTimeMillis() + 60000
            )
        } else {
            redisTemplate.opsForValue().set(key, newUsage, Duration.ofMinutes(1))
            RateLimitResult(
                allowed = true,
                complexity = complexity,
                remaining = MAX_COMPLEXITY_PER_MINUTE - newUsage,
                resetAt = System.currentTimeMillis() + 60000
            )
        }
    }
}

data class RateLimitResult(
    val allowed: Boolean,
    val complexity: Int,
    val remaining: Int,
    val resetAt: Long
)
```

#### 5. Add to GraphQL Execution

```kotlin
@Component
class ComplexityCheckingGraphQLHandler(
    private val rateLimiter: ComplexityBasedRateLimiter,
    private val schema: GraphQLSchema
) {
    
    fun executeQuery(
        request: GraphQLRequest,
        clientId: String
    ): GraphQLResponse {
        val limitResult = rateLimiter.checkComplexityLimit(
            clientId,
            request.query,
            schema,
            request.variables ?: emptyMap()
        )
        
        if (!limitResult.allowed) {
            return GraphQLResponse(
                errors = listOf(
                    GraphQLError(
                        message = "Query complexity limit exceeded",
                        extensions = mapOf(
                            "complexity" to limitResult.complexity,
                            "remaining" to limitResult.remaining,
                            "resetAt" to limitResult.resetAt
                        )
                    )
                )
            )
        }
        
        // Add complexity info to response headers
        val response = graphQL.execute(request)
        response.extensions = mapOf(
            "complexity" to limitResult.complexity,
            "remaining" to limitResult.remaining
        )
        
        return response
    }
}
```

## Cost Directive Patterns

### Simple Cost

```graphql
type Query {
  user(id: ID!): User @cost(value: 1)
}
```

### Cost with Multiplier

```graphql
type Query {
  users(first: Int!): [User!]! @cost(value: 1, multipliers: ["first"])
}
```

### Multiple Multipliers

```graphql
type Query {
  search(
    first: Int!
    after: String
  ): SearchConnection! @cost(value: 2, multipliers: ["first"])
}
```

### Nested Costs

```graphql
type User {
  id: ID!
  posts(first: Int!): [Post!]! @cost(value: 2, multipliers: ["first"])
}

type Post {
  id: ID!
  comments(first: Int!): [Comment!]! @cost(value: 1, multipliers: ["first"])
}
```

## Best Practices

### 1. Set Realistic Costs

Assign costs based on actual resource usage:

```graphql
# Cheap field (simple lookup)
type User {
  id: ID! @cost(value: 1)
  name: String! @cost(value: 1)
}

# Expensive field (database join)
type User {
  posts(first: Int!): [Post!]! @cost(value: 5, multipliers: ["first"])
}

# Very expensive field (external API call)
type User {
  recommendations(first: Int!): [Product!]! @cost(value: 10, multipliers: ["first"])
}
```

### 2. Monitor Complexity Distribution

```kotlin
@Component
class ComplexityMetrics(
    private val meterRegistry: MeterRegistry
) {
    
    fun recordQueryComplexity(complexity: Int) {
        meterRegistry.timer("graphql.query.complexity").record(complexity.toLong(), TimeUnit.MILLISECONDS)
        meterRegistry.gauge("graphql.query.complexity.max", complexity)
    }
}
```

### 3. Implement Graceful Degradation

```kotlin
fun executeQuery(request: GraphQLRequest): GraphQLResponse {
    val complexity = analyzer.calculateComplexity(request.query, schema)
    
    return when {
        complexity > HARD_LIMIT -> {
            // Reject query
            GraphQLResponse(errors = listOf(GraphQLError("Query too complex")))
        }
        complexity > SOFT_LIMIT -> {
            // Execute with timeout
            executeWithTimeout(request, Duration.ofSeconds(5))
        }
        else -> {
            // Execute normally
            graphQL.execute(request)
        }
    }
}
```

### 4. Provide Feedback

Include complexity info in responses:

```kotlin
response.extensions = mapOf(
    "complexity" to calculatedComplexity,
    "remaining" to remainingBudget,
    "resetAt" to resetTime
)
```

### 5. Document Costs

Document field costs in schema:

```graphql
"""
Get user by ID.

Cost: 1
"""
type Query {
  user(id: ID!): User @cost(value: 1)
}

"""
Get all users with pagination.

Cost: 1 × first parameter
"""
type Query {
  users(first: Int!): [User!]! @cost(value: 1, multipliers: ["first"])
}
```

## Comparison with Other Approaches

| Approach | Prevents DoS | Fair Rate Limiting | Complexity | Implementation |
|----------|--------------|-------------------|------------|-----------------|
| Request-based | ❌ | ❌ | Low | Easy |
| Depth limiting | ✅ | ❌ | Low | Easy |
| Complexity analysis | ✅ | ✅ | Medium | Medium |
| Query whitelisting | ✅ | ✅ | High | Hard |

## References

- [Shopify - Rate Limiting GraphQL APIs](https://shopify.engineering/rate-limiting-graphql-apis-calculating-query-complexity)
- [GraphQL Security - Query Complexity Analysis](https://graphql.org/learn/security/#query-complexity-analysis)
- [GraphQL Cost Directives - IBM](https://ibm.github.io/graphql-specs/cost-spec.html)
- [graphql-query-complexity - GitHub](https://github.com/slicknode/graphql-query-complexity)
