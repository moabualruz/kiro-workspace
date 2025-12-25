---
inclusion: always
---

# Architecture: Factory-Return Dependency Injection Pattern

**Category:** Architecture / Dependency Injection  
**Version:** 1.0  
**Date:** 2025-12-25  
**Authority:** AGENTS.md, architecture-standards.md

**Purpose:**  
Define the generic factory-return DI pattern for multi-module projects. This pattern avoids circular dependencies by having each module return services for registration rather than importing the DI container type.

---

## Executive Summary

**Core Pattern**: Each module defines a factory that returns service instances. A central collector gathers all factories at initialization time and registers their services.

**Key Benefits**:
- **No circular dependencies**: Feature modules only depend on common infrastructure
- **Discovery-based**: Only included modules contribute services
- **Feature flag compatible**: Build flags control which modules are included
- **Decentralized ownership**: Each module defines its own services

---

## Generic Pattern (Language-Agnostic)

### Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    DI Container / Registry                   │
│  - Collects all ServiceFactories at startup                 │
│  - Registers returned services                              │
│  - Provides resolution API                                  │
└─────────────────────────────────────────────────────────────┘
                              ▲
                              │ collect()
                              │
┌─────────────────────────────────────────────────────────────┐
│                    Common Infrastructure                     │
│  - ServiceEntry: type-erased service wrapper                │
│  - ServiceFactory: returns Vec<ServiceEntry>                │
│  - collect_all_services(): gathers from all factories       │
└─────────────────────────────────────────────────────────────┘
                              ▲
                              │ depends on (one-way)
        ┌─────────────────────┼─────────────────────┐
        │                     │                     │
┌───────┴───────┐    ┌───────┴───────┐    ┌───────┴───────┐
│   Module A    │    │   Module B    │    │   Module C    │
│  - di.{ext}   │    │  - di.{ext}   │    │  - di.{ext}   │
│  - Services   │    │  - Services   │    │  - Services   │
└───────────────┘    └───────────────┘    └───────────────┘
```

### Flow

1. **Module Registration**: Each module defines a factory function
2. **Discovery**: Build system/runtime collects all factories
3. **Collection**: DI container calls each factory's `create()` method
4. **Registration**: Returned services are registered in container
5. **Resolution**: Application code resolves services by type

---

## Rules (MANDATORY - All Languages)

### Rule 1: One-Way Dependency Flow

```
Feature modules → Common infrastructure → DI container

NEVER: Feature modules → DI container (creates circular dep)
```

### Rule 2: Concrete Types Only

```
NEVER register interfaces/traits directly
ALWAYS register concrete implementations
```

### Rule 3: Graceful Constructor Failure

```
If a service constructor can fail:
  - Handle the error in the factory
  - Skip registration OR provide fallback
  - NEVER panic/throw during startup
```

### Rule 4: Consistent Naming

```
Factory names: kebab-case (e.g., "user-service", "data-store")
Factory functions: language conventions (snake_case, camelCase, etc.)
```

---

## Language-Specific Implementations

When working in a specific language, check for or create:

| Language | Steering Document | Learning Document |
|----------|-------------------|-------------------|
| **Rust** | `rust-di-factory-pattern.md` | `learning/best-practices/architecture/rust-inventory-di-pattern.md` |
| **TypeScript** | `typescript-di-factory-pattern.md` | `learning/best-practices/architecture/typescript-di-pattern.md` |
| **Go** | `go-di-factory-pattern.md` | `learning/best-practices/architecture/go-wire-di-pattern.md` |
| **Java/Kotlin** | `jvm-di-factory-pattern.md` | `learning/best-practices/architecture/spring-di-pattern.md` |
| **Python** | `python-di-factory-pattern.md` | `learning/best-practices/architecture/python-di-pattern.md` |

### Creating Language-Specific Documents

**When to Create**: First time using this pattern in a new language/framework

**Process**:
1. Check if language-specific steering exists in `.ai/control-sack/grains/`
2. If NOT found → Create using template below
3. Reference this generic document as parent
4. Document language-specific idioms and libraries
5. Update `grains/index.md` with new entry

**Template for Language-Specific Steering**:
```markdown
---
inclusion: fileMatch
fileMatchPattern: ['**/*.{ext}']
---

# {Language}: Factory-Return DI Pattern

**Parent Document:** [Generic Factory-Return Pattern](./architecture-di-factory-pattern.md)
**Category:** Architecture / Dependency Injection  
**Language:** {Language}
**Framework:** {Framework if applicable}

## Language-Specific Implementation

[Concrete code examples and idioms]

## Recommended Libraries

[DI containers, discovery mechanisms for this language]

## Common Pitfalls

[Language-specific gotchas]
```

---

## Investigation Triggers

**Create Language-Specific Document When**:
- Working on multi-module project in new language
- Existing DI approach causes circular dependencies
- Team needs standardized DI pattern for language
- Framework-specific DI extension needed

**Investigation Steps**:
1. Search for existing patterns in `learning/best-practices/architecture/`
2. Research language ecosystem for DI libraries
3. Prototype minimal implementation
4. Document in learning/ first
5. Promote to steering once validated

---

## Conditional Loading

**Always Load**: When designing DI architecture, refactoring module dependencies

**Load When Needed** (trigger keywords):
- **DI architecture** (dependency injection, service registration): This document
- **Circular dependencies** (circular, dependency cycle): This document
- **Factory pattern** (factory, service factory): This document
- **Multi-module DI** (modules, services, container): This document

---

## Related Documents

- **Learning**: `learning/best-practices/architecture/dependency-injection.md`
- **Architecture**: `.ai/control-sack/grains/architecture-standards.md`
- **Rust-specific**: `.ai/control-sack/grains/rust-di-factory-pattern.md`
