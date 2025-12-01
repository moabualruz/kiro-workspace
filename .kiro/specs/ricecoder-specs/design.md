# Ricecoder Specification System - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Overview

The Specification System manages specs (requirements, design, tasks) and steering documents that guide code generation. Supports YAML (default) and Markdown formats.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                    Spec Manager                              │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    Spec     │  │  Steering   │  │    Validation       │ │
│  │   Loader    │  │   Loader    │  │    Engine           │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    YAML     │  │  Markdown   │  │    Template         │ │
│  │   Parser    │  │   Parser    │  │    Resolver         │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### SpecManager
- Central coordinator for spec operations
- Manages spec lifecycle
- Handles spec discovery

### SpecLoader
- Loads specs from files
- Supports YAML and Markdown
- Resolves spec references

### SteeringLoader
- Loads steering documents
- Merges global and project steering
- Applies steering rules

### ValidationEngine
- Validates spec structure
- Checks required fields
- Reports validation errors

### YamlParser
- Parses YAML spec files
- Handles frontmatter
- Supports includes

### MarkdownParser
- Parses Markdown spec files
- Extracts structured data
- Handles code blocks

### TemplateResolver
- Resolves template references
- Handles inheritance
- Merges configurations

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
```

## Spec Format (YAML)

```yaml
# spec.yaml
id: feature-name
name: Feature Name
version: "1.0"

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

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Spec Parsing Round-Trip
*For any* valid spec, parsing and serializing SHALL produce semantically equivalent output.
**Validates: Requirements 1.1, 1.2**

### Property 2: Steering Merge Consistency
*For any* global and project steering, merging SHALL produce consistent rules with project taking precedence.
**Validates: Requirements 2.1, 2.2**

### Property 3: Validation Completeness
*For any* spec, validation SHALL detect all structural errors and report them clearly.
**Validates: Requirements 3.1, 3.2**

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
    
    #[error("Parse error: {0}")]
    ParseError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub struct ValidationError {
    pub path: String,
    pub message: String,
    pub severity: Severity,
}
```

## Testing Strategy

### Unit Tests
- YAML parsing tests
- Markdown parsing tests
- Validation tests

### Property-Based Tests
- Spec parsing round-trip
- Steering merge consistency
- Validation completeness

### Integration Tests
- Full spec loading
- Steering application

---

## Dependencies

- `serde` - Serialization
- `serde_yaml` - YAML parsing
- `pulldown-cmark` - Markdown parsing
- `regex` - Pattern matching
