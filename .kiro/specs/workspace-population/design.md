# Workspace Population - Design Document

## Overview

This design outlines the structure and content for populating a multi-technology workspace with comprehensive resources. The workspace will support 7 backend technologies, 3 frontend technologies, and enforce offline-first architecture with hexagonal/clean architecture patterns across all projects.

The design follows a modular approach where each folder serves a specific purpose, and resources are organized by concern rather than technology where appropriate. This allows developers to find relevant information quickly regardless of which technology stack they're using.

## Architecture

### Workspace Structure

```
workspace/
├── projects/                    # All project code (isolated by default)
│   ├── <project-name>/         # Individual projects go here
│   └── <product-name>/         # Grouped products (when sharing is needed)
│       ├── mobile-app/
│       ├── web-app/
│       └── backend-service/
├── shared/                      # Shared resources (opt-in only, explicit instruction required)
│   └── <product-name>/         # Shared logic/schemas per product
├── best-practices/              # Universal architectural patterns
│   ├── architecture/
│   ├── testing/
│   ├── security/
│   └── performance/
├── boilerplates/                # Technology-specific scaffolding (flat structure)
│   ├── kotlin-spring-boot/
│   ├── kotlin-ktor/
│   ├── php-symfony/
│   ├── rust-axum/
│   ├── rust-actix/
│   ├── go-gin/
│   ├── go-echo/
│   ├── go-fiber/
│   ├── typescript-nestjs/
│   ├── python-fastapi/
│   ├── python-flask/
│   ├── python-django/
│   ├── java-spring-boot/
│   ├── java-quarkus/
│   ├── java-micronaut/
│   ├── sveltekit-typescript/
│   ├── flutter-dart/
│   └── rust-gpui/
├── templates/                   # Reusable code patterns
│   ├── domain/
│   ├── application/
│   ├── infrastructure/
│   └── interfaces/
├── style-guides/                # Language-specific conventions
│   ├── kotlin.md
│   ├── php.md
│   ├── rust.md
│   ├── go.md
│   ├── typescript.md
│   ├── python.md
│   ├── java.md
│   ├── dart.md
│   └── sveltekit.md
├── knowledge-base/              # Technical references
│   ├── architecture/
│   ├── patterns/
│   ├── offline-first/
│   └── troubleshooting/
├── checklists/                  # Workflow checklists
├── automation/                  # Scripts and tools
├── operations/                  # Deployment and maintenance
├── .kiro/                       # Kiro configuration
│   ├── steering/               # AI assistant guidance
│   ├── specs/                  # Feature specifications
│   │   ├── <project-name>/    # Per-project specs
│   │   │   ├── context/       # Project-specific AI context
│   │   │   ├── requirements.md
│   │   │   ├── design.md
│   │   │   └── tasks.md
│   │   └── workspace-population/  # This spec
│   ├── hooks/                  # Agent hooks
│   └── settings/               # Workspace-level MCP config (optional)
└── .vscode/                     # VS Code workspace settings
```

### Design Principles

1. **Separation by Concern**: Best practices organized by architectural concern (architecture, testing, security) rather than technology
2. **Technology-Specific Boilerplates**: Each technology gets its own complete project scaffold in a flat structure
3. **Reusable Templates**: Code templates provided in multiple language variants
4. **Progressive Disclosure**: Start with high-level patterns, drill down to specifics
5. **Cross-Reference**: Documents reference each other to build comprehensive understanding
6. **Project Isolation**: All resources support per-project usage without assuming cross-project relationships
7. **Opt-In Sharing**: Shared resources only used when explicitly instructed
8. **Flat Boilerplate Structure**: All boilerplates at same level (no backend/frontend subfolders) for easier discovery

### Workspace Rules Integration

This design aligns with the workspace rules defined in `.kiro/steering/workspace-rules.md`:

- **Projects Folder**: All actual project code goes in `projects/`, isolated by default
- **Shared Folder**: Only used when explicitly instructed (e.g., "these projects share schemas")
- **Boilerplates**: Available globally but applied per-project without mixing contexts
- **Best Practices**: Universal guidelines applied project-by-project
- **Specs**: Each project gets `.kiro/specs/<project-name>/` with requirements, design, tasks
- **Context Files**: Project-specific AI context in `.kiro/specs/<project-name>/context/`
- **No Assumptions**: Never assume cross-project relationships unless explicitly stated

## Components and Interfaces

### 1. Best Practices Module

#### Architecture Best Practices

**File**: `best-practices/architecture/hexagonal-architecture.md`

Content structure:

- Core concepts and principles
- Layer responsibilities (Domain, Application, Infrastructure, Interfaces)
- Dependency rules and inversion of control
- Port and adapter patterns
- Integration with DDD tactical patterns
- Examples in pseudo-code
- Common pitfalls and solutions

**File**: `best-practices/architecture/offline-first.md`

Content structure:

- Offline-first principles
- Local storage strategies (SQLite, IndexedDB, Protocol Buffers)
- Sync patterns (pull-based, push-based, bidirectional)
- Conflict resolution strategies (Last Write Wins, CRDTs, custom resolvers)
- Queue management for pending operations
- Network state detection and handling
- Examples across platforms

**File**: `best-practices/architecture/ddd-tactical-patterns.md`

Content structure:

- Entities and value objects
- Aggregates and aggregate roots
- Domain services
- Repositories
- Domain events
- Factories
- Specifications
- Examples in multiple languages

**File**: `best-practices/architecture/cqrs-event-driven.md`

Content structure:

- CQRS-lite pattern (simplified CQRS)
- Command and query separation
- Event sourcing basics
- Domain events vs integration events
- Event bus patterns
- Saga patterns for distributed transactions
- Examples in multiple languages

#### Testing Best Practices

**File**: `best-practices/testing/testing-strategy.md`

Content structure:

- Test pyramid (unit, integration, e2e)
- TDD workflow
- Test doubles (mocks, stubs, fakes)
- Testing hexagonal architecture (testing through ports)
- Contract testing for APIs
- Snapshot testing for UI
- Golden tests
- Performance testing
- Security testing

**File**: `best-practices/testing/offline-first-testing.md`

Content structure:

- Testing sync mechanisms
- Simulating network conditions
- Testing conflict resolution
- Testing queue management
- Integration testing with local storage
- End-to-end offline scenarios

#### Security Best Practices

**File**: `best-practices/security/authentication-authorization.md`

Content structure:

- JWT best practices
- OAuth2/OIDC patterns
- Session management
- RBAC and ABAC patterns
- Secure token storage (offline-first considerations)
- API security

**File**: `best-practices/security/data-protection.md`

Content structure:

- Encryption at rest
- Encryption in transit
- Secure local storage
- PII handling
- GDPR compliance patterns
- HIPAA compliance patterns (PHI protection, technical safeguards, audit logging, access controls, breach notification)
- Secure key management

#### Performance Best Practices

**File**: `best-practices/performance/optimization.md`

Content structure:

- Database query optimization
- Caching strategies
- Lazy loading patterns
- Pagination and infinite scroll
- Background processing
- Resource pooling
- Memory management

### 2. Boilerplates Module

Each boilerplate follows a consistent structure adapted to the technology:

#### Backend Boilerplate Structure (Hexagonal Architecture)

Each backend boilerplate in `boilerplates/<technology-name>/` follows this structure:

```
boilerplates/<technology-name>/
├── README.md                    # Setup and usage instructions
├── src/
│   ├── domain/                  # Core business logic
│   │   ├── entities/
│   │   ├── value-objects/
│   │   ├── repositories/        # Repository interfaces (ports)
│   │   ├── services/            # Domain services
│   │   └── events/              # Domain events
│   ├── application/             # Use cases and orchestration
│   │   ├── use-cases/
│   │   ├── commands/
│   │   ├── queries/
│   │   ├── handlers/
│   │   └── ports/               # Application ports
│   ├── infrastructure/          # External concerns
│   │   ├── persistence/         # Database implementations
│   │   ├── messaging/           # Event bus implementations
│   │   ├── external-services/   # Third-party API clients
│   │   └── config/              # Configuration
│   └── interfaces/              # Entry points
│       ├── http/                # REST/GraphQL controllers
│       ├── cli/                 # Command-line interfaces
│       └── events/              # Event listeners
├── tests/
│   ├── unit/
│   ├── integration/
│   └── e2e/
└── <config-files>               # Technology-specific configs
```

#### Frontend Boilerplate Structure (Offline-First)

Each frontend boilerplate in `boilerplates/<technology-name>/` follows this structure:

```
boilerplates/<technology-name>/
├── README.md
├── src/
│   ├── domain/                  # Business logic
│   │   ├── entities/
│   │   ├── value-objects/
│   │   └── services/
│   ├── application/             # Use cases
│   │   ├── use-cases/
│   │   └── state/               # State management
│   ├── infrastructure/          # External concerns
│   │   ├── storage/             # Local storage (SQLite, IndexedDB)
│   │   ├── sync/                # Sync engine
│   │   ├── api/                 # API clients
│   │   └── queue/               # Operation queue
│   ├── presentation/            # UI layer
│   │   ├── components/
│   │   ├── pages/
│   │   ├── layouts/
│   │   └── styles/
│   └── shared/                  # Shared utilities
├── tests/
└── <config-files>
```

#### Specific Technology Boilerplates

All boilerplates are located directly in `boilerplates/<technology-name>/` (flat structure, no backend/frontend subfolders):

**Kotlin Spring Boot** (`boilerplates/kotlin-spring-boot/`)

- Spring Boot 3.x with Kotlin
- Gradle build configuration
- Spring Data JPA for persistence
- Spring Web for REST APIs
- Example entity, repository, use case, controller
- Application properties configuration
- Docker support

**Kotlin Ktor** (`boilerplates/kotlin-ktor/`)

- Ktor framework with Kotlin
- Exposed ORM for persistence
- Dependency injection with Koin
- Hexagonal architecture structure
- Example entity, repository, use case, route
- Docker support

**TypeScript NestJS** (`boilerplates/typescript-nestjs/`)

- NestJS framework
- TypeORM or Prisma for persistence
- Dependency injection setup
- Module structure following hexagonal architecture
- Example CQRS implementation
- Jest testing setup
- Docker support

**SvelteKit TypeScript** (`boilerplates/sveltekit-typescript/`)

- SvelteKit with TypeScript
- IndexedDB for local storage (using Dexie.js)
- Service worker for offline support
- Sync engine implementation
- State management with Svelte stores
- Example components and routes
- Vitest testing setup

**Flutter Dart** (`boilerplates/flutter-dart/`)

- Flutter project structure
- Drift (SQLite) for local storage
- Offline-first repository pattern
- Sync engine with conflict resolution
- Riverpod for state management
- Example screens and widgets
- Flutter test setup

**Rust GPUI** (`boilerplates/rust-gpui/`)

- GPUI framework setup
- Local storage with SQLite (rusqlite)
- Offline-first architecture
- GPU-accelerated rendering patterns
- Example views and components
- Rust testing setup

**Note**: Similar structures apply to all other backend technologies (PHP Symfony, Rust Axum/Actix, Go Gin/Echo/Fiber, Python FastAPI/Flask/Django, Java Spring Boot/Quarkus/Micronaut). Each gets its own flat directory in `boilerplates/`.

### 3. Templates Module

Templates are organized by architectural layer and provided in multiple language variants.

#### Domain Templates

**Entity Template** (`templates/domain/entity/`)

Variants:

- `entity.kt` (Kotlin)
- `entity.php` (PHP)
- `entity.rs` (Rust)
- `entity.go` (Go)
- `entity.ts` (TypeScript)
- `entity.py` (Python)
- `entity.java` (Java)

Structure:

```
Entity with:
- Unique identifier
- Value objects as properties
- Business logic methods
- Domain event emission
- Validation rules
- Equality comparison
```

**Value Object Template** (`templates/domain/value-object/`)

Structure:

```
Value Object with:
- Immutability
- Validation in constructor
- Equality by value
- No identity
```

**Repository Interface Template** (`templates/domain/repositories/`)

Structure:

```
Repository interface with:
- CRUD operations
- Query methods
- Specification pattern support
```

#### Application Templates

**Use Case Template** (`templates/application/use-case/`)

Structure:

```
Use Case with:
- Input DTO
- Output DTO
- Execute method
- Repository dependencies
- Domain service dependencies
- Transaction management
- Error handling
```

**Command/Query Template** (`templates/application/cqrs/`)

Structure:

```
Command:
- Command object (immutable)
- Command handler
- Validation
- Domain event emission

Query:
- Query object
- Query handler
- DTO mapping
```

#### Infrastructure Templates

**Repository Implementation Template** (`templates/infrastructure/repository/`)

Structure:

```
Repository implementation with:
- ORM/database client usage
- Entity mapping
- Query implementation
- Transaction handling
- Error handling
```

**API Client Template** (`templates/infrastructure/api-client/`)

Structure:

```
API Client with:
- HTTP client configuration
- Request/response mapping
- Error handling
- Retry logic
- Circuit breaker pattern
```

#### Interface Templates

**REST Controller Template** (`templates/interfaces/rest-controller/`)

Structure:

```
REST Controller with:
- Route definitions
- Request validation
- Use case invocation
- Response mapping
- Error handling
- OpenAPI documentation
```

#### HIPAA Compliance Templates

**HIPAA Audit Logger Template** (`templates/infrastructure/hipaa-audit-logger/`)

Structure:

```
Audit Logger with:
- PHI access event logging
- User authentication event logging
- System security event logging
- Tamper-proof log storage
- 6-year retention implementation
- Audit log querying and reporting
```

**HIPAA Access Control Template** (`templates/application/hipaa-access-control/`)

Structure:

```
Access Control with:
- Unique user identification
- Role-based PHI access
- Automatic session timeout
- Emergency access procedures
- Access authorization workflow
- Minimum necessary enforcement
```

**HIPAA Database Schema Template** (`templates/infrastructure/hipaa-database-schema/`)

Structure:

```
Database Schema with:
- Encrypted PHI columns
- Audit trail tables
- Access log tables
- User authentication tables
- Data retention policies
- Breach detection triggers
```

### 4. Style Guides Module

Each style guide follows a consistent structure:

1. **Language Overview**: Brief introduction and philosophy
2. **Naming Conventions**: Variables, functions, classes, files
3. **Code Organization**: File structure, module organization
4. **Formatting**: Indentation, line length, spacing
5. **Idioms**: Language-specific best practices
6. **Error Handling**: Exception patterns, result types
7. **Async Patterns**: Promises, async/await, coroutines
8. **Testing Conventions**: Test naming, structure, assertions
9. **Documentation**: Comments, doc strings, API docs
10. **Tooling**: Linters, formatters, IDE setup

**Example**: `style-guides/kotlin.md`

- Kotlin coding conventions
- Spring Boot specific conventions
- Ktor specific conventions
- Coroutines best practices
- Data class usage
- Extension functions
- Null safety patterns

**Example**: `style-guides/typescript.md`

- TypeScript best practices
- Type usage (avoid `any`, use strict mode)
- Async/await patterns
- NestJS specific conventions
- SvelteKit specific conventions
- Module organization
- Testing with Jest/Vitest

### 5. Knowledge Base Module

#### Architecture Knowledge

**File**: `knowledge-base/architecture/hexagonal-implementation-guide.md`

Content:

- Step-by-step implementation guide
- Dependency injection patterns per technology
- Testing strategies for each layer
- Common mistakes and solutions
- Migration from layered architecture
- Real-world examples

**File**: `knowledge-base/architecture/ddd-implementation-guide.md`

Content:

- Identifying bounded contexts
- Modeling aggregates
- Implementing repositories
- Domain events implementation
- Anti-corruption layers
- Context mapping

#### Offline-First Knowledge

**File**: `knowledge-base/offline-first/sync-strategies.md`

Content:

- Pull-based sync (polling, long-polling, webhooks)
- Push-based sync (background jobs, service workers)
- Bidirectional sync
- Delta sync optimization
- Batch operations
- Network-aware syncing
- Implementation examples per platform

**File**: `knowledge-base/offline-first/conflict-resolution.md`

Content:

- Last Write Wins (LWW)
- First Write Wins (FWW)
- CRDTs (Conflict-free Replicated Data Types)
- Operational Transformation
- Custom resolution strategies
- Vector clocks and version vectors
- Implementation examples

**File**: `knowledge-base/offline-first/local-storage-guide.md`

Content:

- SQLite (mobile, desktop, web via WASM)
- IndexedDB (web)
- Protocol Buffers (cross-platform)
- Storage size limits
- Migration strategies
- Encryption
- Performance optimization

#### Patterns Knowledge

**File**: `knowledge-base/patterns/cqrs-patterns.md`

Content:

- Command patterns
- Query patterns
- Event sourcing
- Read models
- Projections
- Sagas
- Implementation per technology

**File**: `knowledge-base/patterns/event-driven-patterns.md`

Content:

- Domain events
- Integration events
- Event bus patterns
- Event versioning
- Event replay
- Eventual consistency
- Implementation per technology

#### Troubleshooting

**File**: `knowledge-base/troubleshooting/common-issues.md`

Content:

- Circular dependencies
- N+1 query problems
- Memory leaks
- Sync conflicts
- Performance bottlenecks
- Testing issues
- Solutions per technology

### 6. Checklists Module

**File**: `checklists/new-project-setup.md`

Checklist items:

- [ ] Choose technology stack
- [ ] Copy appropriate boilerplate
- [ ] Configure build tools
- [ ] Set up version control
- [ ] Configure CI/CD
- [ ] Set up local development environment
- [ ] Configure linting and formatting
- [ ] Set up testing framework
- [ ] Configure database
- [ ] Implement offline-first storage
- [ ] Set up logging and monitoring
- [ ] Configure security (authentication, authorization)
- [ ] Document API
- [ ] Create README
- [ ] If handling PHI: Complete HIPAA compliance checklist

**File**: `checklists/offline-first-implementation.md`

Checklist items:

- [ ] Implement local storage layer
- [ ] Create sync engine
- [ ] Implement operation queue
- [ ] Add network state detection
- [ ] Implement conflict resolution
- [ ] Add sync status indicators
- [ ] Test offline scenarios
- [ ] Test sync scenarios
- [ ] Test conflict scenarios
- [ ] Optimize sync performance
- [ ] Add error handling
- [ ] Document sync behavior

**File**: `checklists/code-review.md`

Checklist items:

- [ ] Follows hexagonal architecture
- [ ] Domain logic in domain layer
- [ ] No business logic in controllers
- [ ] Proper dependency injection
- [ ] Tests cover core functionality
- [ ] Error handling implemented
- [ ] Logging added
- [ ] Documentation updated
- [ ] No security vulnerabilities
- [ ] Performance considerations addressed
- [ ] Offline-first requirements met
- [ ] Code style consistent
- [ ] If handling PHI: HIPAA compliance verified (encryption, audit logging, access controls)

**File**: `checklists/hipaa-compliance.md`

Checklist items:

- [ ] Administrative Safeguards: Security management process, assigned security responsibility, workforce training, evaluation procedures
- [ ] Physical Safeguards: Facility access controls, workstation security, device and media controls
- [ ] Technical Safeguards: Access controls (unique user IDs, emergency access, automatic logoff, encryption/decryption)
- [ ] Audit Controls: Audit logging implemented, 6-year retention, tamper-proof logs
- [ ] Integrity Controls: PHI not improperly altered or destroyed
- [ ] Transmission Security: PHI encrypted in transit (TLS 1.2+)
- [ ] Authentication: User identity verification before PHI access
- [ ] Encryption: PHI encrypted at rest (AES-256)
- [ ] Business Associate Agreements: BAAs in place with all vendors accessing PHI
- [ ] Breach Notification: Incident response plan, 60-day notification procedures
- [ ] Minimum Necessary: Access limited to minimum PHI needed
- [ ] Risk Assessment: Annual risk assessments documented
- [ ] Policies and Procedures: HIPAA policies documented and accessible

### 7. Automation Module

#### Cross-Platform CLI Tool (Rust)

**Binary**: `automation/target/release/wst` (Workspace Tools)

The automation module is implemented as a cross-platform CLI tool written in Rust, providing native binaries for Windows, Linux, and macOS (both x64 and ARM architectures).

**Architecture**:

```
automation/
├── Cargo.toml                  # Rust project configuration
├── src/
│   ├── main.rs                 # CLI entry point with clap
│   ├── commands/               # Command implementations
│   │   ├── scaffold.rs         # Project scaffolding
│   │   ├── generate.rs         # Template generation
│   │   ├── test.rs             # Test runner
│   │   ├── lint.rs             # Linter runner
│   │   └── validate_schemas.rs # Schema validation
│   └── utils/                  # Shared utilities
│       ├── colors.rs           # Colored output
│       ├── fs.rs               # File system operations
│       ├── project.rs          # Project discovery
│       └── exec.rs             # Command execution
├── build.sh                    # Unix build script
├── build.ps1                   # Windows build script
├── README.md                   # Main documentation
├── QUICKSTART.md               # Quick start guide
├── MIGRATION.md                # PowerShell to Rust migration guide
├── RUST_IMPLEMENTATION.md      # Technical implementation details
└── EXAMPLES.md                 # Usage examples
```

**Dependencies**:

- `clap` - Command-line argument parsing with subcommands
- `dialoguer` - Interactive prompts and fuzzy selection
- `colored` - Terminal color output
- `serde` + `serde_json` + `serde_yaml` - Serialization
- `walkdir` - Directory traversal
- `regex` - Pattern matching and placeholder replacement
- `anyhow` - Error handling
- `chrono` - Timestamp generation for reports
- `indicatif` - Progress indicators

**Command**: `wst scaffold`

Functionality:

- Interactive prompts for technology selection (from flat `boilerplates/` directory)
- Prompt for project name and location (`projects/<project-name>/` or `projects/<product-name>/<app-name>/`)
- Copy boilerplate from `boilerplates/<technology>/` to target location
- Replace placeholders ({{PROJECT_NAME}}, {{project-name}}, {{ProjectName}}, {{project_name}})
- Create `.kiro/specs/<project-name>/` directory structure with context/ subdirectory
- Initialize git repository
- Install dependencies based on detected project type
- Optional initial test run
- Generate README if not present

Options:

- `--name, -n`: Project name
- `--technology, -t`: Technology/boilerplate
- `--location, -l`: Target location
- `--skip-deps`: Skip dependency installation
- `--skip-tests`: Skip initial tests

**Command**: `wst generate`

Functionality:

- Discover templates from `templates/` directory (category/name structure)
- Select template type (entity, use case, controller, etc.)
- Select language (Kotlin, PHP, Rust, Go, TypeScript, Python, Java, Dart)
- Prompt for names and properties
- Generate name variations (PascalCase, camelCase, kebab-case, snake_case)
- Replace placeholders in template
- Output to file or console
- Create directories as needed

Options:

- `--template, -t`: Template type (e.g., "domain/entity")
- `--language, -l`: Target language
- `--name, -n`: Name for generated code
- `--output, -o`: Output file path
- `--print`: Print to console instead of file

**Command**: `wst test`

Functionality:

- Discover all projects under `projects/` recursively
- Detect project type (Node.js, Rust, Go, Python, Gradle, Maven, PHP, Flutter)
- Detect test framework per project type
- Run tests for each project
- Aggregate results (passed, failed, skipped)
- Generate timestamped JSON report
- Exit with appropriate code (0 for success, 1 for failures)

Options:

- `--filter, -f`: Filter projects by name
- `--verbose, -v`: Show full test output
- `--stop-on-failure`: Stop on first failure

Supported test frameworks:

- Node.js: npm test
- Rust: cargo test
- Go: go test ./...
- Python: pytest or unittest
- Gradle: ./gradlew test
- Maven: mvn test
- PHP: phpunit
- Flutter: flutter test

**Command**: `wst lint`

Functionality:

- Discover all projects under `projects/` recursively
- Detect project type and appropriate linter
- Run linter for each project
- Support auto-fix mode
- Aggregate results (passed, failed, fixed, skipped)
- Generate timestamped JSON report
- Exit with appropriate code

Options:

- `--filter, -f`: Filter projects by name
- `--fix`: Enable auto-fix mode
- `--verbose, -v`: Show full linter output
- `--stop-on-failure`: Stop on first failure

Supported linters:

- Node.js: ESLint (with --fix)
- Rust: Clippy (with --fix --allow-dirty)
- Go: golangci-lint (with --fix) or go vet
- Python: pylint, flake8, mypy
- Kotlin: ktlint (with ktlintFormat)
- Java: checkstyle
- PHP: php-cs-fixer (with fix) or phpcs
- Flutter: dart analyze

**Command**: `wst validate-schemas`

Functionality:

- Find all schema files in `shared/` or specified path
- Support multiple formats (JSON Schema, OpenAPI, GraphQL, Protocol Buffers)
- Validate syntax for each format
- Basic validation without external tools
- Enhanced validation with optional tools (swagger-cli, graphql-schema-linter, protoc)
- Generate timestamped JSON report
- Provide installation guidance for validation tools
- Exit with appropriate code

Options:

- `--path, -p`: Path to schemas (default: shared/)
- `--check-breaking`: Check for breaking changes (planned)
- `--generate-sdk`: Generate SDK guidance
- `--verbose, -v`: Show detailed validation output

Supported schema formats:

- JSON Schema: *.schema.json
- OpenAPI: *.openapi.yaml,*.openapi.yml, openapi.yaml, openapi.yml
- GraphQL: *.graphql,*.gql
- Protocol Buffers: *.proto

**Platform Support**:

- Windows x64
- Windows ARM64
- Linux x64 (glibc)
- Linux ARM64 (glibc)
- macOS x64 (Intel)
- macOS ARM64 (Apple Silicon M1/M2)

**Build Process**:

```bash
# Development build
cargo build

# Release build (optimized)
cargo build --release

# Cross-compilation
rustup target add <target-triple>
cargo build --release --target <target-triple>
```

**Distribution**:

- Build from source on target platform
- Pre-built binaries for common platforms
- Optional: Package managers (cargo install, homebrew, chocolatey)

**Command**: `wst mcp`

Functionality:

- Start MCP (Model Context Protocol) server for AI assistant integration
- Expose all tool functions via HTTP API
- Support JSON-based tool invocation
- Provide tool discovery endpoint
- Enable programmatic access to all workspace automation features

Options:

- `--port, -p`: Port to listen on (default: 3000)
- `--host`: Host to bind to (default: 127.0.0.1)

MCP Endpoints:

- `GET /`: Server information and capabilities
- `GET /tools/list`: List all available tools with schemas
- `POST /tools/call`: Execute a tool with JSON parameters

Available MCP Tools:

- `scaffold`: Scaffold a new project from boilerplate
- `generate`: Generate code from template
- `test`: Run tests across projects
- `lint`: Run linters across projects
- `validate_schemas`: Validate shared schemas
- `discover_projects`: Discover all projects in workspace
- `list_boilerplates`: List available boilerplates
- `list_templates`: List available templates

MCP Integration:

```json
{
  "mcpServers": {
    "workspace-tools": {
      "command": "wst",
      "args": ["mcp", "--port", "3000"],
      "env": {}
    }
  }
}
```

**Legacy PowerShell Scripts**:
The original PowerShell scripts have been moved to `legacy-powershell/` for reference but are deprecated:

- `legacy-powershell/scaffold-project.ps1`
- `legacy-powershell/generate-from-template.ps1`
- `legacy-powershell/run-all-tests.ps1`
- `legacy-powershell/lint-all.ps1`
- `legacy-powershell/validate-schemas.ps1`

See `legacy-powershell/README.md` for migration information.

### 8. Operations Module

**File**: `operations/ci-cd-setup.md`

Content per technology:

- GitHub Actions workflows
- GitLab CI configurations
- Jenkins pipelines
- Build steps
- Test execution
- Deployment steps
- Environment configuration

**File**: `operations/database-migrations.md`

Content:

- Migration strategies per technology
- Flyway (Java, Kotlin)
- Liquibase (Java, Kotlin)
- Alembic (Python)
- TypeORM migrations (TypeScript)
- Diesel migrations (Rust)
- Rollback procedures
- Zero-downtime migrations

**File**: `operations/monitoring-logging.md`

Content:

- Structured logging patterns
- Log aggregation (ELK, Loki)
- Metrics collection (Prometheus, Grafana)
- Distributed tracing (Jaeger, Zipkin)
- Error tracking (Sentry)
- Performance monitoring
- Implementation per technology

**File**: `operations/deployment.md`

Content:

- Docker containerization
- Kubernetes deployment
- Cloud deployment (AWS, GCP, Azure)
- Environment configuration
- Secrets management
- Blue-green deployment
- Canary deployment
- Rollback procedures

**File**: `operations/hipaa-risk-assessment.md`

Content:

- Risk assessment methodology
- Asset inventory procedures
- Threat identification
- Vulnerability assessment
- Risk determination matrix
- Mitigation strategies
- Documentation requirements
- Annual review process

**File**: `operations/hipaa-breach-response.md`

Content:

- Breach detection procedures
- Containment steps
- Breach assessment criteria
- Notification timelines (60 days to individuals, HHS)
- Media notification (500+ individuals)
- Mitigation and remediation
- Documentation requirements
- Post-incident review

## Data Models

### Boilerplate Metadata

```typescript
interface BoilerplateMetadata {
  name: string;
  technology: string;
  framework?: string;
  architecture: 'hexagonal' | 'clean';
  features: string[];
  dependencies: Dependency[];
  setupInstructions: string;
  examples: Example[];
}

interface Dependency {
  name: string;
  version: string;
  purpose: string;
}

interface Example {
  name: string;
  description: string;
  files: string[];
}
```

### Template Metadata

```typescript
interface TemplateMetadata {
  name: string;
  layer: 'domain' | 'application' | 'infrastructure' | 'interfaces';
  languages: string[];
  placeholders: Placeholder[];
  usage: string;
  examples: string[];
}

interface Placeholder {
  name: string;
  description: string;
  defaultValue?: string;
}
```

## Error Handling

### Documentation Errors

- Missing files: Provide clear error messages with expected file locations
- Broken links: Validate all internal references
- Outdated content: Include last updated dates

### Automation Errors

- Script failures: Provide detailed error messages and recovery steps
- Invalid inputs: Validate user inputs with helpful error messages
- Dependency issues: Check for required tools and provide installation instructions

## Testing Strategy

### Documentation Testing

- Link validation: Ensure all internal links are valid
- Code example validation: Ensure code examples compile/run
- Consistency checks: Verify consistent terminology and structure

### Boilerplate Testing

- Scaffold test: Ensure boilerplates can be copied and built successfully
- Example test: Ensure example code runs without errors
- Integration test: Verify boilerplates work with automation scripts

### Template Testing

- Generation test: Ensure templates generate valid code
- Compilation test: Ensure generated code compiles
- Integration test: Verify generated code integrates with boilerplates

### Automation Testing

- Unit tests: Test individual script functions
- Integration tests: Test end-to-end workflows
- Error handling tests: Verify graceful error handling

## Implementation Notes

### Content Creation Priority

1. **Phase 1: Core Architecture** (Highest Priority)
   - Hexagonal architecture best practices
   - Offline-first best practices
   - DDD tactical patterns
   - CQRS and event-driven patterns

2. **Phase 2: Primary Technologies** (High Priority)
   - Kotlin Spring Boot boilerplate
   - TypeScript NestJS boilerplate
   - SvelteKit TypeScript boilerplate
   - Flutter Dart boilerplate
   - Core templates (entity, use case, repository)

3. **Phase 3: Secondary Technologies** (Medium Priority)
   - Remaining backend boilerplates
   - Rust GPUI boilerplate
   - Additional templates
   - Style guides

4. **Phase 4: Supporting Resources** (Lower Priority)
   - Knowledge base articles
   - Checklists
   - Automation scripts
   - Operations documentation

### Content Sources

Research has identified excellent resources:

- Herberto Graca's Explicit Architecture article for hexagonal/DDD integration
- Android Developer Guide for offline-first patterns
- GeeksforGeeks Clean Architecture guide
- Technology-specific GitHub repositories for boilerplate examples
- Official framework documentation for best practices

### Maintenance Strategy

- Version control all content
- Include last updated dates
- Regular reviews for outdated content
- Community contributions via pull requests
- Automated testing for code examples
- Link validation in CI/CD

### Cross-Platform Considerations

- Shared schemas in `/shared/schemas/` when explicitly requested
- SDK generation from schemas
- Consistent domain models across platforms
- Event schema versioning
- API contract testing

## Diagrams

### Hexagonal Architecture Layers

```
┌─────────────────────────────────────────────────────────┐
│                    Interfaces Layer                      │
│  (HTTP Controllers, CLI, Event Listeners, GraphQL)      │
└────────────────────┬────────────────────────────────────┘
                     │ Adapters (Primary)
┌────────────────────▼────────────────────────────────────┐
│                  Application Layer                       │
│     (Use Cases, Commands, Queries, Handlers)            │
└────────────────────┬────────────────────────────────────┘
                     │ Uses
┌────────────────────▼────────────────────────────────────┐
│                    Domain Layer                          │
│  (Entities, Value Objects, Domain Services, Events)     │
└────────────────────┬────────────────────────────────────┘
                     │ Ports (Interfaces)
┌────────────────────▼────────────────────────────────────┐
│                Infrastructure Layer                      │
│  (Database, External APIs, Messaging, File System)      │
└─────────────────────────────────────────────────────────┘
```

### Offline-First Data Flow

```
┌──────────────┐
│   UI Layer   │
└──────┬───────┘
       │
┌──────▼────────────────────────────────────────────┐
│              Application Layer                     │
│         (Use Cases, State Management)             │
└──────┬────────────────────────────────────────────┘
       │
┌──────▼────────────────────────────────────────────┐
│           Local Storage (Source of Truth)         │
│         (SQLite, IndexedDB, Protocol Buffers)     │
└──────┬────────────────────────────────────────────┘
       │
┌──────▼────────────────────────────────────────────┐
│              Sync Engine                          │
│  (Queue, Conflict Resolution, Network Detection)  │
└──────┬────────────────────────────────────────────┘
       │
┌──────▼────────────────────────────────────────────┐
│            Remote API (Network)                   │
└───────────────────────────────────────────────────┘
```

### Workspace Organization

```
workspace/
│
├── projects/           ← All project code (isolated by default)
│   ├── <project-name>/ ← Individual projects
│   └── <product-name>/ ← Grouped products (when sharing is explicit)
│       ├── mobile-app/
│       ├── web-app/
│       └── backend/
│
├── shared/             ← Shared resources (opt-in only, explicit instruction)
│   └── <product-name>/ ← Shared logic/schemas per product
│
├── best-practices/     ← Universal patterns (architecture, testing, security)
│   └── Organized by concern, not technology
│
├── boilerplates/       ← Technology-specific scaffolding (flat structure)
│   ├── kotlin-spring-boot/
│   ├── typescript-nestjs/
│   ├── sveltekit-typescript/
│   └── ... (all technologies at same level)
│
├── templates/          ← Reusable code patterns
│   └── Multi-language variants for common components
│
├── style-guides/       ← Language conventions
│   └── One file per language/framework
│
├── knowledge-base/     ← Deep-dive technical docs
│   └── Implementation guides and troubleshooting
│
├── checklists/         ← Workflow checklists
│   └── Step-by-step guides for common tasks
│
├── automation/         ← Scripts and tools
│   └── Automate repetitive tasks
│
├── operations/         ← Deployment and maintenance
│   └── CI/CD, monitoring, migrations
│
└── .kiro/              ← Kiro configuration
    ├── steering/       ← AI assistant guidance
    ├── specs/          ← Feature specifications (per-project)
    ├── hooks/          ← Agent hooks
    └── settings/       ← Workspace-level settings
```

## Design Decisions

### Why Hexagonal Architecture?

- Clear separation of concerns
- Testability through ports
- Framework independence
- Aligns with DDD tactical patterns
- Supports offline-first requirements

### Why Offline-First?

- Better user experience
- Resilience to network issues
- Performance benefits
- Required for mobile and desktop apps
- Aligns with modern app expectations

### Why Multi-Language Templates?

- Developers work across multiple technologies
- Consistent patterns across the stack
- Easier to learn new languages
- Promotes best practices universally

### Why Separate Boilerplates per Framework?

- Each framework has unique conventions
- Avoids one-size-fits-all compromises
- Easier to maintain
- Better developer experience

### Why Knowledge Base Separate from Best Practices?

- Best practices: High-level principles
- Knowledge base: Detailed implementation guides
- Different use cases and audiences
- Easier to navigate

## Future Enhancements

1. **Interactive Documentation**: Web-based documentation with search and examples
2. **Code Generators**: CLI tools for generating code from templates
3. **Validation Tools**: Automated validation of project structure against patterns
4. **Migration Guides**: Guides for migrating between architectures or technologies
5. **Video Tutorials**: Screencasts demonstrating patterns and workflows
6. **Community Contributions**: Process for accepting external contributions
7. **Versioning**: Semantic versioning for boilerplates and templates
8. **Package Registry**: Publish boilerplates as packages for easy installation
