# Code Review Standards (Legacy)

**Note**: This document has been refactored. See the new structure:

- **Parent Document**: [Quality Steering](./quality-steering.md) - Generic quality guidance
- **Specialized Document**: [Quality Code Review Steering](./quality-code-review-steering.md) - Detailed code review standards

---

# Code Review Standards (Original Content)

**Purpose**: Code review processes, findings classification, and automated correction. Reviews enforce workspace standards while remaining actionable and non-blocking.

## Core Principles

Every finding includes specific suggestions. Severity-based triage (Critical blocks merge, Warning suggests improvement, Info provides FYI). Enforce workspace standards. Consider project context and pragmatic trade-offs. Flag implicit assumptions and undocumented patterns.

## Severity Levels

| Level | Blocks Merge | Examples |
|-------|--------------|----------|
| **Critical** | ✅ Yes | Security vulnerabilities, memory safety violations, compilation errors, broken tests, governance violations |
| **Warning** | ❌ No | Code quality issues, performance concerns, testing gaps, architecture deviations, style inconsistencies |
| **Info** | ❌ No | Refactoring suggestions, educational notes, consistency observations |

## Quick Reference

| Category | Critical | Warning | Info |
|----------|----------|---------|------|
| **Security** | Unvalidated input, hardcoded secrets, unsafe code | Missing validation, weak auth | Security best practices |
| **Architecture** | Circular deps, layering violations, type errors | Tight coupling, missing abstractions | Refactoring opportunities |
| **Quality** | Broken tests, compilation errors | Naming, complexity, duplication | Style suggestions |
| **Compliance** | Missing tests for public APIs, undocumented errors | Insufficient coverage | Coverage opportunities |

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "code review", "review", "PR", "pull request", "merge", "findings", "critical", "warning", "code quality"

**Review Enforcement**:

- Classify findings by severity (Critical, Warning, Info)
- Provide specific, actionable suggestions
- Enforce workspace standards consistently
- Consider project context and trade-offs

## Conditional Loading

**Always Load When**: Conducting code reviews, setting up review processes, training team members

**Load When Needed** (trigger keywords in parentheses):

- **Quality Issues** (quality, lint, warnings): [quality-standards.md](./quality-standards.md)
- **Security Reviews** (security, vulnerability): [security-compliance.md](./security-compliance.md)
- **Architecture Reviews** (architecture, design): [architecture-standards.md](./architecture-standards.md)
- **Language-Specific Reviews** (rust, python, typescript): [language-steering.md](./language-steering.md)

## See Also

**Best Practices**: [Coding Standards](../../learning/style-guides/CODING-STANDARDS.md) | [File Naming](../../learning/style-guides/file-naming.md) | [Code Review Guide](../../learning/best-practices/code-quality/code-review-guide.md) | [Security Review Checklist](../../learning/checklists/security-review.md) | [Code Review Checklist](../../learning/checklists/code-review.md)

**Related Standards**: [Quality Standards](./quality-standards.md) | [Security Compliance](./security-compliance.md) | [Architecture Standards](./architecture-standards.md) | [Language Steering](./language-steering.md)

**Language-Specific**: [Rust Code Quality](./rust-code-quality.md) | [TypeScript Standards](./typescript-standards.md) | [Python Standards](./python-standards.md) | [Go Standards](./go-standards.md) | [Java Standards](./java-standards.md)
