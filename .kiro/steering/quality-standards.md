---
inclusion: always
---

# Quality Standards Steering

**Purpose**: High-level guidance for code quality, testing strategies, and quality enforcement. For comprehensive details, see [Quality Standards Guide](../../best-practices/code-quality/).

---

## Core Principles

1. **Zero Warnings in Production**: All code must compile/lint without warnings. Warnings indicate potential bugs; fix them or suppress with explicit justification.
2. **Language-First Conventions**: Follow language-specific naming and style conventions before workspace preferences. Language idioms always take precedence.
3. **Type Safety First**: Leverage language type systems for correctness. Avoid `any` types, unsafe patterns, and implicit coercions.
4. **Comprehensive Testing**: Use testing pyramid: unit tests (70%), integration tests (20%), E2E tests (10%). All public APIs must have tests.
5. **Test Failures Are Bugs**: Assertion failures must always be fixed immediately. Structural errors can be temporarily quarantined with explicit expiration dates.
6. **Documentation is Code**: Public APIs require documentation with examples. Undocumented code is incomplete code.

---

## Quality Enforcement Standards

| Aspect | Standard | Implementation |
|--------|----------|-----------------|
| **Code Formatting** | Language-specific formatters (prettier, rustfmt, black, go fmt) | Run formatters in CI/CD; reject unformatted code. Auto-format on save in development. |
| **Linting** | Enable all linters; treat warnings as errors | Rust: clippy with deny-all; TypeScript: ESLint strict; Python: pylint/flake8. Document suppressions. |
| **Type Checking** | Strict mode enabled; no `any` types | TypeScript: `strict: true`; Python: type hints on all functions; Rust: leverage type system. |
| **Documentation** | 100% of public APIs documented with examples | Doc comments on all public items. Include usage examples. Link to comprehensive guides. |
| **Testing Coverage** | Unit tests (80%+), Integration (60%+), E2E (critical paths) | Measure coverage; aim for 80%+ unit test coverage. Integration tests for cross-module interactions. |
| **Error Handling** | Explicit error propagation; never silently swallow errors | Use language-native error types (Result, Exception, Error). Log errors with context. |
| **Naming Conventions** | Follow language conventions; workspace standards for files/databases | See [language-steering.md](./language-steering.md) for language-specific patterns. |

---

## Test Failure Classification and Handling

### Assertion Failures (Must Fix Immediately)

**Definition**: Test assertions fail because code logic is incorrect.

**Examples**:
- Expected value doesn't match actual value
- Function returns wrong type or value
- Business logic produces incorrect result

**Action**: Fix the code immediately. Assertion failures indicate bugs that must be resolved.

**Never**: Skip, ignore, or quarantine assertion failures.

### Structural Errors (Can Quarantine Temporarily)

**Definition**: Test infrastructure issues, not code logic issues.

**Examples**:
- Test setup/teardown fails
- External service unavailable
- Test environment misconfigured
- Flaky timing issues

**Action**: Quarantine with explicit expiration date (max 7 days). Document reason and fix plan.

**Format**:
```rust
#[test]
#[ignore = "QUARANTINE: Database connection timeout - Fix by 2025-01-31"]
fn test_database_integration() { ... }
```

### When to Quarantine vs. Fix

| Scenario | Action | Reason |
|----------|--------|--------|
| Code logic is wrong | Fix immediately | Assertion failures are bugs |
| Test infrastructure broken | Quarantine + fix | Temporary infrastructure issue |
| External service down | Quarantine + mock | Mock external dependencies |
| Flaky timing issue | Fix test, not code | Improve test reliability |
| Environment misconfigured | Quarantine + document | Fix environment, not code |

---

## Code Quality Decision Guide for AI Assistants

### When Writing Code

**Always**:
- ✓ Follow language-specific naming conventions (see [language-steering.md](./language-steering.md))
- ✓ Enable strict type checking and linting
- ✓ Document all public APIs with examples
- ✓ Write tests for all public functions (unit + integration)
- ✓ Handle errors explicitly; never silently swallow
- ✓ Use language-native error types and patterns
- ✓ Format code with language-specific formatters

**Never**:
- ✗ Use `any` types or unsafe patterns
- ✗ Suppress linter warnings without justification
- ✗ Leave TODOs without context or owner
- ✗ Commit code with failing tests
- ✗ Skip documentation for public APIs
- ✗ Ignore compiler/linter warnings

### When Reviewing Generated Code

**Validate**:
- [ ] Code compiles/lints without warnings
- [ ] All public APIs are documented
- [ ] Tests exist for all public functions
- [ ] Error handling is explicit
- [ ] Naming follows language conventions
- [ ] Type checking is strict (no `any` types)

**Fix before writing**:
- [ ] Format code with language formatter
- [ ] Suppress linter warnings with justification
- [ ] Add missing documentation
- [ ] Add missing tests
- [ ] Fix type safety issues

### When Encountering Test Failures

**Step 1: Classify the failure**
- Is it an assertion failure (code logic wrong)?
- Is it a structural error (infrastructure issue)?

**Step 2: Take action**
- Assertion failure → Fix code immediately
- Structural error → Quarantine with expiration + fix infrastructure

**Step 3: Document**
- Record reason for quarantine
- Set explicit expiration date (max 7 days)
- Link to fix plan or issue tracker

**Step 4: Follow up**
- Re-enable test when fixed
- Verify fix resolves issue
- Update documentation if needed

---

## Language-Specific Quality Standards

| Language | Formatter | Linter | Type Checking | Error Pattern |
|----------|-----------|--------|---------------|---------------|
| **Rust** | rustfmt | clippy (deny-all) | Strict (Result types) | `Result<T, E>` with `?` operator |
| **TypeScript** | prettier | ESLint (strict) | `strict: true` in tsconfig | `throw Error` or custom error classes |
| **Python** | black | pylint/flake8 | Type hints on all functions | `raise Exception` or custom exceptions |
| **Kotlin** | ktlint | detekt | Strict null safety | `throw Exception` or sealed classes |
| **Java** | google-java-format | checkstyle | Generics, no raw types | `throw Exception` or custom exceptions |
| **Go** | go fmt | golangci-lint | Strict type checking | Return error as last value |
| **PHP** | php-cs-fixer | phpstan | Type declarations | `throw Exception` or custom exceptions |

---

## See Also

- **Code Quality Best Practices**: [best-practices/code-quality/](../../best-practices/code-quality/)
- **Testing Best Practices**: [best-practices/testing/](../../best-practices/testing/)
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md)
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the [Quality Standards Guide](../../best-practices/code-quality/).**
