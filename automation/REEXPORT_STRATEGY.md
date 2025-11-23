# Re-Export Strategy for Automation Project

## Overview

This document outlines the comprehensive re-export strategy to fix all imports across the automation project using Rust's re-export mechanism.

## Core Principle

Every module's `mod.rs` should re-export all public types from its submodules, allowing simplified imports.

## Benefits

1. **Simplified Imports**: `use workspace_tools::generation::Template` instead of deep nesting
2. **Centralized API**: All public exports defined in one place per module
3. **Easier Refactoring**: Moving files doesn't break imports
4. **Clear Public API**: Explicit about what's public vs internal
5. **Better IDE Support**: Cleaner autocomplete suggestions

## Re-Export Hierarchy

```
workspace_tools (lib.rs)
├── core/mod.rs
│   ├── entity, error, identity, initialization, namespace, project, versioning, workspace
├── cli/mod.rs
│   ├── completion, error, help, parser, registry, router, interactive
├── commands/mod.rs
├── infrastructure/mod.rs
│   ├── boilerplate_management/mod.rs
│   ├── build/mod.rs
│   ├── generation/mod.rs (45+ submodules)
│   ├── governance/mod.rs
│   ├── learning/mod.rs
│   ├── llm_integration/mod.rs
│   ├── metadata/mod.rs
│   ├── migration/mod.rs
│   ├── mcp/mod.rs
│   ├── protocol/mod.rs
│   ├── standards/mod.rs
│   ├── storage/mod.rs
│   ├── telemetry/mod.rs
│   ├── testing/mod.rs
│   ├── workflow/mod.rs
│   └── document_management/mod.rs
├── utils/mod.rs
└── deprecated/mod.rs
```

## Implementation Pattern

### Level 1: Leaf Module (Single File)
```rust
// src/infrastructure/generation/boilerplate.rs
pub struct Boilerplate { /* ... */ }
pub struct BoilerplateFile { /* ... */ }
```

### Level 2: Parent Module (Multiple Files)
```rust
// src/infrastructure/generation/mod.rs
pub mod boilerplate;
pub mod cache;
pub mod error;
pub mod orchestrator;
pub mod renderer;
pub mod template;

// Re-export commonly used types
pub use boilerplate::{Boilerplate, BoilerplateFile};
pub use cache::GenerationCache;
pub use error::{GenerationError, GenerationResult};
pub use orchestrator::GenerationOrchestrator;
pub use renderer::TemplateRenderer;
pub use template::{Template, TemplateContext};

// Prelude for convenience imports
pub mod prelude {
    pub use super::{
        Boilerplate, BoilerplateFile, GenerationCache, GenerationError, GenerationResult,
        GenerationOrchestrator, TemplateRenderer, Template, TemplateContext,
    };
}
```

### Level 3: Top-Level Module
```rust
// src/infrastructure/mod.rs
pub mod boilerplate_management;
pub mod build;
pub mod generation;
pub mod governance;
pub mod learning;
pub mod llm_integration;
pub mod metadata;
pub mod migration;
pub mod mcp;
pub mod protocol;
pub mod standards;
pub mod storage;
pub mod telemetry;
pub mod testing;
pub mod workflow;
pub mod document_management;

// Re-export key types from submodules
pub use generation::{
    Boilerplate, GenerationConfig, GenerationOutput, Template, TemplateRenderer,
};
pub use boilerplate_management::BoilerplateManager;
pub use governance::GovernanceEngine;
pub use standards::StandardsValidator;
pub use workflow::WorkflowEngine;
pub use learning::LearningEngine;
pub use llm_integration::LlmClient;
pub use metadata::MetadataStore;
pub use storage::StorageEngine;
pub use telemetry::Telemetry;
pub use testing::TestRunner;
pub use build::BuildEngine;
pub use protocol::ProtocolHandler;
pub use migration::MigrationEngine;
pub use mcp::McpServer;
pub use document_management::DocumentManager;

pub mod prelude {
    pub use super::{
        Boilerplate, GenerationConfig, GenerationOutput, Template, TemplateRenderer,
        BoilerplateManager, GovernanceEngine, StandardsValidator, WorkflowEngine,
        LearningEngine, LlmClient, MetadataStore, StorageEngine, Telemetry, TestRunner,
        BuildEngine, ProtocolHandler, MigrationEngine, McpServer, DocumentManager,
    };
}
```

## Import Patterns After Re-Export

### Before (Deep Nesting)
```rust
use workspace_tools::infrastructure::generation::template::Template;
use workspace_tools::infrastructure::generation::orchestrator::GenerationOrchestrator;
use workspace_tools::infrastructure::generation::error::GenerationError;
```

### After (Simplified)
```rust
use workspace_tools::generation::{Template, GenerationOrchestrator, GenerationError};
// or
use workspace_tools::infrastructure::generation::{Template, GenerationOrchestrator, GenerationError};
// or with prelude
use workspace_tools::prelude::*;
```

## Implementation Phases

### Phase 1: Core Module Re-Exports
- Update `src/core/mod.rs` with re-exports
- Create `src/core/prelude.rs`

### Phase 2: CLI Module Re-Exports
- Update `src/cli/mod.rs` with re-exports
- Create `src/cli/prelude.rs`

### Phase 3: Infrastructure Submodules
- Update each infrastructure submodule's `mod.rs`:
  - generation, boilerplate_management, governance, standards, workflow
  - learning, llm_integration, metadata, storage, telemetry
  - testing, build, protocol, migration, mcp, document_management

### Phase 4: Utils and Commands
- Update `src/utils/mod.rs`
- Update `src/commands/mod.rs`

### Phase 5: Root Library
- Update `src/lib.rs` with final re-exports

### Phase 6: Fix All Imports
- Update all source files to use re-exported paths
- Run `cargo check` to verify
- Run `cargo clippy` to identify issues
- Run `cargo test` to ensure functionality

## Verification Steps

1. **Compile Check**
   ```bash
   cargo check
   ```

2. **Clippy Lint**
   ```bash
   cargo clippy --all-targets --all-features -- -D warnings
   ```

3. **Test Suite**
   ```bash
   cargo test --all-features
   ```

4. **Documentation**
   ```bash
   cargo doc --no-deps --open
   ```

## Maintenance Guidelines

1. **When Adding New Types**
   - Add to module's `mod.rs` re-exports
   - Add to module's `prelude` if commonly used
   - Update parent module re-exports if top-level

2. **When Removing Types**
   - Remove from re-exports
   - Update prelude
   - Check for breaking changes

3. **When Moving Files**
   - Update re-exports in old location
   - Add re-exports in new location
   - Verify imports still work

4. **When Refactoring**
   - Keep re-exports stable
   - Avoid breaking public API
   - Document migration path if needed
