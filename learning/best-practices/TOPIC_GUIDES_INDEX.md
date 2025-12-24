# Topic Guides Index

**Purpose**: Central navigation for all topic-specific comprehensive guides in the workspace.

**Last Updated**: November 24, 2025

---

## Overview

This index provides quick access to comprehensive guides for major topics across the workspace. Each guide consolidates:

- Core principles and best practices
- Design patterns and approaches
- Implementation strategies
- Common pitfalls and anti-patterns
- Cross-language examples
- Related resources and templates

---

## Topic Guides

### API Design

**File**: [best-practices/api-design/comprehensive-guide.md](./api-design/comprehensive-guide.md)

**Key Topics**:
- API versioning strategies
- Backward compatibility
- Deprecation and sunset process
- REST API design
- GraphQL design
- Error handling
- Documentation standards

**Related Resources**:
- [Architecture Standards](.ai/control-sack/architecture-standards.md)
- [REST API Best Practices](./api-design/rest-api-design.md)
- [GraphQL Best Practices](./api-design/graphql-design.md)
- [Deprecation Templates](./api-design/deprecation-templates/)

**Templates**:
- [OpenAPI Specification](../../templates/api-design/openapi.yaml)
- [GraphQL Schema](../../templates/api-design/graphql-schema.graphql)

---

### Architecture

**File**: [best-practices/architecture/comprehensive-guide.md](./architecture/comprehensive-guide.md)

**Key Topics**:
- Core architecture principles
- Layered architecture
- Domain-Driven Design (DDD)
- Hexagonal architecture
- CQRS and event-driven
- Microservices
- Offline-first architecture
- Design patterns

**Related Resources**:
- [Architecture Standards](.ai/control-sack/architecture-standards.md)
- [DDD Tactical Patterns](./architecture/ddd-tactical-patterns.md)
- [Hexagonal Architecture](./architecture/hexagonal-architecture.md)
- [CQRS and Event-Driven](./architecture/cqrs-event-driven.md)
- [Offline-First Guide](./architecture/offline-first.md)

**Knowledge Base**:
- [DDD Implementation](../../knowledge-base/architecture/ddd-implementation-guide.md)
- [Microservices Architecture](../../knowledge-base/architecture/microservices/)
- [Event Sourcing](../../knowledge-base/architecture/event-sourcing/)

**Templates**:
- [Domain Entity](../../templates/domain/entity/)
- [Repository](../../templates/domain/repository/)
- [Use Case](../../templates/application/use-case/)

---

### Testing

**File**: [best-practices/testing/comprehensive-guide.md](./testing/comprehensive-guide.md) *(to be created)*

**Key Topics**:
- Testing pyramid
- Unit testing
- Integration testing
- End-to-end testing
- Property-based testing
- Mocking and stubbing
- Test coverage
- Flaky test handling

**Related Resources**:
- [Quality Standards](.ai/control-sack/quality-standards.md)
- [Testing Checklists](../../checklists/)

**Knowledge Base**:
- [Testing Strategies](../../knowledge-base/testing/)
- [Rust Testing](../../knowledge-base/rust/testing/)

---

### Security

**File**: [best-practices/security/comprehensive-guide.md](./security/comprehensive-guide.md) *(to be created)*

**Key Topics**:
- Authentication and authorization
- Data protection
- Input validation
- SQL injection prevention
- XSS prevention
- CSRF protection
- Secrets management
- Dependency security
- HIPAA compliance

**Related Resources**:
- [Security and Compliance](.ai/control-sack/security-compliance.md)
- [Authentication/Authorization](./security/authentication-authorization.md)
- [Data Protection](./security/data-protection.md)
- [HIPAA Compliance](../../checklists/hipaa-compliance.md)

**Templates**:
- [HIPAA Access Control](../../templates/application/hipaa-access-control/)
- [HIPAA Audit Logger](../../templates/infrastructure/hipaa-audit-logger/)
- [Security Headers](../../templates/infrastructure/security/)

---

### Observability

**File**: [best-practices/observability/comprehensive-guide.md](./observability/comprehensive-guide.md) *(to be created)*

**Key Topics**:
- Logging strategies
- Metrics collection
- Distributed tracing
- Correlation IDs
- Multi-tenant observability
- Grafana dashboards
- Alerting
- Performance monitoring

**Related Resources**:
- [Observability](.ai/control-sack/observability.md)
- [Comprehensive Observability Framework](./observability/comprehensive-observability-framework.md)
- [Loki Logging](../../knowledge-base/observability/loki-logging.md)
- [Prometheus Metrics](../../knowledge-base/observability/prometheus-metrics.md)
- [Tempo Tracing](../../knowledge-base/observability/tempo-tracing.md)

---

### Code Quality

**File**: [best-practices/code-quality/comprehensive-guide.md](./code-quality/comprehensive-guide.md) *(to be created)*

**Key Topics**:
- Code formatting
- Linting
- Type checking
- Documentation
- Code review
- Dependency management
- Quality metrics

**Related Resources**:
- [Quality Standards](.ai/control-sack/quality-standards.md)

---

### White-Labeling

**File**: [best-practices/white-labeling/comprehensive-guide.md](./white-labeling/comprehensive-guide.md) *(to be created)*

**Key Topics**:
- Design tokens
- Component theming
- CSS custom properties
- Runtime theme configuration
- Asset management
- Email/PDF branding
- Custom domain mapping

**Related Resources**:
- [White-Labeling Standards](.ai/control-sack/white-labeling-standards.md)
- [Design Tokens](./white-labeling/design-tokens.md)
- [Component Theming](./white-labeling/component-theming.md)
- [CSS Custom Properties](./white-labeling/css-custom-properties.md)

---

### Databases

**File**: [best-practices/databases/comprehensive-guide.md](./databases/comprehensive-guide.md) *(to be created)*

**Key Topics**:
- Database design
- Query optimization
- Indexing strategies
- Migration management
- Connection pooling
- Caching strategies
- Backup and recovery

**Related Resources**:
- [Database Best Practices](./databases/)

---

### Event-Driven Architecture

**File**: [best-practices/event-driven/comprehensive-guide.md](./event-driven/comprehensive-guide.md) *(to be created)*

**Key Topics**:
- Event design
- Event sourcing
- CQRS patterns
- Message queues
- Event streaming
- Saga pattern
- Eventual consistency

**Related Resources**:
- [Event-Driven Patterns](../../knowledge-base/patterns/event-driven-patterns.md)
- [CQRS Patterns](../../knowledge-base/patterns/cqrs-patterns.md)

---

## Navigation by Use Case

### Building a New API

1. Start with [API Design](./api-design/comprehensive-guide.md)
2. Choose architecture from [Architecture](./architecture/comprehensive-guide.md)
3. Implement with language guide from [Language Guides](../knowledge-base/LANGUAGE_GUIDES_INDEX.md)
4. Add testing from [Testing](./testing/comprehensive-guide.md)
5. Secure with [Security](./security/comprehensive-guide.md)
6. Monitor with [Observability](./observability/comprehensive-guide.md)

### Building a Web Application

1. Choose architecture from [Architecture](./architecture/comprehensive-guide.md)
2. Design UI with [White-Labeling](./white-labeling/comprehensive-guide.md)
3. Implement with language guide from [Language Guides](../knowledge-base/LANGUAGE_GUIDES_INDEX.md)
4. Add testing from [Testing](./testing/comprehensive-guide.md)
5. Secure with [Security](./security/comprehensive-guide.md)
6. Monitor with [Observability](./observability/comprehensive-guide.md)

### Building a Microservices System

1. Design with [Architecture](./architecture/comprehensive-guide.md) (Microservices section)
2. Design APIs with [API Design](./api-design/comprehensive-guide.md)
3. Implement events with [Event-Driven Architecture](./event-driven/comprehensive-guide.md)
4. Add testing from [Testing](./testing/comprehensive-guide.md)
5. Secure with [Security](./security/comprehensive-guide.md)
6. Monitor with [Observability](./observability/comprehensive-guide.md)

---

## Cross-Topic Relationships

```
┌─────────────────────────────────────────────────────┐
│              Architecture                           │
│  (Defines system structure and boundaries)          │
└────────────────┬────────────────────────────────────┘
                 │
    ┌────────────┼────────────┐
    │            │            │
    ▼            ▼            ▼
┌────────┐  ┌────────┐  ┌──────────┐
│  API   │  │ Events │  │ Database │
│ Design │  │ Driven │  │ Design   │
└────────┘  └────────┘  └──────────┘
    │            │            │
    └────────────┼────────────┘
                 │
    ┌────────────┼────────────┐
    │            │            │
    ▼            ▼            ▼
┌────────┐  ┌────────┐  ┌──────────┐
│Testing │  │Security│  │Observ.  │
└────────┘  └────────┘  └──────────┘
    │            │            │
    └────────────┼────────────┘
                 │
                 ▼
          ┌──────────────┐
          │Code Quality  │
          └──────────────┘
```

---

## Contributing

When adding new topic guides:

1. Create `best-practices/<topic>/comprehensive-guide.md`
2. Include all major topics from steering files
3. Add cross-references to related resources
4. Update this index
5. Add to use case navigation

---

## Version History

- **v1.0.0** (2024-11-24): Initial topic guides
  - API Design comprehensive guide
  - Architecture comprehensive guide
  - Index and navigation structure
