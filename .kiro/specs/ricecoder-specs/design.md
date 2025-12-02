# Ricecoder Specification System - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha (1a) - Basic, Beta (1b) - Full with AI-Assisted Writing

---

## Overview

The Specification System manages specs (requirements, design, tasks) and steering documents in the `projects/ricecoder/` project that guide code generation. Supports YAML (default) and Markdown formats. Provides spec discovery, loading, validation, querying, and AI-assisted spec writing capabilities to enable spec-driven development workflows. All specs are stored in `projects/ricecoder/.ricecoder/specs/` and all steering documents are stored in `projects/ricecoder/.ricecoder/steering/`.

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
└──────────────────────────────────────────────────────────────────┘
```

**Design Rationale**: The architecture separates concerns into three layers:
- **Management Layer**: Coordinates spec operations and lifecycle
- **Query & Inheritance Layer**: Enables spec discovery, filtering, and hierarchical resolution
- **Parsing Layer**: Handles format-specific parsing and serialization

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

## Testing Strategy

### Unit Tests

- YAML parsing and serialization
- Markdown parsing and serialization
- Validation rule enforcement
- Query filtering and sorting
- Inheritance resolution
- Change tracking

### Property-Based Tests

- **Property 1**: Spec parsing round-trip (YAML and Markdown)
- **Property 2**: Steering merge consistency
- **Property 3**: Validation completeness
- **Property 4**: Spec inheritance precedence
- **Property 5**: Circular dependency detection
- **Property 6**: Query result consistency

### Integration Tests

- Full spec loading workflow
- Steering application to specs
- Spec discovery and querying
- Inheritance resolution with multiple levels
- Change tracking and history

---

## Dependencies

- `serde` - Serialization framework
- `serde_yaml` - YAML parsing and serialization
- `pulldown-cmark` - Markdown parsing
- `regex` - Pattern matching for validation
- `chrono` - Timestamp handling
- `thiserror` - Error type derivation
- `proptest` - Property-based testing
