---
inclusion: always
title: Boilerplates and Templates Guide
description: Comprehensive guide to available boilerplates and code templates
version: 1.0.0
---

# Boilerplates and Templates Guide

## Overview

This workspace provides comprehensive boilerplates for project scaffolding and templates for code generation. Use these resources to quickly start new projects or generate consistent code patterns.

## Available Boilerplates

### Backend Frameworks

#### TypeScript / Node.js

**NestJS**: [boilerplates/typescript-nestjs/](../../boilerplates/typescript-nestjs/)

- Enterprise-grade Node.js framework
- Dependency injection
- TypeScript-first
- Modular architecture
- **Best Practices**: [best-practices/project-structures/typescript-nestjs.md](../../best-practices/project-structures/typescript-nestjs.md)
- **Style Guide**: [style-guides/typescript.md](../../style-guides/typescript.md)

#### Python

**FastAPI**: [boilerplates/python-fastapi/](../../boilerplates/python-fastapi/)

- Modern, fast web framework
- Automatic API documentation
- Type hints and validation
- Async support
- **Best Practices**: [best-practices/project-structures/python-fastapi.md](../../best-practices/project-structures/python-fastapi.md)
- **Style Guide**: [style-guides/python.md](../../style-guides/python.md)

**Django**: [boilerplates/python-django/](../../boilerplates/python-django/)

- Full-featured web framework
- ORM and admin interface
- Security features
- Batteries included

**Flask**: [boilerplates/python-flask/](../../boilerplates/python-flask/)

- Lightweight micro-framework
- Flexible and extensible
- Simple and minimalist

#### Rust

**Axum**: [boilerplates/rust-axum/](../../boilerplates/rust-axum/)

- Modern async web framework
- Tower middleware
- Type-safe routing
- High performance
- **Best Practices**: [best-practices/project-structures/rust-axum.md](../../best-practices/project-structures/rust-axum.md)
- **Style Guide**: [style-guides/rust.md](../../style-guides/rust.md)
- **Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)

**Actix**: [boilerplates/rust-actix/](../../boilerplates/rust-actix/)

- Actor-based framework
- High performance
- WebSocket support
- Mature ecosystem

**GPUI**: [boilerplates/rust-gpui/](../../boilerplates/rust-gpui/)

- Desktop application framework
- GPU-accelerated UI
- Reactive architecture
- Cross-platform

#### Go

**Gin**: [boilerplates/go-gin/](../../boilerplates/go-gin/)

- Fast HTTP framework
- Middleware support
- JSON validation
- Error management
- **Best Practices**: [best-practices/project-structures/go-gin.md](../../best-practices/project-structures/go-gin.md)
- **Style Guide**: [style-guides/go.md](../../style-guides/go.md)

**Fiber**: [boilerplates/go-fiber/](../../boilerplates/go-fiber/)

- Express-inspired framework
- Zero memory allocation
- Fast routing
- Middleware support

**Echo**: [boilerplates/go-echo/](../../boilerplates/go-echo/)

- High performance framework
- Extensible middleware
- Data binding
- Template rendering

#### Kotlin

**Spring Boot**: [boilerplates/kotlin-spring-boot/](../../boilerplates/kotlin-spring-boot/)

- Enterprise Java framework
- Dependency injection
- Auto-configuration
- Production-ready
- **Best Practices**: [best-practices/project-structures/kotlin-spring-boot.md](../../best-practices/project-structures/kotlin-spring-boot.md)
- **Style Guide**: [style-guides/kotlin.md](../../style-guides/kotlin.md)
- **Gradle Guide**: [style-guides/kotlin-gradle.md](../../style-guides/kotlin-gradle.md)

**Spring Boot Enterprise**: [boilerplates/kotlin-spring-boot-enterprise/](../../boilerplates/kotlin-spring-boot-enterprise/)

- Extended enterprise features
- Multi-tenancy support
- Advanced security
- Observability built-in

**Ktor**: [boilerplates/kotlin-ktor/](../../boilerplates/kotlin-ktor/)

- Lightweight async framework
- Coroutines support
- Flexible routing
- Kotlin DSL

#### Java

**Spring Boot**: [boilerplates/java-spring-boot/](../../boilerplates/java-spring-boot/)

- Industry-standard framework
- Comprehensive ecosystem
- Production-ready features
- **Style Guide**: [style-guides/java.md](../../style-guides/java.md)

**Micronaut**: [boilerplates/java-micronaut/](../../boilerplates/java-micronaut/)

- Cloud-native framework
- Fast startup time
- Low memory footprint
- Ahead-of-time compilation

**Quarkus**: [boilerplates/java-quarkus/](../../boilerplates/java-quarkus/)

- Kubernetes-native framework
- GraalVM support
- Developer joy
- Reactive and imperative

#### PHP

**Symfony**: [boilerplates/php-symfony/](../../boilerplates/php-symfony/)

- Full-stack framework
- Reusable components
- Best practices
- Large ecosystem
- **Style Guide**: [style-guides/php.md](../../style-guides/php.md)

### Frontend Frameworks

#### SvelteKit

**SvelteKit TypeScript**: [boilerplates/sveltekit-typescript/](../../boilerplates/sveltekit-typescript/)

- Modern meta-framework
- Server-side rendering
- File-based routing
- TypeScript support
- **Style Guide**: [style-guides/sveltekit.md](../../style-guides/sveltekit.md)

### Mobile Frameworks

#### Flutter

**Flutter Dart**: [boilerplates/flutter-dart/](../../boilerplates/flutter-dart/)

- Cross-platform mobile framework
- Single codebase
- Native performance
- Rich widget library
- **Style Guide**: [style-guides/dart.md](../../style-guides/dart.md)

**Flutter Melos Monorepo**: [boilerplates/flutter-melos-monorepo/](../../boilerplates/flutter-melos-monorepo/)

- Monorepo structure
- Shared packages
- Workspace management
- Coordinated releases

## Code Templates

### Domain Layer

**Entity**: [templates/domain/entity/](../../templates/domain/entity/)

- Base entity structure
- Identity management
- Domain validation
- Equality comparison

**Value Object**: [templates/domain/value-object/](../../templates/domain/value-object/)

- Immutable objects
- Validation logic
- Equality by value
- Type safety

**Domain Event**: [templates/domain/event/](../../templates/domain/event/)

- Event structure
- Event metadata
- Versioning support
- Serialization

**Repository Interface**: [templates/domain/repository/](../../templates/domain/repository/)

- Repository contracts
- Query methods
- Persistence abstraction
- Domain-focused API

**Domain Service**: [templates/domain/service/](../../templates/domain/service/)

- Business logic orchestration
- Cross-aggregate operations
- Domain rules enforcement

### Application Layer

**Use Case**: [templates/application/use-case/](../../templates/application/use-case/)

- Command/Query handlers
- Application services
- Transaction boundaries
- Orchestration logic

**CQRS**: [templates/application/cqrs/](../../templates/application/cqrs/)

- Command handlers
- Query handlers
- Command/Query separation
- Event publishing

**DTO**: [templates/application/dto/](../../templates/application/dto/)

- Data transfer objects
- Request/Response models
- Validation attributes
- Serialization

**Validation**: [templates/application/validation/](../../templates/application/validation/)

- Input validation
- Business rule validation
- Validation pipelines
- Error handling

**HIPAA Access Control**: [templates/application/hipaa-access-control/](../../templates/application/hipaa-access-control/)

- PHI access control
- Audit logging
- Emergency access
- Compliance enforcement

### Infrastructure Layer

**Repository Implementation**: [templates/infrastructure/repository/](../../templates/infrastructure/repository/)

- Concrete implementations
- ORM integration
- Query optimization
- Caching strategies

**API Client**: [templates/infrastructure/api-client/](../../templates/infrastructure/api-client/)

- HTTP client wrappers
- Error handling
- Retry logic
- Circuit breaker

**Exception Handler**: [templates/infrastructure/exception-handler/](../../templates/infrastructure/exception-handler/)

- Global exception handling
- Error response formatting
- Logging integration
- Status code mapping

**Security**: [templates/infrastructure/security/](../../templates/infrastructure/security/)

- Authentication
- Authorization
- Token management
- Encryption utilities

**GraphQL**: [templates/infrastructure/graphql/](../../templates/infrastructure/graphql/)

- Resolvers
- Schema definitions
- Query/Mutation handlers
- Subscriptions

**Contract Testing**: [templates/infrastructure/contract-testing/](../../templates/infrastructure/contract-testing/)

- Consumer contracts
- Provider verification
- Contract versioning
- Test generation

**Feature Flags**: [templates/infrastructure/feature-flags/](../../templates/infrastructure/feature-flags/)

- Feature toggle implementation
- Configuration management
- A/B testing support
- Gradual rollouts

**Metering**: [templates/infrastructure/metering/](../../templates/infrastructure/metering/)

- Usage tracking
- Billing integration
- Quota management
- Analytics

**HIPAA Audit Logger**: [templates/infrastructure/hipaa-audit-logger/](../../templates/infrastructure/hipaa-audit-logger/)

- Audit log implementation
- PHI access tracking
- Compliance reporting
- Tamper-proof logging

**HIPAA Database Schema**: [templates/infrastructure/hipaa-database-schema/](../../templates/infrastructure/hipaa-database-schema/)

- Encrypted PHI columns
- Audit trail tables
- Access control schema
- Consent management

### Interface Layer

**REST Controller**: [templates/interfaces/rest-controller/](../../templates/interfaces/rest-controller/)

- API endpoints
- Request/Response mapping
- HTTP status codes
- Error handling

### Workflow Templates

**Workflow System**: [templates/workflows/](../../templates/workflows/)

- [Workflow Schema](../../templates/workflows/workflow-schema.json)
- [Examples](../../templates/workflows/examples/)
- [Code Generation](../../templates/workflows/codegen/)
- [Validation](../../templates/workflows/validation/)

**Use Cases**:

- Business process automation
- Multi-step approvals
- State machine workflows
- Process orchestration

### UI Composition Templates

**UI Compositions**: [templates/ui-compositions/](../../templates/ui-compositions/)

- [UI Components Guide](../../templates/ui-compositions/UI-COMPONENTS.md)
- [Schema Definition](../../templates/ui-compositions/ui-composition-schema.json)
- [Examples](../../templates/ui-compositions/examples/)
- [Code Generation](../../templates/ui-compositions/codegen/)
- [Validation](../../templates/ui-compositions/validation/)

**Use Cases**:

- Dynamic form generation
- Configuration-driven UIs
- White-label applications
- Admin panels

### Legal Templates

**Business Associate Agreement**: [templates/legal/business-associate-agreement.md](../../templates/legal/business-associate-agreement.md)

- HIPAA BAA template
- Compliance requirements
- Liability clauses
- Termination terms

## Style Guides

### Language-Specific

- **TypeScript**: [style-guides/typescript.md](../../style-guides/typescript.md)
- **Python**: [style-guides/python.md](../../style-guides/python.md)
- **Rust**: [style-guides/rust.md](../../style-guides/rust.md)
- **Go**: [style-guides/go.md](../../style-guides/go.md)
- **Kotlin**: [style-guides/kotlin.md](../../style-guides/kotlin.md)
- **Java**: [style-guides/java.md](../../style-guides/java.md)
- **PHP**: [style-guides/php.md](../../style-guides/php.md)
- **Dart**: [style-guides/dart.md](../../style-guides/dart.md)
- **SvelteKit**: [style-guides/sveltekit.md](../../style-guides/sveltekit.md)

### General Standards

**Coding Standards**: [style-guides/CODING-STANDARDS.md](../../style-guides/CODING-STANDARDS.md)

- General principles
- Code organization
- Naming conventions
- Documentation standards

**File Naming**: [style-guides/file-naming.md](../../style-guides/file-naming.md)

- Naming conventions
- Directory structure
- File organization
- Consistency rules

## Best Practices by Technology

### Project Structures

- **TypeScript NestJS**: [best-practices/project-structures/typescript-nestjs.md](../../best-practices/project-structures/typescript-nestjs.md)
- **Python FastAPI**: [best-practices/project-structures/python-fastapi.md](../../best-practices/project-structures/python-fastapi.md)
- **Rust Axum**: [best-practices/project-structures/rust-axum.md](../../best-practices/project-structures/rust-axum.md)
- **Go Gin**: [best-practices/project-structures/go-gin.md](../../best-practices/project-structures/go-gin.md)
- **Kotlin Spring Boot**: [best-practices/project-structures/kotlin-spring-boot.md](../../best-practices/project-structures/kotlin-spring-boot.md)

**Overview**: [best-practices/project-structures/README.md](../../best-practices/project-structures/README.md)

## Choosing the Right Boilerplate

### Decision Matrix

| Use Case | Recommended | Alternative | Reason |
|----------|-------------|-------------|--------|
| Enterprise API | Kotlin Spring Boot | Java Spring Boot | Mature ecosystem, production-ready |
| High Performance API | Rust Axum | Go Gin | Maximum performance, type safety |
| Rapid Prototyping | Python FastAPI | TypeScript NestJS | Fast development, auto-docs |
| Microservices | Go Gin | Rust Actix | Fast startup, low memory |
| Mobile App | Flutter | React Native | Single codebase, native performance |
| Desktop App | Rust GPUI | Electron | Native performance, GPU acceleration |
| Full-Stack Web | SvelteKit | Next.js | Modern, fast, SSR support |

### Technology Selection Criteria

**Consider**:

1. **Team Expertise**: Choose familiar technologies
2. **Performance Requirements**: High-load systems need Rust/Go
3. **Development Speed**: Python/TypeScript for rapid development
4. **Ecosystem Maturity**: Java/Kotlin for enterprise
5. **Type Safety**: TypeScript/Rust/Kotlin for large codebases
6. **Community Support**: Popular frameworks have better resources

## Template Usage Patterns

### Generating Code from Templates

Templates support placeholder replacement for consistent code generation:

**Supported Placeholders**:

- `{{Name}}`: Original name (e.g., "User")
- `{{name}}`: Lowercase (e.g., "user")
- `{{NAME}}`: Uppercase (e.g., "USER")
- `{{name-kebab}}`: Kebab case (e.g., "user-entity")
- `{{name_snake}}`: Snake case (e.g., "user_entity")
- `{{NamePascal}}`: Pascal case (e.g., "User")
- `{{nameCamel}}`: Camel case (e.g., "user")

### Common Workflows

**Create New Entity**:

1. Use entity template
2. Define properties
3. Add validation rules
4. Create repository interface
5. Implement repository
6. Add use cases

**Create New API Endpoint**:

1. Define DTO
2. Add validation
3. Create use case
4. Implement controller
5. Add tests
6. Document API

## White-Labeling Support

**White-Labeling Best Practices**: [best-practices/white-labeling/](../../best-practices/white-labeling/)

**Key Resources**:

- [Asset Management](../../best-practices/white-labeling/asset-management.md)
- [Component Theming](../../best-practices/white-labeling/component-theming.md)
- [CSS Custom Properties](../../best-practices/white-labeling/css-custom-properties.md)
- [Custom Domain Mapping](../../best-practices/white-labeling/custom-domain-mapping.md)
- [Design Tokens](../../best-practices/white-labeling/design-tokens.md)
- [Email/PDF Branding](../../best-practices/white-labeling/email-pdf-branding.md)
- [Flutter Theme Switching](../../best-practices/white-labeling/flutter-theme-switching.md)
- [Runtime Theme Configuration](../../best-practices/white-labeling/runtime-theme-configuration.md)

**Branding Schemas**: [best-practices/white-labeling/branding-schemas/](../../best-practices/white-labeling/branding-schemas/)

**Theme API Examples**: [best-practices/white-labeling/theme-api-examples/](../../best-practices/white-labeling/theme-api-examples/)

## Related Documentation

- **Architecture Patterns**: [.kiro/steering/architecture-patterns.md](./architecture-patterns.md)
- **Testing Strategies**: [.kiro/steering/testing-strategies.md](./testing-strategies.md)
- **Security & Compliance**: [.kiro/steering/security-compliance.md](./security-compliance.md)
- **Workspace Rules**: [.kiro/steering/workspace-rules.md](./workspace-rules.md)

## Quick Reference

| Category | Count | Location |
|----------|-------|----------|
| Backend Boilerplates | 20+ | [boilerplates/](../../boilerplates/) |
| Domain Templates | 5 | [templates/domain/](../../templates/domain/) |
| Application Templates | 4 | [templates/application/](../../templates/application/) |
| Infrastructure Templates | 9 | [templates/infrastructure/](../../templates/infrastructure/) |
| Interface Templates | 1 | [templates/interfaces/](../../templates/interfaces/) |
| Style Guides | 10 | [style-guides/](../../style-guides/) |
| Best Practices | 5 | [best-practices/project-structures/](../../best-practices/project-structures/) |
