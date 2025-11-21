---
inclusion: always
title: Architecture Patterns and Design Guidelines
description: Comprehensive guide to architecture patterns available in the workspace
version: 1.0.0
---

# Architecture Patterns and Design Guidelines

## Overview

This workspace provides comprehensive architecture patterns and implementation guides. Use these resources when designing new features or refactoring existing code.

## Core Architecture Patterns

### Domain-Driven Design (DDD)

**Implementation Guide**: [knowledge-base/architecture/ddd-implementation-guide.md](../../knowledge-base/architecture/ddd-implementation-guide.md)

**When to Use**:

- Complex business domains
- Multiple bounded contexts
- Rich domain models
- Event-driven systems

**Key Concepts**:

- Entities, Value Objects, Aggregates
- Domain Events
- Repositories
- Domain Services

**Best Practices**: [best-practices/architecture/ddd-tactical-patterns.md](../../best-practices/architecture/ddd-tactical-patterns.md)

### Hexagonal Architecture (Ports & Adapters)

**Implementation Guide**: [knowledge-base/architecture/hexagonal-implementation-guide.md](../../knowledge-base/architecture/hexagonal-implementation-guide.md)

**When to Use**:

- Need for technology independence
- Multiple integration points
- Testability is critical
- Long-term maintainability

**Best Practices**: [best-practices/architecture/hexagonal-architecture.md](../../best-practices/architecture/hexagonal-architecture.md)

### CQRS and Event-Driven Architecture

**Pattern Guide**: [knowledge-base/patterns/cqrs-patterns.md](../../knowledge-base/patterns/cqrs-patterns.md)

**Event-Driven Patterns**: [knowledge-base/patterns/event-driven-patterns.md](../../knowledge-base/patterns/event-driven-patterns.md)

**Best Practices**: [best-practices/architecture/cqrs-event-driven.md](../../best-practices/architecture/cqrs-event-driven.md)

**When to Use**:

- Read/write workload separation
- Event sourcing requirements
- Scalability needs
- Audit trail requirements

### Offline-First Architecture

**Best Practices**: [best-practices/architecture/offline-first.md](../../best-practices/architecture/offline-first.md)

**Implementation Guides**:

- [Conflict Resolution](../../knowledge-base/offline-first/conflict-resolution.md)
- [Local Storage Guide](../../knowledge-base/offline-first/local-storage-guide.md)
- [Sync Strategies](../../knowledge-base/offline-first/sync-strategies.md)

**Testing**: [best-practices/testing/offline-first-testing.md](../../best-practices/testing/offline-first-testing.md)

**Checklist**: [checklists/offline-first-implementation.md](../../checklists/offline-first-implementation.md)

**When to Use**:

- Mobile applications
- Unreliable network conditions
- Field operations
- Enhanced user experience

## Specialized Architecture Patterns

### Microservices

**Knowledge Base**: [knowledge-base/architecture/microservices/](../../knowledge-base/architecture/microservices/)

**When to Use**:

- Large-scale systems
- Independent team deployment
- Technology diversity
- Scalability requirements

### Modular Monolith

**Knowledge Base**: [knowledge-base/architecture/modular-monolith/](../../knowledge-base/architecture/modular-monolith/)

**When to Use**:

- Starting a new project
- Team size < 20 developers
- Simpler deployment model
- Clear module boundaries

### Event Sourcing

**Knowledge Base**: [knowledge-base/architecture/event-sourcing/](../../knowledge-base/architecture/event-sourcing/)

**When to Use**:

- Complete audit trail required
- Time-travel debugging needed
- Event replay capabilities
- Complex business workflows

### Web3 Architecture

**Knowledge Base**: [knowledge-base/architecture/web3/](../../knowledge-base/architecture/web3/)

**When to Use**:

- Blockchain integration
- Decentralized applications
- Smart contract interaction
- Cryptocurrency features

## Templates for Architecture Components

### Domain Layer Templates

**Entity Template**: [templates/domain/entity/](../../templates/domain/entity/)

- Base entity structure
- Identity management
- Domain validation

**Value Object Template**: [templates/domain/value-object/](../../templates/domain/value-object/)

- Immutable value objects
- Validation logic
- Equality comparison

**Domain Event Template**: [templates/domain/event/](../../templates/domain/event/)

- Event structure
- Event metadata
- Event versioning

**Repository Interface Template**: [templates/domain/repository/](../../templates/domain/repository/)

- Repository contracts
- Query methods
- Persistence abstraction

**Domain Service Template**: [templates/domain/service/](../../templates/domain/service/)

- Business logic orchestration
- Cross-aggregate operations

### Application Layer Templates

**Use Case Template**: [templates/application/use-case/](../../templates/application/use-case/)

- Command/Query handlers
- Application services
- Transaction boundaries

**CQRS Templates**: [templates/application/cqrs/](../../templates/application/cqrs/)

- Command handlers
- Query handlers
- Command/Query separation

**DTO Template**: [templates/application/dto/](../../templates/application/dto/)

- Data transfer objects
- Request/Response models
- Validation attributes

**Validation Template**: [templates/application/validation/](../../templates/application/validation/)

- Input validation
- Business rule validation
- Validation pipelines

### Infrastructure Layer Templates

**Repository Implementation**: [templates/infrastructure/repository/](../../templates/infrastructure/repository/)

- Concrete repository implementations
- ORM integration
- Query optimization

**API Client Template**: [templates/infrastructure/api-client/](../../templates/infrastructure/api-client/)

- HTTP client wrappers
- Error handling
- Retry logic

**Exception Handler Template**: [templates/infrastructure/exception-handler/](../../templates/infrastructure/exception-handler/)

- Global exception handling
- Error response formatting
- Logging integration

**Security Templates**: [templates/infrastructure/security/](../../templates/infrastructure/security/)

- Authentication
- Authorization
- Token management

### Interface Layer Templates

**REST Controller Template**: [templates/interfaces/rest-controller/](../../templates/interfaces/rest-controller/)

- API endpoints
- Request/Response mapping
- HTTP status codes

**GraphQL Templates**: [templates/infrastructure/graphql/](../../templates/infrastructure/graphql/)

- Resolvers
- Schema definitions
- Query/Mutation handlers

## Schema Sharing Patterns

**Schema Sharing Guide**: [knowledge-base/patterns/schema-sharing.md](../../knowledge-base/patterns/schema-sharing.md)

**When to Use**:

- Multi-platform products (mobile + web + backend)
- Shared type definitions
- API contract enforcement
- SDK generation

**Best Practices**:

- Version schemas properly
- Use semantic versioning
- Document breaking changes
- Generate SDKs automatically

## Workflow Patterns

**BPMN Patterns**: [knowledge-base/workflows/bpmn-patterns/](../../knowledge-base/workflows/bpmn-patterns/)

**Workflow Templates**: [templates/workflows/](../../templates/workflows/)

- [Workflow Schema](../../templates/workflows/workflow-schema.json)
- [Examples](../../templates/workflows/examples/)
- [Code Generation](../../templates/workflows/codegen/)

**When to Use**:

- Complex business processes
- Multi-step approvals
- State machine requirements
- Process automation

## UI Composition Patterns

**UI Composition Templates**: [templates/ui-compositions/](../../templates/ui-compositions/)

- [UI Components Guide](../../templates/ui-compositions/UI-COMPONENTS.md)
- [Schema Definition](../../templates/ui-compositions/ui-composition-schema.json)
- [Examples](../../templates/ui-compositions/examples/)
- [Code Generation](../../templates/ui-compositions/codegen/)

**When to Use**:

- Dynamic UI generation
- White-label applications
- Form builders
- Configuration-driven UIs

## Rust-Specific Architecture Patterns

### Trait-Based Polymorphism

**Guide**: [architecture-patterns/rust/trait-based-polymorphism.md](../../architecture-patterns/rust/trait-based-polymorphism.md)

**When to Use**:

- Replacing OOP inheritance patterns
- Building extensible systems
- Implementing strategy patterns
- Creating flexible APIs

**Key Concepts**:

- Trait objects vs generics
- Blanket implementations
- Associated types
- Sealed traits

### Event-Driven Architecture in Rust

**Guide**: [architecture-patterns/rust/event-driven-architecture.md](../../architecture-patterns/rust/event-driven-architecture.md)

**When to Use**:

- Loosely-coupled systems
- Async/await workflows
- Pub/sub patterns
- Event sourcing

**Key Tools**:

- tokio channels
- crossbeam
- async-trait
- Event buses

### Plugin Architecture

**Guide**: [architecture-patterns/rust/plugin-architecture.md](../../architecture-patterns/rust/plugin-architecture.md)

**When to Use**:

- Extensible CLI tools
- Dynamic loading requirements
- Third-party integrations
- Modular systems

**Key Concepts**:

- Dynamic library loading
- Trait-based plugin contracts
- Plugin discovery
- Versioning strategies

### ECS (Entity-Component-System) Patterns

**Guide**: [architecture-patterns/rust/ecs-patterns.md](../../architecture-patterns/rust/ecs-patterns.md)

**When to Use**:

- High-performance systems
- Data-oriented design
- Game engines
- Simulation systems

**Key Concepts**:

- Entity management
- Component storage
- System scheduling
- Query systems

### Domain-Driven Design in Rust

**Guide**: [architecture-patterns/rust/domain-driven-design.md](../../architecture-patterns/rust/domain-driven-design.md)

**When to Use**:

- Complex business domains
- Type-driven modeling
- Aggregate design
- Bounded contexts

**Key Concepts**:

- Type-driven domain modeling
- Entities and value objects
- Aggregates
- Domain events

### Modular Composition

**Guide**: [architecture-patterns/rust/modular-composition.md](../../architecture-patterns/rust/modular-composition.md)

**When to Use**:

- Large projects
- Workspace organization
- Clear module boundaries
- Dependency management

**Key Concepts**:

- Module hierarchies
- Visibility rules
- Workspace structure
- Feature flags

### Dependency Inversion

**Guide**: [architecture-patterns/rust/dependency-inversion.md](../../architecture-patterns/rust/dependency-inversion.md)

**When to Use**:

- Testable code
- Loose coupling
- Flexible architectures
- Trait-based design

**Key Concepts**:

- Trait-based dependencies
- Inversion of control
- Dependency injection
- Mock implementations

### Command Bus Pattern

**Guide**: [architecture-patterns/rust/command-bus.md](../../architecture-patterns/rust/command-bus.md)

**When to Use**:

- Command handling
- CQRS patterns
- Event sourcing
- Workflow orchestration

**Key Concepts**:

- Command definitions
- Command handlers
- Async dispatch
- Error handling

### State Machines

**Guide**: [architecture-patterns/rust/state-machines.md](../../architecture-patterns/rust/state-machines.md)

**When to Use**:

- Complex state management
- Workflow engines
- Protocol implementations
- Validation workflows

**Key Concepts**:

- Enum-based states
- Type-safe transitions
- State invariants
- Error handling

### CLI Architecture Patterns

**Guide**: [architecture-patterns/rust/cli-architecture-patterns.md](../../architecture-patterns/rust/cli-architecture-patterns.md)

**When to Use**:

- Building CLI applications
- Command hierarchies
- Configuration management
- Output formatting

**Key Concepts**:

- Command dispatch
- Argument parsing
- Configuration layers
- Error handling

### Microservice Patterns

**Guide**: [architecture-patterns/rust/microservice-patterns.md](../../architecture-patterns/rust/microservice-patterns.md)

**When to Use**:

- Distributed systems
- CLI workers
- Service-oriented architecture
- Async communication

**Key Concepts**:

- Service boundaries
- Async messaging
- Error handling
- Observability

## Architecture Decision Guidelines

### Choosing an Architecture Pattern

1. **Start Simple**: Begin with modular monolith unless you have specific reasons for microservices
2. **Domain Complexity**: Use DDD for complex business domains
3. **Technology Independence**: Use hexagonal architecture for long-term flexibility
4. **Scalability**: Consider CQRS/Event Sourcing for high-scale read/write separation
5. **Offline Requirements**: Use offline-first patterns for mobile or unreliable networks

### Combining Patterns

Patterns can be combined effectively:

- **DDD + Hexagonal**: Domain model with clean architecture boundaries
- **CQRS + Event Sourcing**: Separate read/write models with event store
- **Microservices + DDD**: Each microservice as a bounded context
- **Offline-First + CQRS**: Local command queue with eventual consistency

### Anti-Patterns to Avoid

- ❌ **Premature Microservices**: Don't start with microservices for small projects
- ❌ **Anemic Domain Model**: Don't use DDD if you just have CRUD operations
- ❌ **Over-Engineering**: Don't apply complex patterns to simple problems
- ❌ **Inconsistent Patterns**: Don't mix patterns without clear boundaries

## Code Generation

Use the workspace automation tool to generate architecture components:

```bash
# Generate domain entity
wst generate --template domain/entity --language TypeScript --name User

# Generate repository
wst generate --template domain/repository --language Kotlin --name UserRepository

# Generate use case
wst generate --template application/use-case --language Python --name CreateUser
```

See [automation/README.md](../../automation/README.md) for complete documentation.

## Related Documentation

- **Specification-Driven Development**: [.kiro/steering/specification-driven-development.md](./specification-driven-development.md)
- **Testing Strategies**: [.kiro/steering/testing-strategies.md](./testing-strategies.md)
- **Security Guidelines**: [.kiro/steering/security-compliance.md](./security-compliance.md)
- **Observability**: [.kiro/steering/observability.md](./observability.md)

## Quick Reference

| Pattern | Complexity | Use Case | Knowledge Base | Best Practices |
|---------|-----------|----------|----------------|----------------|
| Modular Monolith | Low | Starting projects | [Link](../../knowledge-base/architecture/modular-monolith/) | - |
| Hexagonal | Medium | Clean architecture | [Link](../../knowledge-base/architecture/hexagonal-implementation-guide.md) | [Link](../../best-practices/architecture/hexagonal-architecture.md) |
| DDD | High | Complex domains | [Link](../../knowledge-base/architecture/ddd-implementation-guide.md) | [Link](../../best-practices/architecture/ddd-tactical-patterns.md) |
| CQRS | High | Read/Write separation | [Link](../../knowledge-base/patterns/cqrs-patterns.md) | [Link](../../best-practices/architecture/cqrs-event-driven.md) |
| Microservices | Very High | Large-scale systems | [Link](../../knowledge-base/architecture/microservices/) | - |
| Offline-First | Medium | Mobile/Unreliable networks | [Link](../../knowledge-base/offline-first/) | [Link](../../best-practices/architecture/offline-first.md) |
