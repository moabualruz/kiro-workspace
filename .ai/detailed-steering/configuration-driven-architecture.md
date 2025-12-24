# Configuration-Driven Architecture

**Purpose**: Implementing configuration-driven architecture across ricecoder and workspace projects. Enables extensible, maintainable systems supporting unlimited customizations through configuration instead of code changes.

## Core Principles

Configuration as source of truth (YAML/JSON, not hardcoded). Generic first, specific second. Pluggable providers through trait implementations. Graceful degradation for unconfigured domains. Validation and safety with clear error messages.

## Standards

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Configuration Format** | YAML (human), JSON (programmatic) | All configuration files |
| **Domain Parameter** | `domain: &str` not enum | All domain-specific code |
| **Provider Registry** | Trait objects, hot-reload support | Multi-domain systems |
| **Fallback Behavior** | Generic implementation for unconfigured domains | All domain-specific features |
| **Validation** | JSON Schema validation, clear error messages | All configuration loading |

## Decision Criteria

**Use Configuration-Driven When**: Supporting multiple domains/languages/variants, enabling runtime customization, reducing code complexity, supporting plugins, improving maintainability, frequent new variants

**Don't Use When**: Simple single-purpose systems, performance-critical paths, embedded systems, compile-time guarantees required, prototyping

**Use Trait Objects For**: Unlimited domain support, external provider registration, runtime selection, plugin systems, variants without code changes

**Use Enums For**: Fixed small sets (3-5 max), compile-time exhaustiveness, performance-critical paths, unlikely to change

## Architecture Pattern

```
Configuration Loader → Provider Registry → Generic Engine (with fallback)
```

Load domain definitions from YAML/JSON → Validate against schema → Register providers → Query by domain → Fall back to generic → Support hot-reload

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "configuration-driven", "plugin", "provider", "extensible", "configurable", "multi-domain", "trait objects", "hot-reload"

**Architecture Enforcement**:

- Recommend configuration over code changes
- Validate provider pattern implementations
- Ensure graceful degradation for unconfigured domains
- Enforce YAML/JSON schema validation

## Conditional Loading

**Always Load When**: Building extensible systems, supporting multiple domains/languages/providers, implementing plugin architectures, designing configurable behavior

**Load When Needed** (trigger keywords in parentheses):

- **Architecture Design** (architecture, patterns, design): [architecture-standards.md](./architecture-standards.md)
- **Quality Implementation** (testing, validation): [quality-standards.md](./quality-standards.md)
- **Language Support** (multi-language, providers): [language-steering.md](./language-steering.md)
- **Provider Implementation** (templates, scaffolding): Use code templates from these concrete README.md files for scaffolding: learning/boilerplates/rust-workspace/README.md, learning/boilerplates/rust-simple-cli/README.md, learning/boilerplates/rust-plugin-system/README.md, learning/boilerplates/rust-library/README.md, learning/boilerplates/rust-gpui/README.md, learning/boilerplates/rust-ecs-application/README.md, learning/boilerplates/rust-event-driven/README.md, learning/boilerplates/rust-complex-cli/README.md, learning/boilerplates/rust-cli-with-config/README.md, learning/boilerplates/rust-axum/README.md, learning/boilerplates/rust-async-cli/README.md, learning/boilerplates/rust-actix/README.md, learning/boilerplates/typescript-nestjs/README.md, learning/boilerplates/typescript-nestjs-enterprise/README.md, learning/boilerplates/python-fastapi/README.md, learning/boilerplates/python-fastapi-enterprise/README.md, learning/boilerplates/python-django/README.md, learning/boilerplates/python-flask/README.md, learning/boilerplates/go-gin/README.md, learning/boilerplates/go-fiber/README.md, learning/boilerplates/go-echo/README.md, learning/boilerplates/java-spring-boot/README.md, learning/boilerplates/java-spring-boot-enterprise/README.md, learning/boilerplates/java-quarkus/README.md, learning/boilerplates/java-micronaut/README.md, learning/boilerplates/kotlin-spring-boot/README.md, learning/boilerplates/kotlin-spring-boot-enterprise/README.md, learning/boilerplates/kotlin-ktor/README.md, learning/boilerplates/flutter-dart/README.md, learning/boilerplates/flutter-melos-monorepo/README.md, learning/boilerplates/php-symfony/README.md

## See Also

**Knowledge Base**: Follow architecture knowledge from these concrete files: learning/knowledge-base/architecture/ddd-implementation-guide.md, learning/knowledge-base/architecture/event-driven-architecture.md, learning/knowledge-base/architecture/hexagonal-implementation-guide.md, learning/knowledge-base/architecture/multi-tenancy-comprehensive.md

**Best Practices**: Follow these architecture pattern guides: learning/best-practices/architecture/comprehensive-guide.md, learning/best-practices/architecture/cqrs-event-driven.md, learning/best-practices/architecture/cqrs-pattern.md, learning/best-practices/architecture/ddd-tactical-patterns.md, learning/best-practices/architecture/dependency-injection.md, learning/best-practices/architecture/domain-driven-design.md, learning/best-practices/architecture/hexagonal-architecture.md, learning/best-practices/architecture/hexagonal-implementation-guide.md, learning/best-practices/architecture/layered-architecture.md, learning/best-practices/architecture/microservices-architecture.md, learning/best-practices/architecture/modular-monolith.md, learning/best-practices/architecture/multi-tenant-guide.md, learning/best-practices/architecture/offline-first-architecture.md, learning/best-practices/architecture/offline-first-guide.md, learning/best-practices/architecture/offline-first.md, learning/best-practices/architecture/plugin-architecture.md, learning/best-practices/architecture/repository-pattern.md, learning/best-practices/architecture/service-layer.md

**Templates**: Use code templates from these concrete files for Rust provider implementation: learning/templates/rust/async-handler.rs, learning/templates/rust/cli-app-main.rs, learning/templates/rust/cli-command.rs, learning/templates/rust/config-struct.rs, learning/templates/rust/error-type.rs, learning/templates/rust/plugin-interface.rs, learning/templates/rust/test-module.rs, learning/templates/rust/trait-implementation.rs. Use templates from these concrete files for application configuration: learning/templates/application/cqrs/README.md, learning/templates/application/dto/README.md, learning/templates/application/hipaa-access-control/README.md, learning/templates/application/use-case/README.md, learning/templates/application/validation/README.md

**Related Standards**: [Architecture Standards](./architecture-standards.md) | [Quality Standards](./quality-standards.md) | [Language Steering](./language-steering.md)
