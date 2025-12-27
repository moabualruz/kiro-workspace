# OpenCode → RiceCoder Migration — Design Document

## Overview

This design document describes HOW to migrate OpenCode (TypeScript/Bun) to RiceCoder (Rust/Tokio) using the Universal Port & Integration Playbook methodology.

### Architecture Summary

```
┌─────────────────────────────────────────────────────────────┐
│                      MIGRATION SYSTEM                        │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│   ┌─────────────┐   ┌─────────────┐   ┌─────────────┐       │
│   │  Reference  │   │ Conformance │   │   Target    │       │
│   │   System    │◄──│    Layer    │◄──│   System    │       │
│   │    (RS)     │   │    (CL)     │   │    (TS)     │       │
│   │             │   │             │   │             │       │
│   │  OpenCode   │   │ TypeScript  │   │  RiceCoder  │       │
│   │  Behavior   │   │  → Rust     │   │  Standards  │       │
│   │  in Rust    │   │  Adapters   │   │  Compliant  │       │
│   └─────────────┘   └─────────────┘   └─────────────┘       │
│                                                              │
│   ┌─────────────────────────────────────────────────────┐   │
│   │                  CONTEXT DIRECTORY                   │   │
│   │  00_identity | 01_deps | 02_gaps | 03_contracts     │   │
│   │  04_status | 05_standards | 06_mappings             │   │
│   └─────────────────────────────────────────────────────┘   │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

---

## D.1 Phase Architecture

### D.1.1 Phase 0: Context System

**Purpose**: Establish single source of truth before any code changes.

**Components**:
```
.ai/specs/opencode-to-ricecoder-migration/
├── context/
│   ├── 00_identity.md           # WHO, WHAT, WHEN
│   ├── 01_dependency_inventory.md   # ALL dependencies
│   ├── 02_dependency_gaps.md    # TypeScript→Rust gaps
│   ├── 03_behavioral_contracts.md   # Function contracts
│   ├── 04_reference_status.md   # RS health tracking
│   ├── 05_target_standards.md   # TSS definition
│   └── 06_mapping_tables.md     # Translation rules
├── requirements.md
├── design.md
└── tasks.md
```

**Key Decisions**:
- Context is READ by all agents at session start
- Context is WRITTEN only with explicit authorization
- Context is the ONLY truth—no implicit knowledge

---

### D.1.2 Phase 1: Reference System

**Purpose**: Create faithful behavioral clone of OpenCode in Rust.

**Translation Rules**:

| OpenCode (TypeScript) | RS (Rust) | Preservation |
|----------------------|-----------|--------------|
| 1 .ts file | 1 .rs file | Exact mapping |
| async/await | async/.await | Same flow |
| Promise | Future | Same semantics |
| try/catch | Result/? | Same handling |
| interface/type | struct/trait | Same shape |

**Directory Structure**:
```
projects/rust_reference_opencode/
├── packages/
│   ├── reference_system/        # Main application (Phase 1 output)
│   │   ├── src/
│   │   │   ├── acp/             # Agent Communication Protocol
│   │   │   ├── agent/           # AI agent management
│   │   │   ├── auth/            # Authentication
│   │   │   ├── bus/             # Event system
│   │   │   ├── cli/             # Command line interface
│   │   │   ├── command/         # Command system
│   │   │   ├── config/          # Configuration
│   │   │   ├── file/            # File operations
│   │   │   ├── flag/            # Feature flags
│   │   │   ├── id/              # ID generation
│   │   │   ├── ide/             # IDE integration
│   │   │   ├── installation/    # Installation/version
│   │   │   ├── lsp/             # Language server protocol
│   │   │   ├── permission/      # Permission system
│   │   │   ├── project/         # Project management
│   │   │   ├── provider/        # AI providers
│   │   │   ├── pty/             # Pseudo-terminal
│   │   │   ├── server/          # Server components
│   │   │   ├── session/         # Session management
│   │   │   ├── share/           # Session sharing
│   │   │   ├── shell/           # Shell integration
│   │   │   ├── skill/           # Skill system
│   │   │   ├── snapshot/        # Session snapshots
│   │   │   ├── storage/         # Data persistence
│   │   │   ├── tool/            # Tool implementations
│   │   │   └── util/            # Utility functions
│   │   └── Cargo.toml
│   ├── [other packages]/        # Supporting packages
│   └── Cargo.toml (workspace)
```

**Translation Workflow Steps**:

1. **Dependency Chain Analysis**:
   - Map TypeScript package.json dependencies to Rust Cargo.toml
   - Identify dependency order: util → tool → session → provider → file → agent → lsp → project → ...

2. **File Preparation**:
   - Rename all .ts source files to .rs in package directories
   - Create Cargo.toml files with correct workspace dependencies
   - Set up workspace structure in rust_reference_opencode/

3. **Syntax Translation (Pure)**:
   - Work through dependency order (no circular dependencies)
   - Convert TypeScript syntax to Rust syntax
   - Preserve ALL logic, control flow, and error handling
   - NO additions, reductions, or architectural changes
   - Fix compilation errors with Rust equivalents only

4. **Module-by-Module Translation**:
   - **util/**: Foundation utilities (binary, encode, error, fn, identifier, iife, lazy, path, retry)
   - **tool/**: Core tools (bash, edit, read, write, patch, webfetch, websearch, todo, task, skill, registry)
   - **session/**: Session management (index, compaction, llm, message-v2, prompt, retry, revert, status, summary, system, todo)
   - **provider/**: AI providers (transform)
   - **file/**: File operations (index, ignore, ripgrep, watcher, time)
   - **agent/**: AI agents (agent)
   - **lsp/**: Language server (client, index, language, server)
   - **project/**: Project management (bootstrap, instance, project, state, vcs)
   - Continue with remaining modules in dependency order

5. **Quality Assurance**:
   - NO rebuilds/checks until entire dependency chain translated
   - Each file translated maintains exact behavioral equivalence
   - Workspace compiles successfully only after full translation

**Characterization Test Pattern**:
```rust
#[test]
fn test_bash_tool_characterization() {
    // Capture observed OpenCode behavior
    let input = BashParams {
        command: "echo hello".to_string(),
        workdir: None,
        timeout: None,
    };
    
    let actual = rs_bash_tool::execute(input).await;
    
    // Golden output (captured from OpenCode)
    let expected = ToolResult {
        stdout: "hello\n".to_string(),
        stderr: "".to_string(),
        exit_code: 0,
    };
    
    assert_eq!(actual, expected);
}
```

---

### D.1.3 Phase 2: Target Standards

**Purpose**: Define explicit RiceCoder standards (TSS).

**See**: `context/05_target_standards.md` for full specification.

**Key Standards Summary**:

| Category | Standard |
|----------|----------|
| Crate Layout | Hexagonal architecture |
| Error Handling | thiserror + anyhow |
| Async | Tokio multi-threaded |
| Naming | Rust conventions (snake_case) |
| Testing | cargo test + integration tests |

---

### D.1.4 Phase 3: Conformance Layer

**Purpose**: Isolate RS from TS with translation adapters.

**Directory Structure**:
```
projects/ricecoder/
├── reference_system/        # Phase 1 (unchanged)
├── conformance_layer/       # NEW
│   ├── adapters/
│   │   ├── tool_adapter.rs
│   │   ├── session_adapter.rs
│   │   └── provider_adapter.rs
│   ├── mappings/
│   │   ├── type_mappings.rs
│   │   └── error_mappings.rs
│   └── mod.rs
└── crates/                  # TS (RiceCoder)
    ├── ricecoder-tools/     # Defines ports
    ├── ricecoder-sessions/  # Defines ports
    └── ...
```

**Adapter Pattern**:
```rust
// Conformance Layer Adapter
pub struct ToolAdapter {
    rs_impl: reference_system::RsTool,
}

impl ricecoder_tools::ToolPort for ToolAdapter {
    async fn execute(&self, input: TsToolInput) -> Result<TsToolOutput, TsError> {
        // 1. Translate TS input → RS input
        let rs_input = self.translate_input(input)?;
        
        // 2. Call RS implementation
        let rs_output = self.rs_impl.execute(rs_input).await?;
        
        // 3. Translate RS output → TS output
        self.translate_output(rs_output)
    }
}
```

---

### D.1.5 Phase 4: Alignment

**Purpose**: Verify TS→CL→RS matches RS behavior exactly.

**Validation**:
```
For each characterization test:
  1. Run via RS directly → Result A
  2. Run via TS→CL→RS → Result B
  3. Assert: A == B

If any mismatch:
  - Fix CL translation
  - Update mapping tables
  - Retry validation
```

---

### D.1.6 Phase 5: Slice Migration

**Purpose**: Incrementally replace RS with native TS.

**Slice Examples**:

| Slice ID | Slice Name | Entry Point | RS Files |
|----------|------------|-------------|----------|
| S.1 | Bash Tool | `execute_bash()` | rs_tools/bash.rs |
| S.2 | Read Tool | `execute_read()` | rs_tools/read.rs |
| S.3 | Edit Tool | `execute_edit()` | rs_tools/edit.rs |
| S.4 | Session Create | `create_session()` | rs_session/create.rs |
| S.5 | Session Stream | `stream_llm()` | rs_session/stream.rs |
| ... | ... | ... | ... |

**Differential Test**:
```rust
#[test]
fn test_bash_tool_differential() {
    let input = test_input();
    
    // Old path (via CL to RS)
    let old_result = conformance_layer::bash_adapter::execute(input.clone());
    
    // New path (native TS)
    let new_result = ricecoder_tools::bash::execute(input);
    
    // Must be identical
    assert_eq!(old_result, new_result);
}
```

---

### D.1.7 Phase 6: Decommission

**Purpose**: Remove RS, minimize CL, TS owns all.

**Cleanup Tasks**:
1. Delete `reference_system/` directory
2. Remove RS adapters from CL
3. Keep only external integration adapters
4. Update all documentation
5. Archive context files

---

## D.2 Data Flow Architecture

### D.2.1 Request Flow (Phase 4+)

```
User Request
    │
    ▼
┌─────────────────┐
│ RiceCoder TUI   │  ← ratatui-based
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ ricecoder-cli   │  ← Entry point
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ ricecoder-tools │  ← Tool interfaces (ports)
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ CL Adapter      │  ← Translation
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Reference       │  ← OpenCode behavior
│ System (RS)     │
└─────────────────┘
```

---

## D.3 Error Handling Design

### D.3.1 Error Translation

```rust
// In Conformance Layer
fn translate_error(rs_error: RsError) -> TsError {
    match rs_error {
        RsError::FileNotFound(path) => TsError::IoError {
            kind: IoErrorKind::NotFound,
            path: path.into(),
        },
        RsError::Timeout(duration) => TsError::ToolError {
            name: "timeout".into(),
            message: format!("Operation timed out after {:?}", duration),
        },
        // All translations in 06_mapping_tables.md
    }
}
```

---

## D.4 Testing Strategy

### D.4.1 Test Categories

| Category | Phase | Purpose | Location |
|----------|-------|---------|----------|
| Characterization | 1 | Lock RS behavior | `reference_system/tests/` |
| Alignment | 4 | Verify TS→CL→RS = RS | `conformance_layer/tests/` |
| Differential | 5 | Compare old/new paths | `crates/*/tests/` |
| Integration | 6 | Verify TS standalone | `tests/integration/` |

---

## D.5 Rollback Strategy

| From Phase | Rollback To | Actions |
|------------|-------------|---------|
| 1 | 0 | Delete RS, restart |
| 2 | 1 | Discard TSS, keep RS |
| 3 | 2 | Delete CL, keep TSS |
| 4 | 3 | Fix CL, retry alignment |
| 5 (slice) | 4 | Revert slice, use RS |
| 6 | 5 | Restore RS from archive |

---

## D.6 Success Metrics

| Metric | Target | Measurement |
|--------|--------|-------------|
| Characterization test coverage | ≥95% | Lines covered |
| Alignment test pass rate | 100% | All tests green |
| Differential validation | 0 divergences | Exact match |
| Performance improvement | ≥2x | Benchmark vs OpenCode |
| Memory reduction | ≥50% | Heap usage |
