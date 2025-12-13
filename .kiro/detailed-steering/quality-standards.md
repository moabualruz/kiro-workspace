# Quality Standards

**Command**: Zero warnings in production. Language conventions first. Type safety mandatory. Test all public APIs.

## Standards

| Aspect | Requirement | Enforcement |
|--------|-------------|-------------|
| **Formatting** | Language formatters (rustfmt, prettier, black, go fmt) | CI fails on format violations |
| **Linting** | All linters enabled, warnings as errors | CI fails on warnings |
| **Type Safety** | Strict mode, no `any` types, no implicit coercions | CI type checking |
| **Testing** | 70% unit, 20% integration, 10% E2E using language-native frameworks | CI coverage gates |

## Test Requirements

**Always Test**: Public APIs, error handling, business logic, I/O, concurrent code
**Never Test**: Trivial getters, framework boilerplate, third-party code, UI rendering

## Warning Suppressions

**Allowed**: Dead code in libraries, unused imports in generated code, platform-specific code
**Forbidden**: Compiler errors, safety warnings, unused business logic variables, deprecated APIs

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "quality", "warnings", "errors", "lint", "test coverage", "testing", "code review", "CI/CD", "format", "type safety"

**Quality Enforcement**:

- Use `getDiagnostics` tool for code quality checks
- Enforce zero warnings policy
- Validate test coverage requirements
- Recommend appropriate linting tools

## Conditional Loading

**Always Load**: When setting up quality, reviewing code, establishing testing

**Load When Needed** (trigger keywords in parentheses):

- **Language Work** (rust, python, typescript, language-specific): {lang}-standards.md + learning/style-guides/{lang}.md
- **Code Review** (review, PR, merge): [code-review-standards.md](./code-review-standards.md) + learning/checklists/code-review.md
- **Testing** (test, coverage, unit test, integration): learning/best-practices/testing/ + learning/knowledge-base/testing/
- **CI/CD** (CI, CD, build, pipeline): [operations.md](./operations.md) + learning/operations/ci-examples/

## Resources

**Language Quality**: [rust-code-quality](./rust-code-quality.md) | [typescript-standards](./typescript-standards.md) | [python-standards](./python-standards.md) | [go-standards](./go-standards.md) | [java-standards](./java-standards.md)

**Best Practices**: learning/best-practices/{code-quality,testing,security,performance}/

**Checklists**: learning/checklists/{code-review,security-review,rust-*-checklist}.md
