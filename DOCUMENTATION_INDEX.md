# Workspace Documentation Index

**Purpose**: Central navigation for all documentation in the workspace.

**Last Updated**: November 24, 2025

---

## Quick Start

**New to the workspace?** Start here:
1. [Workspace Governance](./.kiro/steering/workspace-governance.md) - How projects are organized
2. [Language Guides](./knowledge-base/LANGUAGE_GUIDES_INDEX.md) - Pick your language
3. [Topic Guides](./best-practices/TOPIC_GUIDES_INDEX.md) - Pick your topic
4. [Checklists](./checklists/) - Validate your work

---

## Documentation Structure

### Steering Files (`.kiro/steering/`)

Core guidance for all workspace projects:

**Foundational**:
- [Workspace Governance](./workspace-governance.md) - Project isolation, organization, research-first implementation, and communication standards
- [Specification Process](./specification-process.md) - Feature development process and spec lifecycle management
- [Operations](./operations.md) - Command logging, technology stack, and steering maintenance

**Language-Specific**:
- [Language Steering](./language-steering.md) - Conventions for TypeScript, Python, Rust, Kotlin, Go, Java, and PHP

**Topic-Specific**:
- [Architecture Standards](./architecture-standards.md) - Architecture patterns and API design standards
- [Quality Standards](./quality-standards.md) - Quality enforcement, testing approaches, naming conventions, and test failure handling
- [Security Compliance](./security-compliance.md) - Security and compliance
- [Observability](./observability.md) - Logging, metrics, tracing
- [White-Labeling Standards](./white-labeling-standards.md) - Multi-tenant branding
- [Templates and Boilerplates](./templates-boilerplates.md) - Project scaffolding and automatic correction

---

## Knowledge Base (`knowledge-base/`)

Comprehensive guides and patterns:

### Language Guides

**Comprehensive Guides** (consolidated from steering + best practices):
- [Rust Comprehensive Guide](./knowledge-base/rust/comprehensive-guide.md)
- [TypeScript Comprehensive Guide](./knowledge-base/typescript/comprehensive-guide.md)
- [Python Comprehensive Guide](./knowledge-base/python/comprehensive-guide.md)
- [Kotlin Comprehensive Guide](./knowledge-base/kotlin/comprehensive-guide.md)
- [Go Comprehensive Guide](./knowledge-base/go/comprehensive-guide.md)
- [Java Comprehensive Guide](./knowledge-base/java/comprehensive-guide.md)
- [PHP Comprehensive Guide](./knowledge-base/php/comprehensive-guide.md)

**Navigation**:
- [Language Guides Index](./knowledge-base/LANGUAGE_GUIDES_INDEX.md) - Quick access to all language guides

### Architecture & Patterns

- [Architecture Patterns](./knowledge-base/architecture/)
- [DDD Implementation](./knowledge-base/architecture/ddd-implementation-guide.md)
- [Microservices](./knowledge-base/architecture/microservices/)
- [Event Sourcing](./knowledge-base/architecture/event-sourcing/)
- [Offline-First Architecture](./knowledge-base/offline-first/)
- [Workflows](./knowledge-base/workflows/)
- [UI Compositions](./knowledge-base/ui-compositions/)

### Technology-Specific

- [Rust Knowledge Base](./knowledge-base/rust/README.md)
- [Real-Time Communication](./knowledge-base/real-time-communication/)
- [Observability](./knowledge-base/observability/)
- [Troubleshooting](./knowledge-base/troubleshooting/)

---

## Best Practices (`best-practices/`)

Comprehensive guides for major topics:

### Topic Guides

**Comprehensive Guides** (consolidated from steering + best practices):
- [API Design Comprehensive Guide](./best-practices/api-design/comprehensive-guide.md)
- [Architecture Comprehensive Guide](./best-practices/architecture/comprehensive-guide.md)
- [Testing Comprehensive Guide](./best-practices/testing/comprehensive-guide.md)
- [Security Comprehensive Guide](./best-practices/security/comprehensive-guide.md)

**Navigation**:
- [Topic Guides Index](./best-practices/TOPIC_GUIDES_INDEX.md) - Quick access to all topic guides

### Specialized Topics

- [API Design](./best-practices/api-design/)
- [Architecture](./best-practices/architecture/)
- [Testing](./best-practices/testing/)
- [Security](./best-practices/security/)
- [Observability](./best-practices/observability/)
- [White-Labeling](./best-practices/white-labeling/)
- [Documentation](./best-practices/documentation/)
- [Compliance](./best-practices/compliance/)

---

## Style Guides (`style-guides/`)

Language and coding standards:

- [TypeScript Style Guide](./style-guides/typescript.md)
- [Python Style Guide](./style-guides/python.md)
- [Rust Style Guide](./style-guides/rust.md)
- [Go Style Guide](./style-guides/go.md)
- [Kotlin Style Guide](./style-guides/kotlin.md)
- [Java Style Guide](./style-guides/java.md)
- [PHP Style Guide](./style-guides/php.md)
- [Dart Style Guide](./style-guides/dart.md)
- [SvelteKit Style Guide](./style-guides/sveltekit.md)
- [Coding Standards](./style-guides/CODING-STANDARDS.md)
- [File Naming](./style-guides/file-naming.md)

---

## Templates (`templates/`)

Code and documentation templates:

### Domain Layer
- [Entity Template](./templates/domain/entity/)
- [Value Object Template](./templates/domain/value-object/)
- [Domain Event Template](./templates/domain/event/)
- [Repository Interface](./templates/domain/repository/)
- [Domain Service](./templates/domain/service/)

### Application Layer
- [Use Case Template](./templates/application/use-case/)
- [CQRS Templates](./templates/application/cqrs/)
- [DTO Template](./templates/application/dto/)
- [Validation Template](./templates/application/validation/)

### Infrastructure Layer
- [Repository Implementation](./templates/infrastructure/repository/)
- [API Client](./templates/infrastructure/api-client/)
- [Exception Handler](./templates/infrastructure/exception-handler/)
- [Security Templates](./templates/infrastructure/security/)
- [GraphQL Templates](./templates/infrastructure/graphql/)
- [Contract Testing](./templates/infrastructure/contract-testing/)
- [Feature Flags](./templates/infrastructure/feature-flags/)
- [Metering](./templates/infrastructure/metering/)
- [HIPAA Audit Logger](./templates/infrastructure/hipaa-audit-logger/)
- [HIPAA Database Schema](./templates/infrastructure/hipaa-database-schema/)

### Interface Layer
- [REST Controller](./templates/interfaces/rest-controller/)

### Specialized
- [Workflows](./templates/workflows/)
- [UI Compositions](./templates/ui-compositions/)

---

## Boilerplates (`boilerplates/`)

Project scaffolding and starter templates:

### Backend Frameworks
- [TypeScript NestJS](./boilerplates/typescript-nestjs/)
- [Python FastAPI](./boilerplates/python-fastapi/)
- [Rust Axum](./boilerplates/rust-axum/)
- [Go Gin](./boilerplates/go-gin/)
- [Kotlin Spring Boot](./boilerplates/kotlin-spring-boot/)
- [Java Spring Boot](./boilerplates/java-spring-boot/)
- [PHP Symfony](./boilerplates/php-symfony/)

### Frontend Frameworks
- [SvelteKit TypeScript](./boilerplates/sveltekit-typescript/)

### Mobile Frameworks
- [Flutter Dart](./boilerplates/flutter-dart/)

---

## Checklists (`checklists/`)

Validation and review checklists:

- [Code Review Checklist](./checklists/code-review.md)
- [Security Review Checklist](./checklists/security-review.md)
- [Deployment Preparation](./checklists/deployment-preparation.md)
- [HIPAA Compliance Checklist](./checklists/hipaa-compliance.md)
- [New Project Setup](./checklists/new-project-setup.md)
- [Offline-First Implementation](./checklists/offline-first-implementation.md)
- [Rust Security Checklist](./checklists/rust-security-checklist.md)
- [Rust Performance Checklist](./checklists/rust-performance-checklist.md)
- [Rust Release Checklist](./checklists/rust-release-checklist.md)
- [Rust Pre-Publish Checklist](./checklists/rust-pre-publish-checklist.md)
- [Rust Static Analysis Checklist](./checklists/rust-static-analysis-checklist.md)

---

## Operations (`operations/`)

Operational procedures and guidelines:

- [Operational Procedures](./operations/)
- [HIPAA Operations](./operations/hipaa-operations/)
- [Observability Operations](./operations/observability/)

---

## Navigation by Use Case

### Building a New API

1. **Choose Language**: [Language Guides](./knowledge-base/LANGUAGE_GUIDES_INDEX.md)
2. **Design API**: [API Design Guide](./best-practices/api-design/comprehensive-guide.md)
3. **Choose Architecture**: [Architecture Guide](./best-practices/architecture/comprehensive-guide.md)
4. **Implement**: Language-specific guide + boilerplate
5. **Test**: [Testing Guide](./best-practices/testing/comprehensive-guide.md)
6. **Secure**: [Security Guide](./best-practices/security/comprehensive-guide.md)
7. **Monitor**: [Observability Guide](./best-practices/observability/comprehensive-guide.md)
8. **Review**: [Code Review Checklist](./checklists/code-review.md)

### Building a Web Application

1. **Choose Frontend Framework**: [SvelteKit Boilerplate](./boilerplates/sveltekit-typescript/)
2. **Choose Backend**: [Backend Boilerplates](./boilerplates/)
3. **Design Architecture**: [Architecture Guide](./best-practices/architecture/comprehensive-guide.md)
4. **Design UI**: [White-Labeling Guide](./best-practices/white-labeling/comprehensive-guide.md)
5. **Implement**: Language-specific guides
6. **Test**: [Testing Guide](./best-practices/testing/comprehensive-guide.md)
7. **Secure**: [Security Guide](./best-practices/security/comprehensive-guide.md)
8. **Deploy**: [Deployment Checklist](./checklists/deployment-preparation.md)

### Building a Microservices System

1. **Design System**: [Architecture Guide](./best-practices/architecture/comprehensive-guide.md) (Microservices section)
2. **Design APIs**: [API Design Guide](./best-practices/api-design/comprehensive-guide.md)
3. **Design Events**: [Event-Driven Architecture](./best-practices/event-driven/comprehensive-guide.md)
4. **Choose Languages**: [Language Guides](./knowledge-base/LANGUAGE_GUIDES_INDEX.md)
5. **Implement Services**: Language-specific guides + boilerplates
6. **Test**: [Testing Guide](./best-practices/testing/comprehensive-guide.md)
7. **Secure**: [Security Guide](./best-practices/security/comprehensive-guide.md)
8. **Monitor**: [Observability Guide](./best-practices/observability/comprehensive-guide.md)

### Building a Mobile App

1. **Choose Framework**: [Flutter Boilerplate](./boilerplates/flutter-dart/)
2. **Design Architecture**: [Architecture Guide](./best-practices/architecture/comprehensive-guide.md)
3. **Design Offline**: [Offline-First Guide](./knowledge-base/offline-first/)
4. **Implement**: [Dart Guide](./knowledge-base/dart/comprehensive-guide.md)
5. **Test**: [Testing Guide](./best-practices/testing/comprehensive-guide.md)
6. **Secure**: [Security Guide](./best-practices/security/comprehensive-guide.md)
7. **Monitor**: [Observability Guide](./best-practices/observability/comprehensive-guide.md)

---

## Search by Topic

### Authentication & Authorization
- [Security Guide](./best-practices/security/comprehensive-guide.md) - Authentication section
- [API Design Guide](./best-practices/api-design/comprehensive-guide.md) - Security section
- [Templates: Security](./templates/infrastructure/security/)

### Data Protection
- [Security Guide](./best-practices/security/comprehensive-guide.md) - Data Protection section
- [HIPAA Compliance](./checklists/hipaa-compliance.md)
- [Templates: HIPAA](./templates/infrastructure/hipaa-audit-logger/)

### Testing
- [Testing Guide](./best-practices/testing/comprehensive-guide.md)
- [Language Guides](./knowledge-base/LANGUAGE_GUIDES_INDEX.md) - Testing sections
- [Checklists: Code Review](./checklists/code-review.md)

### Performance
- [Language Guides](./knowledge-base/LANGUAGE_GUIDES_INDEX.md) - Performance sections
- [Checklists: Rust Performance](./checklists/rust-performance-checklist.md)
- [Observability Guide](./best-practices/observability/comprehensive-guide.md)

### Observability
- [Observability Guide](./best-practices/observability/comprehensive-guide.md)
- [Knowledge Base: Observability](./knowledge-base/observability/)
- [Operations: Observability](./operations/observability/)

### Architecture
- [Architecture Guide](./best-practices/architecture/comprehensive-guide.md)
- [Knowledge Base: Architecture](./knowledge-base/architecture/)
- [Steering: Architecture Standards](./.kiro/steering/architecture-standards.md)

### API Design
- [API Design Guide](./best-practices/api-design/comprehensive-guide.md)
- [Steering: Architecture Standards](./.kiro/steering/architecture-standards.md)

### White-Labeling
- [White-Labeling Guide](./best-practices/white-labeling/comprehensive-guide.md)
- [Steering: White-Labeling Standards](./white-labeling-standards.md)

---

## Documentation Statistics

| Category | Count | Type |
|----------|-------|------|
| Steering Files | 20+ | Guidance |
| Language Guides | 7 | Comprehensive |
| Topic Guides | 4+ | Comprehensive |
| Best Practices | 8+ | Specialized |
| Style Guides | 9 | Standards |
| Templates | 20+ | Scaffolding |
| Boilerplates | 10+ | Starter |
| Checklists | 12+ | Validation |
| Knowledge Base | 50+ | Reference |

**Total**: 150+ documentation files

---

## Contributing

### Adding New Documentation

1. **Steering Files**: Add to `.kiro/steering/` for workspace-wide guidance
2. **Language Guides**: Update `knowledge-base/<language>/comprehensive-guide.md`
3. **Topic Guides**: Update `best-practices/<topic>/comprehensive-guide.md`
4. **Templates**: Add to `templates/<category>/`
5. **Boilerplates**: Add to `boilerplates/<framework>/`
6. **Checklists**: Add to `checklists/`

### Updating This Index

When adding new documentation:
1. Add entry to appropriate section
2. Update statistics
3. Update navigation by use case if applicable
4. Update search by topic if applicable

---

## Version History

- **v1.0.0** (2024-11-24): Initial comprehensive documentation index
  - 150+ documentation files indexed
  - Navigation by use case added
  - Search by topic added
  - Statistics included
