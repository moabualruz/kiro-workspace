# Language Guides Index

**Purpose**: Central navigation for all language-specific comprehensive guides in the workspace.

**Last Updated**: November 24, 2025

---

## Overview

This index provides quick access to comprehensive guides for all supported languages. Each guide consolidates:

- Language conventions and naming standards
- Type system and safety patterns
- Error handling approaches
- Testing strategies
- Recommended frameworks
- Code quality standards
- Anti-patterns to avoid
- Quick reference tables

---

## Language Guides

### Rust

**File**: [knowledge-base/rust/comprehensive-guide.md](./rust/comprehensive-guide.md)

**Key Topics**:
- Type system and safety
- Ownership and borrowing
- Async/await with Tokio
- Error handling with thiserror
- Testing (unit, integration, property-based)
- Web frameworks (Axum, Actix, Rocket)
- CLI development with clap
- Performance optimization

**Related Resources**:
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - Rust conventions
- [Rust Code Quality](../../.ai/control-sack/rust-code-quality.md)
- [Rust Module Organization](../../.ai/control-sack/rust-module-organization.md)
- [Rust CLI Patterns](../../.ai/control-sack/rust-cli-patterns.md)
- [Rust Style Guide](../style-guides/rust.md)
- [Rust Knowledge Base](./rust/README.md)

**Checklists**:
- [Security Checklist](../checklists/rust-security-checklist.md)
- [Performance Checklist](../checklists/rust-performance-checklist.md)
- [Release Checklist](../checklists/rust-release-checklist.md)

**Boilerplates**:
- [Axum Web Service](../boilerplates/rust-axum/)
- [CLI Application](../boilerplates/rust-simple-cli/)

---

### TypeScript

**File**: [knowledge-base/typescript/comprehensive-guide.md](./typescript/comprehensive-guide.md)

**Key Topics**:
- Strict type mode configuration
- Type annotations and discriminated unions
- Error handling with custom classes
- Async/await and promises
- Testing with Jest
- Backend frameworks (NestJS, Express)
- Frontend frameworks (React)
- Code quality (ESLint, Prettier)

**Related Resources**:
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - TypeScript conventions
- [TypeScript Style Guide](../style-guides/typescript.md)

**Boilerplates**:
- [NestJS Backend](../boilerplates/typescript-nestjs/)

---

### Python

**File**: [knowledge-base/python/comprehensive-guide.md](./python/comprehensive-guide.md)

**Key Topics**:
- PEP 8 naming conventions
- Type hints and mypy
- Error handling with custom exceptions
- Async/await with asyncio
- Testing with pytest
- Backend frameworks (FastAPI, Django, Flask)
- Code quality (Black, Pylint, mypy)

**Related Resources**:
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - Python conventions
- [Python Style Guide](../style-guides/python.md)

**Boilerplates**:
- [FastAPI Backend](../boilerplates/python-fastapi/)

---

### Kotlin

**File**: [knowledge-base/kotlin/comprehensive-guide.md](./kotlin/comprehensive-guide.md)

**Key Topics**:
- Null safety and safe calls
- Extension functions
- Coroutines and async/await
- Testing with JUnit 5
- Backend frameworks (Spring Boot, Ktor)
- Code quality (Ktlint, Detekt)

**Related Resources**:
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - Kotlin conventions
- [Kotlin Style Guide](../style-guides/kotlin.md)

**Boilerplates**:
- [Spring Boot Backend](../boilerplates/kotlin-spring-boot/)
- [Ktor Backend](../boilerplates/kotlin-ktor/)

---

### Go

**File**: [knowledge-base/go/comprehensive-guide.md](./go/comprehensive-guide.md)

**Key Topics**:
- Naming conventions (exported/unexported)
- Error handling patterns
- Interface design
- Concurrency with goroutines and channels
- Testing with table-driven tests
- Web frameworks (Gin, Echo, Fiber)
- Code quality (gofmt, golangci-lint)

**Related Resources**:
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - Go conventions
- [Go Style Guide](../style-guides/go.md)

**Boilerplates**:
- [Gin Web Service](../boilerplates/go-gin/)

---

### Java

**File**: [knowledge-base/java/comprehensive-guide.md](./java/comprehensive-guide.md)

**Key Topics**:
- Naming conventions and packages
- Generics and type safety
- Records (Java 16+)
- Error handling with custom exceptions
- Streams and functional programming
- Testing with JUnit 5
- Backend frameworks (Spring Boot, Quarkus, Micronaut)
- Code quality (Checkstyle)

**Related Resources**:
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - Java conventions
- [Java Style Guide](../style-guides/java.md)

**Boilerplates**:
- [Spring Boot Backend](../boilerplates/java-spring-boot/)

---

### PHP

**File**: [knowledge-base/php/comprehensive-guide.md](./php/comprehensive-guide.md)

**Key Topics**:
- PSR-12 naming conventions
- Type declarations and strict types
- Error handling with custom exceptions
- Dependency injection
- Testing with PHPUnit
- Backend frameworks (Laravel, Symfony)
- Code quality (PHP-CS-Fixer, PHPStan)

**Related Resources**:
- [Language Steering Guide](../../.ai/control-sack/language-steering.md) - PHP conventions
- [PHP Style Guide](../style-guides/php.md)

**Boilerplates**:
- [Symfony Backend](../boilerplates/php-symfony/)

---

## Quick Comparison

| Language | Type System | Async | Testing | Primary Framework |
|----------|-------------|-------|---------|-------------------|
| Rust | Strong (compile-time) | Tokio | Comprehensive | Axum |
| TypeScript | Strong (strict mode) | Promises/async-await | Jest | NestJS |
| Python | Dynamic (type hints) | asyncio | pytest | FastAPI |
| Kotlin | Strong (null-safe) | Coroutines | JUnit 5 | Spring Boot |
| Go | Strong (interfaces) | Goroutines | Table-driven | Gin |
| Java | Strong (generics) | Streams | JUnit 5 | Spring Boot |
| PHP | Dynamic (type hints) | Async libraries | PHPUnit | Laravel |

---

## Common Patterns Across Languages

### Error Handling

All languages support custom error types:
- **Rust**: `thiserror` crate with `Result<T, E>`
- **TypeScript**: Custom error classes extending `Error`
- **Python**: Custom exception classes extending `Exception`
- **Kotlin**: Custom exception classes extending `Exception`
- **Go**: Custom error types implementing `error` interface
- **Java**: Custom exception classes extending `Exception`
- **PHP**: Custom exception classes extending `Exception`

### Testing

All languages support multiple testing levels:
- **Unit Tests**: Test individual functions/methods
- **Integration Tests**: Test component interactions
- **Property-Based Tests**: Test with generated inputs (Rust, Python)

### Async Programming

All languages support concurrent operations:
- **Rust**: Tokio runtime with async/await
- **TypeScript**: Promises and async/await
- **Python**: asyncio with async/await
- **Kotlin**: Coroutines with suspend functions
- **Go**: Goroutines and channels
- **Java**: Streams and CompletableFuture
- **PHP**: Async libraries (ReactPHP, Amp)

---

## Navigation Tips

1. **New to a language?** Start with the comprehensive guide
2. **Need specific patterns?** Check the "Key Topics" section
3. **Looking for examples?** See the boilerplates
4. **Need quality standards?** Check the steering guides
5. **Want to validate code?** Use the checklists

---

## Related Documentation

### Workspace-Wide Standards
- [Quality Standards](../../.ai/control-sack/quality-standards.md)
- [Architecture Standards](../../.ai/control-sack/architecture-standards.md)

### Best Practices
- [API Design](../best-practices/api-design/)
- [Architecture](../best-practices/architecture/)
- [Testing](../best-practices/testing/)
- [Security](../best-practices/security/)
- [Observability](../best-practices/observability/)

### Style Guides
- [All Style Guides](../style-guides/)

---

## Contributing

When adding new language guides:

1. Create `knowledge-base/<language>/comprehensive-guide.md`
2. Include all major topics from steering files
3. Add cross-references to related resources
4. Update this index
5. Add to language comparison table

---

## Version History

- **v1.0.0** (2024-11-24): Initial comprehensive language guides for all supported languages
  - Rust, TypeScript, Python, Kotlin, Go, Java, PHP
  - Consolidated from steering, best practices, style guides, checklists
  - Added cross-references and quick comparisons
