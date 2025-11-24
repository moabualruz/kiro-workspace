---
inclusion: always
title: Templates and Boilerplates Guide
description: Comprehensive guide to available boilerplates, code templates, and automatic correction processes
version: 1.0.0
---

# Templates and Boilerplates Guide

**Purpose**: High-level guidance for project boilerplates, code templates, and automatic correction of generated code. For comprehensive details, see the linked comprehensive guides.

---

## Core Principles

1. **Boilerplate-Driven Development**: Use appropriate boilerplates to quickly scaffold new projects with consistent structure
2. **Template Reusability**: Leverage code templates for consistent implementation patterns across projects
3. **Automatic Correction**: Fix both generated files and their sources to prevent recurring issues
4. **Self-Improving Workspace**: Corrections feed back into boilerplates and templates for continuous improvement
5. **Consistency**: Maintain consistent patterns and standards across all generated code

---

## Quick Reference

| Aspect | Standard | Link |
|--------|----------|------|
| **Backend Boilerplates** | Choose based on framework and language | [boilerplates/](../../boilerplates/) |
| **Code Templates** | Use for consistent implementation patterns | [templates/](../../templates/) |
| **Automatic Correction** | Fix both file and source when issues found | [Correction Process](#automatic-correction-process) |
| **Template Placeholders** | Support name case variations | [Placeholder Reference](#template-placeholders) |
| **White-Labeling** | Design tokens, theming, custom domains | [White-Labeling Support](#white-labeling-support) |

---

## Available Boilerplates

### Backend Frameworks

**TypeScript/Node.js**:
- [NestJS](../../boilerplates/typescript-nestjs/) - Enterprise-grade framework with dependency injection
- [Express](../../boilerplates/typescript-express/) - Lightweight and flexible

**Python**:
- [FastAPI](../../boilerplates/python-fastapi/) - Modern, fast, with auto-docs
- [Django](../../boilerplates/python-django/) - Full-featured with ORM
- [Flask](../../boilerplates/python-flask/) - Lightweight micro-framework

**Rust**:
- [Axum](../../boilerplates/rust-axum/) - Modern async web framework
- [Actix](../../boilerplates/rust-actix/) - Actor-based, high performance
- [GPUI](../../boilerplates/rust-gpui/) - Desktop application framework

**Go**:
- [Gin](../../boilerplates/go-gin/) - Fast HTTP framework
- [Fiber](../../boilerplates/go-fiber/) - Express-inspired
- [Echo](../../boilerplates/go-echo/) - High performance

**Kotlin**:
- [Spring Boot](../../boilerplates/kotlin-spring-boot/) - Enterprise framework
- [Spring Boot Enterprise](../../boilerplates/kotlin-spring-boot-enterprise/) - Extended features
- [Ktor](../../boilerplates/kotlin-ktor/) - Lightweight async

**Java**:
- [Spring Boot](../../boilerplates/java-spring-boot/) - Industry standard
- [Micronaut](../../boilerplates/java-micronaut/) - Cloud-native
- [Quarkus](../../boilerplates/java-quarkus/) - Kubernetes-native

**PHP**:
- [Symfony](../../boilerplates/php-symfony/) - Full-stack framework

### Frontend Frameworks

**SvelteKit**:
- [SvelteKit TypeScript](../../boilerplates/sveltekit-typescript/) - Modern meta-framework with SSR

### Mobile Frameworks

**Flutter**:
- [Flutter Dart](../../boilerplates/flutter-dart/) - Cross-platform mobile
- [Flutter Melos Monorepo](../../boilerplates/flutter-melos-monorepo/) - Monorepo structure

---

## Code Templates

### Domain Layer

| Template | Purpose | Link |
|----------|---------|------|
| Entity | Base entity structure with identity management | [templates/domain/entity/](../../templates/domain/entity/) |
| Value Object | Immutable objects with validation | [templates/domain/value-object/](../../templates/domain/value-object/) |
| Domain Event | Event structure with metadata and versioning | [templates/domain/event/](../../templates/domain/event/) |
| Repository Interface | Repository contracts and persistence abstraction | [templates/domain/repository/](../../templates/domain/repository/) |
| Domain Service | Business logic orchestration | [templates/domain/service/](../../templates/domain/service/) |

### Application Layer

| Template | Purpose | Link |
|----------|---------|------|
| Use Case | Command/Query handlers and application services | [templates/application/use-case/](../../templates/application/use-case/) |
| CQRS | Command and query separation | [templates/application/cqrs/](../../templates/application/cqrs/) |
| DTO | Data transfer objects with validation | [templates/application/dto/](../../templates/application/dto/) |
| Validation | Input and business rule validation | [templates/application/validation/](../../templates/application/validation/) |
| HIPAA Access Control | PHI access control and audit logging | [templates/application/hipaa-access-control/](../../templates/application/hipaa-access-control/) |

### Infrastructure Layer

| Template | Purpose | Link |
|----------|---------|------|
| Repository Implementation | Concrete implementations with ORM integration | [templates/infrastructure/repository/](../../templates/infrastructure/repository/) |
| API Client | HTTP client wrappers with error handling | [templates/infrastructure/api-client/](../../templates/infrastructure/api-client/) |
| Exception Handler | Global exception handling and error formatting | [templates/infrastructure/exception-handler/](../../templates/infrastructure/exception-handler/) |
| Security | Authentication, authorization, encryption | [templates/infrastructure/security/](../../templates/infrastructure/security/) |
| GraphQL | Resolvers and schema definitions | [templates/infrastructure/graphql/](../../templates/infrastructure/graphql/) |
| Contract Testing | Consumer contracts and provider verification | [templates/infrastructure/contract-testing/](../../templates/infrastructure/contract-testing/) |
| Feature Flags | Feature toggle implementation | [templates/infrastructure/feature-flags/](../../templates/infrastructure/feature-flags/) |
| Metering | Usage tracking and billing integration | [templates/infrastructure/metering/](../../templates/infrastructure/metering/) |
| HIPAA Audit Logger | Audit log implementation and compliance | [templates/infrastructure/hipaa-audit-logger/](../../templates/infrastructure/hipaa-audit-logger/) |
| HIPAA Database Schema | Encrypted PHI columns and audit trails | [templates/infrastructure/hipaa-database-schema/](../../templates/infrastructure/hipaa-database-schema/) |

### Interface Layer

| Template | Purpose | Link |
|----------|---------|------|
| REST Controller | API endpoints with request/response mapping | [templates/interfaces/rest-controller/](../../templates/interfaces/rest-controller/) |

### Specialized Templates

| Template | Purpose | Link |
|----------|---------|------|
| Workflow System | Business process automation | [templates/workflows/](../../templates/workflows/) |
| UI Compositions | Dynamic form generation and configuration-driven UIs | [templates/ui-compositions/](../../templates/ui-compositions/) |
| Business Associate Agreement | HIPAA BAA template | [templates/legal/business-associate-agreement.md](../../templates/legal/business-associate-agreement.md) |

---

## Template Placeholders

Templates support placeholder replacement for consistent code generation:

**Supported Placeholders**:

- `{{Name}}`: Original name (e.g., "User")
- `{{name}}`: Lowercase (e.g., "user")
- `{{NAME}}`: Uppercase (e.g., "USER")
- `{{name-kebab}}`: Kebab case (e.g., "user-entity")
- `{{name_snake}}`: Snake case (e.g., "user_entity")
- `{{NamePascal}}`: Pascal case (e.g., "User")
- `{{nameCamel}}`: Camel case (e.g., "user")

---

## Automatic Correction Process

### Core Principle

**When any generated file has any issue, fix both the file AND the source that generated it.**

This ensures continuous improvement and prevents recurring issues across all future generations.

### Correction Workflow

**1. Fix the Issue Immediately**

Correct the problem in the generated file right away. Don't leave broken code.

**2. Analyze the Fix**

Identify:
- The root cause in the source boilerplate/template
- The pattern that needs correction
- Related files that might have the same issue
- The scope of the correction

**3. Update the Source Boilerplate**

Update the source that produced the faulty output:
- **Boilerplate**: `/boilerplates/<project-name>/` - Automatically updated
- **Template**: `/templates/` - Automatically updated
- **Related Templates**: All related templates updated
- **Steering Rule**: `.kiro/steering/` - Updated if systemic issue

**4. Validate Updates**

Before applying automatic boilerplate updates:
- Validation engine checks syntax and structure
- Validation engine verifies the fix is correct
- Validation engine ensures no new issues introduced
- Updates are applied only after validation passes

**5. Ensure Forward Propagation**

All future generations automatically:
- Use the updated boilerplate/rule
- Don't reintroduce the same issue
- Benefit from the correction automatically

**6. Scope to Relevant Languages/Frameworks**

Corrections are scoped to relevant files:
- **TypeScript project issue** → Update TypeScript boilerplates/rules
- **Python project issue** → Update Python boilerplates/rules
- **React component issue** → Update React templates/rules

Unrelated language/framework files are NOT updated.

**7. Track and Document**

The system automatically:
1. Documents the issue: What problem was found
2. Documents the fix: What was changed in the generated file
3. Documents the boilerplate update: What source file was corrected
4. Documents the correction: The specific change made to prevent recurrence
5. Tracks in audit trail: All corrections logged with timestamp and rationale

### When to Apply

Apply this rule:

- ✅ During task execution when generating code
- ✅ When creating files from boilerplates
- ✅ When applying templates
- ✅ When following steering rules that produce incorrect output
- ✅ After any linting, type-checking, or compilation errors
- ✅ When user reports issues with generated code

Do NOT apply:

- ❌ To user-written code (unless explicitly asked)
- ❌ To third-party dependencies
- ❌ To issues in existing project code that wasn't generated by Kiro

### Benefits

- **Self-improving workspace**: Rules get better over time
- **Fewer repeated mistakes**: Fix once, benefit forever
- **Consistent quality**: All projects benefit from corrections
- **Knowledge capture**: Lessons learned are encoded in workspace files
- **Reduced manual intervention**: Automation improves automatically

---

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

---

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

---

## See Also

- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Security & Compliance**: [.kiro/steering/security-compliance.md](./security-compliance.md)
- **Workspace Governance**: [.kiro/steering/workspace-governance.md](./workspace-governance.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the comprehensive guides linked above.**
