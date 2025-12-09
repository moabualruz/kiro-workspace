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
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

The Refactoring Engine provides safe refactoring operations with impact analysis, preview, and rollback capabilities. The implementation follows a language-agnostic, configuration-driven architecture that integrates with the centralized storage system and follows Rust module organization standards.

**Key Design Decisions**:

1. **Language-Agnostic by Default**: Core engine is generic; language-specific behavior is provided through configuration and pluggable providers (REF-4)
2. **Configuration-Driven**: All language-specific rules and transformations are defined in YAML/JSON configuration files, not hardcoded (REF-4)
3. **Graceful Degradation**: Unconfigured languages fall back to generic text-based refactoring instead of failing (REF-4.4, REF-4.5)
4. **Storage Integration**: Configuration loading uses `ricecoder-storage` for consistent path resolution and hierarchy management (REF-5)
5. **Code Reusability**: Leverages existing `ricecoder-storage` and `ricecoder-files` crates to minimize duplication (REF-0)
6. **Module Organization**: Follows Rust standards with proper re-exports in `mod.rs` files for clean public APIs (REF-6)

---

## Architecture

### LSP-First Provider Priority

The refactoring engine implements a provider priority chain that prioritizes external LSP servers for language-specific functionality, with graceful fallback through configuration, built-in providers, and generic text-based refactoring (REF-4):

```
Priority Chain (Highest to Lowest):
1. External LSP Servers (language-specific, maintained by language communities)
   ↓ (If unavailable or fails)
2. Configured Refactoring Rules (YAML/JSON configuration files)
   ↓ (If unavailable or fails)
3. Built-in Language-Specific Providers (Rust, TypeScript, Python)
   ↓ (If unavailable or fails)
4. Generic Text-Based Refactoring (fallback for any language)
```

### System Architecture

```
┌─────────────────────────────────────────────────────────────┐
│              Provider Registry & Selector                    │
│  - Query ricecoder-lsp for available LSP servers            │
│  - Load configured refactoring rules                        │
│  - Manage built-in language providers                       │
│  - Select provider based on priority chain                  │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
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

Follows Rust module organization standards with proper re-exports and clean public APIs (REF-6.1, REF-6.2).

```
projects/ricecoder/crates/ricecoder-refactoring/
├── src/
│   ├── lib.rs                    # Re-exports all public types
│   ├── types.rs                  # Core data structures
│   ├── engine.rs                 # Generic refactoring engine
│   ├── providers.rs              # Provider traits
│   ├── error.rs                  # Error types
│   ├── config/
│   │   ├── mod.rs               # Re-exports: ConfigManager, RefactoringConfig, RefactoringRule
│   │   ├── types.rs             # Configuration types
│   │   ├── loader.rs            # Configuration loading from storage
│   │   └── manager.rs           # Configuration manager with hierarchy
│   ├── impact/
│   │   ├── mod.rs               # Re-exports: ImpactAnalyzer, ImpactAnalysis, DependencyGraph
│   │   ├── analyzer.rs          # Impact analysis implementation
│   │   └── graph.rs             # Dependency graph construction
│   ├── preview/
│   │   ├── mod.rs               # Re-exports: PreviewGenerator
│   │   └── generator.rs         # Preview generation (diffs)
│   ├── safety/
│   │   ├── mod.rs               # Re-exports: SafetyChecker, RollbackHandler
│   │   ├── checker.rs           # Safety validation
│   │   └── rollback.rs          # Rollback handler
│   ├── patterns/
│   │   ├── mod.rs               # Re-exports: PatternStore, RefactoringPattern
│   │   ├── store.rs             # Pattern storage and retrieval
│   │   └── validator.rs         # Pattern validation
│   ├── adapters/
│   │   ├── mod.rs               # Re-exports: RefactoringProvider implementations
│   │   ├── generic.rs           # Generic text-based adapter (fallback)
│   │   ├── rust.rs              # Rust-specific adapter
│   │   ├── typescript.rs        # TypeScript-specific adapter
│   │   └── python.rs            # Python-specific adapter
│   └── validation/
│       ├── mod.rs               # Re-exports: ValidationEngine
│       └── engine.rs            # Validation and test execution
├── tests/
│   ├── refactoring_engine_properties.rs
│   ├── impact_analysis_properties.rs
│   ├── safety_and_rollback_properties.rs
│   ├── configuration_driven_properties.rs
│   └── graceful_degradation_properties.rs
└── Cargo.toml
```

**Module Re-export Pattern** (REF-6.1, REF-6.2):

Each module's `mod.rs` re-exports all public types:

```rust
// src/config/mod.rs
pub use self::types::{RefactoringConfig, RefactoringRule, RefactoringTransformation};
pub use self::loader::ConfigLoader;
pub use self::manager::ConfigManager;

mod types;
mod loader;
mod manager;
```

This ensures clean public APIs and makes it clear what's exported from each module.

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

## Provider Trait and Language Support

**Pluggable Provider Architecture** (REF-4.1, REF-4.3):

Language-specific behavior is provided through trait implementations, enabling unlimited extensibility without code changes.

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

**LSP Provider Trait** (REF-4.1, REF-4.2):

External LSP servers are integrated through a dedicated LSP provider trait:

```rust
pub trait LspProvider: Send + Sync {
    fn is_available(&self) -> bool;
    
    fn perform_operation(
        &self,
        operation: &RefactoringOperation,
    ) -> Result<RefactoringResult, Error>;
    
    fn on_availability_changed(&self, callback: Box<dyn Fn(bool)>);
}
```

**Provider Registry with Priority Chain** (REF-4.1, REF-4.3, REF-4.4, REF-4.5):

The provider registry implements the priority chain: LSP → Configuration → Built-in → Generic

```rust
pub struct ProviderRegistry {
    lsp_providers: HashMap<String, Arc<dyn LspProvider>>,
    configured_providers: HashMap<String, Arc<dyn RefactoringProvider>>,
    builtin_providers: HashMap<String, Arc<dyn RefactoringProvider>>,
    generic_provider: Arc<dyn RefactoringProvider>,
}

impl ProviderRegistry {
    pub fn get_provider(&self, language: &str) -> Arc<dyn RefactoringProvider> {
        // Try LSP first (Priority 1)
        if let Some(provider) = self.lsp_providers.get(language) {
            if provider.is_available() {
                return provider.clone();
            }
        }
        
        // Try configured rules (Priority 2)
        if let Some(provider) = self.configured_providers.get(language) {
            return provider.clone();
        }
        
        // Try built-in providers (Priority 3)
        if let Some(provider) = self.builtin_providers.get(language) {
            return provider.clone();
        }
        
        // Fall back to generic (Priority 4)
        self.generic_provider.clone()
    }
}
```

**Hot Reload Support** (REF-4.5, REF-4.9, REF-4.10):

The system detects LSP server availability changes and configuration updates without restart:

```rust
pub struct ProviderWatcher {
    registry: Arc<ProviderRegistry>,
    lsp_monitor: Arc<LspMonitor>,
}

impl ProviderWatcher {
    pub async fn watch(&self) {
        loop {
            // Check for LSP server availability changes
            let available = self.lsp_monitor.check_availability().await;
            self.registry.update_lsp_availability(available);
            
            // Check for configuration changes
            let config = self.registry.load_configuration().await;
            self.registry.update_configuration(config);
            
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }
}
```

**Graceful Degradation** (REF-4.4, REF-4.5):

For unconfigured languages or when all providers fail, the system falls back to generic text-based refactoring:

```rust
pub struct GenericRefactoringProvider {
    // Text-based pattern matching and transformation
}

impl RefactoringProvider for GenericRefactoringProvider {
    // Implements basic text-based refactoring for any language
}
```

This ensures the system never fails for unsupported languages; it provides basic functionality instead.

---

## Configuration Hierarchy and Loading

**Configuration Priority** (REF-5.3, REF-4.1, REF-4.2):

All configurations follow the same hierarchy, enabling runtime customization without code changes:

```
Priority (highest to lowest):
1. Runtime overrides (CLI flags, API calls)
2. Project-level config (./.agent/refactoring/languages/*.yaml)
3. User-level config (~/.ricecoder/refactoring/languages/*.yaml)
4. Built-in config (ricecoder-storage/refactoring/languages/*.yaml)
5. Fallback (generic text-based refactoring)
```

**Configuration Loading** (REF-5.1, REF-5.2, REF-5.4):

Configuration loading uses `ricecoder-storage` for cross-platform path resolution and consistent hierarchy management:

```rust
pub struct ConfigManager {
    storage: Arc<dyn StorageManager>,
}

impl ConfigManager {
    pub fn load_language_config(&self, language: &str) -> Result<RefactoringConfig, Error> {
        // Try project-level first
        if let Some(config) = self.try_load_project_config(language)? {
            return Ok(config);
        }
        
        // Try user-level
        if let Some(config) = self.try_load_user_config(language)? {
            return Ok(config);
        }
        
        // Fall back to built-in
        self.load_builtin_config(language)
    }
}
```

**Configuration Validation** (REF-4.2, REF-4.6):

All configurations are validated against a schema on load:

```rust
pub struct RefactoringConfig {
    pub language: String,
    pub extensions: Vec<String>,
    pub rules: Vec<RefactoringRule>,
    pub transformations: Vec<RefactoringTransformation>,
}

impl RefactoringConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        // Validate language name
        // Validate rules are well-formed
        // Validate transformations are valid
        // Return clear error messages for invalid config
    }
}
```

**Hot-Reload Support** (REF-4.5):

Configuration changes are detected and reloaded without restarting:

```rust
pub struct ConfigWatcher {
    config_dir: PathBuf,
    reload_tx: mpsc::Sender<ConfigReloadEvent>,
}

impl ConfigWatcher {
    pub async fn watch(&self) -> Result<(), Error> {
        // Watch for file changes
        // Reload configuration on change
        // Notify subscribers of reload
    }
}
```

---

## Storage Integration

**Resource Type Registration** (REF-5.1, REF-5.6):

Configuration resources are registered in `ricecoder-storage`:

```rust
// In ricecoder-storage/src/types.rs
pub enum ResourceType {
    // ... existing types ...
    RefactoringLanguageConfig,
}
```

**Storage Manager Integration** (REF-5.1, REF-5.2, REF-5.4):

The refactoring engine uses `ricecoder-storage` for path resolution and configuration discovery:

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

**Path Resolution** (REF-5.2):

Cross-platform path resolution is handled by `PathResolver` from `ricecoder-storage`:

```rust
pub struct PathResolver {
    base_path: PathBuf,
}

impl PathResolver {
    pub fn resolve(&self, relative_path: &str) -> PathBuf {
        // Handles Windows/Unix path differences
        // Normalizes separators
        // Resolves relative paths correctly
    }
}
```

**Code Reusability** (REF-0.1, REF-0.3, REF-0.4):

The refactoring engine reuses existing infrastructure from `ricecoder-storage` and `ricecoder-files`:

- Configuration loading: Uses `ricecoder-storage` instead of duplicating
- File operations: Uses `ricecoder-files` for atomic operations and backups
- Error handling: Uses common error types from shared crates
- Path resolution: Uses `PathResolver` from `ricecoder-storage`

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

## Refactoring Patterns

**Pattern Storage and Retrieval** (REF-3.1, REF-3.3):

Refactoring patterns are reusable templates that can be applied to multiple contexts:

```rust
pub struct RefactoringPattern {
    pub name: String,
    pub description: String,
    pub template: String,  // Pattern with placeholders
    pub parameters: Vec<PatternParameter>,
    pub scope: PatternScope,  // Global or Project
}

pub enum PatternScope {
    Global,
    Project,
}

pub struct PatternStore {
    global_patterns: HashMap<String, RefactoringPattern>,
    project_patterns: HashMap<String, RefactoringPattern>,
}

impl PatternStore {
    pub fn get_pattern(&self, name: &str) -> Option<RefactoringPattern> {
        // Check project patterns first, then global
    }

    pub fn list_patterns(&self) -> Vec<RefactoringPattern> {
        // Return all available patterns
    }
}
```

**Pattern Customization** (REF-3.1, REF-3.2):

Patterns support parameter substitution for context-specific customization:

```rust
pub struct PatternParameter {
    pub name: String,
    pub placeholder: String,  // e.g., {{old_name}}, {{new_name}}
    pub description: String,
}

pub struct PatternApplication {
    pub pattern: RefactoringPattern,
    pub parameters: HashMap<String, String>,
}

impl PatternApplication {
    pub fn apply(&self, code: &str) -> Result<String, Error> {
        // Substitute parameters in pattern
        // Apply pattern to code
    }
}
```

**Pattern Export/Import** (REF-3.4):

Patterns can be exported and imported for sharing:

```rust
pub struct PatternExporter;

impl PatternExporter {
    pub fn export(&self, pattern: &RefactoringPattern) -> Result<String, Error> {
        // Serialize pattern to YAML/JSON
    }

    pub fn import(&self, data: &str) -> Result<RefactoringPattern, Error> {
        // Deserialize pattern from YAML/JSON
    }
}
```

**Pattern Validation** (REF-3.5):

Patterns are validated before use:

```rust
pub struct PatternValidator;

impl PatternValidator {
    pub fn validate(&self, pattern: &RefactoringPattern) -> Result<(), Error> {
        // Check pattern syntax
        // Validate placeholders
        // Ensure pattern is applicable
    }
}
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

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Refactoring Reversibility

**Statement**: *For any* refactoring operation, rollback SHALL restore the original code state exactly.

**Validates**: Requirements REF-2.1, REF-2.4

**Rationale**: Rollback is critical for safe refactoring. We test this by applying random refactorings, then rolling back, and verifying the original state is restored byte-for-byte.

**Implementation**:
- Create backup before applying refactoring
- Apply refactoring transformation
- Trigger rollback
- Verify original state is restored exactly
- Test with various refactoring types and code patterns

---

### Property 2: Impact Analysis Completeness

**Statement**: *For any* code change, impact analysis SHALL identify all affected files and symbols.

**Validates**: Requirements REF-1.1, REF-1.2

**Rationale**: Impact analysis must be complete to ensure developers understand all consequences of refactoring. We test this by generating random code changes and verifying all affected symbols are identified.

**Implementation**:
- Generate random code with dependencies
- Apply refactoring to a symbol
- Run impact analysis
- Verify all affected symbols are identified
- Verify dependency graph is complete and accurate
- Test with various code patterns and dependency structures

---

### Property 3: Configuration-Driven Language Support

**Statement**: *For any* language with a configured refactoring provider, language-specific refactoring rules SHALL be applied correctly.

**Validates**: Requirements REF-4.1, REF-4.3, REF-5.1

**Rationale**: Configuration-driven architecture enables unlimited language support without code changes. We test this by loading configurations for different languages and verifying rules are applied correctly.

**Implementation**:
- Load language configuration from storage
- Generate random code in that language
- Apply refactoring rules from configuration
- Verify rules are applied correctly
- Verify configuration hierarchy works (project → user → built-in)
- Test with multiple languages (Rust, TypeScript, Python)

---

### Property 4: Graceful Degradation for Unconfigured Languages

**Statement**: *For any* language without a configured refactoring provider, the system SHALL provide generic text-based refactoring instead of failing.

**Validates**: Requirements REF-4.4, REF-4.5

**Rationale**: Graceful degradation ensures the system never fails for unsupported languages. We test this by generating code in unknown languages and verifying generic refactoring works.

**Implementation**:
- Generate code in an unknown language
- Request refactoring without configuration
- Verify generic text-based refactoring is applied
- Verify system doesn't fail or throw errors
- Verify fallback provider is used
- Test with various unknown language patterns

---

### Property 5: Configuration Validation and Error Handling

**Statement**: *For any* invalid refactoring configuration, the system SHALL reject it with clear error messages.

**Validates**: Requirements REF-4.2, REF-4.6

**Rationale**: Configuration validation prevents silent failures and provides clear guidance for fixing issues. We test this by generating invalid configurations and verifying they are rejected with helpful error messages.

**Implementation**:
- Generate random invalid configurations
- Attempt to load configuration
- Verify configuration is rejected
- Verify error messages are clear and actionable
- Verify error messages include remediation steps
- Test with various types of invalid configurations

---

### Property 6: LSP-First Provider Priority

**Statement**: *For any* language with an available LSP server, the system SHALL use the LSP provider before attempting configured rules or built-in providers.

**Validates**: Requirements REF-4.1, REF-4.2, REF-4.3

**Rationale**: LSP-first architecture ensures we leverage specialized, maintained language tools. We test this by simulating LSP availability and verifying the provider chain is followed correctly.

**Implementation**:
- Simulate LSP server availability for a language
- Request refactoring for that language
- Verify LSP provider is selected (not configured or built-in)
- Verify LSP provider is called for the operation
- Test with multiple languages and LSP configurations

---

### Property 7: Provider Fallback Chain

**Statement**: *For any* language, if the selected provider fails or is unavailable, the system SHALL fall back to the next provider in the chain.

**Validates**: Requirements REF-4.4, REF-4.5, REF-4.6

**Rationale**: Graceful degradation ensures the system never fails completely. We test this by simulating provider failures and verifying fallback works correctly.

**Implementation**:
- Simulate LSP server failure
- Request refactoring for that language
- Verify system falls back to configured rules
- If configured rules unavailable, verify fallback to built-in
- If built-in unavailable, verify fallback to generic
- Test all fallback scenarios

---

### Property 8: Hot Reload Without Restart

**Statement**: *For any* LSP server availability change, the system SHALL detect the change and update provider selection without restart.

**Validates**: Requirements REF-4.5, REF-4.9, REF-4.10

**Rationale**: Hot reload improves user experience by enabling dynamic provider switching. We test this by changing LSP availability and verifying provider selection updates.

**Implementation**:
- Start with LSP server available
- Request refactoring (verify LSP is used)
- Simulate LSP server becoming unavailable
- Request refactoring (verify fallback to next provider)
- Simulate LSP server becoming available again
- Request refactoring (verify LSP is used again)
- Test without system restart

---

## Integration Points

### LSP Integration (REF-4.1, REF-4.2)

The refactoring engine integrates with ricecoder-lsp as the highest-priority provider:

**LSP Provider Responsibilities**:
- Query ricecoder-lsp for available LSP servers per language
- Delegate refactoring operations to LSP when available
- Handle LSP failures gracefully with fallback to next provider
- Support multiple LSP servers per language
- Monitor LSP server availability changes
- Detect configuration changes and reload without restart

**LSP Operations Supported**:
- Code analysis and understanding
- Symbol resolution and renaming
- Dependency tracking and impact analysis
- Semantic validation and error detection
- Refactoring suggestions and transformations

**Fallback Behavior**:
- If LSP is unavailable: Use configured refactoring rules
- If configured rules unavailable: Use built-in language providers
- If built-in unavailable: Use generic text-based refactoring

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

- Configuration loading and validation (REF-4.2, REF-4.6)
- Provider implementations for each language (REF-4.3)
- Error handling and error messages (REF-4.6)
- Data model serialization and deserialization
- Pattern storage and retrieval (REF-3.1, REF-3.3)
- Pattern validation (REF-3.5)

### Integration Tests

- Multi-language support with different configurations (REF-4.1, REF-4.3)
- Configuration hierarchy and fallback (REF-5.3)
- Storage integration with `ricecoder-storage` (REF-5.1, REF-5.2)
- End-to-end refactoring workflow (REF-2.1, REF-2.4)
- Impact analysis with real code (REF-1.1, REF-1.2)
- Backup and rollback functionality (REF-2.1, REF-2.4)

### Property-Based Tests

Each property must be implemented as a single property-based test using the testing framework specified in the design:

**Property 1: Refactoring Reversibility**
- **Feature: ricecoder-refactoring, Property 1: Refactoring Reversibility**
- **Validates: Requirements REF-2.1, REF-2.4**
- Generate random refactorings and verify rollback restores original state
- Run 100+ iterations with different refactoring types

**Property 2: Impact Analysis Completeness**
- **Feature: ricecoder-refactoring, Property 2: Impact Analysis Completeness**
- **Validates: Requirements REF-1.1, REF-1.2**
- Generate random code changes and verify all affected symbols are identified
- Run 100+ iterations with different code patterns

**Property 3: Configuration-Driven Language Support**
- **Feature: ricecoder-refactoring, Property 3: Configuration-Driven Language Support**
- **Validates: Requirements REF-4.1, REF-4.3, REF-5.1**
- Load configurations for different languages and verify rules are applied correctly
- Run 100+ iterations with different languages and configurations

**Property 4: Graceful Degradation for Unconfigured Languages**
- **Feature: ricecoder-refactoring, Property 4: Graceful Degradation for Unconfigured Languages**
- **Validates: Requirements REF-4.4, REF-4.5**
- Generate code in unknown languages and verify generic refactoring works
- Run 100+ iterations with different unknown language patterns

**Property 5: Configuration Validation and Error Handling**
- **Feature: ricecoder-refactoring, Property 5: Configuration Validation and Error Handling**
- **Validates: Requirements REF-4.2, REF-4.6**
- Generate invalid configurations and verify they are rejected with clear error messages
- Run 100+ iterations with different types of invalid configurations

**Property 6: LSP-First Provider Priority**
- **Feature: ricecoder-refactoring, Property 6: LSP-First Provider Priority**
- **Validates: Requirements REF-4.1, REF-4.2, REF-4.3**
- Simulate LSP availability and verify LSP provider is selected first
- Run 100+ iterations with different languages and LSP configurations

**Property 7: Provider Fallback Chain**
- **Feature: ricecoder-refactoring, Property 7: Provider Fallback Chain**
- **Validates: Requirements REF-4.4, REF-4.5, REF-4.6**
- Simulate provider failures and verify fallback through chain
- Run 100+ iterations with different failure scenarios

**Property 8: Hot Reload Without Restart**
- **Feature: ricecoder-refactoring, Property 8: Hot Reload Without Restart**
- **Validates: Requirements REF-4.5, REF-4.9, REF-4.10**
- Change LSP availability and verify provider selection updates
- Run 100+ iterations with different availability change patterns

### Testing Framework

- **Unit Tests**: Rust `#[test]` attribute with `assert_*` macros
- **Integration Tests**: Rust `tests/` directory with full integration scenarios
- **Property Tests**: `proptest` crate for property-based testing
  - Minimum 100 iterations per property
  - Custom generators for code patterns, configurations, and refactorings
  - Shrinking enabled for failure analysis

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

## Documentation

**Wiki Documentation** (REF-6.3, REF-6.4, REF-6.5):

All feature documentation is centralized in the ricecoder wiki:

- **Main Guide**: `projects/ricecoder.wiki/Refactoring-Engine.md`
  - Overview of refactoring engine
  - Key features and capabilities
  - How to use the refactoring engine
  - Examples and use cases

- **Configuration Guide**: `projects/ricecoder.wiki/Refactoring-Configuration.md`
  - How to configure refactoring rules
  - Configuration file format (YAML/JSON)
  - Language-specific configuration examples
  - Configuration hierarchy and precedence

- **Architecture Documentation**: `projects/ricecoder.wiki/Refactoring-Architecture.md`
  - Architecture overview
  - Module organization
  - Provider trait and language support
  - Storage integration

- **Patterns Guide**: `projects/ricecoder.wiki/Refactoring-Patterns.md`
  - How to create and use refactoring patterns
  - Pattern templates and customization
  - Pattern export/import
  - Pattern examples

**API Documentation** (REF-6.1, REF-6.2):

All public APIs are documented with:
- Doc comments on all public types and functions
- Usage examples for each component
- Error handling documentation
- Performance characteristics

**Wiki Home Page Update** (REF-6.5):

The wiki home page is updated with links to refactoring documentation:
- Link to main refactoring guide
- Link to configuration guide
- Link to architecture documentation

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-refactoring-unified/requirements.md`
- **Tasks**: `.kiro/specs/ricecoder-refactoring-unified/tasks.md`
- **Architecture Standards**: `.kiro/steering/architecture-standards.md`
- **Module Organization**: `.kiro/steering/rust-module-organization.md`
- **Configuration-Driven Architecture**: `.kiro/steering/configuration-driven-architecture.md`
- **Agent Architecture**: `.kiro/steering/agent-architecture.md`
- **RiceCoder Wiki Documentation**: `.kiro/steering/ricecoder-wiki-documentation.md`
