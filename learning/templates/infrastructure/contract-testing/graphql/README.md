# GraphQL Schema Validation Contract Testing

This directory contains templates for implementing GraphQL schema validation contract testing.

## Overview

GraphQL schema validation ensures:

- **Schema Compatibility**: New schemas are backward compatible
- **Breaking Changes**: Detect removed fields, type changes, etc.
- **Consumer Queries**: Verify consumer queries still work
- **Schema Evolution**: Track schema changes over time

## Key Concepts

### Schema as Contract

In GraphQL, the schema is the contract between client and server:

- **Schema Definition**: Defines available types, fields, queries
- **Breaking Changes**: Removed fields, type changes, required arguments
- **Backward Compatibility**: New schema works with old queries
- **Schema Validation**: Detect breaking changes automatically

## Files

- `graphql-schema-validation.kt` - Schema validation tests
- `graphql-schema-contract.graphql` - Example schema
- `graphql-breaking-changes-test.kt` - Breaking change detection

## Getting Started

### 1. Add Dependencies

```gradle
dependencies {
    testImplementation 'com.graphql-java:graphql-java:21.0'
}
```

### 2. Define Schema

Create `src/main/resources/graphql/schema.graphql`:

```graphql
type Query {
  user(id: ID!): User
  users(first: Int!): UserConnection!
}

type User {
  id: ID!
  name: String!
  email: String!
  createdAt: DateTime!
}

type UserConnection {
  edges: [UserEdge!]!
  pageInfo: PageInfo!
}

type UserEdge {
  node: User!
  cursor: String!
}

type PageInfo {
  hasNextPage: Boolean!
  endCursor: String
}

scalar DateTime
```

### 3. Write Schema Validation Tests

```kotlin
class GraphQLSchemaValidationTest {
    @Test
    fun testSchemaBackwardCompatibility() {
        val validator = SchemaCompatibilityValidator(previousSchema, currentSchema)
        val issues = validator.validateBackwardCompatibility()
        assert(issues.isEmpty())
    }

    @Test
    fun testDetectBreakingChanges() {
        val validator = SchemaCompatibilityValidator(previousSchema, currentSchema)
        val breakingChanges = validator.detectBreakingChanges()
        assert(breakingChanges.isEmpty())
    }
}
```

### 4. Run Tests

```bash
./gradlew test -k GraphQLSchemaValidation
```

## Tools

### GraphQL Inspector

GraphQL Inspector is a CLI tool for schema comparison:

```bash
npm install -g @graphql-inspector/cli

graphql-inspector diff schema-v1.0.0.graphql schema.graphql
```

Output:

```
Breaking Changes:
  - Field 'User.email' was removed
  - Field 'User.phone' type changed from String to String!

Dangerous Changes:
  - Field 'User.name' type changed from String! to String

Safe Changes:
  - Field 'User.address' was added
```

### Apollo Schema Validation

For Apollo-based projects:

```bash
npm install -g @apollo/cli

apollo schema:check --localSchemaFile=schema.graphql
```

## Best Practices

### 1. Schema Design

- **Clear descriptions**: Document all types and fields
- **Consistent naming**: Use consistent naming conventions
- **Proper nullability**: Use `!` for required fields
- **Semantic versioning**: Version schemas semantically

### 2. Breaking Changes

- **Detect early**: Run schema validation in CI/CD
- **Document changes**: Explain breaking changes
- **Provide migration**: Guide consumers on migration
- **Deprecate gradually**: Use `@deprecated` directive

### 3. Schema Evolution

- **Add fields**: Always safe (backward compatible)
- **Remove fields**: Breaking change (use deprecation first)
- **Change types**: Breaking change (use new field instead)
- **Add arguments**: Breaking change if required (use optional)

Example:

```graphql
type User {
  id: ID!
  name: String!
  email: String!
  
  # Deprecated: Use 'email' instead
  emailAddress: String @deprecated(reason: "Use 'email' field")
  
  # New field (safe to add)
  phone: String
}
```

## Multi-Tenant Considerations

When implementing GraphQL schema validation in multi-tenant systems:

1. **Tenant context**: Include tenant ID in queries
2. **Tenant isolation**: Verify tenant data is isolated
3. **Tenant-specific fields**: Support per-tenant schema variations
4. **Tenant permissions**: Verify access control

Example:

```graphql
type Query {
  user(id: ID!, tenantId: ID!): User
  users(first: Int!, tenantId: ID!): UserConnection!
}

type User {
  id: ID!
  name: String!
  email: String!
  tenantId: ID!
}
```

## Consumer Query Validation

Validate that consumer queries still work with new schema:

```kotlin
@Test
fun testConsumerQueriesValid() {
    val graphql = GraphQL.newGraphQL(currentSchema).build()

    val query = """
        query GetUser(${'$'}id: ID!) {
            user(id: ${'$'}id) {
                id
                name
                email
            }
        }
    """.trimIndent()

    val result = graphql.execute(query)
    assert(!result.errors.isEmpty())
}
```

## CI/CD Integration

### GitHub Actions

```yaml
name: GraphQL Schema Validation
on: [push, pull_request]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Run schema validation tests
        run: ./gradlew test -k GraphQLSchemaValidation
      - name: Check for breaking changes
        run: npx @graphql-inspector/cli diff schema-v1.0.0.graphql schema.graphql
```

## Troubleshooting

### Schema Validation Fails

1. Check schema syntax is valid
2. Verify schema file location
3. Check for missing type definitions
4. Review error messages

### Breaking Changes Detected

1. Review the breaking changes
2. Decide if change is necessary
3. Provide migration guide for consumers
4. Update schema version

### Consumer Queries Invalid

1. Check query syntax
2. Verify field names match schema
3. Check argument types
4. Review schema changes

## Related Documentation

- [GraphQL Inspector](https://www.graphql-inspector.com/)
- [Apollo Schema Validation](https://www.apollographql.com/docs/apollo-server/schema/validation/)
- [GraphQL Best Practices](https://graphql.org/learn/best-practices/)
- [Schema Design](https://www.apollographql.com/docs/apollo-server/schema/schema/)
