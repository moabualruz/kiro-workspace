# Shared Resources Steering

**Command**: Opt-in shared resources for multi-project products. Explicit sharing only. Product-scoped organization.

## Rules

| Scenario | Action | Requirement |
|----------|--------|-------------|
| **Default project behavior** | Maintain complete isolation; no automatic sharing | All projects start isolated |
| **Explicit sharing request** | Create product-scoped shared resources in `/shared/<product>/` | Only when explicitly instructed to share |
| **Schema sharing** | Use JSON Schema, OpenAPI, GraphQL, or Protocol Buffers | Cross-platform consistency required |
| **SDK generation** | Automate SDK generation for TypeScript, Python, Rust, Dart | Multiple platforms need same API |
| **Event sharing** | Define domain events in shared schemas | Event-driven architecture across projects |
| **Version management** | Use semantic versioning; maintain changelogs and migration guides | Breaking changes possible |

## Sharing Criteria

**Create Shared Resources When**: Multiple projects in same product need identical schemas, APIs, events, or SDKs

**Never Share**: Single-project code, language-specific implementations, experimental features

## Directory Structure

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

## Schema Formats

**JSON Schema**: For data validation across platforms
**OpenAPI**: For REST API contracts
**GraphQL SDL**: For GraphQL APIs
**Protocol Buffers**: For efficient cross-platform serialization

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "shared resources", "cross-project sharing", "product sharing", "shared schemas", "SDK generation", "multi-project"

**Sharing Enforcement**:

- Require explicit instruction before creating shared resources
- Validate product-scoped organization
- Ensure proper schema versioning
- Mandate changelog and migration guide maintenance

## Conditional Loading

**Always Load When**: Setting up shared resources between projects, creating product-scoped schemas, generating cross-platform SDKs

**Load When Needed** (trigger keywords in parentheses):

- **Schema Definition** (schemas, validation, contracts): Use appropriate schema format for cross-platform consistency
- **SDK Generation** (SDK, client libraries, API clients): Automate generation for TypeScript, Python, Rust, Dart
- **Event Architecture** (events, event-driven, domain events): Define shared event schemas for cross-service communication
- **Versioning** (versioning, breaking changes, migration): Use semantic versioning with changelogs and migration guides

## Resources

**Process**: [workspace-governance](./workspace-governance.md) | [architecture-standards](./architecture-standards.md)

**Schemas**: learning/shared/README.md for detailed schema format guidance

**SDK Generation**: learning/shared/README.md for automated SDK generation workflows

**Versioning**: learning/shared/README.md for semantic versioning and migration strategies