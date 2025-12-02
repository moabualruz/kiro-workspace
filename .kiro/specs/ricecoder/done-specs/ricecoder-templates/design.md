# Code Templates - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha

**Parent Spec**: `.kiro/specs/ricecoder-generation/`

---

## Overview

Code Templates provides a template engine for code generation with variable substitution and conditional logic. Templates are implemented as a module within ricecoder-generation, enabling consistent code generation across the system. The system supports multiple naming conventions for placeholders, boilerplate scaffolding from global and project-specific locations, and deterministic code generation.

**Implementation Context**: This design applies to the standalone RiceCoder project (`projects/ricecoder/`), not the automation folder. Templates are implemented in `projects/ricecoder/crates/ricecoder-generation/src/templates/`.

**Key Design Decisions**:

- Templates are stored as files with `.tmpl` extension
- Boilerplate discovery follows precedence: project scope (`./.ricecoder/boilerplates`) > global scope (`~/.ricecoder/boilerplates`)
- All code generation is deterministic (same input always produces identical output)
- Placeholder resolution supports 6 case transformations to handle language-specific naming conventions
- Template caching improves performance for frequently-used templates

## Architecture

Code Templates is implemented as a module within ricecoder-generation:

```
ricecoder-generation/
├── src/
│   ├── lib.rs
│   ├── generator.rs (Code generator)
│   ├── templates/
│   │   ├── mod.rs                    ← Module re-exports
│   │   ├── engine.rs                 ← Template engine (parsing, rendering)
│   │   ├── parser.rs                 ← Template syntax parser
│   │   ├── resolver.rs               ← Placeholder resolution
│   │   ├── boilerplate.rs            ← Boilerplate management
│   │   ├── discovery.rs              ← Boilerplate discovery
│   │   ├── cache.rs                  ← Template caching
│   │   └── error.rs                  ← Error types
│   ├── context_compactor.rs
│   └── token_counter.rs
```

**Integration with ricecoder-generation**: Templates are used by the code generator to produce consistent output. The generator calls the TemplateEngine to render templates with context, which returns formatted code ready for output.

## Components

### TemplateEngine
- Parses template syntax (validates structure)
- Renders templates with context
- Supports conditionals (`{{#if}}...{{/if}}`)
- Supports loops (`{{#each}}...{{/each}}`)
- Supports includes/partials (`{{> partial}}`)
- Integrates with ricecoder-generation system
- **Validates**: Requirements 1.1-1.7

### PlaceholderResolver
- Extracts placeholders from templates
- Validates required placeholders are provided
- Applies case transformations (6 variations)
- Handles nested placeholder resolution
- Supports default values
- **Validates**: Requirements 2.1-2.6

### TemplateLoader
- Loads templates from files (`.tmpl` extension)
- Supports global templates (`~/.ricecoder/templates/`)
- Supports project templates (`./.ricecoder/templates/`)
- Handles template inheritance and includes
- Validates template structure before loading

### BoilerplateDiscovery
- Searches for boilerplates in multiple locations
- Applies precedence: project scope > global scope
- Validates boilerplate structure
- Returns available boilerplates with metadata
- **Validates**: Requirements 4.1-4.3

### BoilerplateManager
- Loads and parses boilerplate definitions
- Prompts for variable customization
- Handles file conflicts (skip/overwrite/merge)
- Validates boilerplate before application
- Supports custom boilerplate creation
- **Validates**: Requirements 3.1-3.6

### TemplateCache
- Caches parsed templates in memory
- Improves performance for frequently-used templates
- Invalidates cache on file changes
- Supports cache statistics and monitoring

### ValidationEngine
- Validates template syntax during parsing
- Checks placeholder references
- Reports clear error messages with line numbers
- Validates boilerplate structure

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

pub struct BoilerplateDiscoveryResult {
    pub boilerplates: Vec<BoilerplateMetadata>,
    pub search_paths: Vec<PathBuf>,
}

pub struct BoilerplateMetadata {
    pub id: String,
    pub name: String,
    pub description: String,
    pub language: String,
    pub source: BoilerplateSource,  // Global or Project
}

pub enum BoilerplateSource {
    Global(PathBuf),
    Project(PathBuf),
}

pub enum ConflictResolution {
    Skip,
    Overwrite,
    Merge,
}
```

## Placeholder Syntax

### Variable Substitution

```text
{{name}}           - lowercase (requirement 2.2)
{{Name}}           - PascalCase (requirement 2.1)
{{NAME}}           - UPPERCASE (requirement 2.3)
{{nameCamel}}      - camelCase (requirement 2.6)
{{name_snake}}     - snake_case (requirement 2.5)
{{name-kebab}}     - kebab-case (requirement 2.4)
```

### Template Logic

```text
{{#if condition}}  - conditional block (requirement 1.3)
{{/if}}

{{#each items}}    - loop block (requirement 1.4)
{{/each}}

{{> partial}}      - include partial (requirement 1.2)
```

**Design Decision**: Placeholder names are case-insensitive internally; the case suffix (e.g., `{{Name}}`, `{{name_snake}}`) determines the output case transformation. This allows a single placeholder value to be used in multiple case variations.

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
**Validates: Requirements 1.1, 1.2, 1.5**

### Property 2: Placeholder Resolution Completeness
*For any* template with placeholders, all required placeholders SHALL be resolved or an error reported.
**Validates: Requirements 1.1, 2.1, 2.2**

### Property 3: Case Transformation Consistency
*For any* placeholder value, applying the same case transformation SHALL produce identical results.
**Validates: Requirements 2.1, 2.2, 2.3, 2.4, 2.5, 2.6**

### Property 4: Boilerplate Idempotence
*For any* boilerplate, scaffolding the same project twice with same inputs SHALL produce identical file structure and content.
**Validates: Requirements 3.1, 3.2, 3.3**

### Property 5: Boilerplate Discovery Precedence
*For any* boilerplate name, when boilerplates exist in both project and global scopes, the project-scoped boilerplate SHALL be discovered and used.
**Validates: Requirements 4.1, 4.2, 4.3**

### Property 6: Template Caching Transparency
*For any* template, rendering from cache SHALL produce identical output to rendering from file.
**Validates: Requirements 1.6**

---

## Error Handling

All errors are explicit and provide clear context to help users understand what went wrong.

```rust
#[derive(Debug, thiserror::Error)]
pub enum TemplateError {
    #[error("Template not found: {0}")]
    NotFound(String),
    
    #[error("Missing required placeholder: {0}")]
    MissingPlaceholder(String),
    
    #[error("Invalid template syntax at line {line}: {message}")]
    InvalidSyntax { line: usize, message: String },
    
    #[error("Render error: {0}")]
    RenderError(String),
    
    #[error("Validation failed: {0}")]
    ValidationFailed(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

#[derive(Debug, thiserror::Error)]
pub enum BoilerplateError {
    #[error("Boilerplate not found: {0}")]
    NotFound(String),
    
    #[error("Invalid boilerplate structure: {0}")]
    InvalidStructure(String),
    
    #[error("File conflict at {path}: {reason}")]
    FileConflict { path: String, reason: String },
    
    #[error("Boilerplate validation failed: {0}")]
    ValidationFailed(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
```

**Design Decision**: Error messages include line numbers for syntax errors (requirement 1.7) and specific context for conflicts (requirement 3.4). This enables users to quickly identify and fix issues.

## Testing Strategy

### Unit Tests
- Template parsing and syntax validation
- Placeholder extraction and validation
- Case transformation for all 6 variations
- Boilerplate discovery and precedence
- Conflict resolution logic
- Error message generation

### Property-Based Tests
- Template rendering determinism (Property 1)
- Placeholder resolution completeness (Property 2)
- Case transformation consistency (Property 3)
- Boilerplate idempotence (Property 4)
- Boilerplate discovery precedence (Property 5)
- Template caching transparency (Property 6)

### Integration Tests
- Full template rendering with conditionals and loops
- Boilerplate scaffolding with file creation
- Template caching and invalidation
- Boilerplate discovery across multiple locations
- Conflict resolution workflows

---

## Dependencies

- `handlebars` or `tera` - Template engine library
- `heck` - Case transformations (PascalCase, snake_case, kebab-case, etc.)
- `serde` - Serialization for boilerplate definitions
- `thiserror` - Error type definitions
- `tokio` - Async runtime (if needed for file I/O)
