# New Standards Requiring Steering Documents - Analysis

## Overview

This document identifies which new standards created during consolidation require corresponding steering documents. Steering documents provide overarching principles and guidance for AI assistants and developers.

## Analysis Criteria

A standard requires a steering document if it:

1. **Represents an overarching principle** that applies across multiple projects or domains
2. **Guides AI assistant behavior** or developer decision-making
3. **Establishes workspace-wide conventions** that should be consistently applied
4. **Addresses cross-cutting concerns** that affect multiple layers or components
5. **Provides strategic guidance** rather than tactical implementation details

## New Standards Identified

### Category 1: Code Quality Standards (best-practices/code-quality/)

**Standards Created:**
- code-review-standard.md
- dependency-management-standard.md
- documentation-standard.md
- formatting-standard.md
- linting-standard.md
- type-checking-standard.md

**Steering Document Needed:** YES
**Rationale:** These standards establish workspace-wide code quality expectations that should guide all development. They represent overarching principles about how code should be reviewed, formatted, and validated.
**Proposed Steering Document:** `code-quality-standards.md`
**Overarching Principle:** "All code in the workspace must meet consistent quality standards for formatting, linting, type safety, and documentation."

### Category 2: Observability Standards (best-practices/observability/)

**Standards Created:**
- structured-logging-standard.md
- metrics-collection-standard.md
- distributed-tracing-standard.md
- log-aggregation-standard.md
- dashboarding-standard.md
- alerting-standard.md

**Steering Document Needed:** YES
**Rationale:** These standards establish how observability should be implemented across all services. They represent a strategic approach to monitoring and debugging that should guide all development.
**Proposed Steering Document:** `observability-standards.md` (already exists, may need update)
**Overarching Principle:** "All services must implement comprehensive observability through structured logging, metrics, and distributed tracing."

### Category 3: Security Standards (best-practices/security/)

**Standards Created:**
- authentication-standard.md
- authorization-standard.md
- encryption-standard.md
- input-validation-standard.md
- output-encoding-standard.md
- csrf-protection-standard.md
- rate-limiting-standard.md
- secrets-management-standard.md

**Steering Document Needed:** YES
**Rationale:** These standards establish security requirements that must be consistently applied. They represent critical overarching principles about how to build secure systems.
**Proposed Steering Document:** `security-standards.md` (already exists as security-compliance.md, may need update)
**Overarching Principle:** "All systems must implement defense-in-depth security with authentication, authorization, encryption, and input validation."

### Category 4: Testing Standards (best-practices/testing/)

**Standards Created:**
- unit-testing-standard.md
- integration-testing-standard.md
- e2e-testing-standard.md
- property-based-testing-standard.md
- contract-testing-standard.md
- snapshot-testing-standard.md
- performance-testing-standard.md
- security-testing-standard.md
- accessibility-testing-standard.md
- async-testing-standard.md

**Steering Document Needed:** YES
**Rationale:** These standards establish a comprehensive testing strategy that should guide all development. They represent overarching principles about test coverage, types, and execution.
**Proposed Steering Document:** `testing-standards.md` (already exists as testing-strategies.md, may need update)
**Overarching Principle:** "All code must be tested with a balanced approach: unit tests for logic, integration tests for components, and property-based tests for correctness."

### Category 5: Architecture Standards (best-practices/architecture/)

**Standards Created:**
- layered-architecture.md
- hexagonal-architecture.md
- microservices-architecture.md
- modular-monolith.md
- domain-driven-design.md
- cqrs-pattern.md
- event-driven-architecture.md
- repository-pattern.md
- service-layer.md
- dependency-injection.md
- plugin-architecture.md
- offline-first-architecture.md

**Steering Document Needed:** YES
**Rationale:** These standards establish architectural patterns that should guide system design decisions. They represent overarching principles about how to structure applications.
**Proposed Steering Document:** `architecture-standards.md` (already exists as architecture-patterns.md, may need update)
**Overarching Principle:** "Systems should be designed using proven architectural patterns that promote separation of concerns, testability, and maintainability."

### Category 6: API Design Standards (best-practices/api-design/)

**Standards Created:**
- url-based-versioning.md
- header-based-versioning.md
- semantic-versioning.md
- deprecation-sunset.md
- backward-compatibility.md
- client-sdk-versioning.md
- api-changelog.md

**Steering Document Needed:** YES
**Rationale:** These standards establish how APIs should be designed and versioned. They represent overarching principles about API stability and evolution.
**Proposed Steering Document:** `api-design-standards.md`
**Overarching Principle:** "APIs must be designed with versioning, backward compatibility, and clear deprecation paths to ensure stability and evolution."

### Category 7: Rust-Specific Standards (best-practices/rust/)

**Standards Created:**
- ownership-and-borrowing.md
- lifetimes.md
- generics-and-traits.md
- pattern-matching.md
- error-handling.md
- async-concurrency.md
- functional-programming.md
- trait-based-design.md
- modular-design.md
- performance-optimization.md
- security.md
- cli-design.md
- cli-argument-parsing.md
- cli-configuration.md
- cli-error-messages.md
- cli-output-formatting.md
- cli-interactive.md

**Steering Document Needed:** YES
**Rationale:** These standards establish Rust-specific patterns and best practices. They represent overarching principles about idiomatic Rust development.
**Proposed Steering Document:** `rust-standards.md` (already exists as rust-code-quality.md and rust-cli-patterns.md, may need consolidation)
**Overarching Principle:** "Rust code should leverage the type system and ownership model for correctness, use idiomatic patterns, and follow community conventions."

### Category 8: White-Labeling Standards (best-practices/white-labeling/)

**Standards Created:**
- asset-management.md
- component-theming.md
- css-custom-properties.md
- custom-domain-mapping.md
- design-tokens.md
- email-pdf-branding.md
- flutter-theme-switching.md
- runtime-theme-configuration.md

**Steering Document Needed:** YES
**Rationale:** These standards establish how white-labeling should be implemented. They represent overarching principles about multi-tenant branding.
**Proposed Steering Document:** `white-labeling-standards.md`
**Overarching Principle:** "White-labeled applications must support runtime branding customization through design tokens, themes, and configuration."

### Category 9: Project Structure Standards (best-practices/project-structures/)

**Standards Created:**
- typescript-nestjs.md
- python-fastapi.md
- rust-axum.md
- go-gin.md
- kotlin-spring-boot.md

**Steering Document Needed:** NO
**Rationale:** These are language/framework-specific project structures. They don't represent overarching principles but rather specific implementations. Existing boilerplates and templates already guide their usage.

### Category 10: Performance Standards (best-practices/performance/)

**Standards Created:**
- optimization.md

**Steering Document Needed:** NO
**Rationale:** This is a single document covering performance optimization. It's already referenced in architecture and testing standards. No separate steering document needed.

## Summary of New Steering Documents Needed

| Category | Steering Document | Priority | Status |
|----------|-------------------|----------|--------|
| Code Quality | code-quality-standards.md | High | NEW |
| Observability | observability-standards.md | High | UPDATE |
| Security | security-standards.md | High | UPDATE |
| Testing | testing-standards.md | High | UPDATE |
| Architecture | architecture-standards.md | High | UPDATE |
| API Design | api-design-standards.md | Medium | NEW |
| Rust | rust-standards.md | Medium | UPDATE |
| White-Labeling | white-labeling-standards.md | Medium | NEW |

## Overarching Principles to Document

1. **Code Quality**: Consistent formatting, linting, type safety, and documentation across all code
2. **Observability**: Comprehensive logging, metrics, and tracing for all services
3. **Security**: Defense-in-depth approach with authentication, authorization, encryption, and validation
4. **Testing**: Balanced testing pyramid with unit, integration, and property-based tests
5. **Architecture**: Proven patterns for separation of concerns and maintainability
6. **API Design**: Versioning, backward compatibility, and clear evolution paths
7. **Rust Development**: Idiomatic Rust leveraging type system and ownership model
8. **White-Labeling**: Runtime branding customization through design tokens and themes

## Next Steps

1. Create new steering documents for categories marked as "NEW"
2. Update existing steering documents for categories marked as "UPDATE"
3. Ensure all steering documents link to relevant standards
4. Verify consistency across all steering documents
