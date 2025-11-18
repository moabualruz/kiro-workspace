# Boilerplate Applier Research Summary

## Design Sections Reviewed

### Design Section 11: Code Generation System

- Boilerplate application is core to deterministic code generation
- Boilerplates provide pre-built project scaffolding for specific technology stacks
- Boilerplate versioning is required for compatibility tracking
- Boilerplate precedence rules determine which boilerplate applies
- Boilerplate inheritance enables code reuse and specialization

### Design Section 19: Template and Boilerplate Registry

- Registry maintains all boilerplates with version information
- Registry includes compatibility information
- Registry is automatically updated when boilerplates are added
- Registry supports queries and searches

### Design Section 7: Template Generation Semantics

- Boilerplate precedence rules: Project-specific > Product-level > Workspace-level > Language/framework > Default
- Boilerplate inheritance enables specialization
- Conflict resolution when multiple boilerplates apply
- Boilerplate transformation order: Load → Apply language-specific → Apply framework-specific → Apply project-specific → Apply metadata substitutions → Apply validation rules → Apply formatting rules → Output final files

## Requirements Reviewed

### Requirement 4: Deterministic Code Generation

- Generation_Engine SHALL produce deterministic and reproducible results
- Generation_Engine SHALL generate code using consistent patterns
- Generation_Engine SHALL respect workspace rules during generation
- Generation_Engine SHALL validate output before completing
- Generation_Engine SHALL update Metadata to track what was generated

### Requirement 37: Workspace-Level Versioning

- Workspace SHALL track version compatibility across all components
- Workspace_System SHALL assign version identifiers to each Boilerplate
- Metadata_Store SHALL maintain compatibility matrix tracking version relationships
- Metadata_Store SHALL track version identifiers used by each Project

### Requirement 43: Template and Boilerplate Registry

- Workspace_System SHALL maintain registry tracking all Boilerplates
- Workspace_System SHALL include version information in registry
- Workspace_System SHALL include compatibility information in registry
- Workspace_System SHALL automatically update registry

### Requirement 101: Template and Boilerplate Inheritance

- Workspace_System SHALL allow Boilerplates to extend base Boilerplates
- Workspace_System SHALL resolve inheritance chains correctly
- Workspace_System SHALL allow overrides at each inheritance level
- Metadata_Store SHALL track inheritance relationships

### Requirement 70: Research-First Implementation

- Developer SHALL research best practices before implementation
- Workspace_System SHALL document research findings
- AI_Component SHALL use research to inform design decisions

## Best Practices Researched

### Boilerplate Design Patterns

1. **Scaffolding Pattern**
   - Pre-built project structure with all necessary files
   - Includes configuration files, build scripts, dependencies
   - Advantages: Complete starting point, reduces setup time
   - Disadvantages: May include unnecessary files, harder to customize

2. **Template-Based Boilerplate Pattern**
   - Boilerplate contains templates that are rendered with metadata
   - Combines boilerplate structure with template flexibility
   - Advantages: Flexible, customizable, deterministic
   - Disadvantages: More complex, requires template engine

3. **Inheritance-Based Boilerplate Pattern**
   - Boilerplates can extend other boilerplates
   - Specialization through inheritance
   - Advantages: Code reuse, consistent structure
   - Disadvantages: Complex inheritance chains, potential conflicts

4. **Composition-Based Boilerplate Pattern**
   - Boilerplates composed from multiple smaller boilerplates
   - Mix and match components
   - Advantages: Flexible, modular
   - Disadvantages: Complex composition logic, potential conflicts

### Boilerplate Application Approaches

1. **File-Based Application**
   - Copy boilerplate files to project directory
   - Apply template substitution to files
   - Advantages: Simple, straightforward
   - Disadvantages: Overwrites existing files, no merge capability

2. **Merge-Based Application**
   - Merge boilerplate files with existing project files
   - Detect and resolve conflicts
   - Advantages: Safe, preserves existing files
   - Disadvantages: Complex merge logic, potential conflicts

3. **Layered Application**
   - Apply boilerplates in layers (base → language → framework → project)
   - Each layer can override previous layers
   - Advantages: Flexible, supports specialization
   - Disadvantages: Complex layer management, potential conflicts

4. **Selective Application**
   - Apply only specific files from boilerplate
   - User selects which files to apply
   - Advantages: Flexible, user control
   - Disadvantages: Manual process, error-prone

### Boilerplate Loading Strategies

1. **File-Based Loading**
   - Load boilerplates from filesystem (`/boilerplates/` directory)
   - Discover boilerplates by scanning directory
   - Advantages: Simple, flexible, supports hot reload
   - Disadvantages: File I/O overhead, no versioning

2. **Registry-Based Loading**
   - Load boilerplates from registry/database
   - Centralized boilerplate management
   - Advantages: Versioned, auditable, centralized
   - Disadvantages: More complex, requires registry

3. **Hybrid Loading**
   - Load from filesystem first
   - Fall back to registry if not found
   - Advantages: Flexible, supports both approaches
   - Disadvantages: More complex caching logic

### Boilerplate Versioning Approaches

1. **Semantic Versioning**
   - MAJOR.MINOR.PATCH format
   - MAJOR: Breaking changes
   - MINOR: New features, backward compatible
   - PATCH: Bug fixes
   - Advantages: Clear versioning, widely understood
   - Disadvantages: Requires discipline

2. **Timestamp-Based Versioning**
   - Use creation/modification timestamp as version
   - Advantages: Automatic, no manual versioning
   - Disadvantages: Not semantic, hard to understand

3. **Content Hash Versioning**
   - Use hash of boilerplate content as version
   - Advantages: Unique, detects changes
   - Disadvantages: Not human-readable

## Recommended Approach

### Boilerplate Schema

```rust
pub struct Boilerplate {
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub boilerplate_type: String,  // e.g., "nestjs-service", "react-app"
    pub compatibility: BoilerplateCompatibility,
    pub tags: Vec<String>,
    pub files: Vec<BoilerplateFile>,
    pub metadata: HashMap<String, serde_json::Value>,
    pub inheritance: Option<BoilerplateInheritance>,
}

pub struct BoilerplateFile {
    pub path: String,
    pub content: String,
    pub is_template: bool,
    pub required_placeholders: Vec<String>,
}

pub struct BoilerplateInheritance {
    pub base_boilerplate: String,
    pub base_version: String,
    pub overrides: Vec<String>,  // Files that override base
}
```

### Boilerplate Application Process

1. **Load Boilerplate**
   - Load boilerplate from filesystem or registry
   - Validate boilerplate structure
   - Resolve inheritance chain

2. **Prepare Files**
   - Collect all files from boilerplate and inherited boilerplates
   - Apply inheritance overrides
   - Validate all required placeholders

3. **Apply Templates**
   - For each file marked as template:
     - Render template with metadata context
     - Validate all placeholders substituted

4. **Write Files**
   - Create project directory structure
   - Write files to project directory
   - Preserve existing files (merge or skip)

5. **Update Metadata**
   - Record boilerplate application in project metadata
   - Track boilerplate version used
   - Update compatibility matrix

### Boilerplate Loading

- Implement file-based loading from `/boilerplates/` directory
- Support boilerplate discovery and registration
- Validate boilerplate structure on load
- Support boilerplate inheritance
- Cache loaded boilerplates in memory

### Boilerplate Versioning

- Use semantic versioning for boilerplates
- Track version in metadata
- Support compatibility checking
- Maintain compatibility matrix
- Support version constraints (min/max)

### Boilerplate Registry

- Extend existing TemplateRegistry to support boilerplates
- Maintain registry of all boilerplates with version information
- Include compatibility information in registry
- Automatically update registry when boilerplates are added
- Support queries and searches

## Implementation Considerations

1. **Determinism**
   - Ensure boilerplate application is deterministic
   - Use sorted keys for consistent output
   - Validate all inputs before application
   - Document any non-deterministic behavior

2. **Performance**
   - Cache loaded boilerplates
   - Minimize file I/O
   - Support parallel boilerplate application
   - Monitor cache hit rates

3. **Error Handling**
   - Validate boilerplate structure on load
   - Report missing files clearly
   - Support dry-run mode
   - Provide helpful error messages

4. **Extensibility**
   - Support custom boilerplate types
   - Support boilerplate composition
   - Support custom boilerplate loaders
   - Support boilerplate transformations

## Gaps or Concerns

1. **Boilerplate Inheritance**: How to handle complex inheritance chains
2. **Conflict Resolution**: How to handle conflicts when multiple boilerplates apply
3. **Boilerplate Composition**: How to compose multiple boilerplates into single project
4. **Performance at Scale**: How to handle large boilerplates efficiently
5. **Boilerplate Testing**: How to test boilerplates before deployment

## Sources

- Yeoman generator framework: <https://yeoman.io/>
- Plop micro-generator framework: <https://plopjs.com/>
- Scaffolder tool: <https://github.com/scaffolder-templates/scaffolder>
- Rust project templates: Cargo templates
- Best practices from existing code generation tools

## Implementation Plan

1. **Phase 1: Core Boilerplate Engine**
   - Define boilerplate schema and validation
   - Implement boilerplate loading from filesystem
   - Implement boilerplate application logic
   - Implement in-memory caching

2. **Phase 2: Versioning and Registry**
   - Implement semantic versioning
   - Extend template registry to support boilerplates
   - Implement compatibility checking
   - Implement version tracking in metadata

3. **Phase 3: Advanced Features**
   - Implement boilerplate inheritance
   - Implement boilerplate composition
   - Implement conflict resolution
   - Implement boilerplate testing framework

4. **Phase 4: Performance and Monitoring**
   - Implement cache statistics
   - Implement performance monitoring
   - Optimize for large workspaces
   - Document performance characteristics
