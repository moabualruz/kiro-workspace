# Code Quality Standards

## Overview

This steering document establishes workspace-wide code quality standards that all projects must follow. These standards ensure consistent, maintainable, and professional code across the entire workspace.

## Core Principle

**All code in the workspace must meet consistent quality standards for formatting, linting, type safety, and documentation.**

## Key Standards

### 1. Code Formatting

**Standard**: [best-practices/code-quality/formatting-standard.md](../../best-practices/code-quality/formatting-standard.md)

**Key Requirements**:

- Use language-specific formatters (prettier, rustfmt, black, gofmt, etc.)
- Enforce consistent indentation (2 or 4 spaces, never tabs)
- Maintain consistent line length (80-120 characters)
- Format code automatically on save or pre-commit

**Guidance for AI Assistants**:

- Always format generated code according to language standards
- Use workspace formatters before committing code
- Suggest formatting improvements during code review

### 2. Linting

**Standard**: [best-practices/code-quality/linting-standard.md](../../best-practices/code-quality/linting-standard.md)

**Key Requirements**:

- Enable linters for all languages (ESLint, Clippy, Pylint, etc.)
- Treat warnings as errors in CI/CD pipelines
- Configure linters to match workspace standards
- Fix linting issues before committing

**Guidance for AI Assistants**:

- Generate code that passes all linting rules
- Suggest linting fixes when issues are found
- Explain why linting rules exist and their benefits

### 3. Type Checking

**Standard**: [best-practices/code-quality/type-checking-standard.md](../../best-practices/code-quality/type-checking-standard.md)

**Key Requirements**:

- Use strict type checking in all projects (TypeScript strict mode, mypy strict, etc.)
- Avoid `any` types unless absolutely necessary
- Document type decisions when using escape hatches
- Validate types in CI/CD pipelines

**Guidance for AI Assistants**:

- Generate fully typed code without `any` types
- Suggest type improvements for existing code
- Explain type system benefits and patterns

### 4. Documentation

**Standard**: [best-practices/code-quality/documentation-standard.md](../../best-practices/code-quality/documentation-standard.md)

**Key Requirements**:

- Document all public APIs with clear descriptions
- Include parameter and return type documentation
- Provide usage examples for complex functions
- Keep documentation up-to-date with code changes
- Use consistent documentation format (JSDoc, docstrings, etc.)

**Guidance for AI Assistants**:

- Generate comprehensive documentation for all public code
- Include examples and edge cases in documentation
- Suggest documentation improvements during review

### 5. Code Review

**Standard**: [best-practices/code-quality/code-review-standard.md](../../best-practices/code-quality/code-review-standard.md)

**Key Requirements**:

- All code must be reviewed before merging
- Reviewers must verify code quality standards compliance
- Address all review comments before merging
- Document review decisions for complex changes

**Guidance for AI Assistants**:

- Suggest code review improvements
- Identify potential quality issues before review
- Explain code quality implications of changes

### 6. Dependency Management

**Standard**: [best-practices/code-quality/dependency-management-standard.md](../../best-practices/code-quality/dependency-management-standard.md)

**Key Requirements**:

- Keep dependencies up-to-date and secure
- Minimize dependency count
- Document dependency choices
- Use lock files for reproducible builds
- Audit dependencies for vulnerabilities

**Guidance for AI Assistants**:

- Suggest minimal, well-maintained dependencies
- Avoid adding unnecessary dependencies
- Recommend security updates when available

## Quality Metrics

### Code Coverage

- **Unit Tests**: 80%+ coverage for business logic
- **Integration Tests**: 60%+ coverage for integration points
- **Overall**: Aim for 75%+ total coverage

### Linting

- **Target**: Zero linting warnings in production code
- **CI/CD**: Fail builds on linting errors
- **Exceptions**: Document and justify any suppressions

### Type Safety

- **Target**: 100% type coverage (no `any` types)
- **Exceptions**: Document and justify any escape hatches
- **Validation**: Enforce in CI/CD pipelines

### Documentation

- **Public APIs**: 100% documented
- **Complex Logic**: Documented with examples
- **Maintenance**: Updated with code changes

## Implementation Checklist

- [ ] Configure formatters for all languages
- [ ] Enable linters with strict rules
- [ ] Enable type checking with strict mode
- [ ] Add documentation requirements to code review
- [ ] Set up CI/CD validation for all standards
- [ ] Train team on standards and tools
- [ ] Review and update standards quarterly

## Related Documentation

- **Testing Strategies**: [.kiro/steering/testing-strategies.md](./testing-strategies.md)
- **Security Standards**: [.kiro/steering/security-standards.md](./security-standards.md)
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)

## Tools and Resources

### Formatters

- **TypeScript/JavaScript**: Prettier
- **Python**: Black, autopep8
- **Rust**: rustfmt
- **Go**: gofmt
- **Kotlin**: ktlint
- **Java**: google-java-format

### Linters

- **TypeScript/JavaScript**: ESLint
- **Python**: Pylint, Flake8
- **Rust**: Clippy
- **Go**: golangci-lint
- **Kotlin**: ktlint
- **Java**: Checkstyle

### Type Checkers

- **TypeScript**: tsc with strict mode
- **Python**: mypy with strict mode
- **Rust**: rustc (built-in)
- **Go**: go vet
- **Kotlin**: kotlinc (built-in)

## Continuous Improvement

Code quality standards should be reviewed and updated:

- **Quarterly**: Review metrics and adjust targets
- **Annually**: Evaluate new tools and practices
- **As Needed**: Address emerging issues or patterns

## Questions and Clarification

For questions about code quality standards:

1. Check the relevant standard document
2. Review examples in the codebase
3. Ask during code review
4. Propose improvements through workspace discussions
