---
inclusion: always
---

# Language Steering

**Purpose**: High-level guidance for language-specific patterns, conventions, and best practices. Language idioms always take precedence over workspace preferences. For comprehensive details, see [Language Style Guides](../../style-guides/).

---

## Core Principles

1. **Language Idioms First**: Follow language-specific conventions and idioms before workspace preferences. When in doubt, choose the idiomatic approach for the language.
2. **Type Safety Over Flexibility**: Leverage each language's type system for compile-time correctness. Avoid `any` types, implicit coercions, and unsafe patterns.
3. **Explicit Error Handling**: Use language-native error handling with explicit propagation. Never silently swallow errors or use generic error types.
4. **Idiomatic Patterns**: Use language-native patterns and constructs. Prefer pattern matching over conditionals (Rust), async/await over callbacks (TypeScript), context managers over try/finally (Python).
5. **Comprehensive Testing**: Write tests using language-native frameworks. Follow testing pyramid: unit tests (70%), integration tests (20%), E2E tests (10%).

---

## Quick Reference

| Language | Naming | Formatter | Linter | Error Handling | Testing |
|----------|--------|-----------|--------|----------------|---------|
| **Rust** | `snake_case` / `PascalCase` | `rustfmt` | `clippy` | `Result<T, E>` with `thiserror` | `src/` + `tests/` |
| **TypeScript** | `camelCase` / `PascalCase` | `prettier` | `ESLint` | Specific error classes | Jest/Vitest |
| **Python** | `snake_case` / `PascalCase` | `black` | `pylint`/`flake8` | Specific exceptions | `pytest` |
| **Go** | `camelCase` / `PascalCase` | `go fmt` | `golangci-lint` | Return `error` last | `testing` package |
| **Java/Kotlin** | `camelCase` / `PascalCase` | `google-java-format` / `ktfmt` | `checkstyle` / `ktlint` | Specific exceptions | JUnit/Kotest |

---

## Decision Criteria

### When to Choose a Language

✅ **Rust**: Core tools, performance-critical code, systems programming, CLI applications
✅ **TypeScript**: Web frontends, Node.js backends, CLI tools with rapid iteration
✅ **Python**: Data processing, scripting, rapid prototyping, machine learning
✅ **Go**: Microservices, concurrent systems, cloud-native tools
✅ **Java/Kotlin**: Enterprise applications, JVM-based systems, Android development

### When to Override Workspace Patterns

✅ **Override for**:
- Language idioms and conventions
- Language-native error handling
- Language-specific type systems
- Language-native testing frameworks

❌ **Don't override for**:
- Workspace governance rules
- Security and compliance standards
- Architecture principles
- Quality standards

---

## Conditional Loading

**Always Load When:**
- Working with any programming language
- Making language selection decisions
- Setting up new projects

**Load Language-Specific Resources When:**
- Working with specific language (load that language's detailed steering, style guide, knowledge base)
- Need framework-specific guidance (load boilerplates and best practices)
- Troubleshooting language-specific issues

## See Also

### Language-Specific Detailed Steering
- **[Rust Standards](./rust-code-quality.md)** - Rust-specific implementation guidance
- **[TypeScript Standards](./typescript-standards.md)** - TypeScript-specific implementation guidance  
- **[Python Standards](./python-standards.md)** - Python-specific implementation guidance
- **[Go Standards](./go-standards.md)** - Go-specific implementation guidance
- **[Java Standards](./java-standards.md)** - Java-specific implementation guidance

### Style Guides (Load When Working With Language)
- **[Rust Style Guide](../style-guides/rust.md)** - Comprehensive Rust coding standards
- **[TypeScript Style Guide](../style-guides/typescript.md)** - TypeScript/JavaScript coding standards
- **[Python Style Guide](../style-guides/python.md)** - Python coding standards (PEP 8+)
- **[Go Style Guide](../style-guides/go.md)** - Go coding standards
- **[Java Style Guide](../style-guides/java.md)** - Java coding standards
- **[Kotlin Style Guide](../style-guides/kotlin.md)** - Kotlin coding standards
- **[Dart/Flutter Style Guide](../style-guides/dart.md)** - Dart and Flutter coding standards
- **[PHP Style Guide](../style-guides/php.md)** - PHP coding standards (PSR compliance)

### Knowledge Base (Load When Need Deep Technical Info)
- **[Multi-Language Comparison](../knowledge-base/multi-language/comparison-guide.md)** - Language comparison and selection guide
- **[Rust Knowledge Base](../knowledge-base/rust/)** - Comprehensive Rust technical documentation
- **[TypeScript Knowledge Base](../knowledge-base/typescript/)** - TypeScript technical documentation
- **[Python Knowledge Base](../knowledge-base/python/)** - Python technical documentation
- **[Go Knowledge Base](../knowledge-base/go/)** - Go technical documentation
- **[Java Knowledge Base](../knowledge-base/java/)** - Java technical documentation
- **[Kotlin Knowledge Base](../knowledge-base/kotlin/)** - Kotlin technical documentation
- **[PHP Knowledge Base](../knowledge-base/php/)** - PHP technical documentation

### Boilerplates (Load When Starting New Project)
- **[Rust Boilerplates](../boilerplates/rust-*)** - Rust project templates (CLI, web, library, etc.)
- **[TypeScript Boilerplates](../boilerplates/typescript-*)** - TypeScript project templates
- **[Python Boilerplates](../boilerplates/python-*)** - Python project templates
- **[Go Boilerplates](../boilerplates/go-*)** - Go project templates
- **[Java Boilerplates](../boilerplates/java-*)** - Java project templates
- **[Kotlin Boilerplates](../boilerplates/kotlin-*)** - Kotlin project templates
- **[Flutter Boilerplates](../boilerplates/flutter-*)** - Flutter/Dart project templates
- **[PHP Boilerplates](../boilerplates/php-*)** - PHP project templates

### Project Structure Examples (Load When Organizing Code)
- **[Rust Project Structures](../best-practices/project-structures/rust/)** - Rust-specific organization patterns
- **[TypeScript/NestJS Structure](../best-practices/project-structures/typescript-nestjs.md)** - TypeScript backend organization
- **[Python/FastAPI Structure](../best-practices/project-structures/python-fastapi.md)** - Python backend organization
- **[Go/Gin Structure](../best-practices/project-structures/go-gin.md)** - Go backend organization
- **[Kotlin/Spring Boot Structure](../best-practices/project-structures/kotlin-spring-boot.md)** - Kotlin backend organization

### General Standards
- **[Quality Standards](./quality-standards.md)** - General quality standards
- **[Architecture Standards](./architecture-standards.md)** - Architecture patterns
- **[Code Review Standards](./code-review-standards.md)** - Review criteria
- **[Security and Compliance](./security-compliance.md)** - Security practices

---

**For detailed guidance, examples, implementation details, and best practices, see the [Language Style Guides](../style-guides/).**

