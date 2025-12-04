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

## Severity Levels

### Critical (Blocks Merge)

- Security vulnerabilities: Unvalidated input, hardcoded secrets, unsafe operations
- Memory safety violations: Unsafe code without justification, potential data races
- Compilation/type errors: Code that won't compile or has type mismatches
- Broken tests: Failing tests or missing tests for public APIs
- Workspace governance violations: Circular dependencies, cross-project coupling

### Warning (Suggest Improvement)

- Code quality issues: Naming violations, excessive complexity, duplication
- Performance concerns: Inefficient algorithms, unnecessary allocations
- Testing gaps: Insufficient coverage, missing edge cases
- Architecture deviations: Layering violations, tight coupling
- Style inconsistencies: Formatting, naming conventions

### Info (FYI)

- Opportunities for improvement: Refactoring suggestions, optimizations
- Educational notes: Explaining why a pattern is preferred
- Consistency observations: "This pattern is used elsewhere"

---

## Quick Reference

| Category | Critical | Warning | Info |
|----------|----------|---------|------|
| **Security** | Unvalidated input, hardcoded secrets, unsafe code | Missing validation, weak auth | Security best practices |
| **Architecture** | Circular deps, layering violations, type errors | Tight coupling, missing abstractions | Refactoring opportunities |
| **Quality** | Broken tests, compilation errors | Naming, complexity, duplication | Style suggestions |
| **Compliance** | Missing tests for public APIs, undocumented errors | Insufficient coverage | Coverage opportunities |

---

## See Also

- **Code Review Standards Guide**: [best-practices/code-review/](../../best-practices/code-review/) - Comprehensive patterns and examples
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Code quality and testing standards
- **Security and Compliance**: [.kiro/steering/security-compliance.md](./security-compliance.md) - Security patterns and requirements
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Architecture and design patterns
- **Language Steering**: [.kiro/steering/language-steering.md](./language-steering.md) - Language-specific conventions

---

**For detailed guidance, examples, implementation details, and best practices, see the [Code Review Standards Guide](../../best-practices/code-review/).**
