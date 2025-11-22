# AutoHelper Architecture Documentation

## 1. Introduction and Goals

### System Overview

**AutoHelper** is a metadata-driven, AI-augmented workspace automation tool that transforms multi-project workspaces into systematic, consistent, and continuously improving development environments. AutoHelper operates as a full engineering operating system supporting many independent projects through deterministic code generation, strict governance, and intelligent learning.

**Tool Location**: AutoHelper is implemented in the `/automation/` folder and evolves from the existing `wst` (Workspace Tools) CLI tool.

**Implementation Language**: Rust for performance, safety, and cross-platform compatibility.

### Quality Goals

1. **Deterministic Code Generation**: Produce consistent, reproducible code generation results across all operations
2. **Workspace Integrity**: Maintain strict project isolation by default with explicit sharing only when requested
3. **Governance Enforcement**: Enforce workspace rules consistently across all projects and operations
4. **Scalability**: Support workspaces with 100+ projects, 50+ templates/boilerplates, and 10,000+ entities
5. **Maintainability**: Keep documentation synchronized with implementation through metadata-driven generation
6. **Security**: Prevent unauthorized access, cross-project contamination, and sensitive data exposure
7. **Extensibility**: Support custom generators, validators, templates, and pipelines

### Stakeholders and Expectations

| Stakeholder | Expectations |
|-------------|--------------|
| **Developer** | Easy-to-use CLI, clear error messages, fast generation, reproducible results |
| **Architect** | Consistency enforcement, architecture visualization, design decision tracking |
| **Administrator** | Governance control, audit trails, workspace configuration, learning management |
| **Compliance Officer** | Audit trails, compliance enforcement, security controls, legal traceability |

---

## 2. Constraints and Boundaries

### Technical Constraints

- **Language**: Rust (performance, safety, cross-platform)
- **CLI Framework**: clap (command parsing, help system)
- **Async Runtime**: tokio (async operations)
- **HTTP Server**: axum (MCP server interface)
- **File System**: walkdir, ignore patterns (project discovery)
- **Configuration**: YAML, TOML, JSON support
- **Error Handling**: anyhow, thiserror (error propagation)

### Organizational Constraints

- **Project Isolation**: Each project under `/projects/` is completely independent by default
- **Explicit Sharing**: Shared resources only created when explicitly requested
- **No Implicit Assumptions**: All defaults must be explicitly declared
- **Human Approval**: Significant changes require explicit developer approval
- **Audit Trail**: All operations must be auditable and traceable

### Workspace Constraints

- **Workspace Types**: Personal, Commercial, Open-Source (affects behavior)
- **Governance Rules**: Workspace-wide rules enforced consistently
- **Steering Rules**: AI guidance files that influence behavior
- **Metadata as Source of Truth**: All configuration stored in metadata

### System Boundaries

**AutoHelper Does**:

- Execute deterministic code generation
- Apply templates and boilerplates
- Perform structural transformations
- Maintain reproducibility and auditability
- Enforce workspace rules and governance
- Manage metadata and configuration

**AutoHelper Does NOT**:

- Replace human decision-making
- Automatically modify code without approval
- Infer architecture or design decisions
- Create implicit dependencies between projects
- Bypass governance or compliance rules
- Modify sensitive content without permission

---

## 3. Context and Scope

### System Context Diagram

```mermaid
C4Context
    title AutoHelper System Context

    Person(developer, "Developer", "Creates and modifies projects")
    Person(architect, "Architect", "Designs systems and enforces consistency")
    Person(admin, "Administrator", "Manages workspace configuration")
    Person(compliance, "Compliance Officer", "Ensures compliance and governance")

    System(autohelper, "AutoHelper", "Workspace automation tool")
    
    System_Ext(kiro, "Kiro IDE", "IDE and AI assistant environment")
    System_Ext(vcs, "Version Control", "Git repositories")
    System_Ext(ci_cd, "CI/CD Pipeline", "Build and deployment automation")
    System_Ext(llm, "Local LLM", "Optional AI refinement")

    Rel(developer, autohelper, "Uses CLI commands")
    Rel(architect, autohelper, "Configures governance")
    Rel(admin, autohelper, "Manages workspace")
    Rel(compliance, autohelper, "Reviews audit trails")
    
    Rel(autohelper, kiro, "Integrates with IDE")
    Rel(autohelper, vcs, "Reads/writes project code")
    Rel(autohelper, ci_cd, "Generates CI/CD configs")
    Rel(autohelper, llm, "Optional refinement")
```

### External Systems and Interfaces

| System | Interface | Purpose |
|--------|-----------|---------|
| **Kiro IDE** | MCP Server | Provides workspace automation capabilities to IDE |
| **Version Control** | File System | Reads/writes project code and metadata |
| **CI/CD Pipeline** | Generated Config | Generates pipeline configurations |
| **Local LLM** | Optional API | Optional final refinement pass |
| **Business Documents** | File Input | Provides context for generation |

### Workspace Directory Structure

```
workspace/
├── projects/                    # All project code (isolated by default)
│   ├── project-A/              # Independent project
│   ├── project-B/              # Independent project
│   └── product-1/              # Grouped product
│       ├── mobile-app/
│       ├── web-app/
│       └── backend-service/
├── shared/                      # Shared resources (opt-in only)
├── boilerplates/                # Project scaffolding templates
├── templates/                   # Code and documentation templates
├── knowledge-base/              # Technical documentation
├── best-practices/              # Universal best practices
├── operations/                  # Operational procedures
├── checklists/                  # Development checklists
├── style-guides/                # Coding standards
└── .kiro/                       # Kiro configuration
    ├── specs/                  # Feature specifications (per-project)
    ├── steering/               # AI guidance
    └── settings/               # Configuration
```

---

## 4. Solution Strategy

### Core Architecture Approach

AutoHelper follows a **metadata-driven, component-based architecture** with clear separation of concerns:

1. **Metadata as Single Source of Truth**: All project configuration stored in metadata
2. **Deterministic Generation**: Templates and boilerplates produce consistent results
3. **Governance Enforcement**: Workspace rules enforced at every operation
4. **Multi-Stage Workflows**: Seven-phase development process for systematic feature development
5. **Learning and Evolution**: Continuous improvement through pattern analysis
6. **Human-in-the-Loop**: Explicit approval at significant decision points

### Key Design Decisions

| Decision | Rationale |
|----------|-----------|
| **Metadata-Driven** | Single source of truth enables consistency and reproducibility |
| **Project Isolation by Default** | Prevents accidental cross-project contamination |
| **Explicit Sharing** | Requires conscious decision to share resources |
| **Deterministic Generation** | Ensures reproducible, auditable results |
| **Multi-Stage Workflows** | Enables systematic development with approval checkpoints |
| **Governance Rules** | Enforces workspace policies consistently |
| **Audit Trail** | Enables compliance and traceability |

### Technology Stack Rationale

- **Rust**: Performance, memory safety, cross-platform compatibility
- **CLI Framework (clap)**: Robust command parsing and help system
- **Async Runtime (tokio)**: Efficient concurrent operations
- **HTTP Server (axum)**: Lightweight MCP server implementation
- **Metadata Storage**: YAML/TOML for human-readable configuration

---

## 5. Building Blocks (Components)

### Core Components

```mermaid
C4Container
    title AutoHelper Container Architecture

    Container(cli, "CLI Interface", "Command-line interface", "clap")
    Container(mcp, "MCP Server", "Model Context Protocol server", "axum")
    Container(gen_engine, "Generation Engine", "Code generation from templates", "Rust")
    Container(metadata, "Metadata Store", "Project and workspace metadata", "YAML/TOML")
    Container(governance, "Governance Engine", "Rules enforcement and validation", "Rust")
    Container(workflow, "Workflow Engine", "Multi-stage workflow orchestration", "Rust")
    Container(learning, "Learning System", "Pattern analysis and improvement", "Rust")
    Container(validation, "Validation Engine", "Code and metadata validation", "Rust")
    Container(audit, "Audit Trail", "Operation logging and traceability", "File-based")
    Container(deprecated, "Deprecated Module", "Legacy code with migration paths", "Rust")

    Rel(cli, gen_engine, "Requests generation")
    Rel(mcp, gen_engine, "Requests generation")
    Rel(gen_engine, metadata, "Reads/updates metadata")
    Rel(gen_engine, governance, "Validates against rules")
    Rel(gen_engine, validation, "Validates output")
    Rel(workflow, gen_engine, "Orchestrates generation")
    Rel(workflow, governance, "Enforces approvals")
    Rel(learning, metadata, "Analyzes patterns")
    Rel(governance, audit, "Logs operations")
    Rel(workflow, audit, "Logs workflow state")
    Rel(cli, deprecated, "Backward compatibility")
```

### Component Responsibilities

| Component | Responsibility |
|-----------|-----------------|
| **CLI Interface** | Parse commands, display results, handle user interaction |
| **MCP Server** | Provide workspace automation to IDE via MCP protocol |
| **Generation Engine** | Generate code from templates, apply boilerplates, manage generation |
| **Metadata Store** | Store/retrieve project and workspace metadata, ensure consistency |
| **Governance Engine** | Enforce workspace rules, validate compliance, manage access control |
| **Workflow Engine** | Orchestrate multi-stage workflows, manage approvals, handle state |
| **Learning System** | Analyze projects, extract patterns, propose improvements |
| **Validation Engine** | Validate syntax, schemas, rules, and consistency |
| **Audit Trail** | Log all operations, maintain traceability, support compliance |
| **Deprecated Module** | Maintain legacy code with clear migration paths and deprecation notices |

### Core Traits and Abstractions

```rust
// Workspace abstraction
pub trait Workspace {
    fn identity(&self) -> WorkspaceIdentity;
    fn metadata(&self) -> &MetadataStore;
    fn governance(&self) -> &GovernanceEngine;
    fn projects(&self) -> Vec<Project>;
}

// Project abstraction
pub trait Project {
    fn name(&self) -> &str;
    fn metadata(&self) -> &ProjectMetadata;
    fn entities(&self) -> Vec<Entity>;
    fn apis(&self) -> Vec<Api>;
}

// Generation abstraction
pub trait Generator {
    fn generate(&self, context: GenerationContext) -> Result<GeneratedCode>;
    fn validate(&self, code: &GeneratedCode) -> Result<ValidationResult>;
}

// Template abstraction
pub trait Template {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    fn apply(&self, context: TemplateContext) -> Result<String>;
}

// Governance abstraction
pub trait GovernanceRule {
    fn name(&self) -> &str;
    fn validate(&self, context: &ValidationContext) -> Result<()>;
    fn enforce(&self, context: &EnforcementContext) -> Result<()>;
}
```

---

## 6. Runtime View

### Multi-Stage Workflow Execution

```mermaid
sequenceDiagram
    participant Developer
    participant CLI
    participant Workflow
    participant AI
    participant Generator
    participant Validator
    participant Metadata

    Developer->>CLI: wst project create
    CLI->>Workflow: Start workflow
    Workflow->>AI: Request analysis
    AI->>Workflow: Return analysis
    Workflow->>Developer: Ask clarification questions
    Developer->>Workflow: Provide answers
    Workflow->>AI: Request refinement
    AI->>Workflow: Return refined model
    Workflow->>Generator: Request generation
    Generator->>Metadata: Read metadata
    Generator->>Generator: Apply templates
    Generator->>Validator: Validate output
    Validator->>Workflow: Return validation result
    Workflow->>Developer: Request approval
    Developer->>Workflow: Approve
    Workflow->>Metadata: Update metadata
    Workflow->>CLI: Return result
    CLI->>Developer: Display success
```

### Code Generation Flow

```mermaid
flowchart TD
    A[Start Generation] --> B[Read Metadata]
    B --> C[Load Templates]
    C --> D[Apply Boilerplates]
    D --> E[Substitute Placeholders]
    E --> F[Apply Transformations]
    F --> G[Validate Syntax]
    G --> H{Valid?}
    H -->|No| I[Report Errors]
    I --> J[End - Failed]
    H -->|Yes| K[Validate Rules]
    K --> L{Compliant?}
    L -->|No| M[Report Violations]
    M --> J
    L -->|Yes| N[Generate Files]
    N --> O[Update Metadata]
    O --> P[Create Audit Entry]
    P --> Q[End - Success]
```

### Approval Pipeline Flow

```mermaid
flowchart TD
    A[Generation Complete] --> B[Identify Approval Points]
    B --> C{Approval Required?}
    C -->|No| D[Auto-Approve]
    C -->|Yes| E[Create Approval Request]
    E --> F[Notify Approvers]
    F --> G{Approved?}
    G -->|Rejected| H[Block Execution]
    G -->|Approved| I[Execute Changes]
    G -->|Expired| J[Timeout]
    I --> K[Update Metadata]
    K --> L[Create Audit Entry]
    L --> M[End]
```

---

## 7. Deployment View

### Workspace Deployment Architecture

```mermaid
C4Deployment
    title AutoHelper Deployment Architecture

    Deployment_Node(dev_machine, "Developer Machine", "Windows/Mac/Linux") {
        Container(cli_local, "CLI", "Command-line interface")
        Container(workspace_local, "Workspace", "Project files and metadata")
    }

    Deployment_Node(ide, "IDE Environment", "VS Code with Kiro") {
        Container(kiro_ext, "Kiro Extension", "IDE integration")
        Container(mcp_client, "MCP Client", "Protocol client")
    }

    Deployment_Node(vcs, "Version Control", "Git Repository") {
        Container(repo, "Repository", "Project code and metadata")
    }

    Rel(cli_local, workspace_local, "Reads/writes")
    Rel(kiro_ext, mcp_client, "Uses")
    Rel(mcp_client, cli_local, "Communicates")
    Rel(cli_local, repo, "Commits/pulls")
```

### File System Layout

```
workspace/
├── projects/
│   ├── project-a/
│   │   ├── src/
│   │   ├── tests/
│   │   ├── package.json
│   │   └── .kiro/
│   │       └── specs/
│   │           ├── requirements.md
│   │           ├── design.md
│   │           └── tasks.md
│   └── project-b/
├── .kiro/
│   ├── specs/
│   │   └── workspace-automation-workflows/
│   │       ├── requirements.md
│   │       ├── design.md
│   │       ├── tasks.md
│   │       └── context/
│   ├── steering/
│   │   ├── project-isolation.md
│   │   ├── governance.md
│   │   └── standards.md
│   └── settings/
│       └── mcp.json
├── boilerplates/
├── templates/
├── knowledge-base/
└── automation/
    ├── src/
    ├── Cargo.toml
    └── ARCHITECTURE.md
```

---

## 8. Cross-Cutting Concepts

### Metadata Management

**Metadata Structure**:

```yaml
workspace:
  identity:
    type: personal|commercial|open-source
    name: workspace-name
  version: "1.0.0"
  
project:
  name: project-name
  namespace: com.org.project
  entities:
    - name: User
      attributes:
        - name: id
          type: UUID
        - name: email
          type: String
  apis:
    - name: UserAPI
      type: REST
      endpoints:
        - method: GET
          path: /users/{id}
```

**Metadata Atomicity**:

- All metadata updates are atomic (all-or-nothing)
- Include timestamp and rationale in updates
- Maintain version history
- Support rollback to previous versions

### Governance and Compliance

**Rule Enforcement**:

1. Define rules in workspace configuration
2. Validate against rules before generation
3. Block generation if violations detected
4. Report violations with remediation steps
5. Log all enforcement actions

**Access Control**:

- Role-based access control (Administrator, Architect, Developer, Reviewer)
- Permission matrix for each role
- Multi-role approval for critical actions
- Audit trail for all access

### Error Handling and Recovery

**Error Categories**:

- Syntax errors (invalid code)
- Schema errors (invalid metadata)
- Rule violations (governance)
- Security violations (access control)
- System errors (I/O, network)

**Recovery Strategies**:

- Automatic retry for transient errors
- Rollback for failed operations
- Manual recovery procedures
- Audit trail for all failures

### Audit Trail

**Logged Events**:

- Code generation operations
- Metadata changes
- Rule enforcement
- Approval decisions
- Access control decisions
- Learning operations
- Workspace changes

**Audit Entry Format**:

```yaml
audit_entry:
  timestamp: "2024-01-01T00:00:00Z"
  event_type: generation|metadata_change|rule_enforcement|approval
  actor: user-id|system-component
  action: action-description
  resource: resource-path
  result: success|failure
  details: additional-details
```

---

## 9. Module Organization Rationale

### Why This Module Structure?

The module organization follows these key principles:

#### 1. Separation of Concerns

Each module has a single, well-defined responsibility:

- **CLI Module**: Handles all user interaction and command routing
- **Commands Module**: Implements business logic for each command
- **Core Module**: Defines domain models and abstractions
- **Infrastructure Module**: Provides service implementations
- **Utils Module**: Offers shared helper functions
- **Deprecated Module**: Isolates legacy code for cleanup

This separation makes the codebase easier to understand, test, and maintain.

#### 2. Dependency Flow

Dependencies flow in one direction (downward):

```
CLI → Commands → Core ← Infrastructure
                  ↓
                Utils
```

This ensures:
- No circular dependencies
- Clear dependency graph
- Easy to understand module relationships
- Testable in isolation

#### 3. Public vs. Internal APIs

**Public APIs** are carefully chosen to expose only what's necessary:
- `core::*` - Domain models (needed by external code)
- `utils::*` - Utilities (general-purpose helpers)
- `infrastructure::governance` - Governance engine (needed by external code)
- `infrastructure::learning` - Learning system (needed by external code)
- `infrastructure::standards` - Standards management (needed by external code)
- `infrastructure::workflow` - Workflow engine (needed by external code)
- `deprecated::*` - Deprecated code (backward compatibility)

**Internal APIs** are hidden from external consumers:
- `cli::*` - CLI framework (internal to binary)
- `commands::*` - Command implementations (internal to CLI)
- Most `infrastructure::*` submodules (exposed via prelude)

This prevents external code from depending on implementation details.

#### 4. Scalability

The module structure supports growth:
- New commands can be added to `commands/` without affecting other modules
- New infrastructure services can be added to `infrastructure/` without affecting other modules
- New utilities can be added to `utils/` without affecting other modules
- Deprecated code is isolated in `deprecated/` for easy cleanup

#### 5. Testability

Each module can be tested in isolation:
- Core models can be tested without infrastructure
- Commands can be tested with mock infrastructure
- Infrastructure services can be tested independently
- Utils can be tested without any dependencies

#### 6. Maintainability

The clear structure makes maintenance easier:
- New developers can quickly understand module responsibilities
- Changes are localized to appropriate modules
- Dependencies are explicit and easy to trace
- Circular dependencies are prevented by design

### Module Responsibilities

#### CLI Module Responsibility

The CLI module is responsible for:
- Parsing command-line arguments
- Routing commands to handlers
- Displaying results to users
- Handling user interaction
- Generating shell completions

It is NOT responsible for:
- Business logic (delegated to Commands)
- Domain models (delegated to Core)
- Service implementations (delegated to Infrastructure)

#### Commands Module Responsibility

The Commands module is responsible for:
- Implementing business logic for each command
- Orchestrating infrastructure services
- Handling command-specific error cases
- Validating command inputs

It is NOT responsible for:
- User interaction (delegated to CLI)
- Domain models (delegated to Core)
- Service implementations (delegated to Infrastructure)

#### Core Module Responsibility

The Core module is responsible for:
- Defining domain models (Workspace, Project, Entity)
- Defining core abstractions and traits
- Managing identity and namespace
- Handling core error types

It is NOT responsible for:
- User interaction (delegated to CLI)
- Business logic (delegated to Commands)
- Service implementations (delegated to Infrastructure)

#### Infrastructure Module Responsibility

The Infrastructure module is responsible for:
- Implementing code generation
- Managing metadata storage
- Enforcing governance rules
- Orchestrating workflows
- Implementing learning system
- Managing standards and validation
- Providing testing infrastructure
- Providing build infrastructure
- Implementing MCP server
- Providing observability

It is NOT responsible for:
- User interaction (delegated to CLI)
- Business logic (delegated to Commands)
- Domain models (delegated to Core)

#### Utils Module Responsibility

The Utils module is responsible for:
- Providing file system utilities
- Providing command execution utilities
- Providing terminal formatting utilities
- Providing project utilities
- Providing common helper functions

It is NOT responsible for:
- Business logic (delegated to Commands)
- Domain models (delegated to Core)
- Service implementations (delegated to Infrastructure)

#### Deprecated Module Responsibility

The Deprecated module is responsible for:
- Maintaining backward compatibility
- Providing clear migration paths
- Isolating legacy code
- Centralizing deprecation information

It is NOT responsible for:
- New functionality (delegated to appropriate modules)
- User interaction (delegated to CLI)
- Business logic (delegated to Commands)

### Design Decisions for Module Organization

#### Decision: Why separate CLI from Commands?

**Rationale**: Separating CLI from Commands allows:
- CLI to focus on user interaction and command routing
- Commands to focus on business logic
- Easy testing of business logic without CLI
- Potential for multiple interfaces (CLI, API, etc.)

#### Decision: Why separate Commands from Core?

**Rationale**: Separating Commands from Core allows:
- Core to define domain models without depending on commands
- Commands to use core models without circular dependencies
- Easy testing of domain models
- Reuse of core models in multiple contexts

#### Decision: Why separate Core from Infrastructure?

**Rationale**: Separating Core from Infrastructure allows:
- Core to define abstractions without implementation details
- Infrastructure to implement services independently
- Easy testing of infrastructure services
- Swapping implementations without affecting core

#### Decision: Why have a Utils module?

**Rationale**: A Utils module allows:
- Sharing common utilities across all modules
- Avoiding duplication of helper functions
- Centralizing utility implementations
- Easy maintenance of utilities

#### Decision: Why have a Deprecated module?

**Rationale**: A Deprecated module allows:
- Maintaining backward compatibility
- Providing clear migration paths
- Isolating legacy code for cleanup
- Tracking deprecation timeline

---

## 10. Architecture Decisions

### Decision 1: Metadata-Driven Architecture

**Context**: Need for consistency, reproducibility, and auditability across all operations

**Decision**: Store all project configuration in metadata as single source of truth

**Rationale**:

- Enables deterministic generation
- Supports reproducibility and auditability
- Facilitates consistency enforcement
- Enables learning and pattern analysis
- Supports metadata-driven behavior

**Consequences**:

- Metadata must stay synchronized with code
- Requires metadata validation
- Adds complexity to generation process
- Enables powerful automation capabilities

### Decision 2: Project Isolation by Default

**Context**: Need to prevent accidental cross-project contamination

**Decision**: Each project is completely independent unless explicitly instructed to share

**Rationale**:

- Prevents hidden side effects
- Requires conscious decision to share
- Maintains clear project boundaries
- Supports independent project evolution
- Simplifies reasoning about projects

**Consequences**:

- Requires explicit sharing configuration
- Prevents automatic cross-project optimization
- Adds configuration overhead for shared resources
- Ensures project independence

### Decision 3: Multi-Stage Workflow

**Context**: Need for systematic development with approval checkpoints

**Decision**: Enforce seven-phase workflow for all development activities

**Rationale**:

- Enables systematic development
- Provides approval checkpoints
- Supports iterative refinement
- Ensures consistency
- Enables AI-automation collaboration

**Consequences**:

- Adds workflow overhead
- Requires developer participation
- Enables better quality control
- Supports reproducibility

### Decision 4: Deterministic Generation

**Context**: Need for reproducible, auditable code generation

**Decision**: Use templates and boilerplates for deterministic generation

**Rationale**:

- Ensures reproducible results
- Enables auditability
- Supports consistency
- Simplifies validation
- Enables learning from patterns

**Consequences**:

- Limits generation flexibility
- Requires template maintenance
- Enables powerful automation
- Supports continuous improvement

### Decision 5: Governance Rules Engine

**Context**: Need to enforce workspace policies consistently

**Decision**: Implement rules engine for governance enforcement

**Rationale**:

- Enforces policies consistently
- Prevents violations
- Enables compliance
- Supports audit trails
- Enables policy evolution

**Consequences**:

- Adds complexity to generation
- Requires rule definition and maintenance
- Enables policy enforcement
- Supports compliance

---

## 11. Quality Requirements

### Performance Requirements

| Requirement | Target | Rationale |
|-------------|--------|-----------|
| Code generation | < 30 seconds for 50 entities | Enable interactive development |
| Metadata queries | < 100 ms | Support responsive CLI |
| Validation | < 10 seconds for 1000 files | Enable fast feedback |
| Memory usage | < 2GB for 100 projects | Support resource-constrained environments |
| Concurrent operations | 5+ simultaneous generations | Support team collaboration |

### Scalability Requirements

| Dimension | Target | Rationale |
|-----------|--------|-----------|
| Projects | 100+ simultaneously | Support large workspaces |
| Templates/Boilerplates | 50+ each | Support diverse technology stacks |
| Entities per project | 1000+ | Support complex domains |
| Total entities | 10,000+ across workspace | Support large-scale systems |
| Concurrent users | 5+ | Support team collaboration |

### Security Requirements

| Requirement | Implementation |
|-------------|-----------------|
| Access Control | Role-based access control with permission matrix |
| Audit Trail | Comprehensive logging of all operations |
| Sandbox Boundaries | Restrict file access to workspace |
| Sensitive Data | Encrypt metadata, prevent PII leakage |
| Compliance | Enforce governance rules, prevent violations |

### Reliability Requirements

| Requirement | Implementation |
|-------------|-----------------|
| Atomicity | All-or-nothing metadata updates |
| Consistency | Metadata validation and synchronization |
| Availability | Graceful degradation in degraded mode |
| Recoverability | Backup and rollback capabilities |
| Auditability | Comprehensive audit trails |

---

## 12. Risks and Technical Debt

### Known Risks

| Risk | Impact | Mitigation |
|------|--------|-----------|
| **Metadata Synchronization** | Code and metadata divergence | Atomic updates, validation, audit trails |
| **Template Maintenance** | Outdated templates cause issues | Learning system, version tracking |
| **Rule Conflicts** | Ambiguous governance | Precedence rules, conflict detection |
| **Performance Degradation** | Slow operations with large workspaces | Caching, indexing, optimization |
| **Cross-Project Contamination** | Accidental sharing | Isolation by default, explicit sharing |

### Technical Debt

| Item | Description | Priority |
|------|-------------|----------|
| **Template Engine** | Current implementation is basic | Medium |
| **Metadata Storage** | File-based storage may not scale | Medium |
| **Error Messages** | Could be more helpful | Low |
| **Documentation** | Needs continuous updates | Medium |
| **Test Coverage** | Could be more comprehensive | Medium |

### Mitigation Strategies

1. **Metadata Synchronization**: Implement atomic transactions, validation, and audit trails
2. **Template Maintenance**: Implement learning system to identify and fix issues
3. **Rule Conflicts**: Implement conflict detection and precedence rules
4. **Performance**: Implement caching, indexing, and optimization
5. **Cross-Project Contamination**: Enforce isolation by default, require explicit sharing

---

## 13. Final Directory Structure and Module Organization

### Project Root Structure

```
automation/
├── src/                        # Source code
│   ├── lib.rs                 # Library root - exports public API
│   ├── main.rs                # Binary entry point
│   ├── cli/                   # CLI framework and command routing
│   ├── commands/              # Command implementations
│   ├── core/                  # Core domain models and abstractions
│   ├── infrastructure/        # Infrastructure layer services
│   ├── utils/                 # Shared utilities and helpers
│   └── deprecated/            # Deprecated code with migration paths
├── tests/                     # Integration tests
├── benches/                   # Benchmark tests
├── config/                    # Configuration files
├── resources/                 # Resource files (templates, schemas, examples)
├── docs/                      # Documentation
├── Cargo.toml                 # Package manifest
├── Cargo.lock                 # Dependency lock file
└── README.md                  # Project README
```

### Source Code Organization (`src/`)

#### 1. CLI Module (`src/cli/`)

**Purpose**: Command-line interface framework and routing

**Key Components**:

- `mod.rs` - Module root and public exports
- `parser.rs` - Command-line argument parsing using clap
- `router.rs` - Command routing and dispatch
- `error.rs` - CLI-specific error handling
- `help.rs` - Help text and documentation
- `completion.rs` - Shell completion generation
- `prompts.rs` - Interactive prompts and user input
- `validation_commands.rs` - Validation command implementations
- `standards_commands.rs` - Standards command implementations
- `compliance_commands.rs` - Compliance command implementations
- `exception_commands.rs` - Exception handling commands
- `error_command.rs` - Error reporting commands
- `help_command.rs` - Help command implementation
- `completion_command.rs` - Completion command implementation
- `backward_compat.rs` - Backward compatibility layer
- `registry.rs` - Command registry
- `integration.rs` - Integration utilities
- `interactive/` - Interactive mode implementations

**Visibility**: Public API for CLI operations

#### 2. Commands Module (`src/commands/`)

**Purpose**: Implementation of all CLI commands

**Key Components**:

- `mod.rs` - Module root and command exports
- `project.rs` - Project management commands
- `entity.rs` - Entity management commands
- `generate.rs` - Code generation commands
- `boilerplate.rs` - Boilerplate scaffolding commands
- `scaffold.rs` - Project scaffolding commands
- `test.rs` - Test execution commands
- `build.rs` - Build commands
- `lint.rs` - Linting commands
- `validate_schemas.rs` - Schema validation commands
- `standards.rs` - Standards management commands
- `standards_cli.rs` - Standards CLI interface
- `standards_validation_cli.rs` - Standards validation CLI
- `spec.rs` - Specification commands
- `learning.rs` - Learning system commands
- `document.rs` - Documentation generation commands
- `migrate.rs` - Migration commands
- `archival.rs` - Archival commands
- `portability.rs` - Portability commands
- `snapshot.rs` - Snapshot testing commands
- `generation.rs` - Generation utilities
- `dataset_builder/` - Dataset builder submodule

**Visibility**: Internal to CLI, not exposed in library API

#### 3. Core Module (`src/core/`)

**Purpose**: Core domain models and abstractions

**Key Components**:

- `mod.rs` - Module root and public exports
- `workspace.rs` - Workspace abstraction and identity
- `project.rs` - Project abstraction and metadata
- `entity.rs` - Entity domain model
- `identity.rs` - Identity and namespace management
- `namespace.rs` - Namespace handling
- `versioning.rs` - Version management
- `initialization.rs` - Workspace initialization
- `error.rs` - Core error types
- `tests.rs` - Core module tests

**Visibility**: Public API for domain models

**Key Abstractions**:

```rust
pub trait Workspace {
    fn identity(&self) -> WorkspaceIdentity;
    fn metadata(&self) -> &MetadataStore;
    fn projects(&self) -> Vec<Project>;
}

pub trait Project {
    fn name(&self) -> &str;
    fn metadata(&self) -> &ProjectMetadata;
    fn entities(&self) -> Vec<Entity>;
}
```

#### 4. Infrastructure Module (`src/infrastructure/`)

**Purpose**: Infrastructure layer containing all service implementations

**Key Submodules**:

- `mod.rs` - Module root and public exports
- `generation/` - Code generation engine
  - Template processing
  - Boilerplate application
  - Placeholder substitution
  - Output validation
- `metadata/` - Metadata storage and management
  - Metadata persistence
  - Metadata queries
  - Metadata validation
  - Version tracking
- `governance/` - Governance rules engine
  - Rule definition and storage
  - Rule validation
  - Compliance checking
  - Access control
- `workflow/` - Workflow orchestration
  - Multi-stage workflow execution
  - Approval management
  - State tracking
  - Error recovery
- `learning/` - Learning system
  - Pattern extraction
  - Opportunity identification
  - Proposal generation
  - Impact analysis
- `standards/` - Standards management
  - Standard definition
  - Standard validation
  - Correction suggestion
  - Report generation
- `testing/` - Testing infrastructure
  - Test execution
  - Test result collection
  - Coverage analysis
  - Report generation
- `build/` - Build infrastructure
  - Build execution
  - Build result collection
  - Error analysis
  - Performance tracking
- `migration/` - Migration utilities
  - Schema migration
  - Data migration
  - Rollback support
- `storage/` - Storage abstraction
  - File system operations
  - Metadata storage
  - Cache management
- `boilerplate_management/` - Boilerplate management
  - Boilerplate discovery
  - Boilerplate application
  - Boilerplate validation
- `document_management/` - Document generation
  - Documentation generation
  - Template processing
  - Output formatting
- `llm_integration/` - LLM integration
  - LLM API communication
  - Prompt engineering
  - Response processing
- `mcp/` - Model Context Protocol
  - MCP server implementation
  - Protocol handling
  - Tool registration
- `protocol/` - Protocol definitions
  - Message formats
  - Protocol handlers
  - Serialization
- `telemetry/` - Observability
  - Logging
  - Metrics collection
  - Tracing

**Visibility**: Internal to library, exposed through prelude

#### 5. Utils Module (`src/utils/`)

**Purpose**: Shared utilities and helpers

**Key Components**:

- `mod.rs` - Module root and public exports
- `fs.rs` - File system utilities
  - File operations
  - Directory traversal
  - Path handling
- `exec.rs` - Command execution utilities
  - Process execution
  - Output capture
  - Error handling
- `colors.rs` - Terminal color utilities
  - Color formatting
  - ANSI codes
  - Color detection
- `project.rs` - Project utilities
  - Project discovery
  - Project validation
  - Project metadata

**Visibility**: Public API for utilities

#### 6. Deprecated Module (`src/deprecated/`)

**Purpose**: Deprecated code and legacy implementations with clear migration paths

**Key Components**:

- `mod.rs` - Module root and deprecation documentation
- `DEPRECATION.md` - Deprecation notices and migration guides
- `INVENTORY.md` - Inventory of deprecated items
- `lib.rs` - Legacy library code (deprecated)
- `mod.rs` - Legacy module code (deprecated)
- `modules/` - Deprecated module implementations

**Visibility**: Public API for backward compatibility

**Deprecation Policy**:

- Items are deprecated when better alternatives exist
- Deprecation notices include migration guidance
- Deprecated items receive bug fixes but no new features
- Items are removed after 6-month migration period
- All deprecations are documented with rationale and timeline

### Configuration Directory (`config/`)

**Purpose**: Configuration files for the project

**Contents**:

- `clippy.toml` - Clippy linting configuration
- `rust-toolchain.toml` - Rust toolchain specification
- `.env.example` - Environment variable template
- `insta.yaml` - Snapshot testing configuration

**Usage**: Loaded at build time or runtime as needed

### Resources Directory (`resources/`)

**Purpose**: Resource files including templates, schemas, and examples

**Structure**:

```
resources/
├── templates/          # Code generation templates
│   ├── entity/        # Entity templates
│   ├── service/       # Service templates
│   ├── controller/    # Controller templates
│   └── ...
├── schemas/           # JSON schemas and validation schemas
│   ├── entity.schema.json
│   ├── project.schema.json
│   └── ...
├── examples/          # Example files and configurations
│   ├── project-example/
│   ├── entity-example/
│   └── ...
└── README.md          # Resources documentation
```

**Usage**: Loaded at runtime for template processing and validation

### Tests Directory (`tests/`)

**Purpose**: Integration tests

**Organization**:

- Integration tests for CLI commands
- End-to-end workflow tests
- Cross-module integration tests

### Benchmarks Directory (`benches/`)

**Purpose**: Performance benchmarks

**Organization**:

- Code generation performance
- Metadata query performance
- Validation performance

### Documentation Directory (`docs/`)

**Purpose**: Project documentation

**Contents**:

- Architecture documentation
- API documentation
- User guides
- Developer guides

## Module Visibility and Boundaries

### Public API (Exported from `lib.rs`)

```rust
pub mod core;              // Domain models
pub mod cli;               // CLI framework
pub mod commands;          // Command implementations
pub mod infrastructure;    // Infrastructure services
pub mod utils;             // Utilities
pub mod deprecated;        // Deprecated code (backward compatibility)

pub use infrastructure::governance;
pub use infrastructure::learning;
pub use infrastructure::protocol;
pub use infrastructure::standards;
pub use infrastructure::workflow;

pub mod prelude {
    // Re-exports commonly used types
}
```

### Internal Modules (Not Exported)

- `commands::*` - Command implementations (internal to CLI)
- `infrastructure::*` - Most infrastructure modules (exposed via prelude)
- `cli::interactive::*` - Interactive mode (internal to CLI)
- `deprecated::*` - Deprecated implementations (exported for backward compatibility)

### Module Dependencies

```
main.rs / lib.rs
├── cli/
│   ├── commands/
│   │   ├── core/
│   │   ├── infrastructure/
│   │   ├── utils/
│   │   └── deprecated/ (backward compatibility)
│   ├── core/
│   ├── infrastructure/
│   ├── utils/
│   └── deprecated/
├── commands/
│   ├── core/
│   ├── infrastructure/
│   ├── utils/
│   └── deprecated/
├── core/
├── infrastructure/
│   ├── core/
│   └── utils/
├── utils/
└── deprecated/
    └── (no dependencies on other modules)
```

## Module Documentation Comments

Each module includes documentation comments explaining its purpose:

### Core Module

```rust
/// Core abstractions and traits
///
/// This module contains the fundamental domain models and abstractions
/// that form the foundation of the workspace automation system.
///
/// # Key Types
///
/// - `Workspace` - Workspace abstraction
/// - `Project` - Project abstraction
/// - `Entity` - Entity domain model
/// - `WorkspaceIdentity` - Workspace identity and type
pub mod core;
```

### CLI Module

```rust
/// Command-line interface framework
///
/// This module provides the CLI framework for parsing commands,
/// routing to handlers, and displaying results to users.
///
/// # Key Components
///
/// - `parser` - Command-line argument parsing
/// - `router` - Command routing and dispatch
/// - `error` - CLI error handling
pub mod cli;
```

### Commands Module

```rust
/// Command implementations
///
/// This module contains implementations of all CLI commands,
/// organized by functional area.
///
/// # Command Categories
///
/// - Project management: `project`, `entity`
/// - Code generation: `generate`, `boilerplate`, `scaffold`
/// - Quality: `test`, `build`, `lint`
/// - Standards: `standards`, `standards_cli`
pub mod commands;
```

### Infrastructure Module

```rust
/// Infrastructure layer
///
/// This module contains all service implementations for:
/// - Code generation
/// - Metadata management
/// - Governance enforcement
/// - Workflow orchestration
/// - Learning and analysis
/// - Standards management
pub mod infrastructure;
```

### Utils Module

```rust
/// Shared utilities
///
/// This module provides utility functions for:
/// - File system operations
/// - Command execution
/// - Terminal formatting
/// - Project utilities
pub mod utils;
```

### Deprecated Module

```rust
/// Deprecated code and legacy implementations
///
/// This module contains code that has been deprecated and is scheduled for removal.
/// Users should migrate to the recommended alternatives as documented in the
/// deprecation notices and migration guides.
///
/// # Purpose
///
/// - Maintain backward compatibility during transition period
/// - Provide clear migration paths for legacy code
/// - Isolate deprecated code for easier cleanup
/// - Centralize deprecation information
///
/// # Deprecation Timeline
///
/// - Current Status: Deprecated items are isolated in this module
/// - Migration Period: 6 months from deprecation announcement
/// - Removal: Items will be removed in the next major version
/// - Support: Deprecated items receive bug fixes but no new features
pub mod deprecated;
```

## Import Paths and Module Access

### From Binary (`main.rs`)

```rust
mod cli;
mod commands;
mod core;
mod infrastructure;
mod utils;

// Direct access to modules
use cli::parser;
use commands::project;
use core::workspace;
use infrastructure::generation;
use utils::fs;
```

### From Library (`lib.rs`)

```rust
pub mod core;
pub mod cli;
pub mod commands;
pub mod infrastructure;
pub mod utils;

// Re-exports for convenience
pub use infrastructure::governance;
pub use infrastructure::learning;

// Prelude for common types
pub mod prelude {
    pub use crate::infrastructure::generation::prelude::*;
}
```

### From Tests

```rust
use automation::core::workspace;
use automation::infrastructure::generation;
use automation::prelude::*;
```

## Circular Dependency Prevention

**Design Principles**:

1. **Layered Architecture**: Dependencies flow downward
   - CLI depends on Commands, Core, Infrastructure, Utils
   - Commands depend on Core, Infrastructure, Utils
   - Infrastructure depends on Core, Utils
   - Core depends on Utils only
   - Utils has no dependencies on other modules

2. **No Circular Dependencies**: Verified by Rust compiler
   - Each module has clear responsibilities
   - Dependencies are explicit and acyclic
   - Trait-based abstractions prevent tight coupling

3. **Module Boundaries**: Clear separation of concerns
   - CLI handles user interaction
   - Commands implement business logic
   - Core defines domain models
   - Infrastructure provides services
   - Utils provides helpers

## Configuration File Locations

### Build Configuration

- `Cargo.toml` - Package manifest and dependencies
- `Cargo.lock` - Dependency lock file
- `config/rust-toolchain.toml` - Rust toolchain version

### Linting Configuration

- `config/clippy.toml` - Clippy linting rules

### Testing Configuration

- `config/insta.yaml` - Snapshot testing configuration

### Environment Configuration

- `config/.env.example` - Environment variable template

## Resource File Locations

### Templates

- `resources/templates/` - Code generation templates
  - Entity templates
  - Service templates
  - Controller templates
  - Other domain-specific templates

### Schemas

- `resources/schemas/` - JSON schemas for validation
  - Entity schema
  - Project schema
  - Workspace schema
  - Other validation schemas

### Examples

- `resources/examples/` - Example files and configurations
  - Project examples
  - Entity examples
  - Configuration examples

---

## 14. Glossary

| Term | Definition |
|------|-----------|
| **AutoHelper** | The workspace automation tool (CLI and system) |
| **Boilerplate** | Pre-built project scaffolding for specific technology stacks |
| **Generation Engine** | Component that performs code generation from templates |
| **Governance Engine** | Component that enforces workspace rules and compliance |
| **Metadata** | Project configuration containing architecture, entities, events, APIs |
| **Metadata Store** | Storage system that maintains all project and workspace metadata |
| **Project** | Independent application or service with its own architecture |
| **Template** | Code patterns and snippets for specific components |
| **Workspace** | Multi-project development environment with shared resources |
| **Workspace Identity** | Type declaration (personal, commercial, open-source) affecting behavior |

---

## Appendix: Component Interaction Diagrams

### Entity Creation Flow

```mermaid
flowchart TD
    A[Developer: Add Entity] --> B[CLI: Parse Command]
    B --> C[Workflow: Start Entity Addition]
    C --> D[AI: Analyze Entity]
    D --> E[Workflow: Ask Clarification]
    E --> F[Developer: Provide Details]
    F --> G[AI: Refine Entity]
    G --> H[Generator: Generate CRUD]
    H --> I[Generator: Generate GraphQL]
    I --> J[Generator: Generate Migration]
    J --> K[Validator: Validate Output]
    K --> L{Valid?}
    L -->|No| M[Report Errors]
    M --> N[End - Failed]
    L -->|Yes| O[Metadata: Update]
    O --> P[Audit: Log Operation]
    P --> Q[End - Success]
```

### Learning Cycle Flow

```mermaid
flowchart TD
    A[Learning System: Start Cycle] --> B[Scan All Projects]
    B --> C[Extract Patterns]
    C --> D[Identify Opportunities]
    D --> E[Generate Proposals]
    E --> F[Analyze Impact]
    F --> G[Present to Developer]
    G --> H{Approved?}
    H -->|Rejected| I[End - Rejected]
    H -->|Approved| J[Apply Changes]
    J --> K[Update Templates]
    K --> L[Update Boilerplates]
    L --> M[Update Rules]
    M --> N[Validate Changes]
    N --> O{Valid?}
    O -->|No| P[Rollback]
    P --> I
    O -->|Yes| Q[Document Changes]
    Q --> R[End - Success]
```

---

## Document Information

- **Version**: 1.0.0
- **Last Updated**: November 17, 2025
- **Author**: AutoHelper Architecture Team
- **Status**: Active
- **Related Documents**:
  - `.kiro/specs/workspace-automation-workflows/requirements.md`
  - `.kiro/specs/workspace-automation-workflows/design.md`
  - `.kiro/specs/workspace-automation-workflows/tasks.md`
