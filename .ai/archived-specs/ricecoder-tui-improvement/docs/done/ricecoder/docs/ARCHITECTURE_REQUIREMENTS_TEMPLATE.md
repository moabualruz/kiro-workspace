# Architecture Requirements Template

**Purpose**: Standard architecture requirements to include in ALL ricecoder feature specs.

**Usage**: Copy the relevant sections below into each feature's requirements.md and design.md files.

---

## Standard Requirements Section (Add to requirements.md)

### Requirement 0: Code Reusability Across Ricecoder Crates

**User Story:** As a developer, I want to reuse common code patterns across ricecoder crates, so that I can reduce duplication and maintain consistency.

#### Acceptance Criteria

1. WHEN implementing features THEN the system SHALL identify and reuse common code from other ricecoder crates
2. WHEN common patterns exist THEN the system SHALL extract to shared modules in `ricecoder-storage`, `ricecoder-files`, or other shared crates
3. WHEN implementing configuration loading THEN the system SHALL use `ricecoder-storage` crate instead of duplicating code
4. WHEN implementing error handling THEN the system SHALL use common error types from shared crates
5. WHEN implementing file operations THEN the system SHALL use `ricecoder-files` crate instead of duplicating code
6. WHEN code is duplicated across crates THEN the system SHALL refactor to shared modules with clear ownership

---

### Requirement N: Configuration-Driven Language/Feature Support

**User Story:** As a system administrator, I want to configure feature behavior through configuration files, so that I can customize without code changes.

#### Acceptance Criteria

1. WHEN loading configuration THEN the system SHALL read definitions from configuration files (YAML/JSON)
2. WHEN loading configuration THEN the system SHALL validate configuration for completeness
3. WHEN analyzing code in a configured language THEN the system SHALL apply language-specific rules from configuration
4. WHEN analyzing code in an unconfigured language THEN the system SHALL provide generic fallback behavior
5. WHEN configuration changes THEN the system SHALL reload without restarting
6. WHEN configuration is invalid THEN the system SHALL report errors with clear remediation steps

---

### Requirement N+1: Storage Integration

**User Story:** As a developer, I want the feature to use the centralized storage system, so that configuration management is consistent across all ricecoder features.

#### Acceptance Criteria

1. WHEN loading configuration THEN the system SHALL use `ricecoder-storage` crate for path resolution
2. WHEN resolving paths THEN the system SHALL use `PathResolver` for cross-platform compatibility
3. WHEN managing configurations THEN the system SHALL support configuration hierarchy (Runtime → Project → User → Built-in → Fallback)
4. WHEN a feature needs configuration THEN the system SHALL load from storage without hardcoding paths
5. WHEN storage paths change THEN the system SHALL continue working without code changes
6. WHEN discovering resources THEN the system SHALL use storage manager to find configurations

---

### Requirement N+2: Module Organization and Documentation

**User Story:** As a developer, I want the feature to follow consistent module organization and have centralized documentation, so that the codebase is easy to navigate and maintain.

#### Acceptance Criteria

1. WHEN organizing modules THEN the system SHALL use `mod.rs` for parent modules with re-exports
2. WHEN defining public APIs THEN the system SHALL re-export all public types in `mod.rs`
3. WHEN documenting features THEN the system SHALL place documentation in `projects/ricecoder/wiki/`
4. WHEN creating feature guides THEN the system SHALL create main guide, configuration guide, and architecture documentation
5. WHEN updating documentation THEN the system SHALL update wiki home page with links
6. WHEN completing features THEN the system SHALL delete old documentation from feature crates

---

## Standard Design Sections (Add to design.md)

### Architecture Pattern

```
┌─────────────────────────────────────────────────────────────┐
│         Language Configuration Loader                        │
│  - Load providers for detected language                     │
│  - Load rules and patterns                                  │
│  - Fallback to generic behavior if unconfigured             │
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
│            Feature Manager (Language-Agnostic)              │
│  - Generic engine with pluggable providers                  │
│  - Language-specific providers loaded from config           │
│  - Graceful degradation for unconfigured languages          │
└─────────────────────────────────────────────────────────────┘
```

### Configuration Hierarchy

```
Priority (highest to lowest):
1. Runtime overrides (CLI flags, API calls)
2. Project-level config (./.agent/{feature}/languages/*.yaml)
3. User-level config (~/.ricecoder/{feature}/languages/*.yaml)
4. Built-in config (ricecoder-storage/{feature}/languages/*.yaml)
5. Fallback (generic behavior)
```

### Module Organization

```
projects/ricecoder/crates/ricecoder-{feature}/
├── src/
│   ├── lib.rs                    # Re-exports public types
│   ├── types.rs                  # Core data structures
│   ├── engine.rs                 # Generic engine
│   ├── providers.rs              # Provider traits
│   ├── config/
│   │   ├── mod.rs               # Re-exports
│   │   ├── types.rs             # Configuration types
│   │   ├── loader.rs            # Configuration loading
│   │   └── manager.rs           # Configuration manager
│   ├── adapters/
│   │   ├── mod.rs               # Re-exports
│   │   ├── rust.rs              # Rust-specific adapter
│   │   ├── typescript.rs        # TypeScript-specific adapter
│   │   └── python.rs            # Python-specific adapter
│   └── error.rs                 # Error types
├── tests/
│   └── {feature}_properties.rs  # Property-based tests
└── Cargo.toml
```

### Standard Provider Trait

```rust
pub trait {Feature}Provider: Send + Sync {
    fn language(&self) -> &str;
    
    async fn process(
        &self,
        code: &str,
        position: Position,
    ) -> Result<{Feature}Result>;
}
```

### Standard Configuration Types

```rust
pub struct {Feature}Config {
    pub language: String,
    pub extensions: Vec<String>,
    pub rules: Vec<{Feature}Rule>,
    pub provider: Option<String>,  // Reference to external provider
}
```

### Standard Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum {Feature}Error {
    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Storage error: {0}")]
    StorageError(#[from] StorageError),

    #[error("Processing failed: {0}")]
    ProcessingFailed(String),
}

pub type Result<T> = std::result::Result<T, {Feature}Error>;
```

---

## Standard Tasks Section (Add to tasks.md)

### Storage Integration Task

```markdown
- [ ] N. Storage Integration

  - [ ] N.1 Integrate with ricecoder-storage
    - Add `ricecoder-storage` dependency to Cargo.toml
    - Refactor configuration loading to use `StorageManager` trait
    - Use `PathResolver` for cross-platform path resolution
    - Implement configuration hierarchy: Runtime → Project → User → Built-in → Fallback
    - _Requirements: Storage-1, Storage-2, Storage-3_

  - [ ] N.2 Move configuration files to ricecoder-storage
    - Create `ricecoder-storage/src/{feature}/` module
    - Create `ricecoder-storage/src/{feature}/languages/` directory
    - Move built-in language configurations
    - Add `ResourceType::{Feature}LanguageConfig` to storage types
    - _Requirements: Storage-1, Storage-2_

  - [ ] N.3 Update module organization for Rust standards
    - Reorganize configuration module with proper re-exports
    - Add re-exports in `src/lib.rs`
    - Update all imports to use re-exported types
    - _Requirements: Architecture standards_

  - [ ] N.4 Move documentation to ricecoder/wiki
    - Create `projects/ricecoder/wiki/{Feature}.md` - Main guide
    - Create `projects/ricecoder/wiki/{Feature}-Configuration.md` - Configuration guide
    - Create `projects/ricecoder/wiki/{Feature}-Architecture.md` - Architecture documentation
    - Update `projects/ricecoder/wiki/Home.md` with links
    - _Requirements: Documentation standards_
```

---

## Checklist for New Specs

When creating a new ricecoder feature spec:

- [ ] Add Requirement 0: Code Reusability
- [ ] Add Configuration-Driven Language Support requirement
- [ ] Add Storage Integration requirement
- [ ] Add Module Organization and Documentation requirement
- [ ] Include architecture diagram with configuration loader and storage layer
- [ ] Include configuration hierarchy documentation
- [ ] Include module organization structure
- [ ] Include provider trait definition
- [ ] Include configuration types
- [ ] Include error handling pattern
- [ ] Add storage integration tasks
- [ ] Add documentation tasks

---

*This template ensures all ricecoder features follow consistent architecture patterns from the start.*
