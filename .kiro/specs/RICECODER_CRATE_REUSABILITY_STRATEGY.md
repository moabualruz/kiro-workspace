# RiceCoder Crate Reusability Strategy

**Status**: ACTIVE - Comprehensive Code Reuse and Dependency Management

**Date**: December 4, 2025

**Purpose**: Maximize code reusability across all ricecoder crates while eliminating circular dependencies through strategic generic crate creation and dependency layering.

---

## Executive Summary

This strategy establishes a unified approach to code reuse across all 18 ricecoder crates. It identifies:

- **Shared functionality** that should be extracted to generic crates
- **Circular dependency risks** and mitigation strategies
- **Dependency layers** that prevent circular dependencies
- **Code reuse patterns** for common functionality
- **Generic crates** to be created for shared concerns

**Key Principle**: Build a layered architecture where lower layers have no dependencies on higher layers, enabling maximum code reuse without circular dependencies.

---

## Current Crate Inventory

### 18 Ricecoder Crates

1. **ricecoder-storage** - Configuration and resource management
2. **ricecoder-files** - File operations and management
3. **ricecoder-cli** - Command-line interface
4. **ricecoder-providers** - Provider abstraction layer
5. **ricecoder-permissions** - Permission and access control
6. **ricecoder-commands** - Command execution
7. **ricecoder-tui** - Terminal user interface
8. **ricecoder-local-models** - Local model integration
9. **ricecoder-specs** - Specification management
10. **ricecoder-generation** - Code generation
11. **ricecoder-research** - Research and analysis
12. **ricecoder-agents** - Agent framework
13. **ricecoder-workflows** - Workflow orchestration
14. **ricecoder-execution** - Execution engine
15. **ricecoder-sessions** - Session management
16. **ricecoder-modes** - Mode management
17. **ricecoder-lsp** - Language Server Protocol
18. **ricecoder-completion** - Code completion (planned)
19. **ricecoder-refactoring** - Refactoring engine (planned)

---

## Dependency Layer Architecture

```
┌─────────────────────────────────────────────────────────────┐
│ Layer 5: Application Features (High-Level)                  │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ ricecoder-cli, ricecoder-tui, ricecoder-agents         │ │
│ │ ricecoder-workflows, ricecoder-lsp, ricecoder-completion│ │
│ │ ricecoder-refactoring                                   │ │
│ └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
                            ↓
┌─────────────────────────────────────────────────────────────┐
│ Layer 4: Domain Services (Mid-Level)                        │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ ricecoder-execution, ricecoder-sessions, ricecoder-modes│ │
│ │ ricecoder-commands, ricecoder-generation                │ │
│ └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
                            ↓
┌─────────────────────────────────────────────────────────────┐
│ Layer 3: Infrastructure Services (Mid-Level)                │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ ricecoder-providers, ricecoder-permissions              │ │
│ │ ricecoder-local-models, ricecoder-research              │ │
│ │ ricecoder-specs                                         │ │
│ └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
                            ↓
┌─────────────────────────────────────────────────────────────┐
│ Layer 2: Core Infrastructure (Low-Level)                    │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ ricecoder-storage, ricecoder-files                      │ │
│ └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
                            ↓
┌─────────────────────────────────────────────────────────────┐
│ Layer 1: Generic Shared Crates (Foundation)                 │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ ricecoder-core (errors, types, traits)                 │ │
│ │ ricecoder-config (configuration management)             │ │
│ │ ricecoder-telemetry (logging, metrics, tracing)        │ │
│ │ ricecoder-validation (input validation, sanitization)  │ │
│ │ ricecoder-async (async utilities, cancellation)        │ │
│ │ ricecoder-diff (diff generation and application)       │ │
│ │ ricecoder-analysis (code analysis, AST utilities)      │ │
│ └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

---

## Generic Crates to Create

### 1. ricecoder-core (Foundation)

**Purpose**: Core types, traits, and error handling used by all crates

**Contents**:
- Common error types with `thiserror`
- Result type alias
- Common traits (Provider, Analyzer, Transformer)
- Type definitions (Position, Range, Symbol, etc.)
- Utility functions

**Dependencies**: None (zero external dependencies except std)

**Used By**: All other crates

**Example**:
```rust
// ricecoder-core/src/lib.rs
pub use self::error::{Error, Result};
pub use self::types::{Position, Range, Symbol};
pub use self::traits::{Provider, Analyzer, Transformer};

mod error;
mod types;
mod traits;
```

---

### 2. ricecoder-config (Configuration Management)

**Purpose**: Unified configuration loading and management

**Contents**:
- Configuration loader (YAML, JSON, TOML)
- Configuration hierarchy (Runtime → Project → User → Built-in)
- Environment variable support
- Configuration validation
- Configuration caching

**Dependencies**: ricecoder-core, serde, serde_yaml, serde_json, toml

**Used By**: ricecoder-storage, ricecoder-lsp, ricecoder-completion, ricecoder-refactoring, all feature crates

**Example**:
```rust
// ricecoder-config/src/lib.rs
pub struct ConfigManager {
    hierarchy: ConfigHierarchy,
}

impl ConfigManager {
    pub fn load<T: DeserializeOwned>(&self, name: &str) -> Result<T> {
        // Load from hierarchy
    }
}
```

---

### 3. ricecoder-telemetry (Logging, Metrics, Tracing)

**Purpose**: Unified observability across all crates

**Contents**:
- Structured logging setup
- Metrics collection
- Distributed tracing
- Performance monitoring
- Error tracking

**Dependencies**: ricecoder-core, tracing, tracing-subscriber, prometheus

**Used By**: All crates

**Example**:
```rust
// ricecoder-telemetry/src/lib.rs
pub fn init_tracing(level: Level) -> Result<()> {
    // Initialize tracing subscriber
}

pub struct Metrics {
    pub request_duration: Histogram,
    pub error_count: Counter,
}
```

---

### 4. ricecoder-validation (Input Validation)

**Purpose**: Unified input validation and sanitization

**Contents**:
- Path validation and sanitization
- String validation (allowlists, patterns)
- Configuration validation
- Input sanitization
- Security checks

**Dependencies**: ricecoder-core, regex

**Used By**: ricecoder-storage, ricecoder-files, ricecoder-commands, all feature crates

**Example**:
```rust
// ricecoder-validation/src/lib.rs
pub fn validate_path(path: &Path) -> Result<PathBuf> {
    // Validate and sanitize path
}

pub fn validate_identifier(name: &str) -> Result<String> {
    // Validate identifier format
}
```

---

### 5. ricecoder-async (Async Utilities)

**Purpose**: Unified async patterns and utilities

**Contents**:
- Cancellation token management
- Timeout utilities
- Stream utilities
- Concurrent execution patterns
- Async error handling

**Dependencies**: ricecoder-core, tokio, futures

**Used By**: ricecoder-execution, ricecoder-workflows, ricecoder-agents, all async crates

**Example**:
```rust
// ricecoder-async/src/lib.rs
pub struct CancellationToken { /* ... */ }

pub async fn with_timeout<F, T>(duration: Duration, f: F) -> Result<T>
where
    F: Future<Output = Result<T>>,
{
    // Execute with timeout
}
```

---

### 6. ricecoder-diff (Diff Generation and Application)

**Purpose**: Unified diff handling across all crates

**Contents**:
- Diff generation (unified, side-by-side)
- Diff parsing
- Hunk application
- Diff validation
- Syntax highlighting for diffs

**Dependencies**: ricecoder-core, similar, syntect

**Used By**: ricecoder-lsp, ricecoder-refactoring, ricecoder-tui, ricecoder-agents

**Example**:
```rust
// ricecoder-diff/src/lib.rs
pub struct DiffGenerator;

impl DiffGenerator {
    pub fn generate(old: &str, new: &str) -> Result<Diff> {
        // Generate unified diff
    }
}

pub struct DiffApplier;

impl DiffApplier {
    pub fn apply_hunk(source: &str, hunk: &Hunk) -> Result<String> {
        // Apply hunk to source
    }
}
```

---

### 7. ricecoder-analysis (Code Analysis Utilities)

**Purpose**: Unified code analysis and AST utilities

**Contents**:
- AST parsing utilities
- Symbol extraction
- Dependency analysis
- Code metrics
- Pattern matching

**Dependencies**: ricecoder-core, tree-sitter, tree-sitter-rust, tree-sitter-typescript, tree-sitter-python

**Used By**: ricecoder-lsp, ricecoder-completion, ricecoder-refactoring, ricecoder-research

**Example**:
```rust
// ricecoder-analysis/src/lib.rs
pub struct CodeAnalyzer;

impl CodeAnalyzer {
    pub fn extract_symbols(code: &str, language: &str) -> Result<Vec<Symbol>> {
        // Extract symbols from code
    }

    pub fn analyze_dependencies(code: &str, language: &str) -> Result<DependencyGraph> {
        // Analyze dependencies
    }
}
```

---

## Circular Dependency Prevention

### Rule 1: Strict Layering

**Principle**: Lower layers NEVER depend on higher layers

```
✓ ALLOWED:
  Layer 5 → Layer 4 → Layer 3 → Layer 2 → Layer 1

✗ FORBIDDEN:
  Layer 1 → Layer 2 (circular)
  Layer 3 → Layer 5 (upward dependency)
```

### Rule 2: Generic Crates at Foundation

**Principle**: Generic crates (Layer 1) have NO dependencies on feature crates

```
✓ ALLOWED:
  ricecoder-core → (only std, no other ricecoder crates)
  ricecoder-config → ricecoder-core
  ricecoder-telemetry → ricecoder-core

✗ FORBIDDEN:
  ricecoder-core → ricecoder-storage (circular)
  ricecoder-config → ricecoder-lsp (upward)
```

### Rule 3: Trait-Based Abstraction

**Principle**: Use traits to decouple implementations

```rust
// ricecoder-core/src/traits.rs
pub trait Provider: Send + Sync {
    fn analyze(&self, code: &str) -> Result<Analysis>;
}

// ricecoder-lsp/src/lib.rs
pub struct LspProvider;
impl Provider for LspProvider {
    fn analyze(&self, code: &str) -> Result<Analysis> {
        // Implementation
    }
}

// ricecoder-completion/src/lib.rs
pub struct CompletionProvider;
impl Provider for CompletionProvider {
    fn analyze(&self, code: &str) -> Result<Analysis> {
        // Implementation
    }
}
```

### Rule 4: Dependency Injection

**Principle**: Inject dependencies rather than creating them

```rust
// ✓ Good: Dependency injection
pub struct RefactoringEngine {
    analyzer: Arc<dyn Analyzer>,
    validator: Arc<dyn Validator>,
}

impl RefactoringEngine {
    pub fn new(analyzer: Arc<dyn Analyzer>, validator: Arc<dyn Validator>) -> Self {
        Self { analyzer, validator }
    }
}

// ✗ Bad: Direct dependency
pub struct RefactoringEngine {
    analyzer: LspAnalyzer,  // Tight coupling
}
```

---

## Code Reuse Patterns

### Pattern 1: Error Handling

**Shared in**: ricecoder-core

```rust
// ricecoder-core/src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Analysis failed: {0}")]
    Analysis(String),

    #[error("Validation failed: {0}")]
    Validation(String),
}

pub type Result<T> = std::result::Result<T, Error>;

// Used by all crates
use ricecoder_core::{Error, Result};
```

### Pattern 2: Configuration Loading

**Shared in**: ricecoder-config

```rust
// ricecoder-config/src/lib.rs
pub struct ConfigManager {
    storage: Arc<StorageManager>,
}

impl ConfigManager {
    pub fn load_language_config(&self, language: &str) -> Result<LanguageConfig> {
        // Try project-level first
        if let Some(config) = self.load_from_project(language)? {
            return Ok(config);
        }

        // Try user-level
        if let Some(config) = self.load_from_user(language)? {
            return Ok(config);
        }

        // Fall back to built-in
        self.load_builtin(language)
    }
}

// Used by ricecoder-lsp, ricecoder-completion, ricecoder-refactoring
use ricecoder_config::ConfigManager;
```

### Pattern 3: Logging and Telemetry

**Shared in**: ricecoder-telemetry

```rust
// ricecoder-telemetry/src/lib.rs
pub fn init_tracing(level: Level) -> Result<()> {
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(level)
        .with_target(true)
        .json()
        .init();
    Ok(())
}

// Used by all crates
use ricecoder_telemetry::init_tracing;

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing(Level::INFO)?;
    // Application code
}
```

### Pattern 4: Input Validation

**Shared in**: ricecoder-validation

```rust
// ricecoder-validation/src/lib.rs
pub fn validate_path(path: &Path) -> Result<PathBuf> {
    // Prevent directory traversal
    if path.components().any(|c| c == Component::ParentDir) {
        return Err(Error::Validation("Path traversal not allowed".into()));
    }

    // Validate path exists or can be created
    Ok(path.to_path_buf())
}

// Used by ricecoder-storage, ricecoder-files, ricecoder-commands
use ricecoder_validation::validate_path;
```

### Pattern 5: Async Utilities

**Shared in**: ricecoder-async

```rust
// ricecoder-async/src/lib.rs
pub async fn with_timeout<F, T>(duration: Duration, f: F) -> Result<T>
where
    F: Future<Output = Result<T>>,
{
    tokio::time::timeout(duration, f)
        .await
        .map_err(|_| Error::Timeout)?
}

// Used by ricecoder-execution, ricecoder-workflows, ricecoder-agents
use ricecoder_async::with_timeout;

async fn execute_with_timeout() -> Result<()> {
    with_timeout(Duration::from_secs(30), async {
        // Long-running operation
    }).await
}
```

### Pattern 6: Diff Handling

**Shared in**: ricecoder-diff

```rust
// ricecoder-diff/src/lib.rs
pub struct DiffGenerator;

impl DiffGenerator {
    pub fn generate(old: &str, new: &str) -> Result<Diff> {
        // Generate unified diff using similar crate
    }
}

pub struct DiffApplier;

impl DiffApplier {
    pub fn apply_hunk(source: &str, hunk: &Hunk) -> Result<String> {
        // Apply hunk to source code
    }
}

// Used by ricecoder-lsp, ricecoder-refactoring, ricecoder-tui
use ricecoder_diff::{DiffGenerator, DiffApplier};
```

### Pattern 7: Code Analysis

**Shared in**: ricecoder-analysis

```rust
// ricecoder-analysis/src/lib.rs
pub struct CodeAnalyzer;

impl CodeAnalyzer {
    pub fn extract_symbols(code: &str, language: &str) -> Result<Vec<Symbol>> {
        // Use tree-sitter to extract symbols
    }

    pub fn analyze_dependencies(code: &str, language: &str) -> Result<DependencyGraph> {
        // Build dependency graph
    }
}

// Used by ricecoder-lsp, ricecoder-completion, ricecoder-refactoring
use ricecoder_analysis::CodeAnalyzer;
```

---

## Crate Dependency Matrix

### Layer 1: Generic Shared Crates (Foundation)

| Crate | Dependencies | Used By |
|-------|--------------|---------|
| ricecoder-core | std only | All crates |
| ricecoder-config | ricecoder-core, serde, serde_yaml | ricecoder-storage, ricecoder-lsp, ricecoder-completion, ricecoder-refactoring |
| ricecoder-telemetry | ricecoder-core, tracing, tracing-subscriber | All crates |
| ricecoder-validation | ricecoder-core, regex | ricecoder-storage, ricecoder-files, ricecoder-commands |
| ricecoder-async | ricecoder-core, tokio, futures | ricecoder-execution, ricecoder-workflows, ricecoder-agents |
| ricecoder-diff | ricecoder-core, similar, syntect | ricecoder-lsp, ricecoder-refactoring, ricecoder-tui |
| ricecoder-analysis | ricecoder-core, tree-sitter, tree-sitter-* | ricecoder-lsp, ricecoder-completion, ricecoder-refactoring |

### Layer 2: Core Infrastructure

| Crate | Dependencies | Used By |
|-------|--------------|---------|
| ricecoder-storage | ricecoder-core, ricecoder-config, ricecoder-validation | ricecoder-files, ricecoder-lsp, ricecoder-completion, ricecoder-refactoring |
| ricecoder-files | ricecoder-core, ricecoder-validation, tokio | ricecoder-storage, ricecoder-commands, ricecoder-execution |

### Layer 3: Infrastructure Services

| Crate | Dependencies | Used By |
|-------|--------------|---------|
| ricecoder-providers | ricecoder-core | ricecoder-local-models, ricecoder-lsp, ricecoder-completion |
| ricecoder-permissions | ricecoder-core, ricecoder-storage | ricecoder-commands, ricecoder-execution |
| ricecoder-local-models | ricecoder-core, ricecoder-providers | ricecoder-execution, ricecoder-agents |
| ricecoder-research | ricecoder-core, ricecoder-analysis | ricecoder-agents, ricecoder-workflows |
| ricecoder-specs | ricecoder-core, ricecoder-storage | ricecoder-generation, ricecoder-commands |

### Layer 4: Domain Services

| Crate | Dependencies | Used By |
|-------|--------------|---------|
| ricecoder-execution | ricecoder-core, ricecoder-async, ricecoder-files, ricecoder-permissions | ricecoder-workflows, ricecoder-agents, ricecoder-cli |
| ricecoder-sessions | ricecoder-core, ricecoder-storage | ricecoder-execution, ricecoder-workflows, ricecoder-cli |
| ricecoder-modes | ricecoder-core, ricecoder-storage | ricecoder-execution, ricecoder-workflows, ricecoder-cli |
| ricecoder-commands | ricecoder-core, ricecoder-files, ricecoder-validation | ricecoder-execution, ricecoder-workflows, ricecoder-cli |
| ricecoder-generation | ricecoder-core, ricecoder-specs, ricecoder-analysis | ricecoder-workflows, ricecoder-agents |

### Layer 5: Application Features

| Crate | Dependencies | Used By |
|-------|--------------|---------|
| ricecoder-cli | ricecoder-core, ricecoder-execution, ricecoder-sessions, ricecoder-modes | Main binary |
| ricecoder-tui | ricecoder-core, ricecoder-diff, ratatui, crossterm | Main binary |
| ricecoder-agents | ricecoder-core, ricecoder-async, ricecoder-execution, ricecoder-workflows | ricecoder-cli, ricecoder-tui |
| ricecoder-workflows | ricecoder-core, ricecoder-async, ricecoder-execution | ricecoder-cli, ricecoder-agents |
| ricecoder-lsp | ricecoder-core, ricecoder-analysis, ricecoder-config, ricecoder-diff | ricecoder-cli |
| ricecoder-completion | ricecoder-core, ricecoder-analysis, ricecoder-config, ricecoder-lsp | ricecoder-cli |
| ricecoder-refactoring | ricecoder-core, ricecoder-analysis, ricecoder-config, ricecoder-diff | ricecoder-cli |

---

## Implementation Roadmap

### Phase 1: Create Generic Foundation Crates (Week 1)

**Tasks**:
1. Create ricecoder-core with common types and traits
2. Create ricecoder-config with configuration management
3. Create ricecoder-telemetry with logging and metrics
4. Create ricecoder-validation with input validation
5. Create ricecoder-async with async utilities
6. Create ricecoder-diff with diff handling
7. Create ricecoder-analysis with code analysis utilities

**Deliverables**:
- 7 new generic crates
- All with zero circular dependencies
- All with comprehensive tests
- All with documentation

### Phase 2: Refactor Existing Crates (Week 2-3)

**Tasks**:
1. Update ricecoder-storage to use ricecoder-config
2. Update ricecoder-files to use ricecoder-validation
3. Update ricecoder-lsp to use ricecoder-analysis, ricecoder-config, ricecoder-diff
4. Update ricecoder-completion to use ricecoder-analysis, ricecoder-config
5. Update ricecoder-refactoring to use ricecoder-analysis, ricecoder-config, ricecoder-diff
6. Update all crates to use ricecoder-telemetry
7. Update all async crates to use ricecoder-async

**Deliverables**:
- All crates refactored to use generic crates
- No circular dependencies
- All tests passing
- Code duplication reduced by 40-60%

### Phase 3: Verify and Optimize (Week 4)

**Tasks**:
1. Run dependency analysis to verify no circular dependencies
2. Measure code duplication reduction
3. Performance testing
4. Documentation updates
5. Integration testing

**Deliverables**:
- Verified dependency graph
- Performance metrics
- Updated documentation
- All tests passing

---

## Code Duplication Reduction Targets

### Current State (Estimated)

- Error handling duplicated across 18 crates: ~500 lines
- Configuration loading duplicated across 5 crates: ~400 lines
- Logging setup duplicated across 18 crates: ~300 lines
- Input validation duplicated across 5 crates: ~250 lines
- Async utilities duplicated across 8 crates: ~400 lines
- Diff handling duplicated across 3 crates: ~300 lines
- Code analysis duplicated across 3 crates: ~350 lines

**Total Estimated Duplication**: ~2,500 lines

### Target State (After Refactoring)

- All error handling in ricecoder-core: ~100 lines
- All configuration in ricecoder-config: ~150 lines
- All logging in ricecoder-telemetry: ~100 lines
- All validation in ricecoder-validation: ~100 lines
- All async utilities in ricecoder-async: ~150 lines
- All diff handling in ricecoder-diff: ~150 lines
- All code analysis in ricecoder-analysis: ~200 lines

**Total After Refactoring**: ~950 lines

**Reduction**: ~60% (1,550 lines eliminated)

---

## Circular Dependency Prevention Checklist

### Before Adding a Dependency

- [ ] Is the dependency in a lower layer?
- [ ] Does the dependency create a cycle?
- [ ] Can the dependency be replaced with a trait?
- [ ] Can the dependency be injected instead?
- [ ] Is the dependency necessary or can it be eliminated?

### Before Creating a New Crate

- [ ] Does it depend only on lower layers?
- [ ] Does it have a single, clear responsibility?
- [ ] Can it be used by multiple other crates?
- [ ] Does it avoid circular dependencies?
- [ ] Is it generic enough for reuse?

### Before Merging Code

- [ ] Run `cargo tree` to verify dependency graph
- [ ] Check for circular dependencies: `cargo tree --duplicates`
- [ ] Verify no upward dependencies
- [ ] Verify all tests pass
- [ ] Verify no clippy warnings

---

## Verification Commands

```bash
# Check for circular dependencies
cargo tree --duplicates

# Visualize dependency graph
cargo tree --graph

# Check specific crate dependencies
cargo tree -p ricecoder-lsp

# Verify no circular imports
cargo check --all

# Run all tests
cargo test --all

# Check for code duplication
cargo clippy --all -- -D warnings
```

---

## Benefits of This Strategy

### 1. Code Reuse

- **60% reduction** in code duplication
- **Single source of truth** for common functionality
- **Easier maintenance** - fix once, benefit everywhere
- **Consistent patterns** across all crates

### 2. Circular Dependency Prevention

- **Strict layering** prevents circular dependencies
- **Trait-based abstraction** enables loose coupling
- **Dependency injection** reduces tight coupling
- **Clear dependency graph** easy to understand and maintain

### 3. Scalability

- **Easy to add new crates** without circular dependencies
- **Generic crates** support unlimited feature crates
- **Modular design** enables parallel development
- **Clear boundaries** between concerns

### 4. Maintainability

- **Fewer lines of code** to maintain
- **Clearer dependencies** easier to understand
- **Consistent error handling** across all crates
- **Unified logging** for better observability

### 5. Testing

- **Generic crates** easier to test in isolation
- **Trait-based design** enables mock implementations
- **Dependency injection** enables better test setup
- **Reduced coupling** enables faster tests

---

## Migration Guide

### For Existing Crates

1. **Identify duplicated code** in your crate
2. **Check if it exists** in a generic crate
3. **Replace with import** from generic crate
4. **Update tests** to use generic crate
5. **Verify no circular dependencies** with `cargo tree`
6. **Run all tests** to ensure compatibility

### For New Crates

1. **Identify dependencies** needed
2. **Check dependency layer** - should only depend on lower layers
3. **Use generic crates** for common functionality
4. **Implement traits** from ricecoder-core
5. **Inject dependencies** rather than creating them
6. **Verify dependency graph** before merging

---

## Related Documents

- **Architecture Standards**: `.kiro/steering/architecture-standards.md`
- **Code Reuse Guide**: `.kiro/steering/ricecoder-reuse.md`
- **Quality Standards**: `.kiro/steering/quality-standards.md`
- **Module Organization**: `.kiro/steering/rust-module-organization.md`

---

## Success Criteria

- [ ] 7 generic crates created with zero circular dependencies
- [ ] All existing crates refactored to use generic crates
- [ ] 60% reduction in code duplication
- [ ] All tests passing
- [ ] No clippy warnings
- [ ] Dependency graph verified with no cycles
- [ ] Documentation complete
- [ ] Performance maintained or improved

---

*Created: December 4, 2025*
*Status: Ready for Implementation*
*Scope: All 18+ ricecoder crates*
