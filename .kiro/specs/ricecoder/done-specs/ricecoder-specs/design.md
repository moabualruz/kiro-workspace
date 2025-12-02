# Ricecoder Specification System - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha (1a) - Basic, Beta (1b) - Full with AI-Assisted Writing

---

## Overview

The Specification System manages specs (requirements, design, tasks) and steering documents in the `projects/ricecoder/` project that guide code generation and development. Supports YAML (default) and Markdown formats. Provides spec discovery, loading, validation, querying, AI-assisted spec writing, and spec-driven development workflow capabilities. All specs are stored in `projects/ricecoder/.ricecoder/specs/` and all steering documents are stored in `projects/ricecoder/.ricecoder/steering/`. The system enables developers to create comprehensive specifications through an iterative, AI-assisted process with explicit approval gates between phases (requirements → design → tasks → execution).

## Architecture

```text
┌──────────────────────────────────────────────────────────────────┐
│                      Spec Manager                                 │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │    Spec      │  │   Steering   │  │    Validation        │   │
│  │   Loader     │  │   Loader     │  │    Engine            │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │    Spec      │  │    Spec      │  │    Change            │   │
│  │   Query      │  │   Inheritance│  │    Tracker           │   │
│  │   Engine     │  │   Resolver   │  │                      │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │    YAML      │  │   Markdown   │  │    Template          │   │
│  │   Parser     │  │   Parser     │  │    Resolver          │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
├──────────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐   │
│  │    AI Spec   │  │   Approval   │  │    Workflow          │   │
│  │   Writer     │  │   Manager    │  │    Orchestrator      │   │
│  └──────────────┘  └──────────────┘  └──────────────────────┘   │
└──────────────────────────────────────────────────────────────────┘
```

**Design Rationale**: The architecture separates concerns into four layers:
- **Management Layer**: Coordinates spec operations and lifecycle
- **Query & Inheritance Layer**: Enables spec discovery, filtering, and hierarchical resolution
- **Parsing Layer**: Handles format-specific parsing and serialization
- **AI & Workflow Layer**: Manages AI-assisted spec writing, approval gates, and spec-driven development workflows

## Components

### SpecManager

Central coordinator for spec operations and lifecycle management in `projects/ricecoder/`.

- Discovers specs in `projects/ricecoder/.ricecoder/specs/` directory
- Loads and caches specs
- Manages spec lifecycle (create, update, delete)
- Coordinates with other components

### SpecLoader

Loads specs from files with format detection and parsing.

- Loads specs from files
- Supports YAML and Markdown formats
- Resolves spec references and includes
- Detects and reports format errors

### SpecQueryEngine

Enables efficient spec discovery and filtering.

- Query by name, type, and status
- Filter by priority, phase, and custom criteria
- Resolve spec dependencies
- Detect circular dependencies
- Return metadata (version, author, creation date)

### SpecInheritanceResolver

Manages hierarchical spec resolution with explicit precedence.

- Resolves spec hierarchy (project > feature > task)
- Merges specs with precedence rules
- Validates inheritance chains
- Reports inheritance conflicts

### ChangeTracker

Tracks spec evolution and modifications.

- Records spec changes with timestamps
- Maintains change history
- Tracks rationale for changes
- Links specs to implementation tasks

### SteeringLoader

Loads and merges steering documents for `projects/ricecoder/`.

- Loads from global steering (`.ricecoder/steering/`)
- Loads from project steering in `projects/ricecoder/.ricecoder/steering/`
- Merges with explicit precedence (project > global > defaults)
- Validates steering syntax and semantics

### ValidationEngine

Validates spec structure and semantic correctness.

- Validates spec structure against schema
- Checks required fields
- Validates EARS compliance (for requirements)
- Validates INCOSE semantic rules
- Reports validation errors with file paths and line numbers

### YamlParser

Parses YAML spec files.

- Parses YAML format
- Handles frontmatter
- Supports includes and references
- Preserves formatting for round-trip

### MarkdownParser

Parses Markdown spec files.

- Parses Markdown format
- Extracts structured data from sections
- Handles code blocks and examples
- Preserves formatting for round-trip

### TemplateResolver

Resolves template references and inheritance.

- Resolves template references
- Handles template inheritance
- Merges template configurations
- Supports template variables

### AISpecWriter

Manages AI-assisted spec writing with conversation history and approval gates.

- Guides users through spec phases sequentially (requirements → design → tasks)
- Maintains conversation history for context
- Generates EARS-compliant requirements from user input
- Creates design documents addressing all requirements
- Breaks down work into actionable tasks with dependencies
- Validates specs against EARS and INCOSE rules
- Identifies gaps and suggests required sections
- Manages approval gates between phases
- Integrates with steering context for AI prompts

### ApprovalManager

Manages approval gates and phase transitions.

- Enforces sequential phase progression
- Tracks approval status for each phase
- Prevents phase transitions without explicit approval
- Records approval timestamps and approver information
- Enables rollback to previous phases for revisions

### WorkflowOrchestrator

Orchestrates spec-driven development workflows.

- Links specs to implementation tasks
- Tracks task completion status
- Validates implementation against acceptance criteria
- Manages spec-to-implementation traceability
- Supports iterative refinement with spec updates

## Data Models

```rust
pub struct Spec {
    pub id: String,
    pub name: String,
    pub version: String,
    pub requirements: Vec<Requirement>,
    pub design: Option<Design>,
    pub tasks: Vec<Task>,
    pub metadata: SpecMetadata,
    pub inheritance: Option<SpecInheritance>,
}

pub struct SpecMetadata {
    pub author: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub phase: SpecPhase,
    pub status: SpecStatus,
}

pub enum SpecPhase {
    Discovery,
    Requirements,
    Design,
    Tasks,
    Execution,
}

pub enum SpecStatus {
    Draft,
    InReview,
    Approved,
    Archived,
}

pub struct SpecInheritance {
    pub parent_id: Option<String>,
    pub precedence_level: u32,  // 0=project, 1=feature, 2=task
    pub merged_from: Vec<String>,
}

pub struct Requirement {
    pub id: String,
    pub user_story: String,
    pub acceptance_criteria: Vec<AcceptanceCriterion>,
    pub priority: Priority,
}

pub struct AcceptanceCriterion {
    pub id: String,
    pub when: String,
    pub then: String,
}

pub struct Design {
    pub overview: String,
    pub architecture: String,
    pub components: Vec<Component>,
    pub data_models: Vec<DataModel>,
    pub correctness_properties: Vec<Property>,
}

pub struct Task {
    pub id: String,
    pub description: String,
    pub subtasks: Vec<Task>,
    pub requirements: Vec<String>,
    pub status: TaskStatus,
    pub optional: bool,
}

pub enum TaskStatus {
    NotStarted,
    InProgress,
    Complete,
}

pub struct Steering {
    pub rules: Vec<SteeringRule>,
    pub standards: Vec<Standard>,
    pub templates: Vec<TemplateRef>,
}

pub struct SteeringRule {
    pub id: String,
    pub description: String,
    pub pattern: String,
    pub action: String,
}

pub struct SpecChange {
    pub id: String,
    pub spec_id: String,
    pub timestamp: DateTime<Utc>,
    pub author: Option<String>,
    pub rationale: String,
    pub changes: Vec<ChangeDetail>,
}

pub struct ChangeDetail {
    pub field: String,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
}

pub struct ConversationMessage {
    pub id: String,
    pub spec_id: String,
    pub role: MessageRole,  // User, Assistant, System
    pub content: String,
    pub timestamp: DateTime<Utc>,
}

pub enum MessageRole {
    User,
    Assistant,
    System,
}

pub struct ApprovalGate {
    pub phase: SpecPhase,
    pub approved: bool,
    pub approved_at: Option<DateTime<Utc>>,
    pub approved_by: Option<String>,
    pub feedback: Option<String>,
}

pub struct SpecWritingSession {
    pub id: String,
    pub spec_id: String,
    pub phase: SpecPhase,
    pub conversation_history: Vec<ConversationMessage>,
    pub approval_gates: Vec<ApprovalGate>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct SpecQuery {
    pub name: Option<String>,
    pub spec_type: Option<SpecType>,
    pub status: Option<SpecStatus>,
    pub priority: Option<Priority>,
    pub phase: Option<SpecPhase>,
    pub custom_filters: Vec<(String, String)>,
}

pub enum SpecType {
    Feature,
    Component,
    Task,
}
```

## Spec Format (YAML)

Specs in `projects/ricecoder/.ricecoder/specs/` use the following YAML format:

```yaml
# projects/ricecoder/.ricecoder/specs/spec.yaml
id: feature-name
name: Feature Name
version: "1.0"

metadata:
  author: "Developer Name"
  phase: requirements
  status: approved
  inheritance:
    parent_id: null
    precedence_level: 0  # 0=project, 1=feature, 2=task

requirements:
  - id: REQ-1
    user_story: "As a user, I want..."
    acceptance_criteria:
      - id: AC-1.1
        when: "user does X"
        then: "system does Y"
    priority: must

design:
  overview: "High-level description"
  architecture: |
    Component diagram...
  components:
    - name: ComponentA
      description: "..."
  correctness_properties:
    - id: PROP-1
      description: "For any X, Y holds"
      validates: [REQ-1.1]

tasks:
  - id: "1"
    description: "Implement feature"
    subtasks:
      - id: "1.1"
        description: "Create module"
        requirements: [REQ-1]
```

**Design Rationale**: YAML is the default format for human readability and editability in `projects/ricecoder/.ricecoder/specs/`. Metadata includes author, phase, and status to support spec lifecycle tracking. Inheritance fields enable hierarchical spec resolution.

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Spec Parsing Round-Trip

*For any* valid spec in YAML or Markdown format, parsing and serializing SHALL produce semantically equivalent output.

**Validates: Requirements 1.1, 1.2, 1.4**

### Property 2: Steering Merge Consistency

*For any* global and project steering documents, merging SHALL produce consistent rules with project taking precedence over global, and global taking precedence over defaults.

**Validates: Requirements 5.4, 5.6**

### Property 3: Validation Completeness

*For any* spec, validation SHALL detect all structural errors and report them with specific file paths and line numbers.

**Validates: Requirements 1.5, 1.6**

### Property 4: Spec Inheritance Precedence

*For any* spec hierarchy (project > feature > task), resolving inheritance SHALL apply precedence rules consistently, with higher-level specs overriding lower-level specs.

**Validates: Requirements 1.7**

### Property 5: Circular Dependency Detection

*For any* set of specs with dependencies, the system SHALL detect and report all circular dependencies with affected spec IDs.

**Validates: Requirements 2.5**

### Property 6: Query Result Consistency

*For any* query with filters, the system SHALL return only specs matching all filter criteria, and results SHALL be consistent across multiple executions with identical input.

**Validates: Requirements 2.1, 2.2**

### Property 7: Phase Progression Enforcement

*For any* spec writing session, phase transitions SHALL only occur after explicit approval of the current phase, and phases SHALL progress sequentially (requirements → design → tasks).

**Validates: Requirements 3.1, 3.8**

### Property 8: Conversation History Preservation

*For any* spec writing session, all conversation messages SHALL be preserved with timestamps and roles, enabling context recovery and audit trails.

**Validates: Requirements 3.7, 3.11**

### Property 9: EARS Compliance Validation

*For any* requirement generated by the AI, validation SHALL verify EARS pattern compliance (Ubiquitous, Event-driven, State-driven, Unwanted event, Optional feature, or Complex).

**Validates: Requirements 3.3, 3.9**

### Property 10: Steering Context Integration

*For any* AI prompt generation, steering context from `projects/ricecoder/.ricecoder/steering/` SHALL be included with project steering taking precedence over global steering.

**Validates: Requirements 5.5, 5.6**

### Property 11: Spec-to-Task Traceability

*For any* implementation task, there SHALL be explicit links to acceptance criteria from the requirements document, enabling validation of implementation against requirements.

**Validates: Requirements 4.4, 4.5**

---

## Spec Querying and Discovery

The SpecQueryEngine enables efficient spec discovery and filtering:

**Query Capabilities**:
- Query by name (exact or partial match)
- Filter by type (Feature, Component, Task)
- Filter by status (Draft, InReview, Approved, Archived)
- Filter by priority (Must, Should, Could)
- Filter by phase (Discovery, Requirements, Design, Tasks, Execution)
- Support custom filter criteria

**Dependency Resolution**:
- Identify all dependencies for a given spec
- Detect circular dependencies
- Report dependency chains
- Validate dependency integrity

**Metadata Retrieval**:
- Return spec version, author, creation date, update date
- Include phase and status information
- Provide inheritance information

---

## Spec Inheritance and Hierarchy

Specs in `projects/ricecoder/` support hierarchical inheritance with explicit precedence:

**Hierarchy Levels** (highest to lowest precedence):
1. Project-level specs (`projects/ricecoder/.ricecoder/specs/`)
2. Feature-level specs (`projects/ricecoder/.ricecoder/specs/feature-name/`)
3. Task-level specs (`projects/ricecoder/.ricecoder/specs/feature-name/task-name/`)

**Inheritance Resolution**:
- Child specs inherit from parent specs
- Child specs can override parent values
- Merging follows explicit precedence rules
- Conflicts are reported with clear messages

**Design Rationale**: Hierarchical specs enable reuse and consistency while allowing flexibility for specific contexts. Explicit precedence prevents ambiguity.

---

## Change Tracking

The ChangeTracker maintains spec evolution history:

**Change Recording**:
- Record all spec modifications with timestamps
- Track author information
- Capture rationale for changes
- Maintain detailed change history

**Change Details**:
- Field-level change tracking
- Old and new values
- Change type (added, modified, deleted)

**Integration with Development**:
- Link specs to implementation tasks
- Track task completion status
- Validate implementation against requirements

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum SpecError {
    #[error("Spec not found: {0}")]
    NotFound(String),
    
    #[error("Invalid spec format: {0}")]
    InvalidFormat(String),
    
    #[error("Validation failed: {0:?}")]
    ValidationFailed(Vec<ValidationError>),
    
    #[error("Parse error at {path}:{line}: {message}")]
    ParseError {
        path: String,
        line: usize,
        message: String,
    },
    
    #[error("Circular dependency detected: {0:?}")]
    CircularDependency(Vec<String>),
    
    #[error("Inheritance conflict: {0}")]
    InheritanceConflict(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub struct ValidationError {
    pub path: String,
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub severity: Severity,
}

pub enum Severity {
    Error,
    Warning,
    Info,
}
```

**Design Rationale**: Errors include file paths and line numbers to enable precise error reporting. Specific error types (CircularDependency, InheritanceConflict) help users understand and fix issues.

## AI-Assisted Spec Writing Workflow

The system guides users through spec creation with AI assistance and explicit approval gates:

**Phase 1: Requirements**
- User provides initial feature idea
- AI expands with research findings and context
- System generates EARS-compliant requirements
- User reviews and approves requirements

**Phase 2: Design**
- AI generates design document addressing all requirements
- System validates design completeness
- User reviews and approves design

**Phase 3: Tasks**
- AI breaks down design into actionable tasks
- System validates task dependencies and traceability
- User reviews and approves tasks

**Phase 4: Execution**
- System links tasks to implementation
- Tracks task completion and validates against acceptance criteria
- Enables iterative refinement with spec updates

**Key Features**:
- Conversation history maintained throughout session
- Approval gates prevent phase transitions without explicit approval
- EARS and INCOSE validation as specs are written
- Gap identification and suggestions for missing sections
- Change tracking with timestamps and rationale

## Steering Context Integration

Steering documents guide AI behavior and code generation:

**Steering Loading**:
- Load from `projects/ricecoder/.ricecoder/steering/` (project-level)
- Load from global steering (workspace-level)
- Merge with project taking precedence over global

**Steering Application**:
- Include steering context in all AI prompts
- Apply steering rules to generated code
- Validate generated code against steering standards
- Support steering-driven code generation

## Testing Strategy

### Unit Tests

- YAML parsing and serialization
- Markdown parsing and serialization
- Validation rule enforcement
- Query filtering and sorting
- Inheritance resolution
- Change tracking
- EARS compliance validation
- Phase progression logic

### Property-Based Tests

- **Property 1**: Spec parsing round-trip (YAML and Markdown)
- **Property 2**: Steering merge consistency
- **Property 3**: Validation completeness
- **Property 4**: Spec inheritance precedence
- **Property 5**: Circular dependency detection
- **Property 6**: Query result consistency
- **Property 7**: Phase progression enforcement
- **Property 8**: Conversation history preservation
- **Property 9**: EARS compliance validation
- **Property 10**: Steering context integration
- **Property 11**: Spec-to-task traceability

### Integration Tests

- Full spec loading workflow
- Steering application to specs
- Spec discovery and querying
- Inheritance resolution with multiple levels
- Change tracking and history
- AI-assisted spec writing workflow with approval gates
- Spec-to-task linking and traceability
- Steering context in AI prompts

---

## Dependencies

- `serde` - Serialization framework
- `serde_yaml` - YAML parsing and serialization
- `pulldown-cmark` - Markdown parsing
- `regex` - Pattern matching for validation
- `chrono` - Timestamp handling
- `thiserror` - Error type derivation
- `proptest` - Property-based testing
