# High-Level Glossary

This glossary defines key concepts you'll encounter when using AutoHelper. Terms are organized by category for easy reference.

---

## Core Concepts

### Workspace
A multi-project development environment containing isolated projects, shared resources, templates, boilerplates, and governance rules. A workspace is the top-level container for all your projects.

**Example**: Your company's development workspace containing 10 microservices, shared libraries, and organizational standards.

**Related**: Project, Metadata, Governance

---

### Project
An independent application or service with its own architecture, dependencies, and specifications. Projects are isolated by default and don't share code unless explicitly instructed.

**Example**: `user-service`, `order-api`, `web-app` are separate projects in the same workspace.

**Related**: Workspace, Entity, Metadata

---

### Metadata
Project configuration describing the project's architecture, entities, events, APIs, and requirements. Metadata is the single source of truth for project structure.

**Example**: Metadata specifies that the User Service has User and Order entities, REST and GraphQL APIs, and PostgreSQL database.

**Related**: Project, Entity, API, Validation

---

### Isolation by Default
Each project is completely independent unless explicitly instructed to share resources. This prevents unintended side effects and maintains clear project boundaries.

**Example**: Changes to user-service don't affect order-service unless they explicitly share code.

**Related**: Project, Explicit Sharing

---

### Explicit Sharing
Shared resources are only created when explicitly requested. Sharing must be intentional and documented.

**Example**: "Enable shared authentication logic between mobile-app and web-app" creates shared auth code.

**Related**: Isolation by Default, Shared Resources

---

## Workflow Concepts

### Spec
A feature specification containing requirements, design, and implementation tasks. Specs guide development through a structured seven-phase workflow.

**Components**:
- **Requirements**: What needs to be built (user stories and acceptance criteria)
- **Design**: How it will be built (architecture and technical decisions)
- **Tasks**: Implementation steps (coding tasks and subtasks)

**Example**: A spec for "User Authentication" includes requirements for login/logout, design for JWT tokens, and tasks for implementing auth endpoints.

**Related**: Requirements, Design, Tasks, Workflow

---

### Requirements
Formal specifications of what the system must do. Requirements follow EARS patterns and include user stories and acceptance criteria.

**Example**: "WHEN a user logs in, THE system SHALL validate credentials and return a JWT token"

**Related**: Spec, Design, Acceptance Criteria

---

### Design
Technical design document describing how requirements will be implemented. Design includes architecture, components, data models, and error handling.

**Example**: Design specifies JWT token structure, database schema for users, and API endpoint design.

**Related**: Spec, Requirements, Architecture

---

### Tasks
Implementation tasks derived from design. Tasks are concrete coding activities that build incrementally on each other.

**Example**: "Implement User entity with validation" → "Implement UserService with CRUD operations" → "Implement UserController with REST endpoints"

**Related**: Spec, Design, Implementation

---

### Workflow
A structured seven-phase development process: Request → Analysis → Clarification → Refinement → Generation → Validation → Business Logic.

**Purpose**: Ensures systematic, consistent development with human approval at each phase.

**Related**: Spec, Requirements, Design, Tasks

---

## Generation Concepts

### Template
Code patterns and snippets for specific components. Templates use placeholders that are replaced with project-specific values.

**Example**: A NestJS service template with placeholders for entity name, fields, and validation rules.

**Related**: Boilerplate, Generation, Placeholder

---

### Boilerplate
Pre-built project scaffolding for specific technology stacks. Boilerplates provide the initial project structure and configuration.

**Example**: A NestJS boilerplate includes project structure, package.json, tsconfig.json, and basic service setup.

**Related**: Template, Generation, Technology Stack

---

### Entity
A domain object with attributes and relationships. Entities represent core business concepts.

**Example**: User entity with fields (name, email, age) and relationships (has many Orders).

**Related**: Attribute, Relationship, API, Migration

---

### Attribute
A property or field of an entity. Attributes have types and constraints.

**Example**: User entity has attributes: name (string), email (string, unique), age (integer, optional).

**Related**: Entity, Type, Validation

---

### Relationship
A connection between entities. Relationships define how entities relate to each other.

**Example**: User has many Orders (one-to-many), Order belongs to User (many-to-one).

**Related**: Entity, Foreign Key

---

### API
An application programming interface for external communication. APIs define how clients interact with the system.

**Types**:
- **REST**: HTTP-based API with endpoints for CRUD operations
- **GraphQL**: Query language for flexible data fetching
- **gRPC**: High-performance RPC framework

**Example**: User Service exposes REST endpoints (/users, /users/{id}) and GraphQL queries (users, user(id)).

**Related**: Endpoint, Operation, Schema

---

### Endpoint
A specific URL path and HTTP method that performs an action. Endpoints are part of REST APIs.

**Example**: `POST /users` creates a new user, `GET /users/{id}` retrieves a user.

**Related**: API, HTTP Method, Request, Response

---

### Migration
A database schema change script. Migrations define how the database evolves over time.

**Example**: Migration 001 creates users table, Migration 002 adds email_verified column.

**Related**: Database, Schema, Version Control

---

### CRUD
Create, Read, Update, Delete operations. CRUD operations are the basic operations for managing entities.

**Example**: Create User, Read User by ID, Update User, Delete User.

**Related**: Entity, API, Endpoint

---

## Governance Concepts

### Steering Rules
AI guidance files that influence workspace behavior and conventions. Steering rules are stored in `.ai/control-sack/` and applied project-by-project.

**Example**: Steering rules specify naming conventions, folder structures, and coding standards.

**Related**: Governance, Compliance, Standards

---

### Governance
Rules and policies that ensure workspace integrity, consistency, and compliance. Governance is enforced during generation and validation.

**Example**: Governance rules prevent cross-project dependencies, enforce naming conventions, and require compliance checks.

**Related**: Steering Rules, Compliance, Validation

---

### Compliance
Requirements for regulatory or organizational standards. Compliance rules are checked during generation.

**Example**: HIPAA compliance requires encryption, audit logging, and access control.

**Related**: Governance, Security, Validation

---

### Validation
Process of checking generated code against rules, standards, and requirements. Validation ensures quality and compliance.

**Example**: Validation checks syntax, linting rules, type safety, and compliance requirements.

**Related**: Governance, Quality, Testing

---

### Approval
Human review and authorization of significant changes. Approvals ensure human control over automation.

**Example**: Code generation requires approval before applying changes to the project.

**Related**: Workflow, Governance, Human-in-the-Loop

---

## Advanced Concepts

### Metadata-Driven Architecture
Architecture where all configuration is stored in metadata rather than hardcoded. This enables systematic generation and consistency.

**Benefit**: Changes to metadata automatically propagate to generated code.

**Related**: Metadata, Generation, Consistency

---

### Deterministic Generation
Code generation that produces consistent, reproducible results. Same input always produces same output.

**Benefit**: Reliable, predictable code generation without surprises.

**Related**: Generation, Templates, Boilerplates

---

### Learning System
Process of analyzing projects to extract patterns and improve templates. Learning enables continuous workspace improvement.

**Example**: Learning system discovers that all services use the same error handling pattern and updates templates to include it.

**Related**: Workspace, Evolution, Patterns

---

### Namespace
Hierarchical naming structure for organizing code and resources. Namespaces prevent naming collisions and organize code logically.

**Example**: `com.company.user_service.auth.AuthService` is a fully qualified namespace.

**Related**: Organization, Naming Convention, Package

---

### Audit Trail
Record of all changes and operations for traceability. Audit trails enable accountability and debugging.

**Example**: Audit trail shows who created the User entity, when it was created, and what changes were made.

**Related**: Governance, Compliance, History

---

### Sandbox
Isolated testing environment for validating templates and boilerplates before deployment.

**Purpose**: Test changes safely without affecting production projects.

**Related**: Testing, Validation, Quality

---

## Concept Relationships

```
Workspace
├─ Projects (isolated by default)
│  ├─ Metadata (configuration)
│  │  ├─ Entities (domain objects)
│  │  ├─ APIs (interfaces)
│  │  └─ Integrations (external connections)
│  ├─ Specs (requirements, design, tasks)
│  └─ Generated Code (from templates)
│
├─ Templates (code patterns)
├─ Boilerplates (project scaffolding)
├─ Steering Rules (guidance)
└─ Governance (rules and policies)
```

---

## Quick Reference by Activity

### Creating a Project
- **Workspace**: Container for your project
- **Project**: Your new application
- **Boilerplate**: Initial project structure
- **Metadata**: Project configuration

### Adding an Entity
- **Entity**: Domain object (User, Order, etc.)
- **Attributes**: Entity properties (name, email, etc.)
- **Relationships**: Connections to other entities
- **Validation**: Rules for entity data

### Generating Code
- **Template**: Code pattern to use
- **Placeholder**: Value to substitute
- **Generation**: Process of creating code
- **Validation**: Checking generated code

### Approving Changes
- **Approval**: Human authorization
- **Audit Trail**: Record of approval
- **Governance**: Rules being enforced
- **Compliance**: Standards being checked

---

## Common Phrases

- **"Isolation by default"**: Projects are independent unless explicitly shared
- **"Metadata-driven"**: Configuration stored in metadata, not hardcoded
- **"Deterministic generation"**: Same input always produces same output
- **"Human-in-the-loop"**: Humans approve significant changes
- **"Explicit sharing"**: Sharing must be intentional and documented
- **"Workspace learning"**: System improves by analyzing projects

---

**Need more help?** → [Quick-Start Guide](QUICKSTART.md) | [Workflows](WORKFLOWS.md) | [Onboarding](ONBOARDING.md)
