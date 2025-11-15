# New Project Setup Checklist

Use this checklist when initializing a new project to ensure all essential components are properly configured.

## 1. Technology Stack Selection

- [ ] Choose backend technology (Kotlin, PHP, Rust, Go, TypeScript, Python, Java)
- [ ] Choose backend framework (Spring Boot, Ktor, Symfony, Axum, Actix, Gin, Echo, Fiber, NestJS, FastAPI, Flask, Django, Quarkus, Micronaut)
- [ ] Choose frontend technology (if applicable): SvelteKit, Flutter, Rust GPUI
- [ ] Choose database (PostgreSQL, MySQL, MongoDB, SQLite)
- [ ] Determine if offline-first architecture is required
- [ ] Document technology decisions and rationale

## 2. Project Scaffolding

- [ ] Copy appropriate boilerplate from `/boilerplates/<technology>/`
- [ ] Place project in `/projects/<project-name>/` or `/projects/<product-name>/<app-name>/`
- [ ] Create `.kiro/specs/<project-name>/` directory structure
- [ ] Create `.kiro/specs/<project-name>/context/` for project-specific AI guidance
- [ ] Replace placeholder names with actual project name
- [ ] Update package/module names and identifiers
- [ ] Remove example code if not needed

## 3. Version Control

- [ ] Initialize git repository (`git init`)
- [ ] Create `.gitignore` file (use technology-specific template)
- [ ] Add `logs/` directory to `.gitignore`
- [ ] Create initial commit
- [ ] Set up remote repository (GitHub, GitLab, Bitbucket)
- [ ] Configure branch protection rules
- [ ] Set up default branch (main/master)
- [ ] Create development branch

## 4. Build Tools Configuration

- [ ] Configure build tool (Gradle, Maven, npm, pip, Cargo, Go modules)
- [ ] Set up dependency management
- [ ] Configure build scripts (build, test, lint, format)
- [ ] Set up environment-specific configurations (dev, staging, prod)
- [ ] Configure source and output directories
- [ ] Set up incremental builds (if applicable)
- [ ] Verify build succeeds locally

## 5. Local Development Environment

- [ ] Install required runtime/SDK versions
- [ ] Install dependencies (`npm install`, `pip install`, `cargo build`, etc.)
- [ ] Configure IDE/editor settings (`.vscode/settings.json`)
- [ ] Set up environment variables (`.env` file, never commit secrets)
- [ ] Create `.env.example` with placeholder values
- [ ] Configure local database connection
- [ ] Set up hot reload/watch mode
- [ ] Document setup steps in README

## 6. Linting and Formatting

- [ ] Install linter (ESLint, Pylint, Clippy, golint, etc.)
- [ ] Configure linter rules (`.eslintrc`, `pylint.rc`, etc.)
- [ ] Install formatter (Prettier, Black, rustfmt, gofmt, etc.)
- [ ] Configure formatter rules
- [ ] Set up pre-commit hooks for linting/formatting
- [ ] Add lint and format scripts to build tool
- [ ] Run linter and fix any issues
- [ ] Configure IDE to format on save

## 7. Testing Framework

- [ ] Install testing framework (Jest, Vitest, pytest, Cargo test, JUnit, etc.)
- [ ] Configure test runner
- [ ] Set up test directory structure (`tests/`, `__tests__/`, etc.)
- [ ] Create example unit test
- [ ] Create example integration test
- [ ] Configure test coverage reporting
- [ ] Set minimum coverage thresholds
- [ ] Add test scripts to build tool
- [ ] Verify tests run successfully

## 8. Database Setup

- [ ] Choose database technology
- [ ] Install database locally or configure Docker container
- [ ] Create database schema/migrations directory
- [ ] Set up ORM/database client (TypeORM, SQLAlchemy, Diesel, GORM, etc.)
- [ ] Create initial migration
- [ ] Configure connection pooling
- [ ] Set up database seeding for development
- [ ] Document database setup in README
- [ ] Test database connection

## 9. Offline-First Storage (If Applicable)

- [ ] Choose local storage technology (SQLite, IndexedDB, Drift)
- [ ] Implement local storage layer
- [ ] Create repository interfaces for offline access
- [ ] Set up sync queue for pending operations
- [ ] Implement network state detection
- [ ] Configure conflict resolution strategy
- [ ] Test offline functionality
- [ ] Document offline capabilities

## 10. Logging and Monitoring

- [ ] Set up structured logging library
- [ ] Configure log levels (debug, info, warn, error)
- [ ] Set up log rotation/retention
- [ ] Create `logs/` directory (add to `.gitignore`)
- [ ] Configure logging for different environments
- [ ] Add request/response logging (for APIs)
- [ ] Set up error tracking (Sentry, Rollbar, etc.)
- [ ] Configure performance monitoring (if needed)
- [ ] Test logging output

## 11. Security Configuration

- [ ] Set up authentication mechanism (JWT, OAuth2, session-based)
- [ ] Configure authorization/access control (RBAC, ABAC)
- [ ] Implement password hashing (bcrypt, Argon2)
- [ ] Set up CORS configuration (for APIs)
- [ ] Configure security headers (CSP, HSTS, X-Frame-Options)
- [ ] Implement rate limiting
- [ ] Set up input validation
- [ ] Configure secure session management
- [ ] Enable HTTPS for production
- [ ] Document security measures

## 12. API Documentation

- [ ] Choose API documentation tool (OpenAPI/Swagger, GraphQL Playground)
- [ ] Set up API documentation generation
- [ ] Document all endpoints with descriptions
- [ ] Add request/response examples
- [ ] Document authentication requirements
- [ ] Document error responses
- [ ] Set up interactive API explorer
- [ ] Keep documentation in sync with code

## 13. CI/CD Pipeline

- [ ] Choose CI/CD platform (GitHub Actions, GitLab CI, Jenkins)
- [ ] Create CI configuration file (`.github/workflows/`, `.gitlab-ci.yml`)
- [ ] Configure automated testing on push/PR
- [ ] Set up automated linting
- [ ] Configure build verification
- [ ] Set up deployment pipeline (if applicable)
- [ ] Configure environment-specific deployments
- [ ] Set up deployment secrets/credentials
- [ ] Test CI/CD pipeline

## 14. Docker Support (Optional)

- [ ] Create `Dockerfile`
- [ ] Create `docker-compose.yml` for local development
- [ ] Configure multi-stage builds for optimization
- [ ] Set up Docker networking
- [ ] Configure volume mounts for development
- [ ] Document Docker usage in README
- [ ] Test Docker build and run

## 15. Documentation

- [ ] Create comprehensive README.md with:
  - [ ] Project overview and purpose
  - [ ] Technology stack
  - [ ] Prerequisites
  - [ ] Installation instructions
  - [ ] Configuration guide
  - [ ] Running the application
  - [ ] Running tests
  - [ ] Project structure
  - [ ] Contributing guidelines
  - [ ] License information
- [ ] Create CONTRIBUTING.md (if open source)
- [ ] Create CHANGELOG.md
- [ ] Document architecture decisions
- [ ] Create API documentation
- [ ] Document deployment process

## 16. HIPAA Compliance (If Handling PHI)

- [ ] Complete HIPAA compliance checklist (`checklists/hipaa-compliance.md`)
- [ ] Implement encryption at rest (AES-256)
- [ ] Implement encryption in transit (TLS 1.2+)
- [ ] Set up audit logging with 6-year retention
- [ ] Implement access controls and authentication
- [ ] Configure automatic session timeout
- [ ] Set up breach notification procedures
- [ ] Document HIPAA safeguards
- [ ] Conduct risk assessment

## 17. Final Verification

- [ ] Run all tests and verify they pass
- [ ] Run linter and verify no errors
- [ ] Build project and verify success
- [ ] Start application and verify it runs
- [ ] Test all critical user flows
- [ ] Review all configuration files
- [ ] Verify all secrets are in environment variables (not committed)
- [ ] Review README for completeness
- [ ] Create initial release/tag
- [ ] Celebrate! 🎉

## Notes

- Adjust this checklist based on project-specific requirements
- Some items may not apply to all projects
- Add project-specific items as needed
- Keep this checklist updated as project setup evolves
