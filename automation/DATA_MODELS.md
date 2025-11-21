# AutoHelper Data Models Documentation

This document provides detailed documentation of the core data models used in AutoHelper.

## Overview

AutoHelper uses a metadata-driven architecture where all project configuration is stored in structured data models. These models serve as the single source of truth for project structure, architecture, and generation rules.

## Core Data Models

### Workspace Model

The Workspace model represents the entire workspace configuration and identity.

```yaml
workspace:
  # Workspace Identity
  identity:
    type: "personal|commercial|open-source"
    name: "workspace-name"
    organization: "organization-name"  # For commercial
    community: "community-name"         # For open-source
  
  # Workspace Version
  version: "1.0.0"
  schema_version: "1.0"
  created: "2024-01-01T00:00:00Z"
  last_modified: "2024-01-01T00:00:00Z"
  
  # Workspace Behavior
  learning:
    enabled: true
    includes_proprietary: false        # Commercial only
    includes_private: false            # OSS only
  
  licensing:
    default_license: "MIT|Apache-2.0|Proprietary"
    enforce_compatibility: true
    allowed_licenses: [...]
  
  namespace:
    strategy: "organizational|community|personal"
    root: "com.organization|org.community|personal"
  
  ip_boundaries:
    enforce: true|false
    private_projects: [...]
    commercial_projects: [...]
    open_source_projects: [...]
  
  # Workspace Metadata
  projects: [...]
  templates: [...]
  boilerplates: [...]
  governance_rules: [...]
```

**Attributes**:

- `identity`: Workspace type and identity declaration
- `version`: Semantic version of workspace
- `learning`: Learning system configuration
- `licensing`: License governance
- `namespace`: Namespace strategy
- `ip_boundaries`: IP protection rules

### Project Model

The Project model represents an individual project within the workspace.

```yaml
project:
  # Project Identity
  name: "project-name"
  namespace: "com.org.project"
  description: "Project description"
  
  # Project Metadata
  version: "1.0.0"
  created: "2024-01-01T00:00:00Z"
  last_modified: "2024-01-01T00:00:00Z"
  
  # Project Configuration
  architecture:
    type: "microservices|monolith|serverless"
    framework: "nestjs|axum|fastapi|gin"
    language: "typescript|rust|python|go"
    database: "postgresql|mongodb|dynamodb"
  
  # Project Classification
  purpose: "api|web|mobile|library|tool"
  category: "commercial|open-source|personal"
  
  # Project Content
  entities: [...]
  apis: [...]
  events: [...]
  integrations: [...]
  
  # Project Governance
  compliance_requirements: [...]
  security_requirements: [...]
  
  # Project State
  state: "creation|active|evolution|archived"
  
  # Applied Templates and Boilerplates
  applied_templates:
    - name: "template-name"
      version: "1.0.0"
      applied_at: "2024-01-01T00:00:00Z"
  
  applied_boilerplates:
    - name: "boilerplate-name"
      version: "1.0.0"
      applied_at: "2024-01-01T00:00:00Z"
```

**Attributes**:

- `name`: Project name
- `namespace`: Hierarchical namespace
- `architecture`: Technology stack and architecture
- `entities`: Domain entities
- `apis`: API definitions
- `events`: Domain events
- `state`: Current lifecycle state

### Entity Model

The Entity model represents a domain entity with attributes and relationships.

```yaml
entity:
  # Entity Identity
  name: "User"
  namespace: "com.org.project.entities"
  description: "User entity"
  
  # Entity Attributes
  attributes:
    - name: "id"
      type: "UUID"
      required: true
      unique: true
      description: "Unique identifier"
    
    - name: "email"
      type: "String"
      required: true
      unique: true
      validation:
        pattern: "^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}$"
        message: "Invalid email format"
    
    - name: "created_at"
      type: "Timestamp"
      required: true
      auto_generated: true
    
    - name: "updated_at"
      type: "Timestamp"
      required: true
      auto_generated: true
  
  # Entity Relationships
  relationships:
    - name: "orders"
      type: "one-to-many"
      target_entity: "Order"
      cardinality: "1..n"
      cascade_delete: false
    
    - name: "profile"
      type: "one-to-one"
      target_entity: "UserProfile"
      cardinality: "1..1"
      cascade_delete: true
  
  # Entity Lifecycle
  lifecycle:
    created_event: "UserCreated"
    updated_event: "UserUpdated"
    deleted_event: "UserDeleted"
  
  # Entity Validation
  validation_rules:
    - name: "email_unique"
      type: "unique"
      fields: ["email"]
    
    - name: "email_format"
      type: "pattern"
      fields: ["email"]
      pattern: "^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}$"
```

**Attributes**:

- `name`: Entity name
- `attributes`: Entity fields with types and constraints
- `relationships`: Relationships to other entities
- `lifecycle`: Associated events
- `validation_rules`: Validation constraints

### API Model

The API model represents an API endpoint or operation.

```yaml
api:
  # API Identity
  name: "UserAPI"
  namespace: "com.org.project.apis"
  type: "REST|GraphQL|gRPC"
  version: "1.0.0"
  
  # API Endpoints (for REST)
  endpoints:
    - method: "GET"
      path: "/users/{id}"
      description: "Get user by ID"
      parameters:
        - name: "id"
          type: "UUID"
          required: true
          location: "path"
      response:
        status: 200
        schema: "User"
      errors:
        - status: 404
          message: "User not found"
    
    - method: "POST"
      path: "/users"
      description: "Create new user"
      request:
        schema: "CreateUserRequest"
      response:
        status: 201
        schema: "User"
      errors:
        - status: 400
          message: "Invalid request"
        - status: 409
          message: "User already exists"
  
  # API Operations (for GraphQL)
  operations:
    - name: "getUser"
      type: "query"
      parameters:
        - name: "id"
          type: "UUID"
          required: true
      response: "User"
    
    - name: "createUser"
      type: "mutation"
      parameters:
        - name: "input"
          type: "CreateUserInput"
          required: true
      response: "User"
  
  # API Security
  security:
    authentication: "JWT|OAuth2|API_KEY"
    authorization: "RBAC|ABAC"
    rate_limiting:
      requests_per_minute: 100
      requests_per_hour: 5000
  
  # API Documentation
  documentation:
    description: "User management API"
    examples:
      - request: "GET /users/123"
        response: "{ id: 123, email: user@example.com }"
```

**Attributes**:

- `name`: API name
- `type`: API type (REST, GraphQL, gRPC)
- `endpoints`: API endpoints (for REST)
- `operations`: API operations (for GraphQL)
- `security`: Security configuration
- `documentation`: API documentation

### Event Model

The Event model represents a domain event.

```yaml
event:
  # Event Identity
  name: "UserCreated"
  namespace: "com.org.project.events"
  version: "1.0.0"
  
  # Event Schema
  schema:
    type: "object"
    properties:
      event_id:
        type: "UUID"
        description: "Unique event identifier"
      aggregate_id:
        type: "UUID"
        description: "User ID"
      event_type:
        type: "string"
        enum: ["UserCreated"]
      timestamp:
        type: "Timestamp"
        description: "Event timestamp"
      data:
        type: "object"
        properties:
          user_id:
            type: "UUID"
          email:
            type: "String"
          created_at:
            type: "Timestamp"
  
  # Event Lifecycle
  lifecycle:
    source_entity: "User"
    trigger: "entity_created"
    handlers:
      - name: "SendWelcomeEmail"
        type: "async"
      - name: "InitializeUserProfile"
        type: "sync"
  
  # Event Documentation
  documentation:
    description: "Emitted when a new user is created"
    example:
      event_id: "550e8400-e29b-41d4-a716-446655440000"
      aggregate_id: "550e8400-e29b-41d4-a716-446655440001"
      event_type: "UserCreated"
      timestamp: "2024-01-01T00:00:00Z"
      data:
        user_id: "550e8400-e29b-41d4-a716-446655440001"
        email: "user@example.com"
        created_at: "2024-01-01T00:00:00Z"
```

**Attributes**:

- `name`: Event name
- `schema`: Event schema definition
- `lifecycle`: Event lifecycle and handlers
- `documentation`: Event documentation

### Integration Model

The Integration model represents a connection to an external system.

```yaml
integration:
  # Integration Identity
  name: "EmailService"
  namespace: "com.org.project.integrations"
  type: "webhook|api|message-queue|database"
  
  # Integration Configuration
  target:
    system: "SendGrid|Stripe|AWS|etc"
    endpoint: "https://api.sendgrid.com"
    protocol: "HTTP|AMQP|JDBC"
  
  # Integration Authentication
  authentication:
    type: "API_KEY|OAuth2|Basic|Mutual_TLS"
    credentials:
      api_key: "${SENDGRID_API_KEY}"
      secret: "${SENDGRID_SECRET}"
  
  # Integration Behavior
  retry_policy:
    max_retries: 3
    backoff_strategy: "exponential"
    initial_delay_ms: 100
    max_delay_ms: 10000
  
  error_handling:
    on_failure: "retry|dead_letter|ignore"
    dead_letter_queue: "email-failures"
  
  # Integration Monitoring
  monitoring:
    log_requests: true
    log_responses: true
    track_latency: true
    alert_on_failure: true
  
  # Integration Documentation
  documentation:
    description: "SendGrid email service integration"
    operations:
      - name: "SendEmail"
        description: "Send email via SendGrid"
        parameters:
          - name: "to"
            type: "String"
          - name: "subject"
            type: "String"
          - name: "body"
            type: "String"
```

**Attributes**:

- `name`: Integration name
- `type`: Integration type
- `target`: Target system configuration
- `authentication`: Authentication configuration
- `retry_policy`: Retry strategy
- `error_handling`: Error handling strategy

### Template Model

The Template model represents a code template.

```yaml
template:
  # Template Identity
  name: "nestjs-service"
  namespace: "com.org.templates"
  version: "1.2.3"
  
  # Template Metadata
  description: "NestJS service template"
  author: "Architecture Team"
  created: "2024-01-01T00:00:00Z"
  
  # Template Compatibility
  compatibility:
    nestjs: ">=9.0.0"
    typescript: ">=4.8.0"
    node: ">=16.0.0"
  
  # Template Content
  files:
    - path: "src/{{service-name}}.service.ts"
      content: |
        import { Injectable } from '@nestjs/common';
        
        @Injectable()
        export class {{ServiceName}}Service {
          // Service implementation
        }
    
    - path: "src/{{service-name}}.controller.ts"
      content: |
        import { Controller } from '@nestjs/common';
        import { {{ServiceName}}Service } from './{{service-name}}.service';
        
        @Controller('{{service-path}}')
        export class {{ServiceName}}Controller {
          constructor(private readonly service: {{ServiceName}}Service) {}
        }
  
  # Template Placeholders
  placeholders:
    - name: "ServiceName"
      description: "Service class name"
      pattern: "^[A-Z][a-zA-Z0-9]*$"
    
    - name: "service-name"
      description: "Service file name (kebab-case)"
      pattern: "^[a-z][a-z0-9-]*$"
    
    - name: "service-path"
      description: "Service API path"
      pattern: "^/[a-z][a-z0-9-/]*$"
  
  # Template Changelog
  changelog:
    - version: "1.2.3"
      date: "2024-01-01"
      changes:
        - "Added error handling"
        - "Improved validation"
    
    - version: "1.2.2"
      date: "2023-12-01"
      changes:
        - "Fixed import paths"
```

**Attributes**:

- `name`: Template name
- `version`: Semantic version
- `compatibility`: Compatibility requirements
- `files`: Template files with placeholders
- `placeholders`: Placeholder definitions
- `changelog`: Version history

### Governance Rule Model

The Governance Rule model represents a workspace governance rule.

```yaml
governance_rule:
  # Rule Identity
  name: "ProjectIsolation"
  namespace: "com.org.governance"
  version: "1.0.0"
  
  # Rule Definition
  description: "Enforce project isolation by default"
  severity: "error|warning"
  
  # Rule Conditions
  conditions:
    - type: "project_creation"
      description: "When creating a project"
    
    - type: "resource_sharing"
      description: "When sharing resources"
  
  # Rule Constraints
  constraints:
    - name: "no_implicit_sharing"
      description: "Prevent implicit resource sharing"
      enforcement: "block"
    
    - name: "explicit_sharing_required"
      description: "Require explicit sharing declaration"
      enforcement: "block"
  
  # Rule Precedence
  precedence: 100
  conflicts_with: []
  
  # Rule Enforcement
  enforcement:
    phase: "validation|generation|execution"
    action: "block|warn|log"
    error_message: "Project isolation violated"
  
  # Rule Documentation
  documentation:
    rationale: "Prevent accidental cross-project contamination"
    examples:
      - "Projects must be independent by default"
      - "Sharing requires explicit configuration"
```

**Attributes**:

- `name`: Rule name
- `description`: Rule description
- `conditions`: When rule applies
- `constraints`: Rule constraints
- `precedence`: Rule precedence
- `enforcement`: How rule is enforced

## Data Model Relationships

### Entity-Relationship Diagram

```mermaid
erDiagram
    WORKSPACE ||--o{ PROJECT : contains
    WORKSPACE ||--o{ TEMPLATE : has
    WORKSPACE ||--o{ BOILERPLATE : has
    WORKSPACE ||--o{ GOVERNANCE_RULE : defines
    
    PROJECT ||--o{ ENTITY : contains
    PROJECT ||--o{ API : contains
    PROJECT ||--o{ EVENT : contains
    PROJECT ||--o{ INTEGRATION : contains
    
    ENTITY ||--o{ ATTRIBUTE : has
    ENTITY ||--o{ RELATIONSHIP : has
    
    API ||--o{ ENDPOINT : has
    ENDPOINT ||--o{ PARAMETER : has
    
    TEMPLATE ||--o{ PLACEHOLDER : has
    BOILERPLATE ||--o{ FILE : contains
    
    GOVERNANCE_RULE ||--o{ CONSTRAINT : defines
```

## Data Model Validation

### Validation Rules

1. **Uniqueness**: Names must be unique within namespace
2. **Naming Conventions**: Follow kebab-case for files, PascalCase for classes
3. **Type Consistency**: All types must be valid and consistent
4. **Reference Integrity**: All references must point to existing entities
5. **Completeness**: All required fields must be present
6. **Compatibility**: Version compatibility must be satisfied

### Validation Examples

```yaml
# Valid Entity
entity:
  name: "User"
  namespace: "com.org.project.entities"
  attributes:
    - name: "id"
      type: "UUID"
      required: true

# Invalid Entity (missing namespace)
entity:
  name: "User"
  attributes:
    - name: "id"
      type: "UUID"

# Invalid Entity (invalid type)
entity:
  name: "User"
  namespace: "com.org.project.entities"
  attributes:
    - name: "id"
      type: "InvalidType"  # Not a valid type
```

## Data Model Versioning

### Version Strategy

- **Major Version**: Breaking changes to model structure
- **Minor Version**: New fields or optional changes
- **Patch Version**: Bug fixes and clarifications

### Migration Strategy

When data model schema changes:

1. Detect schema version
2. Load migration script
3. Transform data to new schema
4. Validate migrated data
5. Backup previous version
6. Update to new version
7. Log migration

---

## Document Information

- **Version**: 1.0.0
- **Last Updated**: November 17, 2025
- **Author**: AutoHelper Architecture Team
- **Status**: Active
- **Related Documents**:
  - `automation/ARCHITECTURE.md`
  - `automation/COMPONENT_DIAGRAMS.md`
  - `.kiro/specs/workspace-automation-workflows/design.md`
