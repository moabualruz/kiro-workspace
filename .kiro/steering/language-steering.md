---
inclusion: always
---

# Language Steering

**Purpose**: High-level guidance for language-specific patterns, conventions, and best practices. Language idioms always take precedence over workspace preferences. For comprehensive details, see [Language Style Guides](../../style-guides/).

---

## Core Principles

1. **Language Idioms First**: Follow language-specific conventions and idioms before workspace preferences. When in doubt, choose the idiomatic approach for the language. Never force patterns from other languages.
2. **Type Safety Over Flexibility**: Leverage each language's type system for compile-time correctness. Avoid `any` types, implicit coercions, and unsafe patterns. Use strict type checking modes.
3. **Explicit Error Handling**: Use language-native error handling with explicit propagation. Never silently swallow errors or use generic error types. Errors must be specific and actionable.
4. **Idiomatic Patterns**: Use language-native patterns and constructs. Prefer pattern matching over conditionals (Rust), async/await over callbacks (TypeScript), context managers over try/finally (Python).
5. **Comprehensive Testing**: Write tests using language-native frameworks. Follow testing pyramid: unit tests (70%), integration tests (20%), E2E tests (10%). All public APIs must have tests.

---

## Language-Specific Standards

### Rust

**When to Use**: Core tools, performance-critical code, systems programming, CLI applications.

**Key Standards**:
- Naming: `snake_case` for variables/functions, `PascalCase` for types/traits
- Formatter: `rustfmt` (non-negotiable)
- Linter: `clippy` with `all = "deny"` (zero warnings)
- Error Handling: `Result<T, E>` with `thiserror` crate; use `?` operator
- Memory: Leverage ownership/borrowing; avoid `clone()` without justification
- Testing: Unit tests in `src/`, integration tests in `tests/`

**Guidance**: See [Rust Code Quality Steering](./rust-code-quality.md) and [Rust Style Guide](../../style-guides/rust.md).

### TypeScript

**When to Use**: Web frontends, Node.js backends, CLI tools with rapid iteration.

**Key Standards**:
- Naming: `camelCase` for variables/functions, `PascalCase` for types/classes
- Formatter: `prettier` (non-negotiable)
- Linter: `ESLint` with strict config; no `any` types
- Error Handling: `throw Error` with specific error classes; use try/catch
- Type Safety: Strict mode enabled; use discriminated unions for variants
- Testing: Jest or Vitest; unit tests in `__tests__/` or `.test.ts` files

**Guidance**: See [TypeScript Style Guide](../../style-guides/typescript.md).

### Python

**When to Use**: Data processing, scripting, rapid prototyping, machine learning.

**Key Standards**:
- Naming: `snake_case` for variables/functions, `PascalCase` for classes
- Formatter: `black` (non-negotiable)
- Linter: `pylint` or `flake8` with strict config
- Error Handling: `raise Exception` with specific exception types; use context managers
- Type Safety: Type hints required; use `mypy` in strict mode
- Testing: `pytest` or `unittest`; tests in `tests/` directory

**Guidance**: See [Python Style Guide](../../style-guides/python.md).

### Go

**When to Use**: Microservices, concurrent systems, cloud-native tools.

**Key Standards**:
- Naming: `camelCase` for unexported, `PascalCase` for exported identifiers
- Formatter: `go fmt` (non-negotiable)
- Linter: `golangci-lint` with strict config
- Error Handling: Return `error` as last return value; check explicitly
- Concurrency: Use goroutines and channels; avoid shared memory
- Testing: `testing` package; tests in `*_test.go` files

**Guidance**: See [Go Style Guide](../../style-guides/go.md).

### Java/Kotlin

**When to Use**: Enterprise applications, JVM-based systems, Android development.

**Key Standards**:
- Naming: `camelCase` for variables/methods, `PascalCase` for classes
- Formatter: `google-java-format` (Java) or `ktfmt` (Kotlin)
- Linter: `checkstyle` (Java) or `ktlint` (Kotlin)
- Error Handling: `throw Exception` with specific exception types; use try-with-resources
- Type Safety: Generics required; avoid raw types
- Testing: JUnit or Kotest; tests in `src/test/`

**Guidance**: See [Java Style Guide](../../style-guides/java.md) or [Kotlin Style Guide](../../style-guides/kotlin.md).

---

## Quick Reference: Decision Matrix

| Scenario | Decision | Rationale |
|----------|----------|-----------|
| **Naming conflict** | Use language convention | Language idioms are more familiar to developers |
| **Error handling** | Use language-native mechanism | Each language has evolved its own best practices |
| **Type safety** | Enable strict mode for language | Catch errors at compile-time, not runtime |
| **Code style** | Use language formatter | Consistency within language community matters more |
| **Testing framework** | Use language-native framework | Developers expect familiar tools |
| **Pattern choice** | Use idiomatic pattern for language | Avoid forcing patterns from other languages |

---

## Common Pitfalls to Avoid

- ❌ Using `any` types in TypeScript or generic `Object` in Java
- ❌ Silently catching exceptions without re-throwing or logging
- ❌ Ignoring compiler/linter warnings
- ❌ Forcing functional patterns in imperative languages (or vice versa)
- ❌ Mixing naming conventions within the same file
- ❌ Using generic error types instead of specific exceptions
- ❌ Skipping tests for "simple" code

---

## See Also

- **Style Guides**: [style-guides/](../../style-guides/) - Language-specific conventions and patterns
- **Rust Guidance**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) - Rust-specific standards
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - General quality standards
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns
- **Code Review Standards**: [.kiro/steering/code-review-standards.md](./code-review-standards.md) - Review criteria

---

**For detailed guidance, examples, implementation details, and best practices, see the [Language Style Guides](../../style-guides/).**

