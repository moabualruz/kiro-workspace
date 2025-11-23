# Workspace Standards and Best Practices

This document defines the generic standards and best practices that apply across all projects in the workspace. These standards ensure consistency, quality, and maintainability across the entire organization.

## Table of Contents

1. [Code Quality Standards](#code-quality-standards)
2. [Naming Conventions](#naming-conventions)
3. [Testing Standards](#testing-standards)
4. [Documentation Standards](#documentation-standards)
5. [Security Standards](#security-standards)
6. [Architecture Standards](#architecture-standards)
7. [API Design Standards](#api-design-standards)
8. [Git and Version Control](#git-and-version-control)
9. [Project Structure](#project-structure)
10. [Observability and Monitoring](#observability-and-monitoring)

---

## Code Quality Standards

### Formatting and Linting

**Applies to**: All projects, all languages

- **Formatting**: Use language-specific formatters (Prettier, rustfmt, Black, gofmt, etc.)
- **Linting**: Enable linters for all languages (ESLint, Clippy, Pylint, etc.)
- **Type Checking**: Use strict type checking in all projects
- **Zero Warnings**: Aim for zero compiler and linter warnings in production code
- **CI/CD Enforcement**: All quality checks must pass in CI/CD pipelines before merging

**Reference**: [.kiro/steering/code-quality-standards.md](.kiro/steering/code-quality-standards.md)

### Code Review Requirements

**Applies to**: All projects

- All code must be reviewed before merging
- Reviewers must verify code quality standards compliance
- Address all review comments before merging
- Document review decisions for complex changes

### Dependency Management

**Applies to**: All projects

- Keep dependencies up-to-date and secure
- Minimize dependency count
- Document dependency choices
- Use lock files for reproducible builds
- Audit dependencies for vulnerabilities regularly

---

## Naming Conventions

### Universal Standards (All Languages)

**Applies to**: All projects, all languages

#### Database Columns
- **Standard**: `snake_case` (e.g., `user_name`, `is_active`, `created_at`)

#### Resource Files
- **Standard**: `kebab-case` or `one-word` (e.g., `user-profile.json`, `config.yaml`)

#### Constants
- **Standard**: `SCREAMING_SNAKE_CASE` (all languages)

#### Boolean Variables
- **Standard**: Prefix with `is_`, `has_`, `can_`, `should_`, `will_`

#### Collection Variables
- **Standard**: Use plural names

#### Acronyms
- **Standard**: Treat as words, not all-caps (e.g., `userId`, not `userID`)

#### Environment Variables
- **Standard**: `SCREAMING_SNAKE_CASE`

#### Git Branches
- **Standard**: `kebab-case` with prefix (e.g., `feature/user-auth`)

#### Git Commits
- **Standard**: Imperative mood, lowercase, no period

**Reference**: [.kiro/steering/naming-conventions.md](.kiro/steering/naming-conventions.md)

---

## Testing Standards

### Testing Pyramid

**Applies to**: All projects

- **Unit Tests (70%)**: Fast, isolated, no external dependencies
- **Integration Tests (20%)**: Real dependencies, moderate speed
- **E2E Tests (10%)**: Full system, slow, critical paths only

### Coverage Goals

**Applies to**: All projects

- **Unit Tests**: 80%+ coverage for business logic
- **Integration Tests**: 60%+ coverage for integration points
- **Overall**: Aim for 75%+ total coverage

### Test Organization

**Applies to**: All projects

- Co-locate unit tests with source code using `.test` or `.spec` suffix
- Place integration tests in dedicated `tests/` directory
- Use descriptive test names
- Follow Arrange-Act-Assert (AAA) pattern

### Property-Based Testing

**Applies to**: All projects with complex logic

- Use property-based testing frameworks
- Test universal properties across all inputs
- Configure tests to run minimum 100 iterations
- Tag each property test with requirement references

**Reference**: [.kiro/steering/testing-strategies.md](.kiro/steering/testing-strategies.md)

---

## Documentation Standards

### Code Documentation

**Applies to**: All projects

- **Public APIs**: 100% documented with clear descriptions
- **Parameters**: Document all parameters and return types
- **Examples**: Provide usage examples for complex functions
- **Maintenance**: Keep documentation up-to-date with code changes

### README Requirements

**Applies to**: All projects

Every project must have a `README.md` with:
- Project description and purpose
- Quick start guide
- Installation instructions
- Usage examples
- Contributing guidelines
- License information

### API Documentation

**Applies to**: All API projects

- Use OpenAPI/Swagger for REST APIs
- Use GraphQL schema for GraphQL APIs
- Include endpoint descriptions and examples
- Document error codes and status codes

### Changelog

**Applies to**: All projects

- Maintain `CHANGELOG.md` with all changes
- Use semantic versioning format
- Categorize changes (Added, Changed, Deprecated, Removed, Fixed)
- Include migration guides for breaking changes

---

## Security Standards

### Authentication and Authorization

**Applies to**: All projects with user access

- Implement multi-factor authentication (MFA) where applicable
- Use OAuth 2.0 / OpenID Connect for third-party integrations
- Implement role-based access control (RBAC)
- Never store passwords in plain text

### Data Protection

**Applies to**: All projects handling sensitive data

- Encrypt sensitive data at rest (AES-256)
- Encrypt all communications in transit (TLS 1.3)
- Use strong encryption algorithms
- Rotate encryption keys regularly
- Never commit secrets to version control

### Input Validation

**Applies to**: All projects

- Validate all input data
- Use allowlists, not denylists
- Sanitize output to prevent injection attacks
- Validate data types and length constraints

### Dependency Security

**Applies to**: All projects

- Run security audits regularly
- Update dependencies promptly for security vulnerabilities
- Review dependency licenses
- Minimize dependency count

**Reference**: [.kiro/steering/security-compliance.md](.kiro/steering/security-compliance.md)

---

## Architecture Standards

### Design Patterns

**Applies to**: All projects

- **Domain-Driven Design (DDD)**: For complex business domains
- **Hexagonal Architecture**: For clean architecture and testability
- **CQRS and Event-Driven**: For read/write separation and scalability
- **Offline-First**: For mobile and unreliable networks
- **Modular Monolith**: For starting projects

**Reference**: [.kiro/steering/architecture-patterns.md](.kiro/steering/architecture-patterns.md)

### Layered Architecture

**Applies to**: All projects

- **Domain Layer**: Business logic, entities, value objects
- **Application Layer**: Use cases, services, DTOs
- **Infrastructure Layer**: Repositories, external integrations
- **Interface Layer**: Controllers, API endpoints, CLI commands

### Module Organization

**Applies to**: All projects

- Clear separation of concerns
- Explicit public APIs through re-exports
- Avoid circular dependencies
- Use feature flags for optional functionality

---

## API Design Standards

### Versioning

**Applies to**: All APIs

- Choose ONE versioning strategy per API
- Support multiple versions during transition period
- Plan deprecation timeline upfront
- Document versioning strategy clearly

### Backward Compatibility

**Applies to**: All APIs

- Never remove or rename existing fields
- Add new fields with sensible defaults
- Support old field names during transition
- Document breaking changes clearly

### Deprecation Process

**Applies to**: All APIs

1. **Announce**: Communicate deprecation 6+ months in advance
2. **Support**: Continue supporting deprecated endpoints
3. **Migrate**: Provide migration guides and tools
4. **Sunset**: Remove after sufficient notice period

**Reference**: [.kiro/steering/api-design-standards.md](.kiro/steering/api-design-standards.md)

---

## Git and Version Control

### Commit Standards

**Applies to**: All projects

- **Message Format**: Imperative mood, lowercase, no period
- **Scope**: Keep commits focused on single logical change
- **Frequency**: Commit frequently with meaningful messages

### Branch Strategy

**Applies to**: All projects

- **Main Branch**: Production-ready code only
- **Develop Branch**: Integration branch for features
- **Feature Branches**: `feature/description` for new features
- **Bugfix Branches**: `bugfix/description` for bug fixes
- **Hotfix Branches**: `hotfix/description` for production fixes

### Pull Request Standards

**Applies to**: All projects

- All code changes must go through pull requests
- Require at least one code review before merging
- Require all CI/CD checks to pass
- Require branch to be up-to-date with main before merging

### Semantic Versioning

**Applies to**: All projects

- **Format**: `MAJOR.MINOR.PATCH`
- **MAJOR**: Breaking changes
- **MINOR**: Backward-compatible features
- **PATCH**: Backward-compatible bug fixes

---

## Project Structure

### Standard Directory Layout

**Applies to**: All projects

```
project-name/
├── src/                    # Source code
├── tests/                  # Integration and E2E tests
├── docs/                   # Documentation
├── config/                 # Configuration files
├── scripts/                # Build and utility scripts
├── .github/                # GitHub workflows
├── .kiro/                  # Kiro configuration
│   └── specs/             # Feature specifications
├── README.md              # Project overview
├── CHANGELOG.md           # Version history
├── LICENSE                # License file
└── .gitignore             # Git ignore rules
```

### Configuration Files

**Applies to**: All projects

- `.env.example`: Template for environment variables (no secrets)
- `.gitignore`: Exclude build artifacts, dependencies, secrets
- `.editorconfig`: Consistent editor settings

### Documentation Files

**Applies to**: All projects

- `README.md`: Project overview and quick start
- `CONTRIBUTING.md`: Contribution guidelines
- `CHANGELOG.md`: Version history and changes
- `docs/`: Detailed documentation

---

## Observability and Monitoring

### Logging

**Applies to**: All projects

- Use structured logging (JSON format)
- Include correlation IDs for request tracing
- Use appropriate log levels (DEBUG, INFO, WARN, ERROR)
- Never log sensitive data
- Aggregate logs centrally for analysis

### Metrics

**Applies to**: All projects

- Track key performance indicators (KPIs)
- Use consistent metric naming conventions
- Include relevant labels/tags for filtering
- Monitor business metrics and technical metrics

### Tracing

**Applies to**: All projects with distributed systems

- Implement distributed tracing
- Use correlation IDs across services
- Track request flow through system
- Monitor latency and error rates

### Health Checks

**Applies to**: All services

- Implement health check endpoints
- Check critical dependencies
- Return appropriate HTTP status codes

**Reference**: [.kiro/steering/observability.md](.kiro/steering/observability.md)

---

## Specification-Driven Development

### Workflow

**Applies to**: All complex features

1. **Discovery**: Research and understand problem space
2. **Requirements**: Define what needs to be built
3. **Design**: Plan how to build it
4. **Tasks**: Create implementation plan
5. **Implementation**: Execute tasks
6. **Testing**: Verify correctness properties

**Reference**: [.kiro/steering/specification-driven-development.md](.kiro/steering/specification-driven-development.md)

---

## Quick Reference Checklist

Use this checklist when starting a new project:

- [ ] Create project structure following standard layout
- [ ] Set up linting and formatting tools
- [ ] Enable strict type checking
- [ ] Configure CI/CD pipeline
- [ ] Set up testing framework
- [ ] Create README.md with project overview
- [ ] Create CONTRIBUTING.md with guidelines
- [ ] Set up code review process
- [ ] Configure security scanning
- [ ] Set up monitoring and logging
- [ ] Document API (if applicable)
- [ ] Create CHANGELOG.md
- [ ] Set up feature specifications (.kiro/specs/)

---

## Related Documentation

- **Workspace Rules**: [.kiro/steering/workspace-rules.md](.kiro/steering/workspace-rules.md)
- **Code Quality Standards**: [.kiro/steering/code-quality-standards.md](.kiro/steering/code-quality-standards.md)
- **Testing Strategies**: [.kiro/steering/testing-strategies.md](.kiro/steering/testing-strategies.md)
- **Security Compliance**: [.kiro/steering/security-compliance.md](.kiro/steering/security-compliance.md)
- **Architecture Patterns**: [.kiro/steering/architecture-patterns.md](.kiro/steering/architecture-patterns.md)
- **API Design Standards**: [.kiro/steering/api-design-standards.md](.kiro/steering/api-design-standards.md)
- **Specification-Driven Development**: [.kiro/steering/specification-driven-development.md](.kiro/steering/specification-driven-development.md)

---

## Version History

- **v1.0.0** (2024-11-23): Initial comprehensive standards documentation
