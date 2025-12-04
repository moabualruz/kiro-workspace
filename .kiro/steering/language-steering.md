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

## See Also

- **Style Guides**: [style-guides/](../../style-guides/) - Language-specific conventions and patterns
- **Rust Guidance**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) - Rust-specific standards
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - General quality standards
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns
- **Code Review Standards**: [.kiro/steering/code-review-standards.md](./code-review-standards.md) - Review criteria

---

**For detailed guidance, examples, implementation details, and best practices, see the [Language Style Guides](../../style-guides/).**

