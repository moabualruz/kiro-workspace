---
inclusion: always
---

# Quality Standards Steering

**Purpose**: High-level guidance for code quality, testing strategies, and quality enforcement across all projects. For comprehensive details, see [Quality Standards Guide](../../best-practices/code-quality/).

---

## Core Principles

1. **Zero Warnings in Production**: All code must compile/lint without warnings. Warnings indicate potential bugs; fix them or suppress with explicit justification and comments.
2. **Language-First Conventions**: Follow language-specific naming and style conventions before workspace preferences. Language idioms always take precedence.
3. **Type Safety First**: Leverage language type systems for compile-time correctness. Avoid `any` types, implicit coercions, and unsafe patterns.
4. **Comprehensive Testing**: Use testing pyramid: unit tests (70%), integration tests (20%), E2E tests (10%). All public APIs must have tests.
5. **Test Failures Are Bugs**: Assertion failures must be fixed immediately. Never commit skipped tests without explicit expiration dates.

---

## Quick Reference

| Aspect | Standard | When to Apply |
|--------|----------|---------------|
| **Code Formatting** | Use language-specific formatters (rustfmt, prettier, black, go fmt) | Before every commit; enforce in CI |
| **Linting** | Enable all linters; treat warnings as errors | All code; configure in CI to fail on warnings |
| **Type Checking** | Strict mode enabled; no `any` types or implicit coercions | All code; enforce in CI |
| **Testing Coverage** | Unit (80%+), Integration (60%+), E2E (critical paths) | All public APIs; enforce minimum coverage in CI |

---

## Decision Criteria

### When to Add Tests

✅ **Always test**:
- Public APIs and exported functions
- Error handling and edge cases
- Business logic and domain rules
- Integration points (file I/O, network, database)
- Concurrent or async code

❌ **Don't test**:
- Trivial getters/setters (unless they contain logic)
- Framework boilerplate (unless customized)
- Third-party library code
- UI rendering (use snapshot tests instead)

### When to Suppress Warnings

✅ **Acceptable suppressions**:
- Dead code in library crates (may be used by consumers)
- Unused imports in generated code
- Clippy warnings that conflict with readability
- Platform-specific code (with `#[cfg(...)]`)

❌ **Never suppress**:
- Compiler errors or safety warnings
- Unused variables in business logic
- Deprecated API usage
- Type mismatches or coercions

---

## See Also

- **Code Quality Best Practices**: [best-practices/code-quality/](../../best-practices/code-quality/) - Comprehensive patterns and examples
- **Testing Best Practices**: [best-practices/testing/](../../best-practices/testing/) - Language-agnostic testing strategies
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md) - Language-specific conventions
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) - Rust-specific standards
- **Code Review Standards**: [.kiro/steering/code-review-standards.md](./code-review-standards.md) - Review criteria

---

**For detailed guidance, examples, implementation details, and best practices, see the [Quality Standards Guide](../../best-practices/code-quality/).**
