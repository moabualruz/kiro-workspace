# OpenCode → RiceCoder Full Project Migration — Implementation Plan

## 🚨 WORKING DIRECTORY & RULES

**WORKING DIRECTORY:** `projects/rust_reference_opencode/` ONLY
- NEVER modify `projects/opencode/` (reference only)
- All translations happen in-place within `rust_reference_opencode/`
- .rs files currently contain TypeScript code - translate to Rust syntax

**CORE RULES:**
- **Pure syntax translation only** - no additions/reductions beyond syntax conversion
- **1:1 file mapping** - each TypeScript file becomes exactly one Rust file
- **Preserve ALL logic** - even if ugly, NEVER delete logic
- **No rebuilds/checks** until entire dependency chain translated
- **Exact dependency mapping** - every package.json has mirrored Cargo.toml
- **Dependency order** - util → tool → session → provider → file → agent → lsp → project → ...

## Overview

COPY → TRANSLATE → FIX → TEST. No analysis phase. Just do it.

**Scope**: Full project migration from TypeScript to Rust
- **Target**: `projects/rust_reference_opencode/` ONLY (in-place translation)
- **Method**: Pure syntax translation, 1:1 file mapping
- **Constraint**: No additional words/letters beyond syntax conversion

**🚨 CRITICAL CONSTRAINTS:**
- **WORK ONLY IN `projects/rust_reference_opencode/` - NEVER touch `projects/opencode/`**
- **NO rebuilds/checks until ENTIRE dependency chain translated**
- **Pure syntax translation ONLY - no additions or reductions**
- **1 TypeScript file = 1 Rust file (exact mapping)**
- **Preserve ALL logic, even if ugly - NEVER delete logic**
- **Fix compilation errors with Rust equivalents only**
- **Every package.json has mirrored Cargo.toml with exact dependencies**
- **Only name change: `/packages/opencode` → `/packages/reference_system`**
- **Work through dependency order: util → tool → session → provider → file → agent → lsp → project → ...**
- **NEVER run cargo commands until you have finished at least 50% of the total files**
- **Do NOT do any tasks from tasks.md unless it is the translate rust files in place from typescript syntax to rust syntax**

## Current Status

| Phase | Status | Progress | Gate Passed |
|-------|--------|----------|-------------|
| Phase 0: Context | [x] | 7/7 | [x] |
| Phase 1: Reference System | [-] | 52/450+ | [ ] |
| Phase 2: Target Standards | [ ] | 0/1 | [ ] |
| Phase 3: Conformance Layer | [ ] | 0/1 | [ ] |
| Phase 4: Alignment | [ ] | 0/1 | [ ] |
| Phase 5: Slice Migration | [ ] | 0/20 | [ ] |
| Phase 6: Decommission | [ ] | 0/1 | [ ] |

---

## Phase 0: Context Setup ✅ COMPLETE

- [x] All 7 context files created
- [x] Routing updated

---

## Phase 1: Reference System Creation

**Gate**: RS compiles (`cargo check`), characterization tests pass

### 1. Translate OpenCode → Rust (1:1)

- [ ] 1. Translate files in `projects/rust_reference_opencode/` (in-place)
  - **CRITICAL RULE**: WORK ONLY IN `projects/rust_reference_opencode/` DIRECTORY
  - **CRITICAL RULE**: NO rebuilds/checks until ENTIRE dependency chain translated
  - **CRITICAL RULE**: Pure syntax translation ONLY - no additions or reductions
  - **Rule**: 1 TypeScript file = 1 Rust file (exact mapping)
  - **Rule**: Preserve ALL logic, even if ugly - NEVER delete logic
  - **Rule**: Fix compilation errors with Rust equivalents only
  - **Rule**: Every package.json has mirrored Cargo.toml with exact dependencies

  - [x] 1.1 `packages/util/src/*.rs` (9/9 files)
    - binary, encode, error, fn, identifier, iife, lazy, path, retry
    - Status: ✅ COMPLETE - Pure syntax translation

  - [x] 1.2 `packages/reference_system/src/tool/*.rs` (10/10 files)
    - bash, edit, read, write, patch, webfetch, websearch, todo, task, skill, registry
    - Status: ✅ COMPLETE - Pure syntax translation

  - [ ] 1.3 `packages/reference_system/src/id/*.rs` (1 file)
    - id - Unique identifier generation
    - Priority: HIGH (used by many modules)

   - [x] 1.4 `packages/reference_system/src/permission/*.rs` (1 file)
     - index - Permission system
     - Priority: HIGH (used by auth/agent)
     - Status: ✅ COMPLETE - Translated to Rust syntax

  - [ ] 1.5 `packages/reference_system/src/flag/*.rs` (1 file)
    - flag - Feature flags
    - Priority: HIGH (used throughout)

  - [ ] 1.6 `packages/reference_system/src/installation/*.rs` (1 file)
    - index - Installation/version info
    - Priority: HIGH (used by CLI)

  - [ ] 1.7 `packages/reference_system/src/storage/*.rs` (1 file)
    - storage - Data persistence layer
    - Priority: HIGH (foundation for sessions)

  - [ ] 1.8 `packages/reference_system/src/config/*.rs` (2 files)
    - config, markdown - Configuration and markdown parsing
    - Priority: HIGH (used by many modules)

  - [ ] 1.9 `packages/reference_system/src/bus/*.rs` (2 files)
    - bus, bus-event - Event system
    - Priority: HIGH (inter-module communication)

  - [ ] 1.10 `packages/reference_system/src/auth/*.rs` (1 file)
    - index - Authentication system
    - Priority: MEDIUM

  - [ ] 1.11 `packages/reference_system/src/agent/*.rs` (1 file)
    - agent - AI agent management
    - Priority: MEDIUM

  - [ ] 1.12 `packages/reference_system/src/skill/*.rs` (2 files)
    - index, skill - Skill system
    - Priority: MEDIUM

   - [x] 1.13 `packages/reference_system/src/session/*.rs` (10 files)
     - compaction, index, llm, message-v2, prompt, retry, revert, status, summary, system, todo
     - Priority: MEDIUM (core functionality)
     - Status: ✅ COMPLETE - index.rs translated to Rust syntax

  - [ ] 1.14 `packages/reference_system/src/provider/*.rs` (1 file)
    - transform - Provider output transformation
    - Priority: MEDIUM

  - [ ] 1.15 `packages/reference_system/src/file/*.rs` (5 files)
    - index, ignore, ripgrep, watcher, time - File operations
    - Priority: MEDIUM

  - [ ] 1.16 `packages/reference_system/src/project/*.rs` (6 files)
    - bootstrap, instance, project, state, vcs - Project management
    - Priority: MEDIUM

  - [ ] 1.17 `packages/reference_system/src/lsp/*.rs` (4 files)
    - client, index, language, server - Language server protocol
    - Priority: MEDIUM

  - [ ] 1.18 `packages/reference_system/src/command/*.rs` (1 file)
    - index - Command system
    - Priority: MEDIUM

  - [ ] 1.19 `packages/reference_system/src/cli/*.rs` (5 files)
    - bootstrap, cmd/acp, cmd/agent, error, ui, upgrade - CLI infrastructure
    - Priority: MEDIUM

  - [ ] 1.20 `packages/reference_system/src/pty/*.rs` (1 file)
    - index - Pseudo-terminal support
    - Priority: LOW

  - [ ] 1.21 `packages/reference_system/src/server/*.rs` (1 file)
    - tui - TUI server
    - Priority: LOW

  - [ ] 1.22 `packages/reference_system/src/acp/*.rs` (3 files)
    - agent, session, types - Agent Communication Protocol
    - Priority: LOW

  - [ ] 1.23 `packages/reference_system/src/mcp/*.rs` (4 files)
    - auth, index, oauth-callback, oauth-provider - Model Context Protocol
    - Priority: LOW

  - [ ] 1.24 `packages/reference_system/src/share/*.rs` (2 files)
    - share, share-next - Session sharing
    - Priority: LOW

  - [ ] 1.25 `packages/reference_system/src/snapshot/*.rs` (1 file)
    - index - Session snapshots
    - Priority: LOW

  - [ ] 1.26 `packages/reference_system/src/shell/*.rs` (1 file)
    - shell - Shell integration
    - Priority: LOW

  - [ ] 1.27 `packages/reference_system/src/ide/*.rs` (1 file)
    - index - IDE integration
    - Priority: LOW

  - [ ] 1.28 `packages/script/src/*.rs` (1 file)
    - index - Script utilities
    - Priority: LOW

  - [ ] 1.29 `packages/sdk/js/src/*.rs` (20+ files)
    - index, client, server, v2/*, gen/* - SDK implementation
    - Priority: LOW

  - [ ] 1.30 `packages/slack/src/*.rs` (1 file)
    - index - Slack integration
    - Priority: LOW

  - [ ] 1.28 `packages/ui/src/*.rs` (UI components)
    - Status: ✅ Cargo.toml created with correct dependencies

  - [ ] 1.29 `packages/app/src/*.rs` (Main application)
    - Status: ✅ Cargo.toml created with correct dependencies

  - [ ] 1.30 `packages/web/src/*.rs` (Web/docs application)
    - Status: ✅ Cargo.toml created with correct dependencies

  - [ ] 1.31 `packages/console/app/src/*.rs` (Console web app)
    - Status: ✅ Cargo.toml created with correct dependencies

  - [ ] 1.32 `packages/console/core/src/*.rs` (Console business logic)
    - Status: ✅ Cargo.toml created with correct dependencies

  - [ ] 1.33 `packages/console/function/src/*.rs` (Console serverless functions)
    - Status: ✅ Cargo.toml created with correct dependencies

  - [ ] 1.34 `packages/console/mail/src/*.rs` (Email templates)
    - Status: ✅ Cargo.toml created with correct dependencies

  - [ ] 1.35 `packages/console/resource/src/*.rs` (Console resources)
    - Status: ✅ Cargo.toml created with correct dependencies

  - [ ] 1.36 `packages/function/src/*.rs` (1 file)
    - api.rs - Serverless function API

  - [ ] 1.37 `packages/slack/src/*.rs` (1 file)
    - index.rs - Slack bot integration

  - [ ] 1.38 `packages/enterprise/src/*.rs` (5 files)
    - core/share.rs, core/storage.rs, routes/api/[...path].rs - Enterprise features

  - [ ] 1.39 `packages/desktop/src/*.rs` (2 files)
    - menu.rs, updater.rs - Desktop application features

  - [ ] 1.40 `packages/app/src/*.rs` (13 files)
    - index.rs, addons/, hooks/, utils/ - Frontend application

  - [ ] 1.41 `packages/ui/src/*.rs` (7 files)
    - index.rs, hooks/, context/, pierre/, components/ - UI components

  - [ ] 1.42 `packages/web/src/*.rs` (3 files)
    - content.config.rs, pages/, types/ - Documentation site

  - [ ] 1.43 `packages/console/app/src/*.rs` (4 files)
    - routes/ - Console web application routes

  - [ ] 1.13 `packages/reference_system/src/id/*.rs` (1+ files)
    - id

  - [ ] 1.14 `packages/reference_system/src/flag/*.rs` (1+ files)
    - flag

  - [ ] 1.15 `packages/reference_system/src/installation/*.rs` (1+ files)
    - index

  - [ ] 1.16 `packages/reference_system/src/pty/*.rs` (1+ files)
    - index

  - [ ] 1.17 `packages/reference_system/src/plugin/*.rs` (1+ files)
    - index

  - [ ] 1.18 `packages/reference_system/src/share/*.rs` (2+ files)
    - share, share-next

  - [ ] 1.19 `packages/reference_system/src/snapshot/*.rs` (1+ files)
    - index

  - [ ] 1.20 `packages/reference_system/src/skill/*.rs` (1+ files)
    - index

  - [ ] 1.21 `packages/reference_system/src/shell/*.rs` (1+ files)
    - shell

  - [ ] 1.22 `packages/reference_system/src/acp/*.rs` (3+ files)
    - agent, session, types

  - [ ] 1.23 `packages/reference_system/src/mcp/*.rs` (4+ files)
    - auth, index, oauth-callback, oauth-provider

  - [ ] 1.24 `packages/reference_system/src/command/*.rs` (1+ files)
    - index

  - [ ] 1.25 `packages/script/src/*.rs` (1+ files)
    - index

  - [ ] 1.26 `packages/sdk/js/src/*.rs` (20+ files)
    - index, client, server, v2/*, gen/*

  - [ ] 1.27 `packages/slack/src/*.rs` (1+ files)
    - index

### 2. Compile to Green

- [ ] 2. Fix ALL compilation errors
  - `cargo check` must pass on entire workspace
  - Fix type mismatches across all packages
  - Fix missing dependencies (add crates to workspace)
  - NEVER delete logic - only fix syntax

### 3. Characterization Tests

- [ ] 3. Port OpenCode tests → Rust tests
  - [ ] 3.1 Port `test/util/*.test.ts` → `util/tests/` (9 test files)
  - [ ] 3.2 Port `test/tool/*.test.ts` → `tool/tests/` (10+ test files)
  - [ ] 3.3 Port `test/session/*.test.ts` → `session/tests/` (12+ test files)
  - [ ] 3.4 Port remaining tests across all packages
  - [ ] 3.5 `cargo test` must pass on entire workspace

---

## Phase 2: Target Standards

**Gate**: TSS finalized in `05_target_standards.md`

- [ ] 4. Finalize TSS
  - Already drafted, review and lock

---

## Phase 3: Conformance Layer

**Gate**: CL wraps RS, TS interfaces defined

- [ ] 5. Create CL adapters
  - RS implements CL interfaces
  - TS (RiceCoder crates) call through CL

---

## Phase 4: Alignment

**Gate**: TS→CL→RS = RS (100% tests pass)

- [ ] 6. Verify alignment
  - All tests pass through both paths
  - No code movement yet

---

## Phase 5: Slice Migration

**Gate**: All slices native TS, RS deleted slice-by-slice

| Slice | Status | Native | Tested | RS Deleted |
|-------|--------|--------|--------|------------|
| S.1 Bash Tool | pending | [ ] | [ ] | [ ] |
| S.2 Read Tool | pending | [ ] | [ ] | [ ] |
| S.3 Edit Tool | pending | [ ] | [ ] | [ ] |
| S.4 Write Tool | pending | [ ] | [ ] | [ ] |
| S.5 Patch Tool | pending | [ ] | [ ] | [ ] |
| S.6 Grep Tool | pending | [ ] | [ ] | [ ] |
| S.7 Glob Tool | pending | [ ] | [ ] | [ ] |
| S.8 WebFetch | pending | [ ] | [ ] | [ ] |
| S.9 WebSearch | pending | [ ] | [ ] | [ ] |
| S.10 Todo | pending | [ ] | [ ] | [ ] |
| S.11 Task | pending | [ ] | [ ] | [ ] |
| S.12 Skill | pending | [ ] | [ ] | [ ] |
| S.13 Session Create | pending | [ ] | [ ] | [ ] |
| S.14 Session Stream | pending | [ ] | [ ] | [ ] |
| S.15 Session Compact | pending | [ ] | [ ] | [ ] |
| S.16 Provider | pending | [ ] | [ ] | [ ] |
| S.17 File Ops | pending | [ ] | [ ] | [ ] |
| S.18 ACP | pending | [ ] | [ ] | [ ] |
| S.19 MCP | pending | [ ] | [ ] | [ ] |
| S.20 Project | pending | [ ] | [ ] | [ ] |

Per slice:
1. Implement native in ricecoder crate
2. Differential test (old path = new path)
3. Delete RS code for slice

---

## Phase 6: Decommission

**Gate**: RS deleted, TS owns all

- [ ] 7. Delete reference_system/, cleanup CL, update docs

---

## Next Action

**CONTINUE HERE**: Task 1.3 - Translate `packages/reference_system/src/session/*.rs`

Current focus: `packages/reference_system/src/session/index.rs` (459 lines - complex session management)
- **WORKING DIRECTORY:** `projects/rust_reference_opencode/`
- **METHOD:** Pure syntax translation only (no additions/reductions)
- **RULE:** 1 TypeScript file = 1 Rust file, preserve ALL logic

**🚨 REMINDER:**
- NO rebuilds/checks until ENTIRE dependency chain translated
- WORK ONLY IN `projects/rust_reference_opencode/`
- Pure syntax translation ONLY

**Progress Tracking**: See `projects/rust_reference_opencode/TRANSLATION_TRACKING.md`
