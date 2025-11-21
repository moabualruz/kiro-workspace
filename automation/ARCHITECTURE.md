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

## 9. Architecture Decisions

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

## 10. Quality Requirements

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

## 11. Risks and Technical Debt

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

## 12. Glossary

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
