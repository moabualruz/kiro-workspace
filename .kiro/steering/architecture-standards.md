# Architecture Standards

**Purpose**: High-level guidance for architecture patterns and API design standards. For comprehensive details, see the linked comprehensive guides.

---

## Core Principles

1. **Pattern-Driven Design**: Choose appropriate architecture patterns based on domain complexity, scalability needs, and team size
2. **API Stability**: Design APIs with versioning, backward compatibility, and clear deprecation paths from the start
3. **Technology Independence**: Use patterns that allow technology changes without major refactoring
4. **Scalability**: Plan for growth and evolution in both architecture and API design
5. **Consistency**: Maintain consistent patterns and standards across all projects

---

## Quick Reference

| Aspect | Standard | Link |
|--------|----------|------|
| **Architecture Patterns** | Choose based on complexity and scale | [knowledge-base/architecture/](../../knowledge-base/architecture/) |
| **Domain-Driven Design** | For complex business domains | [DDD Implementation](../../knowledge-base/architecture/ddd-implementation-guide.md) |
| **Hexagonal Architecture** | For technology independence | [Hexagonal Guide](../../knowledge-base/architecture/hexagonal-implementation-guide.md) |
| **CQRS & Event-Driven** | For read/write separation and scalability | [CQRS Patterns](../../knowledge-base/patterns/cqrs-patterns.md) |
| **Microservices** | For large-scale distributed systems | [Microservices Guide](../../knowledge-base/architecture/microservices/) |
| **Offline-First** | For mobile and unreliable networks | [Offline-First Guide](../../best-practices/architecture/offline-first.md) |
| **API Versioning** | URL-based, header-based, or semantic | [API Design](../../best-practices/api-design/) |
| **Backward Compatibility** | Never remove/rename fields; add with defaults | [Compatibility Guide](../../best-practices/api-design/backward-compatibility.md) |
| **Deprecation Process** | 6+ months notice; provide migration guides | [Deprecation Guide](../../best-practices/api-design/deprecation-sunset.md) |
| **Semantic Versioning** | MAJOR.MINOR.PATCH format | [Semantic Versioning](../../best-practices/api-design/semantic-versioning.md) |

---

## Architecture Patterns

### Core Patterns

**Domain-Driven Design (DDD)**
- Use for: Complex business domains, multiple bounded contexts, rich domain models
- Key concepts: Entities, Value Objects, Aggregates, Domain Events, Repositories
- Best Practices: [DDD Tactical Patterns](../../best-practices/architecture/ddd-tactical-patterns.md)

**Hexagonal Architecture (Ports & Adapters)**
- Use for: Technology independence, multiple integration points, testability
- Key concepts: Ports, Adapters, Domain isolation, Dependency inversion
- Best Practices: [Hexagonal Architecture](../../best-practices/architecture/hexagonal-architecture.md)

**CQRS and Event-Driven Architecture**
- Use for: Read/write separation, event sourcing, scalability, audit trails
- Key concepts: Commands, Queries, Events, Event Store, Projections
- Best Practices: [CQRS & Event-Driven](../../best-practices/architecture/cqrs-event-driven.md)

**Offline-First Architecture**
- Use for: Mobile apps, unreliable networks, field operations
- Key concepts: Local storage, sync strategies, conflict resolution
- Best Practices: [Offline-First](../../best-practices/architecture/offline-first.md)

### Specialized Patterns

**Microservices**: Large-scale systems, independent deployment, technology diversity
**Modular Monolith**: Starting projects, team size < 20, simpler deployment
**Event Sourcing**: Complete audit trail, time-travel debugging, event replay
**Web3 Architecture**: Blockchain integration, decentralized applications

### Rust-Specific Patterns

- **Trait-Based Polymorphism**: Replacing OOP inheritance, extensible systems
- **Event-Driven Architecture**: Loosely-coupled systems, async/await workflows
- **Plugin Architecture**: Extensible CLI tools, dynamic loading
- **ECS (Entity-Component-System)**: High-performance systems, data-oriented design
- **Domain-Driven Design in Rust**: Type-driven modeling, aggregate design
- **Modular Composition**: Large projects, workspace organization
- **Dependency Inversion**: Testable code, loose coupling
- **Command Bus Pattern**: Command handling, CQRS patterns
- **State Machines**: Complex state management, workflow engines
- **CLI Architecture Patterns**: Command hierarchies, configuration management
- **Microservice Patterns**: Distributed systems, async communication

---

## API Design Standards

### Versioning Strategies

| Strategy | Format | Use Case | Link |
|----------|--------|----------|------|
| URL-Based | `/api/v1/users` | Most common, clear versioning | [Guide](../../best-practices/api-design/) |
| Header-Based | `Accept: application/vnd.api+json;version=1` | RESTful, cleaner URLs | [Guide](../../best-practices/api-design/) |
| Semantic | `1.2.3` (MAJOR.MINOR.PATCH) | Version numbering standard | [Guide](../../best-practices/api-design/semantic-versioning.md) |

**Key Requirements**:
- Choose ONE versioning strategy per API
- Document versioning strategy clearly
- Support multiple versions during transition
- Plan deprecation timeline upfront

### Backward Compatibility

**Key Requirements**:
- Never remove or rename existing fields
- Add new fields with sensible defaults
- Support old field names during transition
- Document breaking changes clearly
- Provide migration guides for breaking changes

**Guidance**: [Backward Compatibility Guide](../../best-practices/api-design/backward-compatibility.md)

### Deprecation and Sunset

**Process**:
1. **Announce**: Communicate deprecation 6+ months in advance
2. **Support**: Continue supporting deprecated endpoints
3. **Migrate**: Provide migration guides and tools
4. **Sunset**: Remove after sufficient notice period

**Deprecation Headers**:
```
Deprecation: true
Sunset: Wed, 21 Nov 2025 07:28:00 GMT
Link: <https://api.example.com/docs/migration>; rel="deprecation"
```

**Guidance**: [Deprecation Guide](../../best-practices/api-design/deprecation-sunset.md)

### API Changelog

**Requirements**:
- Document all changes in each release
- Categorize changes (Added, Changed, Deprecated, Removed, Fixed)
- Include migration guides for breaking changes
- Maintain changelog in version control
- Link to detailed documentation

**Guidance**: [API Changelog Guide](../../best-practices/api-design/api-changelog.md)

### Client SDK Versioning

**Strategy**:
- SDKs follow semantic versioning
- SDK version matches API version for major releases
- Document SDK compatibility with API versions
- Provide migration guides for SDK updates

**Guidance**: [SDK Versioning Guide](../../best-practices/api-design/client-sdk-versioning.md)

---

## API Design Principles

1. **Consistency**: Use consistent naming, response formats, error handling, authentication
2. **Clarity**: Clear endpoint names, documented parameters, usage examples, error codes
3. **Stability**: Maintain backward compatibility, plan for evolution, communicate changes
4. **Security**: Require authentication, implement rate limiting, validate inputs, use HTTPS
5. **Performance**: Efficient queries, pagination support, caching, monitoring

---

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

---

## Templates for Architecture Components

### Domain Layer
- **Entity**: [templates/domain/entity/](../../templates/domain/entity/)
- **Value Object**: [templates/domain/value-object/](../../templates/domain/value-object/)
- **Domain Event**: [templates/domain/event/](../../templates/domain/event/)
- **Repository Interface**: [templates/domain/repository/](../../templates/domain/repository/)
- **Domain Service**: [templates/domain/service/](../../templates/domain/service/)

### Application Layer
- **Use Case**: [templates/application/use-case/](../../templates/application/use-case/)
- **CQRS**: [templates/application/cqrs/](../../templates/application/cqrs/)
- **DTO**: [templates/application/dto/](../../templates/application/dto/)
- **Validation**: [templates/application/validation/](../../templates/application/validation/)

### Infrastructure Layer
- **Repository Implementation**: [templates/infrastructure/repository/](../../templates/infrastructure/repository/)
- **API Client**: [templates/infrastructure/api-client/](../../templates/infrastructure/api-client/)
- **Exception Handler**: [templates/infrastructure/exception-handler/](../../templates/infrastructure/exception-handler/)
- **Security**: [templates/infrastructure/security/](../../templates/infrastructure/security/)
- **GraphQL**: [templates/infrastructure/graphql/](../../templates/infrastructure/graphql/)

### Interface Layer
- **REST Controller**: [templates/interfaces/rest-controller/](../../templates/interfaces/rest-controller/)

---

## See Also

- **Specification-Driven Development**: [.kiro/steering/specification-process.md](./specification-process.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Security Guidelines**: [.kiro/steering/security-compliance.md](./security-compliance.md)
- **Observability**: [.kiro/steering/observability.md](./observability.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the comprehensive guides linked above.**
