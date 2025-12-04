# Ricecoder Architecture Refactoring - Design

**Status**: ACTIVE - Applies to all ricecoder features

**Date**: December 4, 2025

**Purpose**: Define architecture patterns and implementation approach for refactoring all ricecoder features.

---

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                    Ricecoder Features                       │
│  (LSP, Completion, Refactoring, Hooks, Themes, etc.)       │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│              Configuration-Driven Layer                      │
│  (Pluggable Providers, Configuration Loading)              │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│              Storage Integration Layer                       │
│  (StorageManager, PathResolver, ResourceType)              │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│                  ricecoder-storage Crate                    │
│  (Global Store, Project Store, Configuration Manager)      │
└─────────────────────────────────────────────────────────────┘
```

---

## Configuration Hierarchy

All features implement the same configuration hierarchy:

```
Priority (highest to lowest):
1. Runtime overrides (CLI flags, API calls)
2. Project-level config (./.agent/feature/languages/*.yaml)
3. User-level config (~/.ricecoder/feature/languages/*.yaml)
4. Built-in config (ricecoder-storage/feature/languages/*.yaml)
5. Fallback (generic behavior)
```

---

## Storage Integration Pattern

### Step 1: Add Resource Type

```rust
// ricecoder-storage/src/types.rs
pub enum ResourceType {
    // ... existing types ...
    FeatureLanguageConfig,  // Add for each feature
}
```

### Step 2: Create Storage Module

```
ricecoder-storage/src/feature/
├── mod.rs
└── languages/
    ├── rust.yaml
    ├── typescript.yaml
    └── python.yaml
```

### Step 3: Implement Configuration Loading

```rust
// feature/src/config/manager.rs
use ricecoder_storage::manager::StorageManager;
use ricecoder_storage::types::ResourceType;

pub struct FeatureConfigManager {
    storage: Arc<dyn StorageManager>,
}

impl FeatureConfigManager {
    pub fn load_language_config(&self, language: &str) -> Result<LanguageConfig, Error> {
        // Try project-level first
        if let Some(project_path) = self.storage.project_resource_path(ResourceType::FeatureLanguageConfig) {
            let config_path = project_path.join(format!("{}.yaml", language));
            if config_path.exists() {
                return load_config_from_file(&config_path);
            }
        }

        // Try user-level
        let global_path = self.storage.global_resource_path(ResourceType::FeatureLanguageConfig);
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

## Configuration-Driven Architecture Pattern

### Step 1: Define Provider Trait

```rust
// feature/src/providers.rs
pub trait FeatureProvider: Send + Sync {
    fn analyze(&self, code: &str, language: &str) -> Result<Output, Error>;
}
```

### Step 2: Implement Generic Engine

```rust
// feature/src/engine.rs
pub struct GenericFeatureEngine {
    registry: Arc<ConfigRegistry>,
    providers: Arc<ProviderRegistry>,
}

impl GenericFeatureEngine {
    pub fn execute(&self, code: &str, language: &str) -> Result<Output, Error> {
        // Get provider for language
        if let Some(provider) = self.providers.get(language) {
            return provider.analyze(code, language);
        }

        // Fall back to generic implementation
        self.generic_analyze(code)
    }
}
```

### Step 3: Implement Language-Specific Adapters

```rust
// feature/src/adapters.rs
pub struct RustAdapter;
pub struct TypeScriptAdapter;
pub struct PythonAdapter;

impl FeatureProvider for RustAdapter {
    fn analyze(&self, code: &str, language: &str) -> Result<Output, Error> {
        // Rust-specific implementation
    }
}
```

---

## Module Organization Pattern

### Directory Structure

```
src/
├── lib.rs                    # Re-exports public types
├── types.rs                  # Core data structures
├── engine.rs                 # Generic engine
├── providers.rs              # Provider traits
├── config/
│   ├── mod.rs               # Re-exports
│   ├── types.rs             # Configuration types
│   ├── loader.rs            # Configuration loading
│   └── manager.rs           # Configuration manager
├── adapters.rs              # Language-specific adapters
└── error.rs                 # Error types
```

### Re-Export Pattern

```rust
// src/lib.rs
pub use self::types::{Output, Input};
pub use self::engine::GenericFeatureEngine;
pub use self::providers::FeatureProvider;
pub use self::config::{Config, ConfigManager};
pub use self::error::{Error, Result};

mod types;
mod engine;
mod providers;
mod config;
mod adapters;
mod error;
```

---

## Documentation Pattern

### Wiki Structure

```
projects/ricecoder.wiki/
├── Feature-Name.md              # Main guide
├── Feature-Configuration.md     # Configuration guide
├── Feature-Architecture.md      # Architecture documentation
└── Feature-Language-Support.md  # Language support guide (if applicable)
```

### Main Guide Template

```markdown
# Feature Name

**Status**: ✅ Complete

**Phase**: Phase N

---

## Overview

Brief description of the feature.

## Key Features

- Feature 1
- Feature 2
- Feature 3

## How to Use

Step-by-step usage guide.

## Configuration

Configuration options and examples.

## Examples

Practical examples.

## Troubleshooting

Common issues and solutions.

## See Also

- [Configuration](./Feature-Configuration.md)
- [Architecture](./Feature-Architecture.md)
- [Home](./Home.md)
```

---

## Implementation Phases

### Phase 1: Storage Integration (2-3 hours per feature)

**Tasks**:
1. Add `ricecoder-storage` dependency
2. Refactor configuration loading to use `StorageManager`
3. Use `PathResolver` for cross-platform paths
4. Implement configuration hierarchy

**Deliverables**:
- Feature uses `StorageManager`
- Feature uses `PathResolver`
- Configuration hierarchy implemented

### Phase 2: Configuration Migration (1-2 hours per feature)

**Tasks**:
1. Create storage module for feature
2. Move built-in configurations
3. Add `ResourceType` entry
4. Implement configuration discovery

**Deliverables**:
- Built-in configurations in storage
- `ResourceType` added
- Configuration discovery working

### Phase 3: Module Reorganization (1 hour per feature)

**Tasks**:
1. Reorganize configuration module
2. Add proper re-exports
3. Update all imports
4. Follow Rust standards

**Deliverables**:
- Proper module structure
- Clean public APIs
- All imports updated

### Phase 4: Documentation Migration (1-2 hours per feature)

**Tasks**:
1. Create wiki pages
2. Move architecture documentation
3. Move configuration guide
4. Update wiki home page

**Deliverables**:
- All documentation in wiki
- Old documentation deleted
- Wiki home page updated

### Phase 5: Test Updates (1 hour per feature)

**Tasks**:
1. Update configuration tests
2. Update integration tests
3. Verify all tests pass
4. Verify storage integration

**Deliverables**:
- All tests passing
- Storage integration verified
- Configuration hierarchy verified

### Phase 6: Checkpoint (30 minutes per feature)

**Tasks**:
1. Run full test suite
2. Verify no clippy warnings
3. Verify storage integration
4. Verify backward compatibility

**Deliverables**:
- All tests passing
- Zero warnings
- Backward compatibility verified

---

## Configuration File Format

All features use YAML for configuration:

```yaml
language: rust
extensions:
  - .rs
parser_plugin: tree-sitter-rust
rules:
  - pattern: "unused_variable"
    severity: warning
    message: "Unused variable: {name}"
actions:
  - diagnostic: "unused_variable"
    action: "remove_variable"
```

---

## Error Handling

All features use explicit error types:

```rust
#[derive(Debug, thiserror::Error)]
pub enum FeatureError {
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    #[error("Storage error: {0}")]
    StorageError(#[from] StorageError),
    
    #[error("Analysis failed: {0}")]
    AnalysisFailed(String),
}

pub type Result<T> = std::result::Result<T, FeatureError>;
```

---

## Testing Strategy

### Unit Tests
- Configuration loading
- Provider implementations
- Error handling

### Integration Tests
- Multi-language support
- Configuration hierarchy
- Storage integration

### Property Tests
- Configuration-driven behavior
- Language-specific correctness
- Graceful degradation

---

## Performance Considerations

### Caching
- Cache parsed configurations
- Cache provider instances
- Invalidate on configuration changes

### Optimization
- Lazy load providers
- Batch process requests
- Profile hot paths

### Targets
- Configuration loading: < 100ms
- Provider lookup: < 50ms
- Path resolution: < 10ms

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

## Rollout Strategy

### Phase 1: LSP Integration
- Implement refactoring for LSP
- Verify all tests pass
- Document lessons learned

### Phase 2: Completion & Refactoring
- Apply same pattern to Completion and Refactoring
- Verify consistency
- Update documentation

### Phase 3: Other Features
- Apply pattern to remaining features
- Batch implementation
- Parallel execution where possible

---

## Success Metrics

- [ ] All features use `ricecoder-storage`
- [ ] All features implement configuration-driven architecture
- [ ] All features follow module organization standards
- [ ] All documentation in wiki
- [ ] All tests passing
- [ ] Zero clippy warnings
- [ ] Backward compatibility maintained
- [ ] Configuration hierarchy working
- [ ] Performance targets met

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-refactoring-architecture/requirements.md`
- **Tasks**: `.kiro/specs/ricecoder-refactoring-architecture/tasks.md`
- **Architecture Standards**: `.kiro/steering/architecture-standards.md`
- **Module Organization**: `.kiro/steering/rust-module-organization.md`

