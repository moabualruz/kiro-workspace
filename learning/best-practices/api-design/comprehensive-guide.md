# API Design Comprehensive Guide

**Purpose**: Unified reference for API design standards, versioning, and evolution across the workspace.

**Last Updated**: November 24, 2025

---

## Quick Navigation

- [Core Principles](#core-principles)
- [API Versioning](#api-versioning)
- [Backward Compatibility](#backward-compatibility)
- [Deprecation and Sunset](#deprecation-and-sunset)
- [REST API Design](#rest-api-design)
- [GraphQL Design](#graphql-design)
- [Error Handling](#error-handling)
- [Documentation](#documentation)
- [Resources](#resources)

---

## Core Principles

### 1. Consistency

- Use consistent naming conventions across all endpoints
- Follow consistent response formats
- Use consistent error handling
- Maintain consistent authentication/authorization

### 2. Clarity

- Use clear, descriptive endpoint names
- Document all parameters and responses
- Provide usage examples
- Include error code documentation

### 3. Stability

- Maintain backward compatibility
- Plan for evolution from the start
- Communicate changes clearly
- Provide adequate deprecation periods

### 4. Security

- Require authentication for all endpoints
- Implement rate limiting
- Validate all inputs
- Use HTTPS for all communications

### 5. Performance

- Design for efficient queries
- Support pagination for large datasets
- Use caching where appropriate
- Monitor and optimize performance

---

## API Versioning

### Versioning Strategies

**URL-Based Versioning** (Recommended):
```
GET /api/v1/users
GET /api/v2/users
```

**Header-Based Versioning**:
```
GET /api/users
Accept: application/vnd.api+json;version=1
```

**Semantic Versioning**:
```
Version: 1.2.3 (Major.Minor.Patch)
```

### Version Lifecycle

1. **Current**: Latest version, fully supported
2. **Deprecated**: Old version, still supported but discouraged
3. **Sunset**: Version removed from service

### Deprecation Timeline

- **Announce**: 6+ months before deprecation
- **Support**: Continue supporting deprecated version
- **Migrate**: Provide migration guides and tools
- **Sunset**: Remove after sufficient notice period

---

## Backward Compatibility

### What NOT to Change

❌ Never remove or rename existing fields
❌ Never change field types
❌ Never remove endpoints
❌ Never change HTTP methods
❌ Never change status codes

### What IS Safe to Change

✅ Add new optional fields
✅ Add new endpoints
✅ Add new query parameters
✅ Extend error responses
✅ Improve documentation

### Backward-Compatible Changes

```json
// Old response
{
  "id": "123",
  "name": "John",
  "email": "john@example.com"
}

// New response (backward compatible)
{
  "id": "123",
  "name": "John",
  "email": "john@example.com",
  "phone": null,  // New optional field
  "created_at": "2024-01-01T00:00:00Z"  // New optional field
}
```

---

## Deprecation and Sunset

### Deprecation Headers

```
Deprecation: true
Sunset: Wed, 21 Nov 2025 07:28:00 GMT
Link: <https://api.example.com/docs/migration>; rel="deprecation"
```

### Deprecation Notice

```json
{
  "data": { /* response data */ },
  "deprecation": {
    "message": "This endpoint is deprecated",
    "sunset_date": "2025-11-21T07:28:00Z",
    "migration_guide": "https://api.example.com/docs/migration"
  }
}
```

### Deprecation Process

1. **Announce** (Month 1-2)
   - Add deprecation headers
   - Update documentation
   - Notify users via email/blog

2. **Support** (Month 3-6)
   - Continue full support
   - Provide migration tools
   - Answer migration questions

3. **Sunset** (Month 7+)
   - Remove endpoint
   - Return 410 Gone status
   - Provide final notice

---

## REST API Design

### Endpoint Naming

**Resources** (nouns, plural):
```
GET    /api/v1/users              # List users
POST   /api/v1/users              # Create user
GET    /api/v1/users/{id}         # Get user
PUT    /api/v1/users/{id}         # Update user
DELETE /api/v1/users/{id}         # Delete user
```

**Sub-resources**:
```
GET    /api/v1/users/{id}/orders  # Get user's orders
POST   /api/v1/users/{id}/orders  # Create order for user
```

**Actions** (verbs, when necessary):
```
POST   /api/v1/users/{id}/verify-email
POST   /api/v1/users/{id}/reset-password
```

### HTTP Status Codes

**Success**:
- `200 OK` - Request succeeded
- `201 Created` - Resource created
- `204 No Content` - Request succeeded, no content

**Client Errors**:
- `400 Bad Request` - Invalid request
- `401 Unauthorized` - Authentication required
- `403 Forbidden` - Access denied
- `404 Not Found` - Resource not found
- `409 Conflict` - Resource conflict
- `422 Unprocessable Entity` - Validation failed

**Server Errors**:
- `500 Internal Server Error` - Server error
- `503 Service Unavailable` - Service temporarily unavailable

### Request/Response Format

**Request**:
```json
{
  "email": "user@example.com",
  "name": "John Doe",
  "age": 30
}
```

**Response (Success)**:
```json
{
  "id": "123",
  "email": "user@example.com",
  "name": "John Doe",
  "age": 30,
  "created_at": "2024-01-01T00:00:00Z"
}
```

**Response (Error)**:
```json
{
  "error": {
    "code": "VALIDATION_ERROR",
    "message": "Validation failed",
    "details": [
      {
        "field": "email",
        "message": "Invalid email format"
      }
    ]
  }
}
```

### Pagination

```
GET /api/v1/users?page=1&limit=20

Response:
{
  "data": [ /* items */ ],
  "pagination": {
    "page": 1,
    "limit": 20,
    "total": 100,
    "pages": 5
  }
}
```

### Filtering and Sorting

```
GET /api/v1/users?status=active&sort=-created_at

GET /api/v1/users?email=john@example.com&name=John
```

---

## GraphQL Design

### Schema Design

```graphql
type User {
  id: ID!
  email: String!
  name: String!
  age: Int
  orders: [Order!]!
  createdAt: DateTime!
}

type Order {
  id: ID!
  user: User!
  items: [OrderItem!]!
  total: Float!
  createdAt: DateTime!
}

type Query {
  user(id: ID!): User
  users(first: Int, after: String): UserConnection!
  orders(userId: ID!): [Order!]!
}

type Mutation {
  createUser(input: CreateUserInput!): User!
  updateUser(id: ID!, input: UpdateUserInput!): User!
  deleteUser(id: ID!): Boolean!
}
```

### Query Examples

```graphql
query GetUser {
  user(id: "123") {
    id
    name
    email
    orders {
      id
      total
    }
  }
}

mutation CreateUser {
  createUser(input: {
    email: "user@example.com"
    name: "John"
  }) {
    id
    email
    name
  }
}
```

---

## Error Handling

### Error Response Format

```json
{
  "error": {
    "code": "ERROR_CODE",
    "message": "Human-readable message",
    "status": 400,
    "details": {
      "field": "value"
    },
    "request_id": "req-123-456"
  }
}
```

### Error Codes

**Authentication**:
- `UNAUTHORIZED` - Missing or invalid credentials
- `FORBIDDEN` - Insufficient permissions

**Validation**:
- `VALIDATION_ERROR` - Input validation failed
- `INVALID_REQUEST` - Malformed request

**Resource**:
- `NOT_FOUND` - Resource not found
- `CONFLICT` - Resource conflict
- `GONE` - Resource permanently deleted

**Server**:
- `INTERNAL_ERROR` - Server error
- `SERVICE_UNAVAILABLE` - Service temporarily unavailable

---

## Documentation

### API Documentation

**Required Sections**:
- Overview and purpose
- Authentication requirements
- Base URL and versioning
- Endpoint reference
- Request/response examples
- Error codes and meanings
- Rate limiting
- Pagination
- Filtering and sorting
- Deprecation notices

### OpenAPI/Swagger

```yaml
openapi: 3.0.0
info:
  title: User API
  version: 1.0.0
paths:
  /users:
    get:
      summary: List users
      parameters:
        - name: page
          in: query
          schema:
            type: integer
      responses:
        '200':
          description: Success
          content:
            application/json:
              schema:
                type: array
                items:
                  $ref: '#/components/schemas/User'
```

---

## Changelog

### Format

```markdown
## [1.1.0] - 2024-11-21

### Added
- New endpoint: POST /api/v1/users/{id}/verify
- Support for batch operations

### Changed
- Improved error messages for validation failures

### Deprecated
- GET /api/v1/users/search (use POST /api/v1/users/query instead)

### Removed
- Removed deprecated field: user.legacy_id

### Fixed
- Fixed race condition in concurrent requests
```

---

## Resources

### Steering Guidance
- [Architecture Standards](.ai/control-sack/architecture-standards.md)

### Best Practices
- [REST API Design](./rest-api-design.md)
- [GraphQL Design](./graphql-design.md)
- [Backward Compatibility](./backward-compatibility.md)
- [Deprecation and Sunset](./deprecation-sunset.md)

### Templates
- [OpenAPI Template](../../templates/api-design/openapi.yaml)
- [GraphQL Schema Template](../../templates/api-design/graphql-schema.graphql)

---

## Quick Reference

| Aspect | Standard | Example |
|--------|----------|---------|
| Versioning | URL-based | `/api/v1/users` |
| Naming | Plural nouns | `/users`, `/orders` |
| Status Codes | HTTP standard | `200`, `201`, `400`, `404` |
| Errors | Structured JSON | `{ "error": { "code": "...", "message": "..." } }` |
| Pagination | Limit/offset | `?page=1&limit=20` |
| Deprecation | Headers + notice | `Deprecation: true` |
| Documentation | OpenAPI/Swagger | `openapi.yaml` |

---

## Getting Help

- **REST**: [REST API Best Practices](https://restfulapi.net/)
- **GraphQL**: [GraphQL Best Practices](https://graphql.org/learn/best-practices/)
- **OpenAPI**: [OpenAPI Specification](https://spec.openapis.org/)
