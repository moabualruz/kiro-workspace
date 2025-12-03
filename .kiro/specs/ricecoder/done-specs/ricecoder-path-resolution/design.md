# RiceCoder Path Resolution Refactoring - Design

**Status**: DESIGN PHASE

**Date**: December 3, 2025

**Phase**: Alpha

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Overview

This design refactors path resolution throughout the RiceCoder codebase to use the `ricecoder_storage::PathResolver` abstraction layer instead of hardcoded paths. This ensures consistency, enables environment variable overrides, and centralizes path logic.

**MANDATORY REQUIREMENT**: Every single path resolution operation in the entire codebase MUST use `ricecoder_storage::PathResolver`. No exceptions. No hardcoded paths. This is a non-negotiable architectural constraint.

## Architecture

```
┌─────────────────────────────────────────────────────────┐
│         MANDATORY Path Resolution Layer                  │
│     (ALL path resolution MUST go through this)           │
├─────────────────────────────────────────────────────────┤
│  ricecoder_storage::PathResolver                        │
│  - resolve_global_path() → ~/.ricecoder/                │
│  - resolve_project_path() → .agent/                     │
│  - expand_home() → expand ~ in paths                    │
│                                                          │
│  RULE: NO HARDCODED PATHS PERMITTED                     │
│  RULE: ALL file I/O must use PathResolver               │
│  RULE: ALL config loading must use PathResolver         │
└─────────────────────────────────────────────────────────┘
         ↑                    ↑                    ↑
         │                    │                    │
    ┌────────────┐    ┌──────────────┐    ┌──────────────┐
    │ PromptBuilder   │ CLI Commands │    │ Other Crates │
    │ (steering rules)│ (specs)      │    │ (config)     │
    │ MUST use       │ MUST use     │    │ MUST use     │
    │ PathResolver   │ PathResolver │    │ PathResolver │
    └────────────┘    └──────────────┘    └──────────────┘
```

### Enforcement

Every crate that performs file I/O MUST:
1. Depend on `ricecoder-storage`
2. Import `ricecoder_storage::PathResolver`
3. Use `PathResolver` for ALL path resolution
4. Never hardcode paths
5. Never use relative paths without `PathResolver`

## Components

### PathResolver (ricecoder-storage)

Already exists and provides:

- `resolve_global_path()` - Returns `~/.ricecoder/` or `~/Documents/.ricecoder/`
- `resolve_project_path()` - Returns `.agent/`
- `expand_home()` - Expands `~` in paths
- Environment variable override via `RICECODER_HOME`

### PromptBuilder Refactoring

**Current**: Hardcoded `.kiro/steering` paths
**New**: Use `PathResolver` to resolve paths

```rust
// Before
let project_steering_dir = self.project_root.join(".kiro").join("steering");

// After
use ricecoder_storage::PathResolver;
let project_path = PathResolver::resolve_project_path();
let project_steering_dir = self.project_root.join(project_path).join("steering");
```

### CLI Commands Refactoring

**Current**: Hardcoded `.kiro/specs` paths
**New**: Use `PathResolver` to resolve paths

```rust
// Before
if Path::new(".kiro/specs").exists() { ... }

// After
use ricecoder_storage::PathResolver;
let project_path = PathResolver::resolve_project_path();
let specs_path = project_path.join("specs");
if specs_path.exists() { ... }
```

## Data Models

No new data models needed. Uses existing `PathResolver` from `ricecoder-storage`.

## Path Resolution Hierarchy

```
Priority (highest to lowest):
1. RICECODER_HOME environment variable
2. ~/Documents/.ricecoder/ (Windows/macOS)
3. ~/.ricecoder/ (Linux/fallback)
4. Hardcoded defaults (if home dir not found)

Project paths:
- Always: .agent/ (relative to project root)
- Subdirectories: .agent/specs/, .agent/steering/, .agent/config/
```

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum PathResolutionError {
    #[error("Could not determine home directory")]
    NoHomeDirectory,
    
    #[error("Invalid path encoding: {0}")]
    InvalidPathEncoding(String),
    
    #[error("Path resolution failed: {0}")]
    ResolutionFailed(String),
}
```

## Specific Issues to Address

### Issue 1: PromptBuilder Hardcoded Paths

**Location**: `projects/ricecoder/crates/ricecoder-generation/src/prompt_builder.rs` (lines 160, 166)

**Current Problem**: Uses hardcoded `.kiro/steering` paths instead of using `PathResolver`

**Design Solution**: 
- Import `ricecoder_storage::PathResolver`
- Replace hardcoded `.kiro/steering` with `PathResolver::resolve_project_path().join("steering")`
- Replace hardcoded workspace path with `PathResolver::resolve_global_path()`
- Add error handling for path resolution failures

### Issue 2: CLI Specs Loading

**Location**: `projects/ricecoder/crates/ricecoder-cli/src/commands/chat.rs` (line 55)

**Current Problem**: Checks for `.kiro/specs` instead of `.agent/specs`

**Design Solution**:
- Import `ricecoder_storage::PathResolver`
- Replace hardcoded `.kiro/specs` with `PathResolver::resolve_project_path().join("specs")`
- Update to check `.agent/specs` as the primary location
- Maintain backward compatibility by checking `.kiro/specs` as fallback

### Issue 3: Missing Dependency

**Location**: `ricecoder-generation` and `ricecoder-cli` crates

**Current Problem**: Don't depend on `ricecoder-storage`

**Design Solution**:
- Add `ricecoder-storage` to `Cargo.toml` in both crates
- Verify dependencies compile without errors
- Ensure no circular dependencies are introduced

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system.*

### Property 1: Path Resolution Consistency

*For any* path resolution call with the same environment, the result SHALL be identical across multiple invocations.
**Validates: Requirements 1.1, 1.2**

### Property 2: Environment Variable Override

*For any* `RICECODER_HOME` environment variable set, the system SHALL use that path instead of default paths.
**Validates: Requirements 1.3**

### Property 3: Project Path Correctness

*For any* project, the resolved project path SHALL be `.agent/` relative to the project root.
**Validates: Requirements 1.4**

### Property 4: Global Path Correctness

*For any* system without `RICECODER_HOME` set, the resolved global path SHALL be either `~/.ricecoder/` or `~/Documents/.ricecoder/`.
**Validates: Requirements 1.5**

### Property 5: Backward Compatibility

*For any* existing `.kiro/` configuration, the system SHALL continue to read it via the workspace adapter.
**Validates: Requirements 3.1**

### Property 6: Dependency Isolation

*For any* crate that needs path resolution, it SHALL depend on `ricecoder-storage` and not implement custom path logic.
**Validates: Requirements 2.1, 2.2**

## Testing Strategy

### Unit Tests

- Path resolution with `RICECODER_HOME` environment variable set
- Path resolution without `RICECODER_HOME` environment variable
- Home directory expansion with `~` prefix
- Project path resolution returns `.agent/`
- Global path resolution returns correct OS-specific path
- Error handling for missing home directory
- Error handling for invalid path encoding

### Integration Tests

- PromptBuilder loads steering rules from correct location (`.agent/steering/`)
- CLI loads specs from correct location (`.agent/specs/`)
- Backward compatibility: system reads `.kilo/` paths via adapter
- Environment variable overrides work end-to-end
- Precedence is correct: project > global > defaults
- Both `.agent/` and `.kiro/` configurations can coexist

### Property-Based Tests

- Path resolution consistency (Property 1): Multiple calls with same environment return identical results
- Environment variable override (Property 2): `RICECODER_HOME` is respected when set
- Project path correctness (Property 3): Project path is always `.agent/` relative to project root
- Global path correctness (Property 4): Global path is `~/.ricecoder/` or `~/Documents/.ricecoder/`
- Backward compatibility (Property 5): Existing `.kiro/` configurations continue to work
- Dependency isolation (Property 6): All path resolution goes through `PathResolver`, not custom logic

---

## Implementation Plan

1. Add `ricecoder-storage` dependency to `ricecoder-generation` and `ricecoder-cli`
2. Refactor `PromptBuilder` to use `PathResolver`
3. Refactor CLI commands to use `PathResolver`
4. Add unit tests for path resolution
5. Add integration tests
6. Update documentation
7. Verify backward compatibility

---

## Design Decisions and Rationale

### Decision: Use Existing PathResolver

**Rationale**: `ricecoder-storage::PathResolver` already exists and provides all needed functionality. No need to reinvent the wheel.

### Decision: Project Path Always .agent/

**Rationale**: RiceCoder's default is `.agent/`, not `.kiro/`. This aligns with the project's architecture.

### Decision: Support RICECODER_HOME Override

**Rationale**: Enables users to customize storage location, important for CI/CD and multi-machine setups.

### Decision: Maintain Backward Compatibility

**Rationale**: Existing workspace specs in `.kiro/` should continue to work via the adapter layer.

---

## Dependencies

- ricecoder-storage - Provides PathResolver
- ricecoder-generation - Uses path resolution
- ricecoder-cli - Uses path resolution
- ricecoder-providers - May use path resolution
