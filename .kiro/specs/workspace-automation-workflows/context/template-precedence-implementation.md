# Template Precedence and Conflict Resolution Implementation

## Overview

Task 21 has been successfully completed. This implementation provides a comprehensive template precedence and conflict resolution system for the AutoHelper workspace automation tool.

## Components Implemented

### 1. Template Precedence Engine (`precedence.rs`)

**Purpose**: Manages template selection based on priority hierarchy and resolves conflicts when multiple templates apply to the same file.

**Key Features**:

- **Priority Levels**: Five-tier priority system (Default < LanguageFramework < Workspace < Product < Project)
- **Template Registration**: Register templates at specific priority levels with source tracking
- **Template Selection**: Select highest-priority template for a given file
- **Matching Templates**: Find all templates that match a file path
- **Conflict Resolution**: Resolve conflicts between templates using priority ordering
- **Override Markers**: Support for `@override`, `@merge`, and `@skip` markers in template content
- **Inheritance Chain**: Support for template inheritance with specialization

**Key Types**:

```rust
pub enum TemplatePriority {
    Default = 0,
    LanguageFramework = 1,
    Workspace = 2,
    Product = 3,
    Project = 4,
}

pub struct PrioritizedTemplate {
    pub template: Template,
    pub priority: TemplatePriority,
    pub source: String,
}

pub enum OverrideMarker {
    Override,  // Use this template, ignore others
    Merge,     // Merge with other templates
    Skip,      // Skip this template
}

pub struct TemplatePrecedenceEngine {
    templates_by_priority: HashMap<TemplatePriority, Vec<PrioritizedTemplate>>,
}
```

**Key Methods**:

- `register_template()`: Register a template at a specific priority level
- `select_template()`: Select the highest-priority template for a file
- `find_matching_templates()`: Find all templates matching a file
- `resolve_conflicts()`: Resolve conflicts between templates
- `apply_inheritance()`: Apply template inheritance chain
- `extract_override_marker()`: Extract override markers from template content

### 2. Conflict Resolver (`conflict_resolver.rs`)

**Purpose**: Provides strategies for resolving conflicts when multiple templates apply to the same file.

**Key Features**:

- **Resolution Strategies**: Three strategies (FirstMatch, DeepMerge, Manual)
- **Conflict Rules**: Define rules for specific file patterns
- **Template Merging**: Deep merge templates with conflict resolution
- **Conflict Detection**: Detect conflicts between templates
- **Severity Levels**: Classify conflicts by severity (medium, high)

**Key Types**:

```rust
pub enum ConflictResolutionStrategy {
    FirstMatch,  // Use first (highest priority) template
    DeepMerge,   // Merge all templates
    Manual,      // Require manual resolution
}

pub struct ConflictResolutionRule {
    pub name: String,
    pub pattern: String,
    pub strategy: ConflictResolutionStrategy,
}

pub struct ConflictResolver {
    pub rules: Vec<ConflictResolutionRule>,
    pub default_strategy: ConflictResolutionStrategy,
}

pub struct ConflictDetectionResult {
    pub file_path: String,
    pub conflict_count: usize,
    pub severity: String,
    pub description: String,
}
```

**Key Methods**:

- `resolve()`: Resolve conflicts between templates
- `add_rule()`: Add a conflict resolution rule
- `find_strategy()`: Find applicable strategy for a file
- `merge_templates()`: Merge multiple templates
- `detect_conflicts()`: Detect conflicts between templates

## Design Decisions

### 1. Priority-Based Selection

The implementation uses a linear priority stack for template selection. This ensures:

- **Determinism**: Same input always produces same output
- **Simplicity**: Easy to understand and debug
- **Performance**: O(n) where n is number of templates

### 2. Hierarchical Inheritance

Templates support inheritance chains:

```
Base Template
    ↓
Language-Specific Template
    ↓
Framework-Specific Template
    ↓
Project-Specific Template
```

This enables code reuse and specialization while maintaining clarity.

### 3. Explicit Override Markers

Templates can include explicit markers to control conflict resolution:

- `@override`: Use this template, ignore others
- `@merge`: Merge with other templates
- `@skip`: Skip this template

This provides explicit control over template behavior.

### 4. Deep Merge Strategy

When merging templates, the implementation:

- Concatenates content
- Merges required placeholders
- Merges optional placeholders (child overrides parent)
- Merges tags
- Merges metadata (child overrides parent)

This ensures all information is preserved while allowing specialization.

## Testing

### Unit Tests (in source files)

**precedence.rs**: 15 tests covering:

- Priority ordering and comparison
- Template registration and selection
- Matching templates
- Conflict resolution
- Override marker extraction
- Template inheritance

**conflict_resolver.rs**: 13 tests covering:

- Strategy parsing and conversion
- Conflict resolution rules
- Template merging
- Conflict detection
- Severity levels

### Integration Tests

**template_precedence_test.rs**: 18 tests covering:

- Engine creation and registration
- Priority-based selection
- Multiple templates at same priority
- Template type matching
- Override marker handling

**conflict_resolver_test.rs**: 23 tests covering:

- Strategy selection
- Rule matching and priority
- Template merging with placeholders
- Conflict detection and severity
- Manual resolution

**Total**: 69 tests, all passing

## Integration with Existing Systems

### Template System

The precedence engine integrates with the existing `Template` type:

- Uses `Template` for storage and rendering
- Respects template validation
- Supports template context and placeholders

### Boilerplate System

The conflict resolver can be used with boilerplates:

- Resolve conflicts between boilerplate files
- Merge boilerplate inheritance chains
- Support boilerplate specialization

### Registry System

The precedence engine can be integrated with `TemplateRegistry`:

- Register templates with priority information
- Query templates by priority
- Track template versions

## Usage Examples

### Basic Template Selection

```rust
let mut engine = TemplatePrecedenceEngine::new();

// Register templates at different priorities
engine.register_template(
    default_template,
    TemplatePriority::Default,
    "default_source",
)?;

engine.register_template(
    project_template,
    TemplatePriority::Project,
    "project_source",
)?;

// Select highest-priority template
let context = TemplateContext::new();
let selected = engine.select_template("test.ts", &context)?;
```

### Conflict Resolution

```rust
let mut resolver = ConflictResolver::new(ConflictResolutionStrategy::FirstMatch);

// Add rule for JSON files
resolver.add_rule(ConflictResolutionRule::new(
    "json_files",
    ".json",
    ConflictResolutionStrategy::DeepMerge,
));

// Resolve conflicts
let resolved = resolver.resolve("config.json", vec![template1, template2])?;
```

### Conflict Detection

```rust
let result = ConflictDetector::detect_conflicts("test.ts", &[template1, template2])?;

if let Some(conflict) = result {
    println!("Conflict detected: {}", conflict.description);
    println!("Severity: {}", conflict.severity);
}
```

## Performance Characteristics

- **Template Selection**: O(n) where n is number of templates
- **Conflict Resolution**: O(n) for FirstMatch, O(n²) for DeepMerge
- **Memory Usage**: O(n) for storing templates
- **Cache Efficiency**: Can be integrated with existing template cache

## Future Enhancements

1. **Advanced Merging**: Implement intelligent merging for code structures
2. **Circular Dependency Detection**: Detect and prevent circular template dependencies
3. **Performance Optimization**: Add caching for frequently selected templates
4. **Conflict Visualization**: Provide visual representation of conflicts
5. **Custom Merge Strategies**: Allow user-defined merge strategies
6. **Template Composition**: Support composing multiple templates into single output

## Requirements Coverage

This implementation satisfies the following requirements:

- **Requirement 4**: Deterministic code generation with consistent patterns
- **Requirement 25**: Correction propagation through templates
- **Requirement 32**: Validation and correction phase
- **Requirement 70**: Research-first implementation with documented findings

## Files Created

1. `automation/src/generation/precedence.rs` - Template precedence engine (290 lines)
2. `automation/src/generation/conflict_resolver.rs` - Conflict resolution system (400 lines)
3. `automation/tests/template_precedence_test.rs` - Precedence tests (330 lines)
4. `automation/tests/conflict_resolver_test.rs` - Conflict resolver tests (380 lines)
5. `.kiro/specs/workspace-automation-workflows/context/template-precedence-research.md` - Research documentation

## Conclusion

The template precedence and conflict resolution system provides a robust foundation for deterministic, reproducible code generation in AutoHelper. The implementation is well-tested, documented, and ready for integration with the broader code generation system.
