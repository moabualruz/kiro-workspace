---
inclusion: always
---

# Code Review Standards Steering

**Purpose**: High-level guidance for code review processes, findings classification, and automated correction. Reviews should enforce workspace standards while remaining actionable and non-blocking. For comprehensive details, see [Code Review Standards Guide](../../best-practices/code-review/).

---

## Core Principles

1. **Actionable Feedback**: Every finding includes specific suggestions for improvement. Never flag issues without proposing a fix or clear next steps.
2. **Severity-Based Triage**: Findings are prioritized by severity (Critical, Warning, Info). Only Critical findings block merges; others are suggestions.
3. **Standards Enforcement**: Reviews enforce workspace standards from quality-standards.md, architecture-standards.md, and language-steering.md. Language conventions take precedence.
4. **Context-Aware Judgment**: Consider project context, existing patterns, and pragmatic trade-offs. Avoid pedantic feedback that doesn't improve maintainability.
5. **Explicit Over Implicit**: Flag implicit assumptions, magic behavior, and undocumented patterns. Require explicit error handling and validation.

---

## Severity Levels and Decision Criteria

### Critical (Blocks Merge)

Flag when code violates non-negotiable standards or introduces risk:

- **Security vulnerabilities**: Unvalidated input, hardcoded secrets, unsafe operations, missing authentication/authorization
- **Memory safety violations**: Unsafe code without justification, potential data races, use-after-free patterns
- **Compilation/type errors**: Code that won't compile or has type mismatches
- **Broken tests**: Failing tests or missing tests for public APIs
- **Workspace governance violations**: Circular dependencies, cross-project coupling, shared resource misuse

**Action**: Require fixes before merge. Provide specific remediation steps.

### Warning (Suggest Improvement)

Flag when code deviates from standards but doesn't block functionality:

- **Code quality issues**: Naming violations, excessive complexity, duplication, missing documentation
- **Performance concerns**: Inefficient algorithms, unnecessary allocations, N+1 queries
- **Testing gaps**: Insufficient coverage, missing edge cases, untested error paths
- **Architecture deviations**: Layering violations, tight coupling, missing abstractions
- **Style inconsistencies**: Formatting, naming conventions, import organization

**Action**: Suggest improvements with examples. Developers can override with justification.

### Info (FYI)

Flag observations that may be useful but don't require action:

- **Opportunities for improvement**: Refactoring suggestions, performance optimizations, better patterns
- **Educational notes**: Explaining why a pattern is preferred, linking to relevant standards
- **Consistency observations**: "This pattern is used elsewhere; consider applying here too"

**Action**: Provide context and links. No response required.

---

## Review Checklist by Category

### Security & Compliance

- [ ] All external input is validated (CLI args, file paths, API data, user input)
- [ ] No secrets in code, logs, error messages, or debug output
- [ ] Authentication/authorization checks are explicit and documented
- [ ] Unsafe code has explicit justification and safety comments
- [ ] Error messages don't leak sensitive information

### Architecture & Design

- [ ] Code respects layering boundaries (domain → application → infrastructure → interfaces)
- [ ] No circular dependencies between modules or crates
- [ ] Public APIs are minimal and well-documented
- [ ] Error types are explicit (no generic `String` errors in public APIs)
- [ ] Configuration is centralized and validated

### Code Quality

- [ ] Naming follows language conventions (snake_case in Rust, camelCase in TypeScript)
- [ ] Functions have single responsibility; complexity is reasonable
- [ ] No code duplication; repeated patterns are extracted
- [ ] Comments explain *why*, not *what*; code should be self-documenting
- [ ] Imports are organized and unused imports removed

### Testing

- [ ] Public APIs have tests (unit or integration)
- [ ] Error cases are tested, not just happy paths
- [ ] Tests are deterministic and don't depend on external state
- [ ] Test names describe what is being tested
- [ ] Coverage aligns with testing pyramid (unit 70%, integration 20%, E2E 10%)

### Documentation

- [ ] Public types and functions have doc comments
- [ ] Complex logic has explanatory comments
- [ ] Breaking changes are documented
- [ ] Examples are provided for non-obvious APIs

---

## Quick Reference

| Category | Critical | Warning | Info |
|----------|----------|---------|------|
| **Security** | Unvalidated input, hardcoded secrets, unsafe code | Missing validation, weak auth | Security best practices |
| **Architecture** | Circular deps, layering violations, type errors | Tight coupling, missing abstractions | Refactoring opportunities |
| **Quality** | Broken tests, compilation errors | Naming, complexity, duplication | Style suggestions |
| **Compliance** | Missing tests for public APIs, undocumented errors | Insufficient coverage | Coverage opportunities |

---

## Common Patterns to Flag

### ✗ Anti-Patterns (Flag as Critical or Warning)

- Generic error types: `Err("something went wrong")`
- Implicit error handling: Silently swallowing errors or panicking
- Unsafe code without justification: `unsafe { ... }` without comment
- Hardcoded values: Magic numbers, paths, credentials
- Circular dependencies: Module A imports B, B imports A
- Missing validation: Accepting external input without checks
- Implicit assumptions: Undocumented preconditions or invariants

### ✓ Patterns to Encourage (Flag as Info if missing)

- Explicit error types: `Result<T, MyError>` with `thiserror`
- Validated input: Allowlists, type-based validation, sanitization
- Clear ownership: Explicit about who owns what data
- Documented invariants: Comments explaining assumptions
- Comprehensive tests: Unit, integration, and property tests
- Type safety: Leveraging type system for correctness

---

## See Also

- **Code Review Standards Guide**: [best-practices/code-review/](../../best-practices/code-review/) - Comprehensive patterns and examples
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Code quality and testing standards
- **Security and Compliance**: [.kiro/steering/security-compliance.md](./security-compliance.md) - Security patterns and requirements
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture and design patterns
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md) - Language-specific conventions

---

**For detailed guidance, examples, implementation details, and best practices, see the [Code Review Standards Guide](../../best-practices/code-review/).**
