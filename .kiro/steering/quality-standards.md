---
inclusion: always
---

# Quality Standards Steering

**Purpose**: High-level guidance for code quality, testing strategies, and quality enforcement across all projects. For comprehensive details, see [Quality Standards Guide](../../best-practices/code-quality/).

---

## Core Principles

1. **Zero Warnings in Production**: All code must compile/lint without warnings. Warnings indicate potential bugs; fix them or suppress with explicit justification and comments. Never ignore warnings in CI/CD pipelines.

2. **Language-First Conventions**: Follow language-specific naming and style conventions before workspace preferences. Language idioms always take precedence. When in doubt, choose the idiomatic approach for the language.

3. **Type Safety First**: Leverage language type systems for compile-time correctness. Avoid `any` types, implicit coercions, and unsafe patterns. Use strict type checking modes (TypeScript strict mode, Rust's type system, Python type hints with mypy).

4. **Comprehensive Testing**: Use testing pyramid: unit tests (70%), integration tests (20%), E2E tests (10%). All public APIs must have tests. Test both happy paths and error cases.

5. **Test Failures Are Bugs**: Assertion failures must be fixed immediately. Structural errors can be temporarily quarantined with explicit expiration dates (e.g., `#[ignore = "TODO: fix by 2025-01-15"]`). Never commit skipped tests without justification.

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

### When to Use Unsafe Code

✅ **Acceptable unsafe**:
- FFI (Foreign Function Interface) calls
- Performance-critical operations with documented safety invariants
- Memory layout assumptions with explicit comments

❌ **Never use unsafe**:
- To work around type system limitations
- For convenience or brevity
- Without explicit safety documentation
- In library code without strong justification

---

## Common Pitfalls to Avoid

| Pitfall | Problem | Solution |
|---------|---------|----------|
| **Ignoring compiler warnings** | Warnings often indicate real bugs | Fix warnings or suppress with explicit justification |
| **Using `any` types** | Defeats type safety; enables runtime errors | Use specific types; leverage type system |
| **Skipping error cases** | Tests pass but code fails in production | Test both success and failure paths |
| **Mixing naming conventions** | Confuses readers; violates language idioms | Follow language conventions consistently |
| **Suppressing linter warnings** | Hides code quality issues | Fix underlying issues; suppress only when justified |
| **Insufficient test coverage** | Bugs slip through to production | Aim for 80%+ unit test coverage |
| **Untested public APIs** | Consumers encounter bugs; breaking changes go unnoticed | Test all public APIs |

---

## Implementation Checklist

Before committing code:

- [ ] Code compiles/runs without warnings
- [ ] All linters pass (or warnings are explicitly suppressed)
- [ ] Type checking passes in strict mode
- [ ] All public APIs have tests
- [ ] Error cases are tested
- [ ] Test coverage meets minimum thresholds
- [ ] Code follows language conventions
- [ ] No `any` types or implicit coercions
- [ ] Comments explain *why*, not *what*
- [ ] No skipped tests without expiration dates

---

## See Also

- **Code Quality Best Practices**: [best-practices/code-quality/](../../best-practices/code-quality/) - Comprehensive patterns and examples
- **Testing Best Practices**: [best-practices/testing/](../../best-practices/testing/) - Language-agnostic testing strategies
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md) - Language-specific conventions
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture patterns
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) - Rust-specific standards
- **Code Review Standards**: [.kiro/steering/code-review-standards.md](./code-review-standards.md) - Review criteria

---

**For detailed guidance, examples, implementation details, and best practices, see the [Quality Standards Guide](../../best-practices/code-quality/).**
