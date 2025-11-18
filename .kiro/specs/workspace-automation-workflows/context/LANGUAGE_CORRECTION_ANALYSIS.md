# Language Correction Analysis: TypeScript → Rust

## Summary

The tasks.md file specifies **TypeScript** for task 1.0, but the existing `wst` (Workspace Tools) project in `/automation/` is written in **Rust**. This is a mistake that needs correction.

## Evidence

### Existing Rust Project

- **Location**: `/automation/`
- **Build System**: Cargo (Rust package manager)
- **Configuration**: `Cargo.toml` with Rust dependencies
- **Source Code**: `src/main.rs`, `src/lib.rs` (Rust files)
- **Binary**: `wst` (Workspace Tools CLI)
- **Status**: Fully functional with 6 commands implemented

### Rust Project Structure

```
automation/
├── Cargo.toml                    # Rust configuration
├── src/
│   ├── main.rs                   # CLI entry point
│   ├── lib.rs                    # Library interface
│   ├── commands/                 # Command implementations
│   │   ├── scaffold.rs
│   │   ├── generate.rs
│   │   ├── test.rs
│   │   ├── lint.rs
│   │   ├── validate_schemas.rs
│   │   └── dataset_builder/
│   ├── mcp/                      # MCP server implementation
│   │   ├── server.rs
│   │   └── tools.rs
│   └── utils/                    # Shared utilities
│       ├── colors.rs
│       ├── fs.rs
│       ├── project.rs
│       └── exec.rs
└── tests/                        # Integration tests
```

### Key Rust Dependencies

- **CLI**: `clap` (argument parsing)
- **Async**: `tokio` (async runtime)
- **Web**: `axum` (web framework for MCP server)
- **Serialization**: `serde`, `serde_json`, `serde_yaml`, `toml`
- **File System**: `walkdir`, `ignore`
- **UI**: `colored`, `dialoguer`, `indicatif`
- **Utilities**: `regex`, `chrono`, `sha1`

### Design Document Reference

From `design.md`:
> **Tool Location**: AutoHelper is implemented in the `/automation/` folder and evolves from the existing `wst` (Workspace Tools) CLI tool.

This clearly indicates AutoHelper should evolve from the existing Rust tool, not be rewritten in TypeScript.

## What Needs to Change

### 1. Task 1.0 Research Step

**Current**: "Research best practices for **TypeScript** project structure and interface design"

**Should Be**: "Research best practices for **Rust** project structure and module organization"

**Changes**:

- Replace TypeScript references with Rust
- Research Rust module system (not TypeScript interfaces)
- Research Rust trait system (equivalent to interfaces)
- Research Rust error handling patterns
- Research Rust async/await patterns (already using tokio)
- Research Rust CLI best practices (already using clap)

### 2. Task 1 Implementation Steps

**Current**:

- Create directory structure for core modules (TypeScript)
- Define TypeScript interfaces
- Create base classes for extensibility

**Should Be**:

- Extend existing Rust module structure
- Define Rust traits for core abstractions
- Create base implementations using Rust patterns
- Leverage existing command structure

### 3. Core Abstractions to Implement (Rust)

Instead of TypeScript interfaces, use Rust traits:

```rust
// Core traits (instead of interfaces)
pub trait Workspace { ... }
pub trait Project { ... }
pub trait Metadata { ... }
pub trait Entity { ... }
pub trait Rule { ... }
pub trait Template { ... }
pub trait Generator { ... }
pub trait Validator { ... }
pub trait LearningSession { ... }
pub trait StorageAdapter { ... }
pub trait AuditTrail { ... }
```

### 4. Module Organization (Rust)

Extend the existing structure:

```
automation/src/
├── core/                         # Core abstractions
│   ├── mod.rs
│   ├── types.rs                  # Type definitions
│   ├── traits.rs                 # Core traits
│   └── errors.rs                 # Error types
├── metadata/                     # Metadata management
│   ├── mod.rs
│   ├── store.rs
│   ├── models.rs
│   └── operations.rs
├── generation/                   # Code generation
│   ├── mod.rs
│   ├── engine.rs
│   ├── templates.rs
│   └── validators.rs
├── governance/                   # Governance and rules
│   ├── mod.rs
│   ├── rules.rs
│   ├── validators.rs
│   └── enforcement.rs
├── learning/                     # Learning system
│   ├── mod.rs
│   ├── analyzer.rs
│   ├── proposer.rs
│   └── storage.rs
├── storage/                      # Persistence layer
│   ├── mod.rs
│   ├── adapters.rs
│   ├── migrations.rs
│   └── audit.rs
├── commands/                     # Existing commands (keep)
├── mcp/                          # Existing MCP server (keep)
├── utils/                        # Existing utilities (keep)
├── main.rs                       # Existing CLI entry (keep)
└── lib.rs                        # Existing library interface (keep)
```

## Rust-Specific Considerations

### 1. Traits vs Interfaces

Rust uses traits instead of interfaces:

```rust
pub trait MetadataStore {
    fn read(&self, id: &str) -> Result<Metadata>;
    fn write(&self, metadata: Metadata) -> Result<()>;
}
```

### 2. Error Handling

Rust uses `Result<T>` and custom error types:

```rust
#[derive(thiserror::Error, Debug)]
pub enum AutoHelperError {
    #[error("Metadata not found: {0}")]
    MetadataNotFound(String),
    
    #[error("Validation failed: {0}")]
    ValidationFailed(String),
}
```

### 3. Async/Await

Already using `tokio` for async operations:

```rust
pub async fn generate(&self, request: GenerationRequest) -> Result<GenerationResult> {
    // Implementation
}
```

### 4. Serialization

Already using `serde` for JSON/YAML:

```rust
#[derive(Serialize, Deserialize)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    // ...
}
```

### 5. Module System

Rust modules are organized by file/directory:

```rust
// src/core/mod.rs
pub mod types;
pub mod traits;
pub mod errors;

pub use types::*;
pub use traits::*;
pub use errors::*;
```

## Files to Update

1. **tasks.md**
   - Task 1.0: Change TypeScript to Rust
   - Task 1: Update implementation steps for Rust
   - All subsequent tasks: Ensure Rust focus

2. **design.md** (Optional)
   - Add section on Rust implementation approach
   - Document trait-based architecture
   - Clarify module organization

3. **requirements.md** (Optional)
   - No changes needed (language-agnostic)
   - Already specifies AutoHelper as the tool

## Recommendation

**Update tasks.md immediately** to reflect Rust as the implementation language. This is a critical correction that affects all subsequent tasks.

The existing Rust project provides:

- ✅ CLI framework (clap)
- ✅ Command structure
- ✅ MCP server foundation
- ✅ File system utilities
- ✅ Project discovery
- ✅ Cross-platform support

These can be extended with the core abstractions (traits, types, error handling) needed for AutoHelper.
