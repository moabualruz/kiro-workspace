# Quality Standards

**Purpose**: Comprehensive guidance for code quality, naming conventions, testing strategies, and test failure handling. For detailed implementation guides, see [best-practices/code-quality/](../../best-practices/code-quality/).

---

## Core Principles

1. **Consistent Quality**: All code in the workspace must meet consistent quality standards for formatting, linting, type safety, and documentation.
2. **Language-First Naming**: Follow language-specific conventions first. Workspace preferences apply only where language conventions don't specify a standard.
3. **Comprehensive Testing**: Use a testing pyramid approach with unit tests (70%), integration tests (20%), and E2E tests (10%).
4. **Assertion Failures Fixed**: Assertion failures must always be fixed. Structural errors can be temporarily quarantined with automatic expiration and escalation.
5. **Continuous Improvement**: Quality standards should be reviewed and updated quarterly to reflect emerging patterns and best practices.

---

## Quick Reference

| Aspect | Standard | Link |
|--------|----------|------|
| **Code Formatting** | Language-specific formatters (prettier, rustfmt, black, gofmt) | [best-practices/code-quality/formatting-standard.md](../../best-practices/code-quality/formatting-standard.md) |
| **Linting** | Enable linters for all languages; treat warnings as errors in CI/CD | [best-practices/code-quality/linting-standard.md](../../best-practices/code-quality/linting-standard.md) |
| **Type Checking** | Strict type checking in all projects; avoid `any` types | [best-practices/code-quality/type-checking-standard.md](../../best-practices/code-quality/type-checking-standard.md) |
| **Documentation** | 100% of public APIs documented with examples | [best-practices/code-quality/documentation-standard.md](../../best-practices/code-quality/documentation-standard.md) |
| **Code Review** | All code reviewed before merging; verify quality standards compliance | [best-practices/code-quality/code-review-standard.md](../../best-practices/code-quality/code-review-standard.md) |
| **Naming Conventions** | Follow language-specific conventions; workspace standards for database/files | [style-guides/naming-conventions.md](../../style-guides/file-naming.md) |
| **Testing Strategy** | Unit (80%+), Integration (60%+), E2E (critical paths) | [best-practices/testing/testing-strategy.md](../../best-practices/testing/testing-strategy.md) |
| **Test Failure Handling** | Fix assertion failures; quarantine structural errors with expiration | [.kiro/test-quarantine-registry.yaml](.kiro/test-quarantine-registry.yaml) |

---

## Code Quality Standards

### 1. Code Formatting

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

---

## Naming Conventions

### Language-Specific Standards

Follow language-specific conventions first. Workspace preferences apply only where language conventions don't specify a standard.

**Quick Reference by Language**:

| Language | Variables | Functions | Classes | Constants | Files |
|----------|-----------|-----------|---------|-----------|-------|
| **TypeScript** | `camelCase` | `camelCase` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `kebab-case` |
| **Python** | `snake_case` | `snake_case` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `snake_case` |
| **Rust** | `snake_case` | `snake_case` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `snake_case` |
| **Go** | `camelCase` | `PascalCase*` | `PascalCase` | `PascalCase` | `snake_case` |
| **Kotlin** | `camelCase` | `camelCase` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `PascalCase` |
| **Java** | `camelCase` | `camelCase` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `PascalCase` |
| **PHP** | `$camelCase` | `snake_case` | `PascalCase` | `SCREAMING_SNAKE_CASE` | `PascalCase` |
| **Dart** | `camelCase` | `camelCase` | `PascalCase` | `camelCase` | `snake_case` |

*Go uses `PascalCase` for exported (public) functions and `camelCase` for unexported (private) functions.

### Workspace-Level Conventions (Fully Compatible)

These standards apply universally across all languages without breaking language conventions:

**Database Columns**: `snake_case` (e.g., `user_name`, `is_active`, `created_at`)

**Resource Files**: `kebab-case` or `one-word` (e.g., `app-config.yaml`, `user-profile.json`)

**Constants**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_RETRIES`, `API_TIMEOUT`, `DEFAULT_PORT`)

**Boolean Variables**: Prefix with `is`, `has`, `can`, `should`, `will` (language-specific casing)

**Collection Variables**: Use plural names (language-specific casing)

**API Endpoints**: `kebab-case` in URLs (e.g., `/api/v1/user-profiles`)

**Environment Variables**: `SCREAMING_SNAKE_CASE` (e.g., `DATABASE_URL`, `JWT_SECRET`)

**Git Branches**: `kebab-case` with prefix (e.g., `feature/user-auth`, `bugfix/login-redirect`)

**Git Commits**: Imperative mood, lowercase, no period (e.g., `add user authentication`)

**Project Names**: `kebab-case` (e.g., `user-management-service`, `api-gateway`)

**Feature Flags**: `SCREAMING_SNAKE_CASE` with feature prefix (e.g., `FEATURE_NEW_DASHBOARD`)

**Metrics**: `snake_case` with underscore separators (e.g., `http_requests_total`, `cache_hit_ratio`)

**Log Fields**: `snake_case` (e.g., `user_id`, `request_id`, `response_time_ms`)

---

## Testing Strategies

### Testing Pyramid

**Unit Tests (70%)**:

- Fast execution (< 100ms per test)
- No external dependencies
- High code coverage (80%+)
- Test single responsibility
- When to write: Business logic, domain models, utility functions, validation logic, calculations

**Integration Tests (20%)**:

- Moderate execution time (< 5s per test)
- Real dependencies (database, message queue)
- Test integration points
- Verify contracts
- When to write: Repository implementations, API endpoints, message handlers, external service integrations

**End-to-End Tests (10%)**:

- Slow execution (10s+ per test)
- Full system deployment
- User perspective
- Critical paths only
- When to write: Critical user journeys, payment flows, authentication flows, data migration paths

### Test Organization

**Directory Structure**:

```
projects/my-api/
├── src/
│   ├── domain/
│   │   ├── entities/
│   │   │   ├── user.entity.ts
│   │   │   └── user.entity.spec.ts      # Unit tests
│   │   └── services/
│   │       ├── user.service.ts
│   │       └── user.service.spec.ts
│   └── infrastructure/
│       ├── repositories/
│       │   ├── user.repository.ts
│       │   └── user.repository.integration.spec.ts  # Integration tests
│       └── api/
│           ├── user.controller.ts
│           └── user.controller.integration.spec.ts
└── tests/
    ├── e2e/
    │   └── user-registration.e2e.spec.ts  # E2E tests
    ├── fixtures/
    │   └── user.fixtures.ts
    └── helpers/
        └── test-database.ts
```

**Naming Conventions**:

- Unit Tests: `*.spec.ts`, `*_test.go`, `*_test.py`
- Integration Tests: `*.integration.spec.ts`, `*_integration_test.go`
- E2E Tests: `*.e2e.spec.ts`, `*_e2e_test.go`
- Fixtures: `*.fixtures.ts`, `*_fixtures.py`
- Helpers: `test-*.ts`, `test_*.py`

### Test Coverage Goals

- **Unit Tests**: 80%+ coverage for business logic
- **Integration Tests**: 60%+ coverage for integration points
- **Overall**: Aim for 75%+ total coverage

### Common Testing Patterns

**Arrange-Act-Assert (AAA)**:

```typescript
test('should create user with valid data', async () => {
  // Arrange
  const userData = { name: 'John', email: 'john@example.com' };
  
  // Act
  const user = await createUser(userData);
  
  // Assert
  expect(user).toHaveProperty('id');
  expect(user.name).toBe('John');
});
```

**Given-When-Then (BDD)**:

```typescript
describe('User Registration', () => {
  describe('Given valid user data', () => {
    describe('When creating a user', () => {
      it('Then should return created user with ID', async () => {
        const user = await createUser({ name: 'John' });
        expect(user).toHaveProperty('id');
      });
    });
  });
});
```

### Mocking Guidelines

**When to Mock**:

- ✅ External APIs
- ✅ Third-party services
- ✅ Time-dependent operations
- ✅ Random number generation
- ✅ File system operations

**When NOT to Mock**:

- ❌ Domain logic (test the real thing)
- ❌ Database (use test database)
- ❌ Simple utilities
- ❌ Framework code

---

## Test Failure Handling Policy

### Core Principle

**Assertion failures must always be fixed. Structural errors can be temporarily quarantined with automatic expiration and escalation.**

### Definitions

**Assertion Failure**: Test logic executes but assertion condition is not met (e.g., expected "John" but got "Jane")

**Structural Error**: Infrastructure/environment issue prevents test from executing properly (e.g., changed API signature, missing mock, external service unavailable)

### Quarantine Process

1. **Identify Error Type**: Is it an assertion failure or structural error?
2. **Attempt Automated Fixes**: Try up to 3 meaningful fixes for structural errors
3. **Quarantine the Test**: If still failing, add to quarantine registry with metadata
4. **Track in Registry**: Record reason, attempts, expiration date, and responsible module
5. **Automatic Expiration**: When expiration date reached, retry the test
6. **Escalation**: If test exceeds max cycles (default: 3), require manual intervention

### Quarantine Configuration

**File**: `.kiro/config/test-quarantine.toml`

```toml
[quarantine]
attempt_threshold = 3                    # Max fix attempts before quarantine
expiration_duration_days = 7             # Days before quarantine expires
max_cycles_before_escalation = 3         # Max quarantine cycles
registry_path = ".kiro/test-quarantine-registry.yaml"
auto_skip_in_default_runs = true         # Skip quarantined tests by default
include_in_full_runs = true              # Include in nightly/release runs
```

### Test Run Behavior

**Default Test Run** (e.g., `npm test`, `cargo test`):

- Execute all tests EXCEPT those in quarantine registry
- Provide clear output about skipped tests
- Don't modify test files to disable tests

**Full Test Run** (nightly, pre-release):

- Execute ALL tests including quarantined ones
- Provide visibility into quarantined test status
- Detect regressions or fixes in quarantined tests

**CI/CD Integration**:

- Use default test run for pull requests
- Use full test run for main branch or release branches
- Report quarantine status in build logs
- Fail if max_cycles_reached tests are encountered

### Best Practices

**Do**:

- ✅ Fix assertion failures immediately
- ✅ Attempt meaningful fixes for structural errors
- ✅ Document the reason for quarantine clearly
- ✅ Assign ownership to responsible module/team
- ✅ Review quarantine registry regularly
- ✅ Escalate tests that exceed max cycles
- ✅ Use full test runs to detect regressions

**Don't**:

- ❌ Quarantine assertion failures
- ❌ Modify test files to disable tests
- ❌ Delete tests automatically
- ❌ Ignore max_cycles_reached escalations
- ❌ Leave tests quarantined indefinitely
- ❌ Skip the attempt phase for structural errors

---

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

---

## Implementation Checklist

- [ ] Configure formatters for all languages
- [ ] Enable linters with strict rules
- [ ] Enable type checking with strict mode
- [ ] Add documentation requirements to code review
- [ ] Set up CI/CD validation for all standards
- [ ] Train team on standards and tools
- [ ] Review and update standards quarterly
- [ ] Set up test quarantine registry
- [ ] Configure test failure handling
- [ ] Document naming conventions for all projects

---

## See Also

- **Code Quality Best Practices**: [best-practices/code-quality/](../../best-practices/code-quality/)
- **Testing Best Practices**: [best-practices/testing/](../../best-practices/testing/)
- **Language Style Guides**: [style-guides/](../../style-guides/)
- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md)
- **Security Standards**: [.kiro/steering/security-compliance.md](./security-compliance.md)
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md)

---

**For detailed guidance, examples, implementation details, and best practices, see the comprehensive guides linked above.**
