# AutoHelper Component Diagrams

This document provides detailed component diagrams for the AutoHelper system architecture.

## System Context Diagram

Shows AutoHelper within the broader workspace ecosystem.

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

## Container Architecture Diagram

Shows major containers and their interactions.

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

## Component Diagram: Generation Engine

Shows internal structure of the Generation Engine.

```mermaid
C4Component
    title Generation Engine Components

    Component(gen_orchestrator, "Generation Orchestrator", "Coordinates generation process")
    Component(template_engine, "Template Engine", "Applies templates and substitutions")
    Component(boilerplate_applier, "Boilerplate Applier", "Applies project scaffolding")
    Component(transformer, "Code Transformer", "Applies transformations")
    Component(gen_validator, "Generation Validator", "Validates generated code")
    Component(metadata_writer, "Metadata Writer", "Updates metadata after generation")

    Rel(gen_orchestrator, template_engine, "Uses")
    Rel(gen_orchestrator, boilerplate_applier, "Uses")
    Rel(gen_orchestrator, transformer, "Uses")
    Rel(gen_orchestrator, gen_validator, "Uses")
    Rel(gen_orchestrator, metadata_writer, "Uses")
```

## Component Diagram: Governance Engine

Shows internal structure of the Governance Engine.

```mermaid
C4Component
    title Governance Engine Components

    Component(rule_engine, "Rule Engine", "Evaluates governance rules")
    Component(access_control, "Access Control Manager", "Manages role-based access")
    Component(compliance_validator, "Compliance Validator", "Validates compliance requirements")
    Component(security_enforcer, "Security Enforcer", "Enforces security constraints")
    Component(isolation_enforcer, "Isolation Enforcer", "Enforces project isolation")

    Rel(rule_engine, access_control, "Uses")
    Rel(rule_engine, compliance_validator, "Uses")
    Rel(rule_engine, security_enforcer, "Uses")
    Rel(rule_engine, isolation_enforcer, "Uses")
```

## Component Diagram: Workflow Engine

Shows internal structure of the Workflow Engine.

```mermaid
C4Component
    title Workflow Engine Components

    Component(workflow_orchestrator, "Workflow Orchestrator", "Coordinates workflow phases")
    Component(phase_handler, "Phase Handler", "Handles individual workflow phases")
    Component(approval_manager, "Approval Manager", "Manages approval pipeline")
    Component(error_handler, "Error Handler", "Handles errors and rollback")
    Component(state_manager, "State Manager", "Manages workflow state")

    Rel(workflow_orchestrator, phase_handler, "Uses")
    Rel(workflow_orchestrator, approval_manager, "Uses")
    Rel(workflow_orchestrator, error_handler, "Uses")
    Rel(workflow_orchestrator, state_manager, "Uses")
```

## Component Diagram: Learning System

Shows internal structure of the Learning System.

```mermaid
C4Component
    title Learning System Components

    Component(pattern_analyzer, "Pattern Analyzer", "Extracts patterns from projects")
    Component(improvement_proposer, "Improvement Proposer", "Generates improvement proposals")
    Component(impact_analyzer, "Impact Analyzer", "Analyzes impact of changes")
    Component(learning_validator, "Learning Validator", "Validates learning results")
    Component(learning_applier, "Learning Applier", "Applies approved changes")

    Rel(pattern_analyzer, improvement_proposer, "Feeds")
    Rel(improvement_proposer, impact_analyzer, "Feeds")
    Rel(impact_analyzer, learning_validator, "Feeds")
    Rel(learning_validator, learning_applier, "Feeds")
```

## Deployment Architecture Diagram

Shows how AutoHelper is deployed in the workspace.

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

## Data Flow Diagrams

### Code Generation Data Flow

```mermaid
flowchart LR
    A[Developer Input] --> B[CLI Parser]
    B --> C[Metadata Reader]
    C --> D[Template Loader]
    D --> E[Template Engine]
    E --> F[Boilerplate Applier]
    F --> G[Code Transformer]
    G --> H[Validator]
    H --> I{Valid?}
    I -->|No| J[Error Report]
    I -->|Yes| K[File Writer]
    K --> L[Metadata Writer]
    L --> M[Audit Logger]
    M --> N[Success Result]
```

### Metadata Update Data Flow

```mermaid
flowchart LR
    A[Change Request] --> B[Governance Check]
    B --> C{Compliant?}
    C -->|No| D[Reject]
    C -->|Yes| E[Metadata Validator]
    E --> F{Valid?}
    F -->|No| G[Reject]
    F -->|Yes| H[Atomic Update]
    H --> I[Audit Log]
    I --> J[Success]
```

### Learning Cycle Data Flow

```mermaid
flowchart LR
    A[All Projects] --> B[Pattern Analyzer]
    B --> C[Pattern Database]
    C --> D[Improvement Proposer]
    D --> E[Impact Analyzer]
    E --> F[Developer Review]
    F --> G{Approved?}
    G -->|No| H[Reject]
    G -->|Yes| I[Apply Changes]
    I --> J[Validate]
    J --> K{Valid?}
    K -->|No| L[Rollback]
    K -->|Yes| M[Success]
```

## Sequence Diagrams

### Project Creation Sequence

```mermaid
sequenceDiagram
    participant Developer
    participant CLI
    participant Workflow
    participant AI
    participant Generator
    participant Metadata
    participant Audit

    Developer->>CLI: wst project create
    CLI->>Workflow: Start workflow
    Workflow->>AI: Request analysis
    AI->>Workflow: Return analysis
    Workflow->>Developer: Ask clarification
    Developer->>Workflow: Provide answers
    Workflow->>AI: Request refinement
    AI->>Workflow: Return refined model
    Workflow->>Generator: Request generation
    Generator->>Generator: Generate code
    Generator->>Metadata: Update metadata
    Workflow->>Developer: Request approval
    Developer->>Workflow: Approve
    Workflow->>Metadata: Finalize metadata
    Workflow->>Audit: Log operation
    Workflow->>CLI: Return result
    CLI->>Developer: Display success
```

### Entity Addition Sequence

```mermaid
sequenceDiagram
    participant Developer
    participant CLI
    participant Generator
    participant Validator
    participant Metadata
    participant Audit

    Developer->>CLI: wst entity add
    CLI->>Generator: Request CRUD generation
    Generator->>Generator: Generate endpoints
    Generator->>Generator: Generate GraphQL
    Generator->>Generator: Generate migration
    Generator->>Validator: Validate output
    Validator->>Validator: Check syntax
    Validator->>Validator: Check schemas
    Validator->>Generator: Return validation
    Generator->>Metadata: Update metadata
    Metadata->>Metadata: Atomic update
    Metadata->>Audit: Log change
    Generator->>CLI: Return result
    CLI->>Developer: Display success
```

### Approval Pipeline Sequence

```mermaid
sequenceDiagram
    participant Developer
    participant Workflow
    participant Approver
    participant Governance
    participant Metadata
    participant Audit

    Developer->>Workflow: Request generation
    Workflow->>Governance: Check approval required
    Governance->>Workflow: Approval required
    Workflow->>Approver: Create approval request
    Approver->>Workflow: Review changes
    Approver->>Workflow: Approve
    Workflow->>Governance: Validate approval
    Governance->>Workflow: Approval valid
    Workflow->>Metadata: Apply changes
    Metadata->>Audit: Log approval
    Workflow->>Developer: Notify success
```

## State Diagrams

### Workflow State Machine

```mermaid
stateDiagram-v2
    [*] --> Request
    Request --> Analysis
    Analysis --> Clarification
    Clarification --> Refinement
    Refinement --> Generation
    Generation --> Validation
    Validation --> Approval
    Approval --> Execution
    Execution --> Complete
    Complete --> [*]
    
    Clarification --> Analysis: More clarification needed
    Validation --> Generation: Validation failed
    Approval --> Execution: Approved
    Approval --> Rejected: Rejected
    Rejected --> [*]
```

### Project Lifecycle State Machine

```mermaid
stateDiagram-v2
    [*] --> Creation
    Creation --> Active
    Active --> Evolution
    Evolution --> Active
    Active --> Archived
    Archived --> [*]
```

### Workspace State Machine

```mermaid
stateDiagram-v2
    [*] --> Operational
    Operational --> Evolution
    Evolution --> Locked
    Locked --> Operational
    Operational --> Deprecation
    Deprecation --> [*]
```

## Entity-Relationship Diagram

### Workspace Metadata Model

```mermaid
erDiagram
    WORKSPACE ||--o{ PROJECT : contains
    WORKSPACE ||--o{ TEMPLATE : has
    WORKSPACE ||--o{ BOILERPLATE : has
    WORKSPACE ||--o{ GOVERNANCE_RULE : defines
    
    PROJECT ||--o{ ENTITY : contains
    PROJECT ||--o{ API : contains
    PROJECT ||--o{ EVENT : contains
    PROJECT ||--o{ INTEGRATION : contains
    
    ENTITY ||--o{ ATTRIBUTE : has
    ENTITY ||--o{ RELATIONSHIP : has
    
    API ||--o{ ENDPOINT : has
    ENDPOINT ||--o{ PARAMETER : has
    
    TEMPLATE ||--o{ PLACEHOLDER : has
    BOILERPLATE ||--o{ FILE : contains
    
    GOVERNANCE_RULE ||--o{ CONSTRAINT : defines
```

## Integration Points Diagram

### External System Integration

```mermaid
graph TB
    AutoHelper["AutoHelper"]
    
    Kiro["Kiro IDE"]
    VCS["Version Control"]
    CICD["CI/CD Pipeline"]
    LLM["Local LLM"]
    
    AutoHelper -->|MCP Protocol| Kiro
    AutoHelper -->|Git Operations| VCS
    AutoHelper -->|Generate Config| CICD
    AutoHelper -->|Optional Refinement| LLM
    
    Kiro -->|Display Results| Developer["Developer"]
    VCS -->|Store Code| Developer
    CICD -->|Build & Deploy| Ops["Operations"]
    LLM -->|Refine Code| Developer
```

---

## Document Information

- **Version**: 1.0.0
- **Last Updated**: November 17, 2025
- **Author**: AutoHelper Architecture Team
- **Status**: Active
- **Related Documents**: 
  - `automation/ARCHITECTURE.md`
  - `.kiro/specs/workspace-automation-workflows/design.md`
