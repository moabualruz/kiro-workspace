# Quality Linting Steering

**Command**: Enable all linters. Treat warnings as errors. Use language-native linting tools. Fix issues immediately.

## Standards

**Linting Tools**:
- Rust: `clippy` with pedantic settings
- TypeScript: `ESLint` with strict rules
- Python: `pylint` with strict configuration
- Go: `golangci-lint` with comprehensive checks
- Java: `checkstyle` + `spotbugs`

**Enforcement**: CI fails on warnings. Linters run on every commit. Zero warnings policy.

## Rules

**Always Lint**: All source code, tests, build scripts
**Treat as Errors**: All linter warnings in CI
**Suppressions**: Documented justifications only, no blanket suppressions
**Performance**: Optimize linter configurations for speed

## Warning Suppressions

**Allowed**: Dead code in libraries, unused imports in generated code, platform-specific code
**Forbidden**: Compiler errors, safety warnings, unused business logic variables, deprecated APIs

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "lint", "linting", "clippy", "eslint", "pylint", "warnings"

**Linting Enforcement**:
- Configure linters with strict settings
- Ensure all warnings are addressed
- Use appropriate suppressions sparingly
- Integrate linting into development workflow

## Conditional Loading

**Always Load**: When setting up code quality, configuring CI/CD, reviewing code

**Load When Needed** (trigger keywords in parentheses):
- **Language-Specific Linting** (rust, python, typescript, go, java): Load {lang}-standards.md + ../../learning/style-guides/{lang}.md
- **CI/CD Integration** (CI, build, pipeline): [operations.md](../operations.md) + ../../learning/operations/ci-examples/
- **Code Review** (review, PR, findings): [quality-code-review-steering.md](./quality-code-review-steering.md)

## Resources

**Best Practices**: ../../learning/best-practices/code-quality/linting-standard.md
**Checklists**: ../../learning/checklists/rust-static-analysis-checklist.md