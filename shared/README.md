# Shared Resources

## Overview

The `shared/` directory is an **opt-in** location for resources that are explicitly shared between multiple projects within the same product. By default, all projects under `/projects/` are completely isolated and independent.

**Key Principle**: Shared resources are ONLY used when you explicitly instruct that projects should share logic, schemas, or other assets.

## When to Use Shared Resources

### Default Behavior: Isolation

Projects are isolated by default:

- ✅ Each project has its own architecture
- ✅ Each project has its own dependencies
- ✅ Each project has its own business logic
- ❌ No automatic sharing between projects
- ❌ No assumed relationships between projects

### Explicit Sharing Triggers

Use the `shared/` directory ONLY when you explicitly state:

- "These projects belong to the same product"
- "Enable cross-platform shared logic between mobile-app and web-app"
- "These projects must share schemas"
- "Generate shared SDKs for both frontend and backend"
- "Create shared domain models for these projects"
- "Unify the event system across these projects"

### Examples of Explicit Requests

**✅ Triggers Shared Resources:**

```
"The mobile-app and web-app under product-1 should share authentication schemas"
→ Creates: shared/product-1/schemas/auth.schema.json

"Generate a TypeScript SDK from the backend API for the frontend to use"
→ Creates: shared/product-1/sdk/typescript/

"These three projects (mobile, web, backend) belong to the same product and need shared domain events"
→ Creates: shared/product-1/events/
```

**❌ Does NOT Trigger Shared Resources:**

```
"Add authentication to the project"
→ Implements auth in that specific project only

"Create a new API endpoint"
→ Adds endpoint to that project only

"Update the user model"
→ Updates model in that project only
```

## Directory Structure

When shared resources are used, organize them by product:

```
shared/
└── <product-name>/
    ├── schemas/              # Shared data schemas
    │   ├── json-schema/     # JSON Schema files
    │   ├── openapi/         # OpenAPI specifications
    │   ├── graphql/         # GraphQL SDL files
    │   └── protobuf/        # Protocol Buffer definitions
    ├── sdk/                  # Generated SDKs
    │   ├── typescript/      # TypeScript SDK
    │   ├── python/          # Python SDK
    │   ├── rust/            # Rust SDK
    │   └── dart/            # Dart SDK
    ├── events/               # Domain event schemas
    │   └── *.event.json     # Event definitions
    ├── types/                # Shared type definitions
    └── docs/                 # Shared documentation
        ├── CHANGELOG.md     # Version history
        └── MIGRATION.md     # Migration guides
```

### Example: Product with Multiple Apps

```
shared/
└── ecommerce-platform/
    ├── schemas/
    │   ├── openapi/
    │   │   └── api.v1.yaml
    │   ├── json-schema/
    │   │   ├── product.schema.json
    │   │   ├── order.schema.json
    │   │   └── user.schema.json
    │   └── protobuf/
    │       └── messages.proto
    ├── sdk/
    │   ├── typescript/
    │   │   ├── package.json
    │   │   └── src/
    │   └── dart/
    │       ├── pubspec.yaml
    │       └── lib/
    ├── events/
    │   ├── order-placed.event.json
    │   ├── payment-processed.event.json
    │   └── inventory-updated.event.json
    └── docs/
        ├── CHANGELOG.md
        └── MIGRATION.md
```

## Schema Formats

### JSON Schema

Use JSON Schema for data validation across platforms.

**Example**: `shared/product-1/schemas/json-schema/user.schema.json`

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "https://example.com/schemas/user.schema.json",
  "title": "User",
  "description": "User entity schema",
  "type": "object",
  "properties": {
    "id": {
      "type": "string",
      "format": "uuid",
      "description": "Unique user identifier"
    },
    "email": {
      "type": "string",
      "format": "email",
      "description": "User email address"
    },
    "name": {
      "type": "string",
      "minLength": 1,
      "maxLength": 100,
      "description": "User full name"
    },
    "createdAt": {
      "type": "string",
      "format": "date-time",
      "description": "Account creation timestamp"
    }
  },
  "required": ["id", "email", "name", "createdAt"],
  "additionalProperties": false
}
```

**Usage**:

- Validate API requests/responses
- Generate TypeScript types
- Generate documentation
- Ensure consistency across platforms

### OpenAPI Specification

Use OpenAPI for REST API contracts.

**Example**: `shared/product-1/schemas/openapi/api.v1.yaml`

```yaml
openapi: 3.0.3
info:
  title: Product API
  version: 1.0.0
  description: REST API for Product platform

servers:
  - url: https://api.example.com/v1
    description: Production server

paths:
  /users/{userId}:
    get:
      summary: Get user by ID
      operationId: getUserById
      parameters:
        - name: userId
          in: path
          required: true
          schema:
            type: string
            format: uuid
      responses:
        '200':
          description: User found
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/User'
        '404':
          description: User not found

components:
  schemas:
    User:
      type: object
      properties:
        id:
          type: string
          format: uuid
        email:
          type: string
          format: email
        name:
          type: string
      required:
        - id
        - email
        - name
```

**Usage**:

- Generate client SDKs
- Generate server stubs
- API documentation
- Contract testing

### GraphQL SDL

Use GraphQL Schema Definition Language for GraphQL APIs.

**Example**: `shared/product-1/schemas/graphql/schema.graphql`

```graphql
"""
User entity
"""
type User {
  """
  Unique user identifier
  """
  id: ID!
  
  """
  User email address
  """
  email: String!
  
  """
  User full name
  """
  name: String!
  
  """
  Account creation timestamp
  """
  createdAt: DateTime!
}

"""
Query root type
"""
type Query {
  """
  Get user by ID
  """
  user(id: ID!): User
  
  """
  List all users
  """
  users(limit: Int = 10, offset: Int = 0): [User!]!
}

"""
Mutation root type
"""
type Mutation {
  """
  Create a new user
  """
  createUser(input: CreateUserInput!): User!
}

"""
Input for creating a user
"""
input CreateUserInput {
  email: String!
  name: String!
}

"""
ISO 8601 date-time scalar
"""
scalar DateTime
```

**Usage**:

- Generate TypeScript types
- Generate client code
- Schema validation
- API documentation

### Protocol Buffers

Use Protocol Buffers for efficient cross-platform serialization.

**Example**: `shared/product-1/schemas/protobuf/user.proto`

```protobuf
syntax = "proto3";

package product.v1;

import "google/protobuf/timestamp.proto";

// User entity
message User {
  // Unique user identifier
  string id = 1;
  
  // User email address
  string email = 2;
  
  // User full name
  string name = 3;
  
  // Account creation timestamp
  google.protobuf.Timestamp created_at = 4;
}

// Request to get user by ID
message GetUserRequest {
  string user_id = 1;
}

// Response containing user
message GetUserResponse {
  User user = 1;
}

// User service
service UserService {
  // Get user by ID
  rpc GetUser(GetUserRequest) returns (GetUserResponse);
}
```

**Usage**:

- Generate code for multiple languages
- Efficient binary serialization
- gRPC service definitions
- Cross-platform communication

## Domain Event Schemas

Define domain events for cross-platform communication.

**Example**: `shared/product-1/events/order-placed.event.json`

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "https://example.com/events/order-placed.v1.json",
  "title": "OrderPlaced",
  "description": "Event emitted when an order is successfully placed",
  "type": "object",
  "properties": {
    "eventId": {
      "type": "string",
      "format": "uuid",
      "description": "Unique event identifier"
    },
    "eventType": {
      "type": "string",
      "const": "order.placed",
      "description": "Event type identifier"
    },
    "eventVersion": {
      "type": "string",
      "const": "1.0.0",
      "description": "Event schema version"
    },
    "timestamp": {
      "type": "string",
      "format": "date-time",
      "description": "Event occurrence timestamp"
    },
    "aggregateId": {
      "type": "string",
      "format": "uuid",
      "description": "Order ID (aggregate root)"
    },
    "payload": {
      "type": "object",
      "properties": {
        "orderId": {
          "type": "string",
          "format": "uuid"
        },
        "customerId": {
          "type": "string",
          "format": "uuid"
        },
        "totalAmount": {
          "type": "number",
          "minimum": 0
        },
        "currency": {
          "type": "string",
          "pattern": "^[A-Z]{3}$"
        },
        "items": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "productId": {
                "type": "string",
                "format": "uuid"
              },
              "quantity": {
                "type": "integer",
                "minimum": 1
              },
              "price": {
                "type": "number",
                "minimum": 0
              }
            },
            "required": ["productId", "quantity", "price"]
          }
        }
      },
      "required": ["orderId", "customerId", "totalAmount", "currency", "items"]
    }
  },
  "required": ["eventId", "eventType", "eventVersion", "timestamp", "aggregateId", "payload"]
}
```

**Usage**:

- Event-driven architecture
- Cross-service communication
- Event sourcing
- Audit trails

## SDK Generation

### TypeScript SDK from OpenAPI

**Tool**: `openapi-generator` or `@openapitools/openapi-generator-cli`

**Command**:

```bash
npx @openapitools/openapi-generator-cli generate \
  -i shared/product-1/schemas/openapi/api.v1.yaml \
  -g typescript-axios \
  -o shared/product-1/sdk/typescript \
  --additional-properties=npmName=@product-1/api-client,npmVersion=1.0.0
```

**Generated Structure**:

```
shared/product-1/sdk/typescript/
├── package.json
├── tsconfig.json
├── src/
│   ├── api/
│   │   └── user-api.ts
│   ├── models/
│   │   └── user.ts
│   └── index.ts
└── README.md
```

**Usage in Projects**:

```typescript
import { UserApi, Configuration } from '@product-1/api-client';

const config = new Configuration({
  basePath: 'https://api.example.com/v1',
  accessToken: 'your-token'
});

const userApi = new UserApi(config);
const user = await userApi.getUserById('user-id');
```

### Python SDK from OpenAPI

**Tool**: `openapi-generator`

**Command**:

```bash
openapi-generator generate \
  -i shared/product-1/schemas/openapi/api.v1.yaml \
  -g python \
  -o shared/product-1/sdk/python \
  --additional-properties=packageName=product_api_client,packageVersion=1.0.0
```

**Generated Structure**:

```
shared/product-1/sdk/python/
├── setup.py
├── requirements.txt
├── product_api_client/
│   ├── __init__.py
│   ├── api/
│   │   └── user_api.py
│   ├── models/
│   │   └── user.py
│   └── configuration.py
└── README.md
```

**Usage in Projects**:

```python
from product_api_client import ApiClient, Configuration, UserApi

config = Configuration(
    host="https://api.example.com/v1",
    access_token="your-token"
)

with ApiClient(config) as api_client:
    user_api = UserApi(api_client)
    user = user_api.get_user_by_id("user-id")
```

### Rust Types from Protocol Buffers

**Tool**: `prost` (Protocol Buffers compiler for Rust)

**Cargo.toml**:

```toml
[dependencies]
prost = "0.12"
prost-types = "0.12"

[build-dependencies]
prost-build = "0.12"
```

**build.rs**:

```rust
fn main() {
    prost_build::compile_protos(
        &["../../shared/product-1/schemas/protobuf/user.proto"],
        &["../../shared/product-1/schemas/protobuf/"],
    ).unwrap();
}
```

**Usage in Projects**:

```rust
use product::v1::User;

let user = User {
    id: "user-id".to_string(),
    email: "user@example.com".to_string(),
    name: "John Doe".to_string(),
    created_at: Some(prost_types::Timestamp::default()),
};
```

### GraphQL Client Generation

**Tool**: `graphql-code-generator`

**Configuration**: `codegen.yml`

```yaml
schema: shared/product-1/schemas/graphql/schema.graphql
generates:
  shared/product-1/sdk/typescript/src/generated.ts:
    plugins:
      - typescript
      - typescript-operations
      - typescript-react-apollo
    config:
      withHooks: true
      withComponent: false
```

**Command**:

```bash
npx graphql-code-generator --config codegen.yml
```

**Usage in Projects**:

```typescript
import { useUserQuery } from '@product-1/graphql-client';

function UserProfile({ userId }: { userId: string }) {
  const { data, loading, error } = useUserQuery({
    variables: { id: userId }
  });
  
  if (loading) return <div>Loading...</div>;
  if (error) return <div>Error: {error.message}</div>;
  
  return <div>{data?.user?.name}</div>;
}
```

## Versioning Strategies

### Semantic Versioning

Use semantic versioning (MAJOR.MINOR.PATCH) for all shared schemas and SDKs:

- **MAJOR**: Breaking changes (incompatible API changes)
- **MINOR**: New features (backward-compatible additions)
- **PATCH**: Bug fixes (backward-compatible fixes)

**Example**:

```
shared/product-1/schemas/openapi/
├── api.v1.yaml          # Version 1.x.x
├── api.v2.yaml          # Version 2.x.x (breaking changes)
└── CHANGELOG.md
```

### Changelog Maintenance

Maintain a changelog for all shared resources.

**Example**: `shared/product-1/docs/CHANGELOG.md`

```markdown
# Changelog

All notable changes to shared schemas and SDKs will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.0.0] - 2024-11-15

### Breaking Changes
- Renamed `User.username` to `User.email` in all schemas
- Removed deprecated `User.legacyId` field
- Changed `Order.status` from string to enum

### Migration Guide
See [MIGRATION.md](MIGRATION.md#v2.0.0) for detailed migration instructions.

## [1.2.0] - 2024-10-01

### Added
- New `User.phoneNumber` optional field
- New `Order.trackingNumber` field
- GraphQL subscription for order updates

### Changed
- Improved validation for email addresses
- Updated OpenAPI documentation

## [1.1.0] - 2024-09-15

### Added
- New `Product.category` field
- Support for pagination in list endpoints

### Fixed
- Fixed date-time format in event schemas
```

### Migration Guides

Provide migration guides for breaking changes.

**Example**: `shared/product-1/docs/MIGRATION.md`

```markdown
# Migration Guide

## Migrating to v2.0.0

### Breaking Changes

#### 1. User Schema Changes

**Before (v1.x.x)**:
```json
{
  "id": "123",
  "username": "john@example.com",
  "legacyId": "old-123"
}
```

**After (v2.0.0)**:

```json
{
  "id": "123",
  "email": "john@example.com"
}
```

**Migration Steps**:

1. Update all references from `username` to `email`
2. Remove all references to `legacyId`
3. Update validation logic to use email format

**Code Changes**:

TypeScript:

```typescript
// Before
const username = user.username;

// After
const email = user.email;
```

Python:

```python
# Before
username = user.username

# After
email = user.email
```

#### 2. Order Status Enum

**Before (v1.x.x)**:

```json
{
  "status": "pending"
}
```

**After (v2.0.0)**:

```json
{
  "status": "PENDING"
}
```

**Migration Steps**:

1. Update all status strings to uppercase enum values
2. Update status comparisons to use enum constants
3. Regenerate SDKs to get new enum types

**Valid Status Values**:

- `PENDING`
- `PROCESSING`
- `SHIPPED`
- `DELIVERED`
- `CANCELLED`

### Timeline

- **v1.x.x Support**: Maintained until 2025-03-15
- **v2.0.0 Release**: 2024-11-15
- **Migration Deadline**: 2025-03-15

### Support

For migration assistance, contact the platform team or open an issue.

```

## Tooling Recommendations

### Schema Validation

- **JSON Schema**: `ajv` (JavaScript), `jsonschema` (Python), `serde_json` + `jsonschema` (Rust)
- **OpenAPI**: `swagger-cli`, `@apidevtools/swagger-cli`, `openapi-spec-validator` (Python)
- **GraphQL**: `graphql-schema-linter`, `@graphql-inspector/cli`
- **Protocol Buffers**: `protoc` (official compiler)

### SDK Generation

- **OpenAPI**: `openapi-generator`, `@openapitools/openapi-generator-cli`
- **GraphQL**: `graphql-code-generator`, `apollo-codegen`
- **Protocol Buffers**: `protoc` with language plugins (`protoc-gen-go`, `prost-build`, etc.)

### Documentation

- **OpenAPI**: Swagger UI, ReDoc, Stoplight
- **GraphQL**: GraphQL Playground, GraphiQL, Apollo Studio
- **Protocol Buffers**: `protoc-gen-doc`

### Version Control

- **Schema Versioning**: Git tags, separate version files
- **Breaking Change Detection**: `openapi-diff`, `graphql-inspector diff`
- **Changelog Generation**: `conventional-changelog`, `standard-version`

## Best Practices

### 1. Always Version Schemas

Include version information in all schemas:

```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "$id": "https://example.com/schemas/user.v1.schema.json",
  "version": "1.0.0"
}
```

### 2. Document Breaking Changes

Clearly document all breaking changes in CHANGELOG.md and provide migration guides.

### 3. Maintain Backward Compatibility

When possible, maintain backward compatibility:

- Add new optional fields instead of modifying existing ones
- Deprecate fields before removing them
- Support multiple versions simultaneously during transitions

### 4. Automate SDK Generation

Integrate SDK generation into CI/CD pipelines:

```yaml
# .github/workflows/generate-sdks.yml
name: Generate SDKs

on:
  push:
    paths:
      - 'shared/**/schemas/**'

jobs:
  generate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Generate TypeScript SDK
        run: |
          npx @openapitools/openapi-generator-cli generate \
            -i shared/product-1/schemas/openapi/api.v1.yaml \
            -g typescript-axios \
            -o shared/product-1/sdk/typescript
      - name: Commit generated code
        run: |
          git config user.name "GitHub Actions"
          git config user.email "actions@github.com"
          git add shared/product-1/sdk/
          git commit -m "chore: regenerate SDKs" || true
          git push
```

### 5. Test Schema Changes

Validate schemas before committing:

```bash
# Validate OpenAPI
swagger-cli validate shared/product-1/schemas/openapi/api.v1.yaml

# Validate JSON Schema
ajv validate -s shared/product-1/schemas/json-schema/user.schema.json -d test-data.json

# Validate GraphQL
graphql-schema-linter shared/product-1/schemas/graphql/schema.graphql
```

### 6. Use Schema References

Avoid duplication by using schema references:

```yaml
# OpenAPI with $ref
components:
  schemas:
    User:
      $ref: '../json-schema/user.schema.json'
```

### 7. Document Usage Examples

Include usage examples in schema documentation:

```yaml
# OpenAPI example
paths:
  /users:
    post:
      requestBody:
        content:
          application/json:
            schema:
              $ref: '#/components/schemas/CreateUserInput'
            examples:
              basic:
                value:
                  email: "user@example.com"
                  name: "John Doe"
```

## Summary

- **Opt-In Only**: Shared resources are used only with explicit instruction
- **Product-Scoped**: Organize shared resources by product name
- **Multiple Formats**: Support JSON Schema, OpenAPI, GraphQL, Protocol Buffers
- **SDK Generation**: Automate SDK generation for multiple languages
- **Versioning**: Use semantic versioning and maintain changelogs
- **Migration Guides**: Provide clear migration paths for breaking changes
- **Tooling**: Use industry-standard tools for validation and generation
- **Best Practices**: Version everything, document changes, automate processes

For questions or assistance with shared resources, refer to the workspace documentation or contact the platform team.
