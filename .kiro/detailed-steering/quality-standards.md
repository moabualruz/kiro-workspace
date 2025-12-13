# Quality Standards (Legacy)

**Note**: This document has been refactored. See the new structure:

- **Parent Document**: [Quality Steering](./quality-steering.md) - Generic quality guidance with conditional links
- **Specialized Documents**:
  - [Formatting](./quality-formatting-steering.md)
  - [Linting](./quality-linting-steering.md)
  - [Type Safety](./quality-type-safety-steering.md)
  - [Testing](./quality-testing-steering.md)
  - [Code Review](./quality-code-review-steering.md)

---

# Quality Standards (Original Content)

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

- **Language Work** (rust, python, typescript, language-specific): {lang}-standards.md + ../../learning/style-guides/{lang}.md + learning/style-guides/file-naming.md
- **Code Review** (review, PR, merge): [code-review-standards.md](./code-review-standards.md) + ../../learning/checklists/code-review.md
- **Testing** (test, coverage, unit test, integration): ../../learning/best-practices/testing/comprehensive-guide.md, ../../learning/best-practices/testing/comprehensive-testing-framework.md, ../../learning/best-practices/testing/test-frameworks/README.md, ../../learning/best-practices/testing/test-frameworks/go-testing.md, ../../learning/best-practices/testing/test-frameworks/python-pytest.md, ../../learning/best-practices/testing/test-frameworks/typescript-jest.md, ../../learning/best-practices/testing/test-frameworks/dart-flutter.md, ../../learning/best-practices/testing/test-frameworks/kotlin-junit.md, ../../learning/best-practices/testing/test-frameworks/java-junit.md, ../../learning/best-practices/testing/test-frameworks/rust-cargo.md, ../../learning/best-practices/testing/async-testing-standard.md, ../../learning/best-practices/testing/accessibility-testing-standard.md, ../../learning/best-practices/testing/security-testing-standard.md, ../../learning/best-practices/testing/performance-testing-standard.md, ../../learning/best-practices/testing/contract-testing-standard.md, ../../learning/best-practices/testing/snapshot-testing-standard.md, ../../learning/best-practices/testing/e2e-testing-standard.md, ../../learning/best-practices/testing/property-based-testing-standard.md, ../../learning/best-practices/testing/integration-testing-standard.md, ../../learning/best-practices/testing/unit-testing-standard.md, ../../learning/best-practices/testing/rust/unit-testing.md, ../../learning/best-practices/testing/rust/test-organization.md, ../../learning/best-practices/testing/rust/test-fixtures.md, ../../learning/best-practices/testing/rust/snapshot-testing.md, ../../learning/best-practices/testing/rust/property-based-testing.md, ../../learning/best-practices/testing/rust/integration-testing.md, ../../learning/best-practices/testing/rust/dependency-isolation.md, ../../learning/best-practices/testing/rust/cli-testing.md, ../../learning/best-practices/testing/rust/async-testing.md, ../../learning/best-practices/testing/rust/README.md, ../../learning/best-practices/testing/testing-strategy.md, ../../learning/best-practices/testing/offline-first-testing.md + ../../learning/knowledge-base/testing/testing-strategies.md
- **CI/CD** (CI, CD, build, pipeline): [operations.md](./operations.md) + ../../learning/operations/ci-examples/README.md

## Resources

**Language Quality**: [rust-code-quality](./rust-code-quality.md) | [typescript-standards](./typescript-standards.md) | [python-standards](./python-standards.md) | [go-standards](./go-standards.md) | [java-standards](./java-standards.md)

**Best Practices**: learning/style-guides/CODING-STANDARDS.md, ../../learning/best-practices/code-quality/dependency-management-standard.md, ../../learning/best-practices/code-quality/documentation-standard.md, ../../learning/best-practices/code-quality/code-review-standard.md, ../../learning/best-practices/code-quality/type-checking-standard.md, ../../learning/best-practices/code-quality/formatting-standard.md, ../../learning/best-practices/code-quality/linting-standard.md, ../../learning/best-practices/testing/comprehensive-guide.md, ../../learning/best-practices/testing/comprehensive-testing-framework.md, ../../learning/best-practices/testing/test-frameworks/README.md, ../../learning/best-practices/testing/test-frameworks/go-testing.md, ../../learning/best-practices/testing/test-frameworks/python-pytest.md, ../../learning/best-practices/testing/test-frameworks/typescript-jest.md, ../../learning/best-practices/testing/test-frameworks/dart-flutter.md, ../../learning/best-practices/testing/test-frameworks/kotlin-junit.md, ../../learning/best-practices/testing/test-frameworks/java-junit.md, ../../learning/best-practices/testing/test-frameworks/rust-cargo.md, ../../learning/best-practices/testing/async-testing-standard.md, ../../learning/best-practices/testing/accessibility-testing-standard.md, ../../learning/best-practices/testing/security-testing-standard.md, ../../learning/best-practices/testing/performance-testing-standard.md, ../../learning/best-practices/testing/contract-testing-standard.md, ../../learning/best-practices/testing/snapshot-testing-standard.md, ../../learning/best-practices/testing/e2e-testing-standard.md, ../../learning/best-practices/testing/property-based-testing-standard.md, ../../learning/best-practices/testing/integration-testing-standard.md, ../../learning/best-practices/testing/unit-testing-standard.md, ../../learning/best-practices/testing/rust/unit-testing.md, ../../learning/best-practices/testing/rust/test-organization.md, ../../learning/best-practices/testing/rust/test-fixtures.md, ../../learning/best-practices/testing/rust/snapshot-testing.md, ../../learning/best-practices/testing/rust/property-based-testing.md, ../../learning/best-practices/testing/rust/integration-testing.md, ../../learning/best-practices/testing/rust/dependency-isolation.md, ../../learning/best-practices/testing/rust/cli-testing.md, ../../learning/best-practices/testing/rust/async-testing.md, ../../learning/best-practices/testing/rust/README.md, ../../learning/best-practices/testing/testing-strategy.md, ../../learning/best-practices/testing/offline-first-testing.md, ../../learning/best-practices/security/comprehensive-guide.md, ../../learning/best-practices/security/secrets-management-standard.md, ../../learning/best-practices/security/output-encoding-standard.md, ../../learning/best-practices/security/csrf-protection-standard.md, ../../learning/best-practices/security/rate-limiting-standard.md, ../../learning/best-practices/security/input-validation-standard.md, ../../learning/best-practices/security/encryption-standard.md, ../../learning/best-practices/security/authorization-standard.md, ../../learning/best-practices/security/authentication-standard.md, ../../learning/best-practices/security/data-protection.md, ../../learning/best-practices/security/authentication-authorization.md, ../../learning/best-practices/performance/optimization.md

**Checklists**: ../../learning/checklists/code-review.md, ../../learning/checklists/security-review.md, ../../learning/checklists/rust-static-analysis-checklist.md, ../../learning/checklists/rust-security-checklist.md, ../../learning/checklists/rust-release-checklist.md, ../../learning/checklists/rust-pre-publish-checklist.md, ../../learning/checklists/rust-performance-checklist.md, ../../learning/checklists/rust-cli-checklist.md
