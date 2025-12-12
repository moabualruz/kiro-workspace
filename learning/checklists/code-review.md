# Code Review Checklist

Use this checklist when reviewing code to ensure quality, maintainability, security, and architectural compliance.

## 1. Hexagonal Architecture Compliance

- [ ] Domain logic is in the domain layer (entities, value objects, domain services)
- [ ] Application logic is in the application layer (use cases, commands, queries)
- [ ] Infrastructure concerns are in the infrastructure layer (database, external APIs)
- [ ] Interface/adapter code is in the interfaces layer (controllers, CLI, event listeners)
- [ ] Dependencies point inward (infrastructure → application → domain)
- [ ] No domain layer dependencies on outer layers
- [ ] Ports (interfaces) are defined in domain/application layers
- [ ] Adapters implement ports in infrastructure/interfaces layers
- [ ] No business logic leaking into adapters

## 2. Domain Layer Review

- [ ] Entities have clear identity and lifecycle
- [ ] Value objects are immutable
- [ ] Value objects validate in constructor
- [ ] Domain logic is in entities/value objects (not services)
- [ ] Domain services only for operations spanning multiple entities
- [ ] Domain events are emitted for significant state changes
- [ ] No infrastructure dependencies in domain layer
- [ ] Aggregates enforce invariants
- [ ] Aggregate boundaries are clear and appropriate
- [ ] Repository interfaces are defined (not implementations)

## 3. Application Layer Review

- [ ] Use cases have single responsibility
- [ ] Use cases orchestrate domain logic (not implement it)
- [ ] Commands represent write operations
- [ ] Queries represent read operations (CQRS)
- [ ] DTOs are used for input/output (not domain entities)
- [ ] Transaction boundaries are clear
- [ ] Error handling is appropriate
- [ ] No business logic in use cases (delegated to domain)
- [ ] Dependencies are injected (not instantiated)

## 4. Infrastructure Layer Review

- [ ] Repository implementations map between domain and persistence
- [ ] Database queries are optimized (no N+1 problems)
- [ ] External API clients handle errors gracefully
- [ ] Retry logic is implemented where appropriate
- [ ] Circuit breakers are used for external services
- [ ] Configuration is externalized (not hardcoded)
- [ ] Secrets are not committed to version control
- [ ] Connection pooling is configured properly
- [ ] Transactions are handled correctly

## 5. Interface Layer Review

- [ ] Controllers are thin (delegate to use cases)
- [ ] No business logic in controllers
- [ ] Request validation is performed
- [ ] Response mapping is clean
- [ ] HTTP status codes are appropriate
- [ ] Error responses are consistent
- [ ] API documentation is up to date
- [ ] Authentication/authorization is enforced
- [ ] CORS is configured properly (if applicable)

## 6. Dependency Injection

- [ ] Dependencies are injected via constructor
- [ ] No service locator pattern (anti-pattern)
- [ ] Dependencies are interfaces (not concrete classes)
- [ ] Dependency lifetimes are appropriate (singleton, scoped, transient)
- [ ] Circular dependencies are avoided
- [ ] DI container is configured correctly
- [ ] Dependencies are testable (mockable)

## 7. Test Coverage

- [ ] Unit tests exist for domain logic
- [ ] Unit tests exist for use cases
- [ ] Integration tests exist for repositories
- [ ] Integration tests exist for API endpoints
- [ ] Tests are independent (no shared state)
- [ ] Tests are deterministic (no flaky tests)
- [ ] Test names are descriptive
- [ ] Tests follow AAA pattern (Arrange, Act, Assert)
- [ ] Edge cases are tested
- [ ] Error scenarios are tested
- [ ] Test coverage meets minimum threshold
- [ ] Tests are fast and focused

## 8. Error Handling

- [ ] Errors are caught and handled appropriately
- [ ] Custom exceptions are used for domain errors
- [ ] Error messages are clear and actionable
- [ ] Sensitive information is not exposed in errors
- [ ] Errors are logged with appropriate context
- [ ] Stack traces are logged for debugging
- [ ] User-facing errors are user-friendly
- [ ] Error handling is consistent across codebase
- [ ] Retry logic is implemented where appropriate
- [ ] Fallback mechanisms exist for critical operations

## 9. Logging

- [ ] Logging is structured (JSON format preferred)
- [ ] Log levels are appropriate (debug, info, warn, error)
- [ ] Sensitive data is not logged (passwords, tokens, PII)
- [ ] Request/response logging includes correlation IDs
- [ ] Performance metrics are logged
- [ ] Errors are logged with full context
- [ ] Logging is consistent across codebase
- [ ] Log verbosity is configurable per environment

## 10. Documentation

- [ ] Code is self-documenting (clear names, simple logic)
- [ ] Complex logic has explanatory comments
- [ ] Public APIs have documentation comments
- [ ] README is up to date
- [ ] Architecture decisions are documented
- [ ] API documentation is current
- [ ] Configuration options are documented
- [ ] Deployment process is documented

## 11. Security Vulnerabilities

- [ ] No SQL injection vulnerabilities
- [ ] No XSS vulnerabilities
- [ ] No CSRF vulnerabilities
- [ ] Input validation is performed
- [ ] Output encoding is performed
- [ ] Authentication is required for protected endpoints
- [ ] Authorization checks are in place
- [ ] Passwords are hashed (bcrypt, Argon2)
- [ ] Tokens are stored securely
- [ ] Secrets are not hardcoded
- [ ] Dependencies are up to date (no known vulnerabilities)
- [ ] Security headers are set (CSP, HSTS, etc.)
- [ ] Rate limiting is implemented
- [ ] HTTPS is enforced in production

## 12. Performance Considerations

- [ ] Database queries are optimized
- [ ] Indexes are used appropriately
- [ ] N+1 query problems are avoided
- [ ] Caching is used where appropriate
- [ ] Lazy loading is used for large datasets
- [ ] Pagination is implemented for lists
- [ ] Background jobs are used for long-running tasks
- [ ] Resource pooling is configured
- [ ] Memory leaks are avoided
- [ ] Algorithms are efficient (time/space complexity)

## 13. Offline-First Requirements (If Applicable)

- [ ] Local storage is implemented correctly
- [ ] Sync engine is working properly
- [ ] Operation queue handles offline operations
- [ ] Network state detection is implemented
- [ ] Conflict resolution is handled
- [ ] Optimistic UI updates are implemented
- [ ] Sync status is visible to users
- [ ] Offline functionality is tested
- [ ] Data consistency is maintained
- [ ] Performance is acceptable offline

## 14. Code Style Consistency

- [ ] Code follows project style guide
- [ ] Naming conventions are consistent
- [ ] Formatting is consistent (use formatter)
- [ ] Linter rules are followed (no warnings)
- [ ] Imports are organized
- [ ] Dead code is removed
- [ ] TODOs are tracked or removed
- [ ] Magic numbers are replaced with constants
- [ ] Code is DRY (Don't Repeat Yourself)
- [ ] Functions/methods are appropriately sized

## 15. HIPAA Compliance (If Handling PHI)

- [ ] PHI is encrypted at rest (AES-256)
- [ ] PHI is encrypted in transit (TLS 1.2+)
- [ ] Access to PHI is logged (audit trail)
- [ ] Authentication is required for PHI access
- [ ] Authorization checks are in place
- [ ] Automatic session timeout is implemented
- [ ] Minimum necessary standard is enforced
- [ ] PHI is not logged or exposed in errors
- [ ] Audit logs are tamper-proof
- [ ] Audit logs have 6-year retention
- [ ] Breach detection mechanisms are in place
- [ ] Business Associate Agreements are in place

## 16. Code Quality

- [ ] Code is readable and understandable
- [ ] Functions/methods have single responsibility
- [ ] Classes have single responsibility
- [ ] Abstractions are appropriate (not over-engineered)
- [ ] Code is maintainable
- [ ] Code is testable
- [ ] Coupling is low
- [ ] Cohesion is high
- [ ] SOLID principles are followed
- [ ] Design patterns are used appropriately (not overused)

## 17. API Design (If Applicable)

- [ ] RESTful conventions are followed
- [ ] HTTP methods are used correctly (GET, POST, PUT, DELETE)
- [ ] Status codes are appropriate
- [ ] Request/response formats are consistent
- [ ] Versioning strategy is in place
- [ ] Pagination is implemented for collections
- [ ] Filtering and sorting are supported
- [ ] Rate limiting is implemented
- [ ] API documentation is complete
- [ ] Backward compatibility is maintained

## 18. Database Changes

- [ ] Migrations are reversible
- [ ] Migrations are tested
- [ ] Indexes are added for query performance
- [ ] Foreign keys maintain referential integrity
- [ ] Default values are appropriate
- [ ] Null constraints are appropriate
- [ ] Data types are appropriate
- [ ] Migration naming is clear
- [ ] No data loss in migrations

## 19. Configuration and Environment

- [ ] Configuration is externalized
- [ ] Environment variables are used for secrets
- [ ] Default values are sensible
- [ ] Configuration is validated on startup
- [ ] Different configs for different environments
- [ ] No hardcoded URLs or credentials
- [ ] Feature flags are used appropriately

## 20. Git and Version Control

- [ ] Commit messages are clear and descriptive
- [ ] Commits are atomic (single logical change)
- [ ] No merge conflicts
- [ ] No commented-out code
- [ ] No debug code or console.logs
- [ ] Branch naming follows conventions
- [ ] PR description is clear and complete
- [ ] Related issues are linked

## Review Process

### Before Submitting PR

- [ ] Run all tests locally
- [ ] Run linter and fix issues
- [ ] Review your own code first
- [ ] Update documentation
- [ ] Add/update tests for changes
- [ ] Verify no secrets are committed

### During Review

- [ ] Understand the context and requirements
- [ ] Review code thoroughly (don't rush)
- [ ] Test the changes locally if needed
- [ ] Provide constructive feedback
- [ ] Ask questions if unclear
- [ ] Approve only if all concerns are addressed

### After Review

- [ ] Address all feedback
- [ ] Re-request review if significant changes
- [ ] Merge only after approval
- [ ] Delete feature branch after merge
- [ ] Verify deployment (if applicable)

## Notes

- Not all items apply to every PR
- Use judgment - focus on what matters
- Be constructive and respectful in feedback
- Prioritize critical issues (security, bugs) over style
- Automate what can be automated (linting, formatting)
- Keep reviews timely (within 24 hours)
