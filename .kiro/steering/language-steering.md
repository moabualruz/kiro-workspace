# Language Steering Guide

**Purpose**: Language-specific patterns, conventions, and best practices for all workspace projects.

**Applies To**: All TypeScript, Python, Rust, Kotlin, Java, Go, and PHP projects in the workspace.

---

## Quick Reference by Language

| Language | Variables | Functions | Classes | Constants | Files | Packages |
|----------|-----------|-----------|---------|-----------|-------|----------|
| **TypeScript** | `camelCase` | `camelCase` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `kebab-case` | `kebab-case` |
| **Python** | `snake_case` | `snake_case` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `snake_case` | `lowercase` |
| **Rust** | `snake_case` | `snake_case` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `snake_case` | `snake_case` |
| **Kotlin** | `camelCase` | `camelCase` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `PascalCase` | `lowercase` |
| **Java** | `camelCase` | `camelCase` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `PascalCase` | `lowercase` |
| **Go** | `camelCase` | `PascalCase*` | `PascalCase` | `PascalCase` | `snake_case` | `lowercase` |
| **PHP** | `$camelCase` | `snake_case` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `PascalCase` | `PascalCase` |

*Go uses `PascalCase` for exported (public) functions and `camelCase` for unexported (private) functions.

---

## TypeScript

**Reference**: [style-guides/typescript.md](../../style-guides/typescript.md)

### Key Patterns

- **Type Safety**: Strict mode configuration with `noImplicitAny`, `strictNullChecks`, `strictFunctionTypes`
- **Error Handling**: Custom error classes extending `Error`, discriminated unions for results
- **Async/Await**: Promise handling with async/await, concurrent operations with `Promise.all`
- **Frameworks**: NestJS (enterprise), Express (lightweight), Fastify (high performance)
- **Testing**: Jest for unit tests, integration tests with test modules

### Anti-Patterns to Avoid

- ❌ Using `any` type
- ❌ Ignoring errors silently
- ❌ Mutable global state

---

## Python

**Reference**: [style-guides/python.md](../../style-guides/python.md)

### Key Patterns

- **Type Hints**: Always use type hints (PEP 8), complex types with `typing` module
- **Error Handling**: Custom exception classes, specific exception handling
- **Async/Await**: asyncio for async functions, `asyncio.gather` for concurrent operations
- **Frameworks**: FastAPI (modern APIs), Django (full-featured), Flask (lightweight)
- **Testing**: pytest for unit tests, async testing with `@pytest.mark.asyncio`

### Anti-Patterns to Avoid

- ❌ Mutable default arguments
- ❌ Bare except clauses
- ❌ Global state

---

## Rust

**Reference**: [style-guides/rust.md](../../style-guides/rust.md) | [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) | [.kiro/steering/rust-module-organization.md](./rust-module-organization.md)

### Key Patterns

- **Type System**: Use types for validation, enums for state, Result for error handling
- **Ownership**: Prefer borrowing over cloning, use mutable borrowing when needed
- **Error Handling**: Custom error types with `thiserror`, error propagation with `?`
- **Async/Await**: Tokio for async runtime, channels for communication
- **Frameworks**: Axum (modern async), Actix (actor-based), Rocket (ergonomic)
- **Module Organization**: Re-export public types, use prelude pattern

### Anti-Patterns to Avoid

- ❌ Excessive cloning
- ❌ Unwrap in production code
- ❌ Ignoring errors
- ❌ Unnecessary allocations

---

## Kotlin

**Reference**: [style-guides/kotlin.md](../../style-guides/kotlin.md) | [style-guides/kotlin-gradle.md](../../style-guides/kotlin-gradle.md)

### Key Patterns

- **Null Safety**: Non-nullable by default, explicit nullable types, safe calls and Elvis operator
- **Extension Functions**: Add functions to existing types
- **Coroutines**: Async/await with coroutines, concurrent operations with `coroutineScope`
- **Data Classes**: Immutable with auto-generated methods, `copy()` for updates
- **Sealed Classes**: Type-safe results and state management
- **Frameworks**: Spring Boot (enterprise), Ktor (lightweight async)

### Anti-Patterns to Avoid

- ❌ Using `!!` operator
- ❌ Mutable global state
- ❌ Ignoring exceptions

---

## Java

**Reference**: [style-guides/java.md](../../style-guides/java.md)

### Key Patterns

- **Type Safety**: Generics, records (Java 16+), bounded generics
- **Exception Handling**: Custom exception classes, explicit error handling
- **Dependency Injection**: Spring Framework with constructor injection
- **Streams**: Stream API for functional programming, collectors for aggregation
- **Frameworks**: Spring Boot (enterprise), Quarkus (cloud-native), Micronaut (lightweight)
- **Testing**: JUnit 5 with descriptive test names, integration tests with Spring

### Anti-Patterns to Avoid

- ❌ Null pointer exceptions (use Optional)
- ❌ Mutable global state
- ❌ Catching generic Exception

---

## Go

**Reference**: [style-guides/go.md](../../style-guides/go.md)

### Key Patterns

- **Error Handling**: Explicit error handling with `if err != nil`, custom error types
- **Interfaces**: Small, focused interfaces, interface composition
- **Concurrency**: Goroutines for concurrent execution, channels for communication
- **Dependency Injection**: Functional options pattern for flexible configuration
- **Frameworks**: Gin (recommended), Echo (lightweight), Fiber (Express-like)
- **Testing**: Table-driven tests for comprehensive coverage

### Anti-Patterns to Avoid

- ❌ Ignoring errors with `_`
- ❌ Naked returns
- ❌ Defer in loops

---

## PHP

**Reference**: [style-guides/php.md](../../style-guides/php.md)

### Key Patterns

- **Type Declarations**: Type hints (PHP 7.0+), strict types, nullable types (PHP 7.1+)
- **Error Handling**: Custom exception classes, explicit error handling
- **Dependency Injection**: Constructor injection, service containers
- **Traits**: Code reuse with traits, repository pattern
- **Frameworks**: Laravel (full-featured), Symfony (enterprise), Slim (lightweight)
- **Testing**: PHPUnit for unit tests, integration tests with Laravel

### Anti-Patterns to Avoid

- ❌ Global variables
- ❌ Silent failures with `@`
- ❌ Type juggling issues (use strict comparison `===`)

---

## Common Patterns Across All Languages

### Error Handling

All languages should:
- ✅ Use custom exception/error types
- ✅ Handle errors explicitly
- ✅ Provide context in error messages
- ✅ Log errors appropriately

### Type Safety

All languages should:
- ✅ Use strict type checking where available
- ✅ Avoid generic types (any, dynamic, etc.)
- ✅ Validate input at boundaries
- ✅ Use type systems for domain modeling

### Async/Await

All languages should:
- ✅ Use language-native async mechanisms
- ✅ Handle concurrent operations properly
- ✅ Implement proper error handling in async code
- ✅ Avoid blocking operations in async contexts

### Testing

All languages should:
- ✅ Write unit tests for business logic
- ✅ Write integration tests for component interactions
- ✅ Use appropriate testing frameworks
- ✅ Aim for 80%+ code coverage

### Dependency Injection

All languages should:
- ✅ Use constructor injection
- ✅ Depend on abstractions (interfaces/traits)
- ✅ Avoid global state
- ✅ Make dependencies explicit

---

## Framework Selection by Use Case

### Backend APIs

| Use Case | Recommended | Alternative | Reason |
|----------|-------------|-------------|--------|
| Enterprise | Kotlin Spring Boot | Java Spring Boot | Mature ecosystem, production-ready |
| High Performance | Rust Axum | Go Gin | Maximum performance, type safety |
| Rapid Development | Python FastAPI | TypeScript NestJS | Fast development, auto-docs |
| Microservices | Go Gin | Rust Actix | Fast startup, low memory |

### Frontend

| Use Case | Recommended | Alternative | Reason |
|----------|-------------|-------------|--------|
| Full-Stack Web | SvelteKit | Next.js | Modern, fast, SSR support |
| React | TypeScript | JavaScript | Type safety, better IDE support |

### CLI Applications

| Use Case | Recommended | Alternative | Reason |
|----------|-------------|-------------|--------|
| High Performance | Rust | Go | Maximum performance, type safety |
| Rapid Development | Python | TypeScript | Fast development, easy scripting |

---

## Related Documentation

### Workspace Steering
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md)
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)
- **Rust Module Organization**: [.kiro/steering/rust-module-organization.md](./rust-module-organization.md)
- **Rust CLI Patterns**: [.kiro/steering/rust-cli-patterns.md](./rust-cli-patterns.md)

### Style Guides
- **TypeScript**: [style-guides/typescript.md](../../style-guides/typescript.md)
- **Python**: [style-guides/python.md](../../style-guides/python.md)
- **Rust**: [style-guides/rust.md](../../style-guides/rust.md)
- **Go**: [style-guides/go.md](../../style-guides/go.md)
- **Kotlin**: [style-guides/kotlin.md](../../style-guides/kotlin.md)
- **Java**: [style-guides/java.md](../../style-guides/java.md)
- **PHP**: [style-guides/php.md](../../style-guides/php.md)
- **Dart**: [style-guides/dart.md](../../style-guides/dart.md)
- **SvelteKit**: [style-guides/sveltekit.md](../../style-guides/sveltekit.md)

### Best Practices
- **Project Structures**: [best-practices/project-structures/](../../best-practices/project-structures/)
- **Code Quality**: [best-practices/code-quality/](../../best-practices/code-quality/)
- **Testing**: [best-practices/testing/](../../best-practices/testing/)
- **Architecture**: [best-practices/architecture/](../../best-practices/architecture/)

### Knowledge Base
- **Rust**: [knowledge-base/rust/](../../knowledge-base/rust/)
- **TypeScript**: [knowledge-base/typescript/](../../knowledge-base/typescript/)
- **Python**: [knowledge-base/python/](../../knowledge-base/python/)
- **Kotlin**: [knowledge-base/kotlin/](../../knowledge-base/kotlin/)
- **Java**: [knowledge-base/java/](../../knowledge-base/java/)
- **Go**: [knowledge-base/go/](../../knowledge-base/go/)
- **Dart**: [knowledge-base/dart/](../../knowledge-base/dart/)

---

## Summary

This consolidated language steering guide provides:

- **Quick reference table** for naming conventions across all languages
- **Language-specific patterns** for each supported language
- **Common patterns** that apply across all languages
- **Framework selection guidance** for different use cases
- **Links to detailed resources** for each language

For language-specific details, refer to the individual style guides and knowledge base resources linked above.
