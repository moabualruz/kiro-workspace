---
inclusion: always
---

# Language Steering

**Purpose**: Language-specific patterns, conventions, and best practices for all workspace projects. For comprehensive details, see [Language Style Guides](../../style-guides/).

---

## Core Principles

1. **Language-First Conventions**: Follow language-specific naming and style conventions before applying workspace preferences. Language idioms take precedence over workspace preferences.
2. **Consistent Patterns**: Use language-native patterns and idioms; avoid forcing patterns from other languages into contexts where they don't belong.
3. **Type Safety**: Leverage each language's type system for validation and correctness. Avoid `any` types and unsafe patterns.
4. **Error Handling**: Use language-native error handling mechanisms with explicit error propagation. Never silently swallow errors.
5. **Testing**: Write tests using language-native frameworks and patterns. Follow the testing pyramid: unit tests (70%), integration tests (20%), E2E tests (10%).

---

## Language Quick Reference

| Language | Naming Conventions | Key Patterns | Style Guide |
|----------|-------------------|--------------|-------------|
| **TypeScript** | `camelCase` vars/functions, `PascalCase` classes/types | Type safety, async/await, discriminated unions | [style-guides/typescript.md](../../style-guides/typescript.md) |
| **Python** | `snake_case` vars/functions, `PascalCase` classes | Type hints, async/await, custom exceptions | [style-guides/python.md](../../style-guides/python.md) |
| **Rust** | `snake_case` vars/functions, `PascalCase` types/traits | Ownership, Result types, trait-based design | [style-guides/rust.md](../../style-guides/rust.md) |
| **Kotlin** | `camelCase` vars/functions, `PascalCase` classes | Null safety, coroutines, data classes | [style-guides/kotlin.md](../../style-guides/kotlin.md) |
| **Java** | `camelCase` vars/functions, `PascalCase` classes | Generics, streams, dependency injection | [style-guides/java.md](../../style-guides/java.md) |
| **Go** | `camelCase` unexported, `PascalCase` exported | Explicit error handling, interfaces, concurrency | [style-guides/go.md](../../style-guides/go.md) |
| **PHP** | `$camelCase` vars, `snake_case` functions, `PascalCase` classes | Type declarations, dependency injection, traits | [style-guides/php.md](../../style-guides/php.md) |
| **Dart** | `camelCase` vars/functions, `PascalCase` classes | Null safety, async/await, mixins | [style-guides/dart.md](../../style-guides/dart.md) |

---

## Error Handling by Language

| Language | Pattern | Example |
|----------|---------|---------|
| **TypeScript** | Throw `Error` or custom error classes; use try/catch | `throw new ValidationError("Invalid input")` |
| **Python** | Raise custom exceptions; use try/except | `raise ValueError("Invalid input")` |
| **Rust** | Return `Result<T, E>`; use `?` operator for propagation | `fn validate() -> Result<(), Error> { ... }` |
| **Kotlin** | Throw exceptions or use sealed classes for typed errors | `throw IllegalArgumentException("Invalid input")` |
| **Java** | Throw checked/unchecked exceptions; use try/catch/finally | `throw new IllegalArgumentException("Invalid input")` |
| **Go** | Return error as last value; check explicitly | `if err != nil { return err }` |
| **PHP** | Throw exceptions; use try/catch | `throw new InvalidArgumentException("Invalid input")` |

---

## Language-Specific Implementation Guidance

### Rust

- Always use `Result<T, E>` for fallible operations; never use `unwrap()` in library code
- Leverage the type system for compile-time correctness
- Use trait-based design for abstraction and polymorphism
- See [rust-code-quality.md](./rust-code-quality.md) and [rust-module-organization.md](./rust-module-organization.md) for detailed guidance

### TypeScript

- Enable strict mode in `tsconfig.json`; never use `any` types
- Use discriminated unions for type-safe error handling
- Prefer `const` over `let`; avoid `var`
- Use async/await over promise chains

### Python

- Use type hints on all function signatures
- Leverage dataclasses or Pydantic for data validation
- Use custom exception classes for domain-specific errors
- Follow PEP 8 naming conventions strictly

### Go

- Always check errors explicitly; never ignore error returns
- Use interfaces for abstraction; keep them small (1-3 methods)
- Leverage goroutines for concurrency; use channels for communication
- Avoid global state; prefer dependency injection

### Java/Kotlin

- Use generics for type safety; avoid raw types
- Leverage streams API for functional operations
- Use dependency injection frameworks (Spring, Dagger)
- Kotlin: prefer data classes, sealed classes, and extension functions

### PHP

- Use type declarations on all function parameters and return types
- Leverage PSR standards for consistency
- Use dependency injection containers
- Avoid global state and superglobals

---

## Decision Guide for AI Assistants

### When Choosing a Language

- **Rust**: Core tools, performance-critical code, CLI applications, systems programming
- **TypeScript**: Web frontends, Node.js backends, full-stack applications
- **Python**: Data processing, scripting, rapid prototyping, machine learning
- **Go**: Microservices, concurrent systems, cloud-native applications
- **Java/Kotlin**: Enterprise applications, Android development, large-scale systems
- **PHP**: Web applications, content management systems
- **Dart**: Flutter mobile applications, cross-platform UI

### When to Apply Workspace vs Language Conventions

**Always apply language conventions for**:

- Naming (camelCase, snake_case, PascalCase)
- Error handling patterns
- Async/concurrency patterns
- Module/package organization
- Testing frameworks and patterns

**Apply workspace conventions for**:

- File naming (when language doesn't specify)
- Directory structure (when language doesn't specify)
- Documentation format (markdown, doc comments)
- Commit message format
- CI/CD pipeline structure

**When in conflict**: Language conventions always win.

### Common Pitfalls to Avoid

- ❌ Using `any` types in TypeScript; use proper typing instead
- ❌ Silently catching exceptions; always handle or propagate errors
- ❌ Mixing error handling patterns (e.g., exceptions + return codes)
- ❌ Ignoring language-specific idioms (e.g., using loops instead of streams in Java)
- ❌ Forcing naming conventions from one language into another
- ❌ Writing tests in wrong framework for the language
- ❌ Ignoring null/nil safety features (use Optional, Option, nullable types)

---

## AI Assistant Decision Tree

### Step 1: Identify the Language

When working with code, first identify the target language. If not specified, check:

1. File extension (`.ts`, `.py`, `.rs`, etc.)
2. Project configuration (package.json, Cargo.toml, pyproject.toml, etc.)
3. Existing codebase patterns
4. User request context

### Step 2: Apply Language-Specific Conventions

Once language is identified:

1. **Check the language's style guide** in `style-guides/` directory
2. **Apply naming conventions** from the quick reference table below
3. **Use language-native patterns** for error handling, async, testing
4. **Never override** language conventions with workspace preferences

### Step 3: When Language Doesn't Specify

For aspects not covered by language conventions:

1. Check workspace conventions in `.kiro/steering/`
2. Apply workspace standards for file naming, directory structure, documentation
3. Document any custom decisions in code comments

### Step 4: Validate Against Quality Standards

Before finalizing code:

1. Check [quality-standards.md](./quality-standards.md) for code quality requirements
2. Verify type safety and error handling
3. Ensure tests follow language-native patterns
4. Confirm documentation is complete

---

## See Also

- **Style Guides**: [style-guides/](../../style-guides/) - Language-specific conventions and patterns
- **Rust Guidance**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md), [.kiro/steering/rust-module-organization.md](./rust-module-organization.md), [.kiro/steering/rust-cli-patterns.md](./rust-cli-patterns.md)
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Code quality across all languages
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns and API design
- **Testing Best Practices**: [best-practices/testing/](../../best-practices/testing/) - Language-agnostic testing strategies

---

**For detailed guidance, examples, implementation details, and best practices, see the [Language Style Guides](../../style-guides/).**
