# Ricecoder Templates & Boilerplates - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Overview

The Templates module provides a template engine for code generation and boilerplate management for project scaffolding. Supports multiple languages and placeholder substitution.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                   Template Manager                           │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │  Template   │  │ Boilerplate │  │    Placeholder      │ │
│  │   Engine    │  │   Manager   │  │    Resolver         │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │  Template   │  │   Output    │  │    Validation       │ │
│  │   Loader    │  │  Formatter  │  │    Engine           │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### TemplateManager
- Central coordinator for template operations
- Manages template discovery
- Handles template caching

### TemplateEngine
- Renders templates with context
- Supports conditionals and loops
- Handles includes

### BoilerplateManager
- Manages project scaffolds
- Handles boilerplate discovery
- Supports customization

### PlaceholderResolver
- Resolves placeholder values
- Supports case transformations
- Handles nested placeholders

### TemplateLoader
- Loads templates from files
- Supports global and project templates
- Handles template inheritance

### OutputFormatter
- Formats generated output
- Language-specific formatting
- Preserves indentation

### ValidationEngine
- Validates generated code
- Checks syntax
- Reports errors

## Data Models

```rust
pub struct Template {
    pub id: String,
    pub name: String,
    pub language: String,
    pub content: String,
    pub placeholders: Vec<Placeholder>,
    pub metadata: TemplateMetadata,
}

pub struct Placeholder {
    pub name: String,
    pub description: String,
    pub default: Option<String>,
    pub required: bool,
    pub transformations: Vec<CaseTransform>,
}

pub enum CaseTransform {
    PascalCase,    // {{Name}}
    CamelCase,     // {{nameCamel}}
    SnakeCase,     // {{name_snake}}
    KebabCase,     // {{name-kebab}}
    UpperCase,     // {{NAME}}
    LowerCase,     // {{name}}
}

pub struct TemplateContext {
    pub values: HashMap<String, String>,
    pub options: RenderOptions,
}

pub struct RenderOptions {
    pub format_output: bool,
    pub validate_syntax: bool,
    pub preserve_whitespace: bool,
}

pub struct Boilerplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub language: String,
    pub files: Vec<BoilerplateFile>,
    pub dependencies: Vec<Dependency>,
    pub scripts: Vec<Script>,
}

pub struct BoilerplateFile {
    pub path: String,
    pub template: String,
    pub condition: Option<String>,
}

pub struct RenderResult {
    pub content: String,
    pub warnings: Vec<String>,
    pub placeholders_used: Vec<String>,
}
```

## Placeholder Syntax

```text
{{name}}           - lowercase
{{Name}}           - PascalCase
{{NAME}}           - UPPERCASE
{{nameCamel}}      - camelCase
{{name_snake}}     - snake_case
{{name-kebab}}     - kebab-case

{{#if condition}}  - conditional
{{/if}}

{{#each items}}    - loop
{{/each}}

{{> partial}}      - include partial
```

## Template Example

```rust
// templates/rust/struct.rs.tmpl
/// {{description}}
#[derive(Debug, Clone)]
pub struct {{Name}} {
    {{#each fields}}
    pub {{name}}: {{type}},
    {{/each}}
}

impl {{Name}} {
    pub fn new({{#each fields}}{{name}}: {{type}}{{#unless @last}}, {{/unless}}{{/each}}) -> Self {
        Self {
            {{#each fields}}
            {{name}},
            {{/each}}
        }
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Template Rendering Determinism
*For any* template and context, rendering SHALL produce identical output for identical inputs.
**Validates: Requirements 1.1, 1.2**

### Property 2: Placeholder Resolution Completeness
*For any* template with placeholders, all required placeholders SHALL be resolved or an error reported.
**Validates: Requirements 2.1, 2.2**

### Property 3: Case Transformation Consistency
*For any* placeholder value, applying the same case transformation SHALL produce identical results.
**Validates: Requirements 2.3**

### Property 4: Boilerplate Idempotence
*For any* boilerplate, scaffolding the same project twice with same inputs SHALL produce identical file structure.
**Validates: Requirements 3.1, 3.2**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum TemplateError {
    #[error("Template not found: {0}")]
    NotFound(String),
    
    #[error("Missing placeholder: {0}")]
    MissingPlaceholder(String),
    
    #[error("Invalid template syntax: {0}")]
    InvalidSyntax(String),
    
    #[error("Render error: {0}")]
    RenderError(String),
    
    #[error("Validation failed: {0}")]
    ValidationFailed(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
```

## Testing Strategy

### Unit Tests
- Template parsing tests
- Placeholder resolution tests
- Case transformation tests

### Property-Based Tests
- Template rendering determinism
- Placeholder resolution completeness
- Case transformation consistency
- Boilerplate idempotence

### Integration Tests
- Full template rendering
- Boilerplate scaffolding

---

## Dependencies

- `handlebars` or `tera` - Template engine
- `heck` - Case transformations
- `serde` - Serialization
