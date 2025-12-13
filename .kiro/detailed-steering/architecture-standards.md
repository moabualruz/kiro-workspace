# Architecture Standards (Legacy)

**Note**: This document has been refactored. See the new structure:

- **Parent Document**: [Architecture Steering](./architecture-steering.md) - Generic architecture guidance with conditional links
- **Specialized Documents**:
  - [System Architecture](./architecture-system-steering.md)
  - [Configuration Architecture](./architecture-configuration-steering.md)

---

# Architecture Standards (Original Content)

**Command**: Project isolation. Metadata-driven design. Deterministic generation. Rust-first implementation.

## Standards

| Aspect | Requirement | Application |
|--------|-------------|-------------|
| **Project Structure** | `/projects/` independent; `/shared/` opt-in only | All new projects |
| **Code Generation** | Deterministic output; no timestamps/random; support all name cases | All generated code |
| **Module Organization** | Re-export in `mod.rs`; clean public APIs | All Rust projects |
| **Error Handling** | Explicit types with `thiserror`; no generic `String` errors | All public APIs |
| **Configuration** | YAML; runtime → project → user → defaults hierarchy | All configurable systems |
| **Layering** | Interfaces → Application → Domain boundaries | Multi-layer projects |

## Sharing Rules

**Create Shared For**: Multiple projects need identical code, explicit request, documented rationale
**Never Share**: Single-project code, language-specific implementations, experimental code

## Configuration Rules

**Use Config For**: Language behavior, runtime customization, multi-tenant settings, feature flags
**Never Config**: Core business logic, security decisions, performance-critical paths

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "architecture", "design patterns", "system design", "project structure", "module organization", "layered", "hexagonal", "DDD"

**Decision Support**:

- Enforce project isolation requirements
- Validate sharing decisions against sharing rules
- Recommend appropriate architecture patterns
- Ensure configuration-driven design principles

## Conditional Loading

**Always Load**: When designing architecture, making decisions, setting up projects

**Load When Needed** (trigger keywords in parentheses):

- **Patterns** (hexagonal, DDD, microservices, event-driven): When implementing specific patterns, always follow the appropriate file: learning/best-practices/architecture/hexagonal-architecture.md for hexagonal architecture, learning/best-practices/architecture/domain-driven-design.md for DDD, learning/best-practices/architecture/layered-architecture.md for layered architecture, learning/best-practices/architecture/microservices-architecture.md for microservices, learning/best-practices/architecture/cqrs-event-driven.md for event-driven patterns, learning/best-practices/architecture/plugin-architecture.md for plugin architecture
- **Language** (rust, python, typescript, project structure): Always follow the appropriate {lang}-standards.md. When setting up project structure for a specific language, load the appropriate guide from: learning/best-practices/project-structures/go-gin.md, learning/best-practices/project-structures/kotlin-spring-boot.md, learning/best-practices/project-structures/python-fastapi.md, learning/best-practices/project-structures/typescript-nestjs.md, learning/best-practices/project-structures/rust/rust-axum.md, learning/best-practices/project-structures/rust/cli-project-layout.md, learning/best-practices/project-structures/rust/feature-flags.md, learning/best-practices/project-structures/rust/internal-vs-external.md, learning/best-practices/project-structures/rust/large-project-layout.md, learning/best-practices/project-structures/rust/monorepo-layout.md, learning/best-practices/project-structures/rust/small-project-layout.md, learning/best-practices/project-structures/rust/test-organization.md
- **Scaffolding** (new project, scaffold, template): Use code templates from these concrete files for implementation templates: learning/templates/rust/async-handler.rs, learning/templates/rust/cli-app-main.rs, learning/templates/rust/cli-command.rs, learning/templates/rust/config-struct.rs, learning/templates/rust/error-type.rs, learning/templates/rust/plugin-interface.rs, learning/templates/rust/test-module.rs, learning/templates/rust/trait-implementation.rs, learning/templates/documentation/api-documentation-example.md, learning/templates/documentation/api-documentation-template.md, learning/templates/documentation/faq-example.md, learning/templates/documentation/faq-template.md, learning/templates/documentation/feature-guide-example.md, learning/templates/documentation/feature-guide-template.md, learning/templates/documentation/troubleshooting-guide-example.md, learning/templates/documentation/troubleshooting-guide-template.md, learning/templates/ui-compositions/README.md, learning/templates/ui-compositions/UI-COMPONENTS.md, learning/templates/workflows/README.md, learning/templates/steering/TEMPLATE.md, learning/templates/legal/business-associate-agreement.md. Use boilerplates from these concrete README.md files for code scaffolding: learning/boilerplates/rust-workspace/README.md, learning/boilerplates/rust-simple-cli/README.md, learning/boilerplates/rust-plugin-system/README.md, learning/boilerplates/rust-library/README.md, learning/boilerplates/rust-gpui/README.md, learning/boilerplates/rust-ecs-application/README.md, learning/boilerplates/rust-event-driven/README.md, learning/boilerplates/rust-complex-cli/README.md, learning/boilerplates/rust-cli-with-config/README.md, learning/boilerplates/rust-axum/README.md, learning/boilerplates/rust-async-cli/README.md, learning/boilerplates/rust-actix/README.md, learning/boilerplates/typescript-nestjs/README.md, learning/boilerplates/typescript-nestjs-enterprise/README.md, learning/boilerplates/python-fastapi/README.md, learning/boilerplates/python-fastapi-enterprise/README.md, learning/boilerplates/python-django/README.md, learning/boilerplates/python-flask/README.md, learning/boilerplates/go-gin/README.md, learning/boilerplates/go-fiber/README.md, learning/boilerplates/go-echo/README.md, learning/boilerplates/java-spring-boot/README.md, learning/boilerplates/java-spring-boot-enterprise/README.md, learning/boilerplates/java-quarkus/README.md, learning/boilerplates/java-micronaut/README.md, learning/boilerplates/kotlin-spring-boot/README.md, learning/boilerplates/kotlin-spring-boot-enterprise/README.md, learning/boilerplates/kotlin-ktor/README.md, learning/boilerplates/flutter-dart/README.md, learning/boilerplates/flutter-melos-monorepo/README.md, learning/boilerplates/php-symfony/README.md. Use architecture knowledge from these concrete files: learning/knowledge-base/architecture/ddd-implementation-guide.md, learning/knowledge-base/architecture/event-driven-architecture.md, learning/knowledge-base/architecture/hexagonal-implementation-guide.md, learning/knowledge-base/architecture/multi-tenancy-comprehensive.md

## Resources

**Process**: [workspace-governance](./workspace-governance.md) | [configuration-driven-architecture](./configuration-driven-architecture.md) | [agent-architecture](./agent-architecture.md)

**Patterns**: Always follow these architecture pattern guides: learning/best-practices/architecture/comprehensive-guide.md, learning/best-practices/architecture/cqrs-event-driven.md, learning/best-practices/architecture/cqrs-pattern.md, learning/best-practices/architecture/ddd-tactical-patterns.md, learning/best-practices/architecture/dependency-injection.md, learning/best-practices/architecture/domain-driven-design.md, learning/best-practices/architecture/hexagonal-architecture.md, learning/best-practices/architecture/hexagonal-implementation-guide.md, learning/best-practices/architecture/layered-architecture.md, learning/best-practices/architecture/microservices-architecture.md, learning/best-practices/architecture/modular-monolith.md, learning/best-practices/architecture/multi-tenant-guide.md, learning/best-practices/architecture/offline-first-architecture.md, learning/best-practices/architecture/offline-first-guide.md, learning/best-practices/architecture/offline-first.md, learning/best-practices/architecture/plugin-architecture.md, learning/best-practices/architecture/repository-pattern.md, learning/best-practices/architecture/service-layer.md. Also follow these knowledge base files: learning/knowledge-base/architecture/ddd-implementation-guide.md, learning/knowledge-base/architecture/event-driven-architecture.md, learning/knowledge-base/architecture/hexagonal-implementation-guide.md, learning/knowledge-base/architecture/multi-tenancy-comprehensive.md

**Structure**: Use project structure guides from the files listed in the Language section above. Use code templates from these concrete files: learning/templates/rust/async-handler.rs, learning/templates/rust/cli-app-main.rs, learning/templates/rust/cli-command.rs, learning/templates/rust/config-struct.rs, learning/templates/rust/error-type.rs, learning/templates/rust/plugin-interface.rs, learning/templates/rust/test-module.rs, learning/templates/rust/trait-implementation.rs, learning/templates/documentation/api-documentation-example.md, learning/templates/documentation/api-documentation-template.md, learning/templates/documentation/faq-example.md, learning/templates/documentation/faq-template.md, learning/templates/documentation/feature-guide-example.md, learning/templates/documentation/feature-guide-template.md, learning/templates/documentation/troubleshooting-guide-example.md, learning/templates/documentation/troubleshooting-guide-template.md, learning/templates/ui-compositions/README.md, learning/templates/ui-compositions/UI-COMPONENTS.md, learning/templates/workflows/README.md, learning/templates/steering/TEMPLATE.md, learning/templates/legal/business-associate-agreement.md. Use boilerplates from these concrete README.md files: learning/boilerplates/rust-workspace/README.md, learning/boilerplates/rust-simple-cli/README.md, learning/boilerplates/rust-plugin-system/README.md, learning/boilerplates/rust-library/README.md, learning/boilerplates/rust-gpui/README.md, learning/boilerplates/rust-ecs-application/README.md, learning/boilerplates/rust-event-driven/README.md, learning/boilerplates/rust-complex-cli/README.md, learning/boilerplates/rust-cli-with-config/README.md, learning/boilerplates/rust-axum/README.md, learning/boilerplates/rust-async-cli/README.md, learning/boilerplates/rust-actix/README.md, learning/boilerplates/typescript-nestjs/README.md, learning/boilerplates/typescript-nestjs-enterprise/README.md, learning/boilerplates/python-fastapi/README.md, learning/boilerplates/python-fastapi-enterprise/README.md, learning/boilerplates/python-django/README.md, learning/boilerplates/python-flask/README.md, learning/boilerplates/go-gin/README.md, learning/boilerplates/go-fiber/README.md, learning/boilerplates/go-echo/README.md, learning/boilerplates/java-spring-boot/README.md, learning/boilerplates/java-spring-boot-enterprise/README.md, learning/boilerplates/java-quarkus/README.md, learning/boilerplates/java-micronaut/README.md, learning/boilerplates/kotlin-spring-boot/README.md, learning/boilerplates/kotlin-spring-boot-enterprise/README.md, learning/boilerplates/kotlin-ktor/README.md, learning/boilerplates/flutter-dart/README.md, learning/boilerplates/flutter-melos-monorepo/README.md, learning/boilerplates/php-symfony/README.md
