# Modular Monolith vs Microservices Mode Documentation

This knowledge base provides comprehensive guidance on implementing modular monolith architecture with the ability to evolve into microservices. It covers decision frameworks, testing strategies, module boundary enforcement, and deployment patterns for both modes.

## Contents

### Decision & Strategy

- **[when-to-use-each-mode.md](when-to-use-each-mode.md)** - Decision guide for choosing monolith vs microservices mode based on team size, complexity, and scalability needs
- **[deployment-mode-selection.md](deployment-mode-selection.md)** - Deployment mode selection logic and configuration strategies
- **[troubleshooting-mode-issues.md](troubleshooting-mode-issues.md)** - Common issues and solutions for both modes

### Monolith Mode

- **[monolith-mode-benefits.md](monolith-mode-benefits.md)** - Benefits of monolith mode for local development, debugging, and testing
- **[monolith-mode-testing.md](monolith-mode-testing.md)** - Unit and component testing strategies in monolith mode

### Microservices Mode

- **[microservices-mode-testing.md](microservices-mode-testing.md)** - Integration and E2E testing strategies in microservices mode

### Architecture & Patterns

- **[module-boundary-enforcement.md](module-boundary-enforcement.md)** - Module boundary enforcement techniques using Spring Modulith and ArchUnit
- **[communication-patterns-both-modes.md](communication-patterns-both-modes.md)** - Spring Events vs Kafka communication patterns for both modes
- **[configuration-profiles.md](configuration-profiles.md)** - Configuration profiles and mode switching strategies

### Operations

- **[ci-cd-pipeline-examples.md](ci-cd-pipeline-examples.md)** - CI/CD pipeline examples showing monolith-unit and microservices-integration stages

## Key Concepts

### Modular Monolith

A modular monolith is a single deployable application with strict module boundaries, clear separation of concerns, and the ability to evolve into microservices. It combines the simplicity of monoliths with the structure of microservices.

**Key Characteristics:**

- Single JVM process (monolith mode) or multiple processes (microservices mode)
- Strict module boundaries enforced by Spring Modulith and ArchUnit
- Domain-driven design with bounded contexts
- Event-driven communication between modules
- Testable in isolation
- Migration path to microservices

### Monolith Mode

Running all modules in a single JVM process for development, testing, and CI/CD.

**Benefits:**

- Faster startup time (~5-10 seconds vs 30-60 seconds)
- Lower memory usage (~500MB-1GB vs 2-4GB)
- Simpler debugging (single debug session)
- No network latency between services
- Easier local development
- Faster test execution

**Use Cases:**

- Local development
- Unit and component testing
- CI/CD pipelines
- Developer onboarding
- Troubleshooting

### Microservices Mode

Running each module as a separate process/container for production-like environments.

**Benefits:**

- Independent scaling
- Fault isolation
- Technology diversity per service
- Team autonomy
- Production-ready deployment

**Use Cases:**

- Production deployment
- Staging environment
- Load testing
- Multi-team development

## Architecture Patterns

### Module Structure

```
modules/
├── shared/                    # REQUIRED: Shared kernel
│   ├── events/               # Domain event interfaces
│   ├── types/                # Value objects
│   └── tenant/               # Tenant context
├── identity/                 # EXAMPLE: Identity module
│   ├── domain/               # Domain logic
│   ├── application/          # Use cases
│   ├── infrastructure/       # Persistence
│   └── interfaces/           # REST/GraphQL
└── orders/                   # EXAMPLE: Orders module
    ├── domain/
    ├── application/
    ├── infrastructure/
    └── interfaces/
```

### Communication Patterns

**Monolith Mode:**

- Spring Events (in-process, synchronous)
- Direct method calls (within module boundaries)
- Shared database with service-specific schemas

**Microservices Mode:**

- Kafka (asynchronous, distributed)
- REST/gRPC (synchronous, distributed)
- Separate databases per service

### Testing Strategy

**Monolith Mode:**

- Unit tests (single module)
- Component tests (module + dependencies)
- Integration tests (all modules in single process)

**Microservices Mode:**

- Contract tests (service boundaries)
- Integration tests (service + external dependencies)
- E2E tests (full system)

## Spring Modulith Integration

Spring Modulith provides:

- Module boundary enforcement at compile time
- Automatic documentation generation
- Event publication and listener management
- Module testing utilities

## ArchUnit Integration

ArchUnit provides:

- Architecture rule enforcement
- Package structure validation
- Dependency rule checking
- Custom architecture tests

## Configuration Profiles

- `local` - Monolith mode for local development
- `ci` - Monolith mode for CI/CD
- `staging` - Microservices mode (production-like)
- `production` - Microservices mode (full distribution)

## Migration Path

The modular monolith architecture enables smooth migration to microservices:

1. **Start with monolith mode** - Fast development, simple debugging
2. **Enforce module boundaries** - Use Spring Modulith and ArchUnit
3. **Test in both modes** - Unit tests in monolith, integration tests in microservices
4. **Identify bottlenecks** - Monitor performance and identify scaling needs
5. **Extract services** - Move modules to separate processes as needed
6. **Maintain communication** - Use Kafka for inter-service communication

## Best Practices

1. **Define clear module boundaries** - Use DDD bounded contexts
2. **Enforce boundaries** - Use Spring Modulith and ArchUnit
3. **Test in both modes** - Ensure tests pass in monolith and microservices
4. **Use events for communication** - Spring Events in monolith, Kafka in microservices
5. **Monitor performance** - Track metrics in both modes
6. **Document decisions** - Record why modules are separate
7. **Plan for migration** - Design with microservices in mind from the start

## References

- [Spring Modulith Documentation](https://spring.io/projects/spring-modulith)
- [ArchUnit Documentation](https://www.archunit.org/)
- [Domain-Driven Design](https://www.domainlanguage.com/ddd/)
- [Modular Monolith Patterns](https://www.modular-monolith.com/)

## Related Knowledge Base

- [Microservices Communication Patterns](../microservices/)
- [Event-Driven Architecture](../event-sourcing/)
- [Database Migrations](../../databases/migrations/)
- [Observability Stack](../../observability/)
