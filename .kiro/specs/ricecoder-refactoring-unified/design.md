# Ricecoder Refactoring Engine - Unified Design

**Status**: DESIGN PHASE

**Date**: December 4, 2025

**Phase**: Post-MVP (Phase 2)

**Architecture**: Language-Agnostic, Configuration-Driven, Storage-Integrated

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

The Refactoring Engine provides safe refactoring operations with impact analysis, preview, and rollback capabilities. The implementation follows a language-agnostic, configuration-driven architecture that integrates with the centralized storage system and follows Rust module organization standards.

---

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│         Language Configuration Loader                        │
│  - Load refactoring rules for detected language             │
│  - Load refactoring transformations                         │
│  - Fallback to generic refactoring if unconfigured          │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│              Storage Integration Layer                       │
│  - StorageManager for path resolution                       │
│  - PathResolver for cross-platform paths                    │
│  - Configuration hierarchy management                       │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│            Refactoring Manager (Language-Agnostic)          │
├─────────────────────────────────────────────────────────────┤
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │ Refactoring  │  │   Impact     │  │    Preview       │  │
│  │   Engine     │  │   Analyzer   │  │    Generator     │  │
│  │ (Generic)    │  │ (Generic)    │  │    (Generic)     │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │ Language-    │  │   Rollback   │  │    Validation    │  │
│  │ Specific     │  │   Handler    │  │    Engine        │  │
│  │ Provider     │  │              │  │                  │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

---

## Module Organization

```
projects/ricecoder/crates/ricecoder-refactoring/
├── src/
│   ├── lib.rs                    # Re-exports public types
│   ├── types.rs                  # Core data structures
│   ├── engine.rs                 # Generic refactoring engine
│   ├── providers.rs              # Provider traits
│   ├── config/
│   │   ├── mod.rs               # Re-exports
│   │   ├── types.rs             # Configuration types
│   │   ├── loader.rs            # Configuration loading
│   │   └── manager.rs           # Configuration manager
│   ├── impact/
│   │   ├── mod.rs               # Re-exports
│   │   ├── analyzer.rs          # Impact analysis
│   │   └── graph.rs             # Dependency graph
│   ├── preview/
│   │   ├── mod.rs               # Re-exports
│   │   └── generator.rs         # Preview generation
│   ├── safety/
│   │   ├── mod.rs               # Re-exports
│   │   ├── checker.rs           # Safety validation
│   │   └── rollback.rs          # Rollback handler
│   ├── adapters/
│   │   ├── mod.rs               # Re-exports
│   │   ├── rust.rs              # Rust-specific adapter
│   │   ├── typescript.rs        # TypeScript-specific adapter
│   │   └── python.rs            # Python-specific adapter
│   └── error.rs                 # Error types
├── tests/
│   ├── refactoring_engine_properties.rs
│   ├── impact_analysis_properties.rs
│   ├── safety_and_rollback_properties.rs
│   └── configuration_driven_properties.rs
└── Cargo.toml
```

---

## Data Models

### Core Types

```rust
pub struct Refactoring {
    pub id: String,
    pub refactoring_type: RefactoringType,
    pub target: RefactoringTarget,
    pub options: RefactoringOptions,
}

pub enum RefactoringType {
    Rename,
    Extract,
    Inline,
    Move,
    ChangeSignature,
}

pub struct RefactoringTarget {
    pub file: PathBuf,
    pub symbol: String,
    pub range: Range,
}

pub struct RefactoringOptions {
    pub dry_run: bool,
    pub auto_rollback_on_failure: bool,
    pub run_tests_after: bool,
}

pub struct RefactoringResult {
    pub changes: Vec<FileChange>,
    pub impact: ImpactAnalysis,
    pub validation: ValidationResult,
}
```

### Configuration Types

```rust
pub struct RefactoringConfig {
    pub language: String,
    pub extensions: Vec<String>,
    pub rules: Vec<RefactoringRule>,
    pub transformations: Vec<RefactoringTransformation>,
    pub provider: Option<String>,  // Reference to external provider
}

pub struct RefactoringRule {
    pub name: String,
    pub pattern: String,  // Pattern to match (language-specific)
    pub refactoring_type: RefactoringType,
    pub enabled: bool,
}

pub struct RefactoringTransformation {
    pub name: String,
    pub from_pattern: String,
    pub to_pattern: String,
    pub description: String,
}
```

### Impact Analysis Types

```rust
pub struct ImpactAnalysis {
    pub affected_files: Vec<PathBuf>,
    pub affected_symbols: Vec<Symbol>,
    pub dependency_graph: DependencyGraph,
    pub risk_level: RiskLevel,
    pub estimated_effort: Effort,
}

pub enum RiskLevel {
    Low,
    Medium,
    High,
}

pub struct DependencyGraph {
    pub nodes: Vec<Symbol>,
    pub edges: Vec<(Symbol, Symbol)>,
}
```

---

## Provider Trait

```rust
pub trait RefactoringProvider: Send + Sync {
    fn analyze_refactoring(
        &self,
        code: &str,
        language: &str,
        refactoring_type: RefactoringType,
    ) -> Result<RefactoringAnalysis, Error>;

    fn apply_refactoring(
        &self,
        code: &str,
        language: &str,
        refactoring: &Refactoring,
    ) -> Result<String, Error>;

    fn validate_refactoring(
        &self,
        original: &str,
        refactored: &str,
        language: &str,
    ) -> Result<ValidationResult, Error>;
}
```

---

## Configuration Hierarchy

All configurations follow the same hierarchy:

```
Priority (highest to lowest):
1. Runtime overrides (CLI flags, API calls)
2. Project-level config (./.agent/refactoring/languages/*.yaml)
3. User-level config (~/.ricecoder/refactoring/languages/*.yaml)
4. Built-in config (ricecoder-storage/refactoring/languages/*.yaml)
5. Fallback (generic text-based refactoring)
```

---

## Storage Integration

### Resource Type

```rust
// In ricecoder-storage/src/types.rs
pub enum ResourceType {
    // ... existing types ...
    RefactoringLanguageConfig,
}
```

### Configuration Loading

```rust
use ricecoder_storage::manager::StorageManager;
use ricecoder_storage::types::ResourceType;

pub struct RefactoringConfigManager {
    storage: Arc<dyn StorageManager>,
}

impl RefactoringConfigManager {
    pub fn load_language_config(&self, language: &str) -> Result<RefactoringConfig, Error> {
        // Try project-level first
        if let Some(project_path) = self.storage.project_resource_path(ResourceType::RefactoringLanguageConfig) {
            let config_path = project_path.join(format!("{}.yaml", language));
            if config_path.exists() {
                return load_config_from_file(&config_path);
            }
        }

        // Try user-level
        let global_path = self.storage.global_resource_path(ResourceType::RefactoringLanguageConfig);
        let config_path = global_path.join(format!("{}.yaml", language));
        if config_path.exists() {
            return load_config_from_file(&config_path);
        }

        // Fall back to built-in
        load_builtin_config(language)
    }
}
```

---

## Configuration File Format

All refactoring configurations use YAML:

```yaml
language: rust
extensions:
  - .rs
parser_plugin: tree-sitter-rust

rules:
  - name: "unused_variable"
    pattern: "let \\w+ = .*;"
    refactoring_type: "remove"
    enabled: true

transformations:
  - name: "rename_function"
    from_pattern: "fn old_name"
    to_pattern: "fn new_name"
    description: "Rename function from old_name to new_name"

  - name: "extract_method"
    from_pattern: "// Extract this block"
    to_pattern: "self.extracted_method()"
    description: "Extract code block into separate method"
```

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum RefactoringError {
    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Storage error: {0}")]
    StorageError(#[from] StorageError),

    #[error("Analysis failed: {0}")]
    AnalysisFailed(String),

    #[error("Refactoring failed: {0}")]
    RefactoringFailed(String),

    #[error("Impact analysis failed: {0}")]
    ImpactAnalysisFailed(String),

    #[error("Validation failed: {0}")]
    ValidationFailed(String),

    #[error("Rollback failed: {0}")]
    RollbackFailed(String),
}

pub type Result<T> = std::result::Result<T, RefactoringError>;
```

---

## Correctness Properties

### Property 1: Refactoring Reversibility

**Statement**: For any refactoring, rollback SHALL restore the original state.

**Validates**: Requirements REF-2.1, REF-2.4

**Implementation**:
- Create backup before applying refactoring
- Track all changes made
- Verify rollback restores original state
- Test with various refactoring types

### Property 2: Semantic Preservation

**Statement**: For any refactoring, the code semantics SHALL be preserved.

**Validates**: Requirements REF-1.1, REF-2.2

**Implementation**:
- Verify AST structure is preserved
- Verify symbol references are updated correctly
- Verify type information is maintained
- Test with various code patterns

### Property 3: Configuration-Driven Language Support

**Statement**: For any language with a configured refactoring provider, refactoring rules SHALL be applied correctly.

**Validates**: Requirements REF-4.1, REF-4.3

**Implementation**:
- Load language configuration
- Apply rules from configuration
- Verify rules are applied correctly
- Test with multiple languages

### Property 4: Generic Fallback for Unconfigured Languages

**Statement**: For any language without a configured refactoring provider, the system SHALL provide generic text-based refactoring.

**Validates**: Requirements REF-4.4, REF-4.5

**Implementation**:
- Detect unconfigured language
- Fall back to generic refactoring
- Verify generic refactoring works
- Test with unknown languages

---

## Integration Points

### LSP Integration

The refactoring engine integrates with LSP for:
- Code analysis and understanding
- Symbol resolution
- Dependency tracking
- Semantic validation

### File Operations

The refactoring engine uses `ricecoder-files` for:
- File reading and writing
- Atomic operations
- Backup creation
- Change tracking

### Storage Integration

The refactoring engine uses `ricecoder-storage` for:
- Configuration loading
- Path resolution
- Resource discovery
- Configuration hierarchy

---

## Performance Considerations

### Caching

- Cache parsed configurations
- Cache provider instances
- Cache dependency graphs
- Invalidate on configuration changes

### Optimization

- Lazy load providers
- Batch process refactorings
- Profile hot paths
- Use incremental analysis

### Targets

- Configuration loading: < 100ms
- Impact analysis: < 2s for typical projects
- Preview generation: < 1s
- Provider lookup: < 50ms

---

## Testing Strategy

### Unit Tests

- Configuration loading and validation
- Provider implementations
- Error handling
- Data model serialization

### Integration Tests

- Multi-language support
- Configuration hierarchy
- Storage integration
- End-to-end refactoring workflow

### Property Tests

- Refactoring reversibility
- Semantic preservation
- Configuration-driven behavior
- Language-specific correctness
- Graceful degradation

---

## Backward Compatibility

### Strategies

1. Maintain old configuration paths as fallback
2. Support both old and new module structures
3. Keep all public APIs unchanged
4. Provide migration path for users

### Verification

- All existing tests pass
- No breaking changes to public APIs
- Old configurations still work
- Graceful degradation for missing configurations

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-refactoring-unified/requirements.md`
- **Tasks**: `.kiro/specs/ricecoder-refactoring-unified/tasks.md`
- **Architecture Standards**: `.kiro/steering/architecture-standards.md`
- **Module Organization**: `.kiro/steering/rust-module-organization.md`
- **Configuration-Driven Architecture**: `.kiro/steering/configuration-driven-architecture.md`
- **Agent Architecture**: `.kiro/steering/agent-architecture.md`
