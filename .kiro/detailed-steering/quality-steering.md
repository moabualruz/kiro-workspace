# Quality Steering

**Command**: Enforce zero warnings. Prioritize language idioms. Mandate type safety. Test all public APIs. Use language-native frameworks.

## Core Principles

Quality assurance drives development. Zero warnings in production. Language conventions override workspace preferences. Type safety mandatory. Comprehensive testing required.

## Standards Overview

| Aspect | Requirement | Enforcement | Specialized Guidance |
|--------|-------------|-------------|---------------------|
| **Formatting** | Language formatters (rustfmt, prettier, black, go fmt) | CI fails on violations | [Formatting Standards](./quality-formatting-steering.md) |
| **Linting** | All linters enabled, warnings as errors | CI fails on warnings | [Linting Standards](./quality-linting-steering.md) |
| **Type Safety** | Strict mode, no `any` types, no implicit coercions | CI type checking | [Type Safety Standards](./quality-type-safety-steering.md) |
| **Testing** | 70% unit, 20% integration, 10% E2E using language-native frameworks | CI coverage gates | [Testing Standards](./quality-testing-steering.md) |
| **Code Review** | Severity-based triage, actionable suggestions | PR reviews | [Code Review Standards](./quality-code-review-steering.md) |

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "quality", "warnings", "errors", "lint", "test coverage", "testing", "code review", "CI/CD", "format", "type safety"

**Quality Enforcement**:
- Use `getDiagnostics` tool for code quality checks
- Enforce zero warnings policy
- Validate test coverage requirements
- Recommend appropriate linting tools

## Conditional Loading

**Always Load**: When establishing quality standards, reviewing code, setting up CI/CD

**Load When Needed** (trigger keywords in parentheses):
- **Formatting Issues** (format, style, prettier, rustfmt, black): [quality-formatting-steering.md](./quality-formatting-steering.md)
- **Linting Problems** (lint, warnings, clippy, eslint, pylint): [quality-linting-steering.md](./quality-linting-steering.md)
- **Type Safety** (types, typescript, type checking, any types): [quality-type-safety-steering.md](./quality-type-safety-steering.md)
- **Testing** (test, coverage, unit test, integration, e2e): [quality-testing-steering.md](./quality-testing-steering.md)
- **Code Review** (review, PR, merge, findings): [quality-code-review-steering.md](./quality-code-review-steering.md)
- **Language-Specific Quality** (rust, python, typescript, go, java): [language-steering.md](./language-steering.md) + {lang}-standards.md

## Resources

**Best Practices**: ../../learning/best-practices/code-quality/dependency-management-standard.md, ../../learning/best-practices/code-quality/documentation-standard.md, ../../learning/best-practices/code-quality/code-review-standard.md, ../../learning/best-practices/code-quality/type-checking-standard.md, ../../learning/best-practices/code-quality/formatting-standard.md, ../../learning/best-practices/code-quality/linting-standard.md

**Checklists**: ../../learning/checklists/code-review.md, ../../learning/checklists/security-review.md, ../../learning/checklists/rust-static-analysis-checklist.md, ../../learning/checklists/rust-security-checklist.md, ../../learning/checklists/rust-release-checklist.md, ../../learning/checklists/rust-pre-publish-checklist.md, ../../learning/checklists/rust-performance-checklist.md, ../../learning/checklists/rust-cli-checklist.md

**Testing Frameworks**: ../../learning/best-practices/testing/comprehensive-guide.md, ../../learning/best-practices/testing/test-frameworks/README.md