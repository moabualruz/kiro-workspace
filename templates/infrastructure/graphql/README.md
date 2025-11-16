# GraphQL Schema Templates

This directory contains reusable GraphQL schema templates for common domains and use cases.

## Overview

These templates follow GraphQL best practices including:

- **Type Safety**: Strong typing with non-null fields where appropriate
- **Naming Conventions**: PascalCase for types, camelCase for fields
- **Pagination**: Cursor-based pagination for scalability
- **Error Handling**: Standardized error types and responses
- **Extensibility**: Designed for federation and composition

## Templates

### Common Domain Schemas

- `user-domain.graphql` - User management, authentication, profiles
- `product-domain.graphql` - E-commerce products, inventory, pricing
- `order-domain.graphql` - Order management, fulfillment, tracking
- `payment-domain.graphql` - Payment processing, transactions, refunds
- `notification-domain.graphql` - Notifications, alerts, subscriptions
- `file-domain.graphql` - File uploads, storage, media management

## Usage

1. Copy the relevant template to your project
2. Replace `{{TENANT_ID}}` with your tenant context variable
3. Adapt field names and types to your domain
4. Add custom resolvers in your Spring Boot GraphQL service
5. Register persisted queries for production use

## Best Practices

### Schema Design

```graphql
# ✅ Good: Clear, descriptive types
type User {
  id: ID!
  email: String!
  firstName: String!
  lastName: String!
  createdAt: DateTime!
}

# ❌ Avoid: Vague or abbreviated names
type U {
  id: ID!
  e: String!
  fn: String!
}
```

### Pagination

Use cursor-based pagination for better performance:

```graphql
type UserConnection {
  edges: [UserEdge!]!
  pageInfo: PageInfo!
  totalCount: Int!
}

type UserEdge {
  cursor: String!
  node: User!
}

type PageInfo {
  hasNextPage: Boolean!
  hasPreviousPage: Boolean!
  startCursor: String
  endCursor: String
}
```

### Error Handling

Define clear error types:

```graphql
type CreateUserPayload {
  user: User
  errors: [UserError!]!
  success: Boolean!
}

type UserError {
  message: String!
  code: String!
  field: String
}
```

### Multi-Tenancy

Include tenant context in queries:

```graphql
type Query {
  user(id: ID!): User
  users(first: Int, after: String): UserConnection!
}

# Tenant context is passed via JWT or headers
# Resolvers validate tenant access automatically
```

## Integration with Spring Boot

See `boilerplates/kotlin-spring-boot-enterprise/` for complete examples of:

- GraphQL schema configuration
- Resolver implementation
- Persisted query registration
- Multi-tenant context propagation

## References

- [GraphQL Best Practices](https://graphql.org/learn/best-practices/)
- [GraphQL Schema Design](https://graphql.org/learn/schema-design/)
- [Spring GraphQL Documentation](https://spring.io/projects/spring-graphql)
- [Persisted Queries](https://best-practices/api-design/graphql/persisted-queries-concept.md)
