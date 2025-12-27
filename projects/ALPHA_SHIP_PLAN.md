# RiceCoder Alpha Ship Plan

**Goal**: Make ricecoder functionally equivalent to crustly, with **complete UI/UX feature parity with opencode**, and alpha-shippable.

**Strategy**: Port crustly's working code into ricecoder's crate architecture rather than reimplementing from scratch.

---

## 🎉 ACTUAL STATE UPDATE (2025-12-27)

**MAJOR DISCOVERY**: Ricecoder is significantly MORE complete than this plan originally estimated!

### Phase Status Summary

| Phase | Original Estimate | Actual State | Remaining Work |
|-------|------------------|--------------|----------------|
| **Phase 1: Tools** | 5-7 days | ✅ **COMPLETE** | All core tools implemented: bash, list, glob, grep added 2025-12-27 |
| **Phase 2: Providers** | 3-4 days | ✅ **COMPLETE** | 11 providers exist (anthropic, openai, azure, ollama, google, qwen, cohere, replicate, together, zen, gcp_vertex) |
| **Phase 3: Agent** | 2-3 days | ✅ **COMPLETE** | ChatService EXISTS with full tool loop at `ricecoder-agents/src/chat/service.rs` |
| **Phase 4: Database** | 2-3 days | ✅ **COMPLETE** | SurrealDB FULLY INTEGRATED in `ricecoder-persistence`, NO SQLite code |
| **Phase 5: TUI** | 5-7 days | ⚠️ Needs audit | Exists but needs OpenCode parity verification |
| **Phase 6: CLI** | 2-3 days | ⚠️ Needs audit | Exists but needs OpenCode parity verification |

### What Actually Exists

**ChatService (Phase 3)** - `ricecoder-agents/src/chat/service.rs`:
- ✅ `ChatService` struct with LLM provider communication
- ✅ `send_message_with_tools()` - Full tool execution loop (lines 209-390)
- ✅ Tool loop detection preventing infinite loops (lines 453-474)
- ✅ Approval callback support for dangerous operations
- ✅ Token usage tracking

**Database (Phase 4)** - `ricecoder-persistence/`:
- ✅ SurrealDB integration with `surrealdb = "2.4"`
- ✅ Memory and Remote connection modes
- ✅ `SurrealProjectRepository`, `SurrealSessionRepository`, `SurrealSpecificationRepository`
- ✅ NO SQLite/SQLx code (already migrated)

**Tools (Phase 1)** - `ricecoder-tools/`:
- ✅ read, write, edit, patch, todo, search, webfetch, batch, lsp, context
- ✅ bash, list, glob, grep (added 2025-12-27, 217 tests pass)

### Test Results (2025-12-27 - Updated 22:35)

| Crate | Tests | Status | Notes |
|-------|-------|--------|-------|
| **ricecoder-tools** | 217 pass | ✅ | +87 from new tools (list, glob, grep) |
| **ricecoder-agents** | 425 pass | ✅ | Full tool loop verified |
| **ricecoder-providers** | 46 pass | ✅ | 11 providers exist |
| **ricecoder-config** | 14 pass | ✅ | Config system works |
| **ricecoder-storage** | 59 pass | ✅ | Path resolution works |
| **ricecoder-sessions** | 77 pass | ✅ | Fixed retry_policy test |
| **ricecoder-tui** | 26 pass | ✅ | 11 layout + 15 widget tests pass (lib tests timeout) |
| **ricecoder-api** | Builds | ✅ | CLI entry point |

### Files Fixed This Session
1. `ricecoder-tools/tests/edit_properties.rs` - Fixed 2 proptest failures
2. `ricecoder-tools/src/list.rs` - **NEW** ListTool implementation (~420 lines)
3. `ricecoder-tools/src/glob.rs` - **NEW** GlobTool implementation (~275 lines)
4. `ricecoder-tools/src/grep.rs` - **NEW** GrepTool implementation (~360 lines)
5. `ricecoder-sessions/src/retry_policy.rs` - Fixed rate limit pattern matching

### Revised Effort Estimate

| Phase | Original | Revised |
|-------|----------|---------|
| Phase 1-4 | 12-17 days | **~3-5 days** (mostly complete, need integration testing) |
| Phase 5-6 | 7-10 days | **5-7 days** (needs OpenCode parity audit) |
| Phase 7-8 | 5-8 days | **3-5 days** (polish) |
| **TOTAL** | 26-38 days | **~11-17 days** |

### ⚠️ IMPORTANT: Porting Rules Still Apply

Even though infrastructure exists, when porting ANY code from crustly:
1. **SurrealDB Rule**: Adapt all database code to use `ricecoder-persistence` (SurrealDB), NOT SQLite patterns
2. **Wiring Verification**: After each phase, verify end-to-end integration works

---

## 🔌 WIRING VERIFICATION (MANDATORY After Each Phase)

After completing any phase, verify the wiring between crates is functional.

### Phase 1 → Wiring Check: Tools ↔ ToolRegistry
```bash
# Verify tools are discoverable and executable
cargo test -p ricecoder-tools
cargo test -p ricecoder-agents --test tool_registry  # if exists
```
- [ ] All tools registered in ToolRegistry
- [ ] Tool execution returns proper ToolOutput
- [ ] Tool errors propagate correctly

### Phase 2 → Wiring Check: Providers ↔ ChatService
```bash
cargo test -p ricecoder-providers
```
- [ ] Provider trait matches ChatService expectations
- [ ] Streaming works end-to-end
- [ ] Token counting integrated

### Phase 3 → Wiring Check: ChatService ↔ Tools ↔ Persistence
```bash
cargo test -p ricecoder-agents
```
- [ ] ChatService can invoke tools via ToolRegistry
- [ ] Tool results feed back into conversation
- [ ] Sessions persist to SurrealDB
- [ ] Messages persist with tool call records

### Phase 4 → Wiring Check: Persistence ↔ All Consumers
```bash
cargo test -p ricecoder-persistence --features surrealdb-backend
```
- [ ] Sessions CRUD works
- [ ] Messages linked to sessions
- [ ] Query performance acceptable

### Phase 5 → Wiring Check: TUI ↔ ChatService ↔ All
```bash
cargo build -p ricecoder-tui
# Manual test: run TUI, send message, verify tool execution displays
```
- [ ] User input reaches ChatService
- [ ] LLM responses stream to TUI
- [ ] Tool approvals display and work
- [ ] Session switching works

### Phase 6 → Wiring Check: CLI ↔ All
```bash
cargo build --release
./target/release/ricecoder --help
./target/release/ricecoder run "test prompt"
```
- [ ] All commands parse correctly
- [ ] Config loads from correct paths
- [ ] Provider selection works
- [ ] Output formats correct (--json, default)

### Integration Test Script (Run After Any Phase)
```bash
#!/bin/bash
# Save as scripts/verify-wiring.sh
set -e

echo "=== Verifying Crate Wiring ==="

echo "1. Testing ricecoder-tools..."
cargo test -p ricecoder-tools --quiet

echo "2. Testing ricecoder-providers..."
cargo test -p ricecoder-providers --quiet

echo "3. Testing ricecoder-agents..."
cargo test -p ricecoder-agents --quiet

echo "4. Testing ricecoder-persistence..."
cargo test -p ricecoder-persistence --quiet

echo "5. Building CLI..."
cargo build -p ricecoder-api --quiet

echo "=== All wiring checks passed ==="
```

---

## Core Principle: Complete OpenCode UI/UX Parity

**CRITICAL**: The goal is NOT just "TUI visual parity" but **complete UI/UX feature parity with opencode across ALL interaction modes**.

### What This Means

| Aspect | Requirement |
|--------|-------------|
| **TUI Experience** | Every visual element, animation, layout, color, and interaction pattern from opencode |
| **CLI Commands** | Every command, subcommand, flag, and option that opencode provides |
| **Help & Usage** | Same help text structure, examples, and error messages |
| **Keybindings** | All keyboard shortcuts, including modal behaviors and chords |
| **Configuration** | Same config file structure, options, and defaults |
| **Output Formats** | Same JSON, plain text, and colored terminal output formats |
| **Error Messages** | Same user-friendly error messages and recovery suggestions |
| **Status Indicators** | Same progress bars, spinners, and status displays |

### Branding Separation

The ONLY differences should be branding-related:
- Product name: "RiceCoder" instead of "OpenCode"
- Binary name: `ricecoder` instead of `opencode`
- Config directory: `.ricecoder/` instead of `.opencode/`
- Theme names can be ricecoder-specific

Everything else - the entire user experience - should be **indistinguishable from opencode** from a feature perspective. A user familiar with opencode should feel immediately at home.

### Additive Features

After achieving parity, RiceCoder may ADD features that opencode doesn't have:
- Additional commands or flags
- Extra configuration options
- New tools or providers
- Enhanced accessibility features

But these MUST be **additive, not replacements**. No "we do it differently" - we do it THE SAME, plus more.

### Why This Matters

1. **User Expectations**: Users coming from opencode expect the same experience
2. **Documentation Reuse**: OpenCode docs should largely apply to RiceCoder
3. **Community Compatibility**: Scripts, configs, and workflows should transfer
4. **Quality Bar**: OpenCode's UX is well-tested; match it before diverging

### Rule 7: Read OpenCode Source Before Implementing (MANDATORY for UI/UX)

**CRITICAL**: Before implementing ANY UI/UX, TUI, CLI, or user-facing feature, you MUST read the corresponding opencode TypeScript source files. No exceptions.

#### Why This Rule Exists

- Guessing or "reimagining" leads to subtle UX differences
- OpenCode's implementation contains edge cases and polish you won't anticipate
- Reading source is faster than debugging UX mismatches later
- TypeScript is readable; don't skip it because it's not Rust

#### Mandatory Reading Process

For EVERY UI/UX task, follow this process:

```
1. IDENTIFY the opencode file(s) that implement the feature
2. READ the full implementation (not just the function signature)
3. DOCUMENT key behaviors, edge cases, and magic values
4. IMPLEMENT in Rust matching the documented behavior
5. VERIFY by comparing behavior side-by-side if possible
```

#### Key OpenCode Source Files to Reference

| Feature | OpenCode Source File(s) | Read Before Implementing |
|---------|------------------------|--------------------------|
| **TUI Layout** | `packages/tui/src/app.tsx`, `packages/tui/src/layout.tsx` | Phase 5.2 |
| **Message Rendering** | `packages/tui/src/components/message.tsx` | Phase 5.3.1 |
| **Prompt Input** | `packages/tui/src/components/input.tsx` | Phase 5.3.2 |
| **Tool Output** | `packages/tui/src/components/tool-result.tsx` | Phase 5.3.3 |
| **Diff Viewer** | `packages/tui/src/components/diff.tsx` | Phase 5.3.4 |
| **Code Blocks** | `packages/tui/src/components/code-block.tsx` | Phase 5.3.5 |
| **Borders** | `packages/tui/src/components/border.tsx` | Phase 5.3.6 |
| **Status Bar** | `packages/tui/src/components/status.tsx` | Phase 5.3.7 |
| **Dialogs** | `packages/tui/src/components/dialog.tsx` | Phase 5.4 |
| **Keybindings** | `packages/tui/src/keybindings.ts` | Phase 5.5 |
| **Themes** | `packages/tui/src/theme.ts`, `packages/opencode/themes/*.json` | Phase 5.1 |
| **CLI Commands** | `packages/opencode/src/cli/*.ts` | Phase 6 |
| **CLI Help** | `packages/opencode/src/cli/help.ts` | Phase 6.2 |
| **Config** | `packages/opencode/src/config/*.ts` | Phase 0 |

#### What to Extract When Reading

When reading each TypeScript file, document:

1. **Constants**: Magic numbers, timeouts, buffer sizes, character limits
2. **Edge Cases**: What happens with empty input? Long input? Unicode?
3. **State Transitions**: What triggers state changes? What are all states?
4. **Error Handling**: What errors are caught? What messages are shown?
5. **Formatting**: Exact string formats, padding, alignment
6. **Colors**: Exact color values, when each color is used
7. **Keybindings**: Exact key combinations, including modifiers
8. **Animations**: Timing, easing, frame rates

#### Example: Reading Before Implementing Borders

**BAD** (guessing):
```rust
// I think opencode uses box-drawing characters
fn render_border() {
    print!("┌─────┐");  // Guessing the style
}
```

**GOOD** (after reading `packages/tui/src/components/border.tsx`):
```rust
// From opencode border.tsx lines 15-28:
// - Uses "┃" for vertical borders (not "│")
// - Uses "━" for horizontal (not "─")  
// - Left border only, no right border
// - 2-char left margin before border
// - Border color from theme.border
fn render_border(theme: &Theme) {
    print!("  ┃");  // Matches opencode exactly
}
```

#### Verification Checklist (For Each UI Task)

Before marking any UI/UX task complete:

- [ ] I have read the corresponding opencode TypeScript file(s)
- [ ] I have documented the key behaviors I observed
- [ ] My implementation matches the documented behaviors
- [ ] I have tested edge cases mentioned in the source
- [ ] Colors, spacing, and characters match exactly

### Implementation Priority

1. **Phase 1-4**: Functional parity (tools, providers, agents, database)
2. **Phase 5**: TUI visual and interaction parity
3. **Phase 6**: CLI command and help parity
4. **Phase 7+**: Additive features unique to RiceCoder

---

## Executive Summary

| Phase | Focus | Effort | Priority |
|-------|-------|--------|----------|
| 0 | Foundation & Config | 2-3 days | P0 - Blocker |
| 1 | Core Tools (17) | 5-7 days | P0 - Blocker |
| 2 | LLM Providers | 3-4 days | P0 - Blocker |
| 3 | Agent Service | 2-3 days | P0 - Blocker |
| 4 | Database & Sessions | 2-3 days | P0 - Blocker |
| 5 | TUI Visual Redesign | 5-7 days | P1 - Important |
| 6 | CLI & Commands | 2-3 days | P1 - Important |
| 7 | Plan Mode | 2-3 days | P2 - Nice to have |
| 8 | Polish & Testing | 3-5 days | P1 - Important |

**Total Estimated Effort**: 26-38 days

---

## ⚠️ ARCHITECTURAL RULES (MANDATORY)

These rules apply to ALL porting work. Violations will cause rework.

### Rule 1: SurrealDB Only

**ALL database usage MUST use SurrealDB.** No SQLite, no SQLx, no other databases.

| Aspect | Requirement |
|--------|-------------|
| Crate | `surrealdb` with features `kv-rocksdb` + `protocol-ws` |
| Modes | Embedded (default) or Client-Server (configurable) |
| Wrapper | All crates use `ricecoder-db` for database access |
| Migration | Remove ALL `sqlx`, `rusqlite` dependencies |

**Config Example**:
```yaml
database:
  mode: embedded  # or "client"
  embedded:
    path: "{Documents}/.ricecoder/data"
  client:
    url: "ws://localhost:8000"
    namespace: "ricecoder"
    database: "main"
```

### Rule 2: Unified Database Crate

Create `ricecoder-db` (or modify `ricecoder-storage`) as the SINGLE source of database connections.

```rust
// All crates depend on ricecoder-db, not surrealdb directly
use ricecoder_db::{Database, DatabaseConfig};

let db = Database::from_config(&config).await?;
db.query("SELECT * FROM sessions").await?;
```

### Rule 3: Port, Don't Rewrite

When porting from crustly:
1. **Copy working code first**, then adapt
2. **Keep the same logic**, change the database layer
3. **Test after each port**, don't accumulate broken code
4. **Match crustly's API** where possible for easier debugging

### Rule 4: Ricecoder Crate Structure

Use ricecoder's existing crate architecture. Don't create new crates unless necessary.

| Domain | Crate | Notes |
|--------|-------|-------|
| Database | `ricecoder-db` (new) or `ricecoder-storage` | SurrealDB wrapper |
| Sessions | `ricecoder-sessions` | Uses ricecoder-db |
| Agents | `ricecoder-agents` | LLM orchestration here |
| Providers | `ricecoder-providers` | Already has providers |
| Tools | `ricecoder-tools` | Already has tool impls |
| TUI | `ricecoder-tui` | Visual layer |
| CLI | `ricecoder-cli` | Entry point |

### Rule 5: Multi-Threaded Runtime (MANDATORY)

**ALL ricecoder crates MUST operate in multi-threaded Tokio runtime mode.** This ensures maximum performance and avoids blocking issues.

#### Runtime Requirements

| Aspect | Requirement |
|--------|-------------|
| Default Runtime | `tokio::runtime::Builder::new_multi_thread()` |
| Test Runtime | `#[tokio::test(flavor = "multi_thread", worker_threads = 2)]` |
| Sync in Async | Cache results or use `try_read()` - NEVER use `block_in_place` |

#### Forbidden Patterns

```rust
// ❌ NEVER DO THIS - requires multi-thread, breaks in tests
tokio::task::block_in_place(|| {
    tokio::runtime::Handle::current().block_on(async { ... })
})

// ❌ NEVER DO THIS - blocks the runtime
futures::executor::block_on(async { ... })

// ❌ NEVER DO THIS in sync functions - panics without runtime
tokio::runtime::Handle::current().block_on(...)
```

#### Correct Patterns

```rust
// ✅ CORRECT: Cache at construction time for sync access
pub struct MyTool {
    cached_description: Arc<RwLock<String>>,
}

impl MyTool {
    fn new() -> Self {
        let description = Self::build_description_sync(); // Build sync at init
        Self {
            cached_description: Arc::new(RwLock::new(description)),
        }
    }
    
    fn metadata(&self) -> ToolMetadata {
        // Use try_read() with fallback - never blocks
        let desc = self.cached_description
            .try_read()
            .map(|d| d.clone())
            .unwrap_or_else(|_| "fallback".to_string());
        // ...
    }
}

// ✅ CORRECT: Make the function async if it needs async work
pub async fn my_async_function() -> Result<...> {
    some_async_call().await
}

// ✅ CORRECT: For CLI entry points, create multi-thread runtime
fn main() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async_main())
}
```

#### Test Configuration

All async tests MUST use multi-threaded runtime:

```rust
// ✅ CORRECT for tests needing multi-thread features
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_my_feature() { ... }

// ✅ ACCEPTABLE for simple async tests (single thread is fine)
#[tokio::test]
async fn test_simple_async() { ... }
```

#### Audit Checklist

- [ ] Search for `block_in_place` - refactor to use caching or async
- [ ] Search for `Handle::current().block_on` - refactor to async
- [ ] Search for `futures::executor::block_on` - refactor to async
- [ ] Ensure CLI main() uses `new_multi_thread()` runtime
- [ ] Ensure all tests pass with default tokio test runtime

### Rule 6: Zero Pre-existing Issues (MANDATORY)

**ALL pre-existing issues MUST be fixed before shipping.** No exceptions.

| Issue Type | Action |
|------------|--------|
| Failing tests | Fix the test or fix the code |
| Compiler warnings | Fix all warnings (treat as errors) |
| Clippy lints | Fix all clippy warnings |
| Runtime panics | Fix the root cause |
| Blocking patterns | Refactor to async or caching |

**Process**:
1. Run `cargo test --workspace` - ALL tests must pass
2. Run `cargo clippy --workspace -- -D warnings` - zero warnings
3. Run `cargo check --workspace` - zero errors
4. Manual testing of core flows

**If a test fails**:
1. Do NOT skip or ignore the test
2. Do NOT delete the test to make CI pass
3. Fix the underlying issue
4. Verify the fix with the test

---

## Phase 0: Foundation & Config (P0 - BLOCKER)

### 0.1 Fix Config Path Resolution

**Problem**: Config not loading, paths not OS-aware

**Source**: `crustly/src/config/mod.rs` (lines 209-276)

**Target**: `ricecoder-storage/src/manager.rs` + `ricecoder-config/`

**Tasks**:

- [ ] **0.1.1** Implement OS-aware Documents resolution
  ```rust
  // Windows: Check registry for Documents folder (user may have moved it)
  // macOS: ~/Documents
  // Linux: ~/Documents or $XDG_DOCUMENTS_DIR
  ```
  - Port logic to `ricecoder-storage/src/manager.rs::PathResolver`
  - Use `dirs` crate's `document_dir()` as base, NOT `home_dir()`

- [ ] **0.1.2** Fix global config path
  - Current (broken): `~/Documents/.ricecoder/config/config.*`
  - Target: `{Documents}/.ricecoder/config/config.{yaml,json,toml}`
  - Modify `PathResolver::resolve_global_path()` in `ricecoder-storage`

- [ ] **0.1.3** Fix project config path
  - Current: `.rice/config.*`
  - Keep as-is, but ensure it's discovered from working directory upward

- [ ] **0.1.4** Wire config loading into CLI startup
  - Check `ricecoder-cli/src/main.rs` - ensure `ConfigLoader::load_merged()` is called
  - Verify config is passed to all components that need it

- [ ] **0.1.5** Add config validation on startup (port from crustly)
  - File: `crustly/src/config/mod.rs::validate()` (lines 467-498)

### 0.2 Fix DefaultsManager

**Problem**: First-run initialization may not create proper directory structure

**Tasks**:

- [ ] **0.2.1** Verify `DefaultsManager::ensure_defaults()` creates:
  ```
  {Documents}/.ricecoder/
  ├── config/
  │   └── config.yaml (with defaults)
  ├── themes/
  ├── sessions/
  ├── logs/
  └── cache/
  ```

- [ ] **0.2.2** Add idempotent folder creation (don't fail if exists)

---

## Phase 1: Core Tools - Port from Crustly (P0 - BLOCKER)

### 1.1 Tool Architecture Alignment

**Crustly Pattern** (works):
```rust
// crustly/src/llm/tools/trait.rs
pub trait Tool: Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn parameters(&self) -> serde_json::Value;
    async fn execute(&self, input: serde_json::Value) -> Result<ToolOutput>;
}
```

**Ricecoder Pattern** (check compatibility):
- File: `ricecoder-tools/src/` - verify trait matches or adapt

### 1.2 Port Each Tool

| Tool | Crustly Source | Ricecoder Target | Status |
|------|---------------|------------------|--------|
| read_file | `llm/tools/read.rs` | `ricecoder-tools/src/read.rs` | TODO |
| write_file | `llm/tools/write.rs` | `ricecoder-tools/src/write.rs` | TODO |
| edit_file | `llm/tools/edit.rs` | `ricecoder-tools/src/edit.rs` | TODO |
| bash | `llm/tools/bash.rs` | `ricecoder-tools/src/bash.rs` | TODO |
| ls | `llm/tools/ls.rs` | `ricecoder-tools/src/ls.rs` | TODO |
| glob | `llm/tools/glob.rs` | `ricecoder-tools/src/glob.rs` | TODO |
| grep | `llm/tools/grep.rs` | `ricecoder-tools/src/grep.rs` | TODO |
| web_search | `llm/tools/web_search.rs` | `ricecoder-tools/src/search.rs` | TODO |
| code_exec | `llm/tools/code_exec.rs` | `ricecoder-tools/src/` (new) | TODO |
| doc_parser | `llm/tools/doc_parser.rs` | `ricecoder-tools/src/` (new) | TODO |
| notebook | `llm/tools/notebook.rs` | `ricecoder-tools/src/` (new) | TODO |
| http_request | `llm/tools/http.rs` | `ricecoder-tools/src/` (new) | TODO |
| context | `llm/tools/context.rs` | `ricecoder-tools/src/` (new) | TODO |
| task | `llm/tools/task.rs` | `ricecoder-tools/src/todo.rs` | Partial |
| plan | `llm/tools/plan_tool.rs` | `ricecoder-tools/src/` (new) | TODO |

**Tasks**:

- [ ] **1.2.1** Create tool porting checklist script
- [ ] **1.2.2** Port `read_file` - simplest, good template
- [ ] **1.2.3** Port `write_file` with approval integration
- [ ] **1.2.4** Port `edit_file` (search/replace logic)
- [ ] **1.2.5** Port `bash` with security approval
- [ ] **1.2.6** Port `ls` with recursive option
- [ ] **1.2.7** Port `glob` with pattern matching
- [ ] **1.2.8** Port `grep` with regex support
- [ ] **1.2.9** Port `web_search`
- [ ] **1.2.10** Port `code_exec` (Python/JS execution)
- [ ] **1.2.11** Port `doc_parser` (PDF/DOCX)
- [ ] **1.2.12** Port `notebook` (Jupyter)
- [ ] **1.2.13** Port `http_request`
- [ ] **1.2.14** Port `context` (session memory)
- [ ] **1.2.15** Port `plan_tool` (plan mode creation)

### 1.3 Tool Registry Integration

**Source**: `crustly/src/llm/tools/registry.rs`

**Tasks**:

- [ ] **1.3.1** Verify `ricecoder-tools` has equivalent registry
- [ ] **1.3.2** Wire all tools into registry at startup
- [ ] **1.3.3** Ensure tool JSON schema generation works

---

## Phase 2: LLM Providers (P0 - BLOCKER)

### 2.1 Provider Trait Alignment

**Crustly** (`llm/provider/trait.rs`):
```rust
pub trait Provider: Send + Sync {
    fn name(&self) -> &'static str;
    fn default_model(&self) -> &str;
    async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse>;
    async fn stream(&self, request: CompletionRequest) -> Result<StreamingResponse>;
    fn calculate_cost(&self, usage: &Usage) -> f64;
    fn capabilities(&self) -> ProviderCapabilities;
}
```

**Tasks**:

- [ ] **2.1.1** Compare with `ricecoder-providers/src/` trait
- [ ] **2.1.2** Align or adapt trait definitions

### 2.2 Port Providers

| Provider | Crustly Source | Ricecoder Target |
|----------|---------------|------------------|
| Anthropic | `llm/provider/anthropic.rs` | `ricecoder-providers/src/anthropic.rs` |
| OpenAI | `llm/provider/openai.rs` | `ricecoder-providers/src/openai.rs` |
| Qwen | `llm/provider/qwen.rs` | `ricecoder-providers/src/qwen.rs` |
| Azure | `llm/provider/azure.rs` | `ricecoder-providers/src/azure.rs` |

**Tasks**:

- [ ] **2.2.1** Port Anthropic provider (streaming, tools, cost)
- [ ] **2.2.2** Port OpenAI provider (+ local LLM support via base_url)
- [ ] **2.2.3** Port Qwen provider (Hermes parser, thinking mode)
- [ ] **2.2.4** Port Azure wrapper

### 2.3 Provider Factory

**Source**: `crustly/src/llm/provider/factory.rs`

**Key Logic**: Auto-detection with fallback chain (Qwen → OpenAI → Anthropic)

**Tasks**:

- [ ] **2.3.1** Port factory pattern to `ricecoder-providers/src/factory.rs`
- [ ] **2.3.2** Wire factory into CLI startup
- [ ] **2.3.3** Add user feedback on provider selection

---

## Phase 3: Agent Service (P0 - BLOCKER) ✅ INFRASTRUCTURE EXISTS - NEEDS WIRING VERIFICATION

### 3.0 Current State Analysis (UPDATED 2025-12-27)

> **⚠️ WIRING STATUS**: ChatService exists but needs verification that:
> 1. ChatService → ToolRegistry → Tools chain works end-to-end
> 2. ChatService → Persistence saves sessions/messages correctly
> 3. ChatService → Providers streaming works
> 4. Approval callbacks wire to TUI correctly

**Ricecoder agents crate HAS**:
- ✅ Well-designed `Agent` trait with execute, supports, metrics
- ✅ `AgentOrchestrator` for scheduling domain agents (CodeReview, Web, DevOps)
- ✅ `ToolInvoker` pattern with 5 working invokers (webfetch, patch, todo, search)
- ✅ `ToolRegistry` for tool discovery and invocation
- ✅ `TaskTool` for spawning subagents (but SessionManager is trait-only)
- ✅ MCP integration with security, rate limiting, audit logging
- ✅ **ChatService** at `ricecoder-agents/src/chat/service.rs` - FULL LLM ORCHESTRATION
- ✅ **Tool execution loop** in `send_message_with_tools()` (lines 209-390)
- ✅ **Loop detection** preventing infinite tool loops (lines 453-474)
- ✅ **Approval callbacks** for dangerous operations
- ✅ **ChatContext** for conversation state management

**Originally thought MISSING but ACTUALLY EXISTS**:
- ~~❌ **LLM Orchestration**~~ → ✅ ChatService handles this
- ~~❌ **Conversation Loop**~~ → ✅ `send_message_with_tools()` implements full loop
- ~~❌ **Approval System**~~ → ✅ Approval callbacks in ChatService

**Key Files**:
- `ricecoder-agents/src/chat/service.rs` - ChatService with tool loop
- `ricecoder-agents/src/chat/context.rs` - ChatContext for state
- `ricecoder-agents/src/chat/types.rs` - ChatMessage, ContentBlock, ToolCall
- `ricecoder-agents/src/tool_registry.rs` - Tool discovery and invocation

### 3.1 Create ChatService (Port from Crustly)

**Source**: `crustly/src/llm/agent/service.rs` (1139 lines)

**Target**: `ricecoder-agents/src/chat/` (new module)

This is the core conversational agent that:
1. Receives user messages
2. Sends to LLM provider
3. Executes tool calls in a loop
4. Handles approvals
5. Persists to database

**New Struct** - `ChatService`:
```rust
pub struct ChatService {
    provider: Arc<dyn Provider>,           // From ricecoder-providers
    db: Database,                          // From ricecoder-db (SurrealDB)
    tool_registry: Arc<ToolRegistry>,      // Existing ricecoder-agents
    max_tool_iterations: usize,            // Default: 10
    system_prompt: Option<String>,
    auto_approve_tools: bool,
    approval_callback: Option<ApprovalCallback>,
    working_directory: PathBuf,
}
```

**Tasks**:

- [ ] **3.1.1** Create `ricecoder-agents/src/chat/mod.rs` module
- [ ] **3.1.2** Port `AgentService` → `ChatService` struct
- [ ] **3.1.3** Port `AgentContext` for token counting/pruning
- [ ] **3.1.4** Adapt to use `ricecoder-providers` trait instead of crustly's
- [ ] **3.1.5** Adapt to use `ricecoder-db` (SurrealDB) instead of SQLx

### 3.2 Tool Execution Loop

**Source**: `crustly/src/llm/agent/service.rs` lines 290-695

**Key Logic to Port**:

```rust
while iteration < max_tool_iterations {
    // 1. Build LLM request with tool definitions
    // 2. Send to provider
    // 3. Extract tool uses from response
    // 4. Check for tool loops (sophisticated detection)
    // 5. Request approval if needed
    // 6. Execute tools via ToolRegistry
    // 7. Add results back to context
    // 8. Repeat until no more tool uses
}
```

**Loop Detection** (lines 371-521):
- Tracks last 15 tool calls with argument signatures
- Different thresholds: exploration=10, modification=2, default=3
- Prevents infinite loops on the same path

**Tasks**:

- [ ] **3.2.1** Port tool execution loop logic
- [ ] **3.2.2** Port loop detection with tool-specific thresholds
- [ ] **3.2.3** Wire to existing `ToolRegistry.invoke_tool()`
- [ ] **3.2.4** Handle `ContentBlock::ToolUse` and `ContentBlock::ToolResult`

### 3.3 Approval System

**Source**: `crustly/src/llm/agent/service.rs` lines 19-36, 534-646

**Types to Port**:
```rust
pub struct ToolApprovalInfo {
    pub tool_name: String,
    pub tool_description: String,
    pub tool_input: Value,
    pub capabilities: Vec<String>,
}

pub type ApprovalCallback = Arc<
    dyn Fn(ToolApprovalInfo) -> Pin<Box<dyn Future<Output = Result<bool>> + Send>>
    + Send + Sync
>;
```

**Tasks**:

- [ ] **3.3.1** Port `ToolApprovalInfo` and `ApprovalCallback` types
- [ ] **3.3.2** Port approval check logic (requires_approval, auto_approve)
- [ ] **3.3.3** Integrate with TUI approval dialog (Phase 5)
- [ ] **3.3.4** Add timeout with auto-deny (5 minutes default)

### 3.4 Context Management

**Source**: `crustly/src/llm/agent/context.rs` (249 lines)

**AgentContext Features**:
- Token estimation (~4 chars/token, +4 overhead per message)
- Image tokens: fixed 1000 tokens
- Tool use tokens: name + JSON input
- `trim_to_fit()`: FIFO removal of oldest messages
- `would_exceed_limit()`: Check before adding content

**Tasks**:

- [ ] **3.4.1** Port `AgentContext` struct to `ricecoder-agents/src/chat/context.rs`
- [ ] **3.4.2** Port token estimation logic
- [ ] **3.4.3** Port `trim_to_fit()` context pruning
- [ ] **3.4.4** Wire to ChatService message handling

### 3.5 Implement SessionManager

**Problem**: `TaskTool` in ricecoder defines `SessionManager` trait but no implementation exists.

**Trait** (from `ricecoder-agents/src/tools/task.rs`):
```rust
pub trait SessionManager: Send + Sync {
    async fn create_session(&self, config: TaskSessionConfig) -> Result<TaskSession, TaskError>;
    async fn execute_prompt(&self, session_id: &str, prompt: &str) -> Result<String, TaskError>;
    async fn get_session_status(&self, session_id: &str) -> Result<TaskSessionStatus, TaskError>;
    async fn abort_session(&self, session_id: &str) -> Result<(), TaskError>;
}
```

**Tasks**:

- [ ] **3.5.1** Create `DefaultSessionManager` implementing `SessionManager`
- [ ] **3.5.2** Use `ChatService` internally for prompt execution
- [ ] **3.5.3** Store sessions in SurrealDB via `ricecoder-db`
- [ ] **3.5.4** Wire to `TaskTool` for subagent spawning

### 3.6 Tool Invokers (ALREADY DONE ✅)

**Status**: `ricecoder-agents/src/tool_invokers.rs` has WORKING implementations:
- ✅ `WebfetchToolInvoker` → `ricecoder-tools::webfetch`
- ✅ `PatchToolInvoker` → `ricecoder-tools::patch`
- ✅ `TodowriteToolInvoker` → `ricecoder-tools::todo`
- ✅ `TodoreadToolInvoker` → `ricecoder-tools::todo`
- ✅ `WebsearchToolInvoker` → `ricecoder-tools::search`

**Remaining**:

- [ ] **3.6.1** Complete `ToolRegistry.discover_builtin_tools()` (currently stub)
- [ ] **3.6.2** Add more tool invokers: `BashToolInvoker`, `ReadToolInvoker`, `WriteToolInvoker`, `EditToolInvoker`, `GlobToolInvoker`, `GrepToolInvoker`, `LsToolInvoker`

**Tasks**:

- [ ] **3.3.1** Replace stubs with calls to ported tools from Phase 1
- [ ] **3.3.2** Wire MCP integration if needed

---

## Phase 4: Database & Sessions (P0 - BLOCKER) ✅ INFRASTRUCTURE COMPLETE

### ⚠️ CRITICAL RULE: SurrealDB Only (PORTING CONSTRAINT - ALWAYS APPLIES)

**ALL database usage in ricecoder MUST use SurrealDB. No SQLite, no other databases.**

**When porting code from crustly**:
1. Replace ALL `sqlx::` calls with `ricecoder-persistence` repository methods
2. Replace ALL SQLite query strings with SurrealQL
3. Use `SurrealProjectRepository`, `SurrealSessionRepository`, etc.
4. NEVER copy SQLite migration files or patterns

**ACTUAL STATE (2025-12-27)**:
- ✅ SurrealDB integrated in `ricecoder-persistence/` crate
- ✅ `surrealdb = "2.4"` with features `["kv-mem", "protocol-ws", "rustls"]`
- ✅ Memory and Remote connection modes implemented
- ✅ `SurrealProjectRepository`, `SurrealSessionRepository`, `SurrealSpecificationRepository`
- ✅ NO SQLite/SQLx code exists (already clean)
- ⚠️ File-based storage disabled due to ndarray version conflict with onnxruntime

**Rationale**:
- Single database technology across all crates
- Supports both embedded (default) and client-server modes
- Graph-aware queries for agent relationships
- Built-in real-time subscriptions for TUI updates
- Rust-native with excellent async support

### 4.0 Database Architecture (NEW - MANDATORY)

**Database Mode Configuration** (`config.yaml`):
```yaml
database:
  # Mode: "embedded" (default) or "client"
  mode: embedded
  
  # Embedded mode settings (file-based, no server needed)
  embedded:
    path: "{Documents}/.ricecoder/data"  # SurrealDB RocksDB storage
    
  # Client mode settings (connect to SurrealDB server)
  client:
    url: "ws://localhost:8000"
    namespace: "ricecoder"
    database: "main"
    username: "root"  # or use keyring
    password: ""      # or use keyring
```

**Unified Database Crate**: `ricecoder-db`

All crates that need database access MUST depend on `ricecoder-db` which provides:
- `DatabaseConnection` - single connection type that works for both modes
- `DatabaseConfig` - parsed from main config
- Auto-switching between embedded/client based on config

**Tasks**:

- [ ] **4.0.1** Create `ricecoder-db` crate (or rename existing storage crate)
  - Add `surrealdb` dependency with features: `kv-rocksdb` (embedded), `protocol-ws` (client)
  ```toml
  [dependencies]
  surrealdb = { version = "2", features = ["kv-rocksdb", "protocol-ws"] }
  ```

- [ ] **4.0.2** Implement `DatabaseConnection` enum:
  ```rust
  pub enum DatabaseConnection {
      Embedded(Surreal<Db>),      // RocksDB backend
      Client(Surreal<Client>),    // WebSocket client
  }
  
  impl DatabaseConnection {
      pub async fn from_config(config: &DatabaseConfig) -> Result<Self>;
      pub async fn query(&self, query: &str) -> Result<Response>;
      // ... unified interface
  }
  ```

- [ ] **4.0.3** Implement auto-migration on startup
  - SurrealDB is schemaless but we define tables/indexes
  - Run schema definitions on first connect

- [ ] **4.0.4** Remove ALL SQLite/SQLx dependencies from workspace
  - Audit `Cargo.toml` files for `sqlx`, `rusqlite`, etc.
  - Replace with `ricecoder-db` dependency

- [ ] **4.0.5** Update all crates to use `ricecoder-db`:
  - `ricecoder-sessions` → use `ricecoder-db`
  - `ricecoder-storage` → use `ricecoder-db`
  - `ricecoder-agents` → use `ricecoder-db`
  - Any other crate with persistence

### 4.1 Schema Definition (SurrealDB)

**SurrealDB Schema** (defined in code, applied on startup):
```surql
-- Sessions
DEFINE TABLE sessions SCHEMAFULL;
DEFINE FIELD id ON sessions TYPE string;
DEFINE FIELD title ON sessions TYPE option<string>;
DEFINE FIELD created_at ON sessions TYPE datetime DEFAULT time::now();
DEFINE FIELD updated_at ON sessions TYPE datetime DEFAULT time::now();
DEFINE FIELD total_tokens ON sessions TYPE int DEFAULT 0;
DEFINE FIELD total_cost ON sessions TYPE float DEFAULT 0.0;
DEFINE FIELD metadata ON sessions TYPE option<object>;
DEFINE INDEX sessions_created ON sessions FIELDS created_at;

-- Messages
DEFINE TABLE messages SCHEMAFULL;
DEFINE FIELD id ON messages TYPE string;
DEFINE FIELD session ON messages TYPE record<sessions>;
DEFINE FIELD role ON messages TYPE string;  -- user, assistant, system
DEFINE FIELD content ON messages TYPE string;
DEFINE FIELD tokens ON messages TYPE int DEFAULT 0;
DEFINE FIELD cost ON messages TYPE float DEFAULT 0.0;
DEFINE FIELD created_at ON messages TYPE datetime DEFAULT time::now();
DEFINE FIELD tool_calls ON messages TYPE option<array<object>>;
DEFINE INDEX messages_session ON messages FIELDS session;
DEFINE INDEX messages_created ON messages FIELDS created_at;

-- Files (tracked in conversation)
DEFINE TABLE files SCHEMAFULL;
DEFINE FIELD id ON files TYPE string;
DEFINE FIELD session ON files TYPE record<sessions>;
DEFINE FIELD path ON files TYPE string;
DEFINE FIELD content_hash ON files TYPE option<string>;
DEFINE FIELD token_count ON files TYPE int DEFAULT 0;
DEFINE FIELD added_at ON files TYPE datetime DEFAULT time::now();
DEFINE INDEX files_session ON files FIELDS session;

-- Tool Executions
DEFINE TABLE tool_executions SCHEMAFULL;
DEFINE FIELD id ON tool_executions TYPE string;
DEFINE FIELD message ON tool_executions TYPE record<messages>;
DEFINE FIELD tool_name ON tool_executions TYPE string;
DEFINE FIELD input ON tool_executions TYPE object;
DEFINE FIELD output ON tool_executions TYPE option<object>;
DEFINE FIELD success ON tool_executions TYPE bool;
DEFINE FIELD duration_ms ON tool_executions TYPE int;
DEFINE FIELD executed_at ON tool_executions TYPE datetime DEFAULT time::now();
DEFINE INDEX tool_exec_message ON tool_executions FIELDS message;

-- Plans (for plan mode)
DEFINE TABLE plans SCHEMAFULL;
DEFINE FIELD id ON plans TYPE string;
DEFINE FIELD session ON plans TYPE record<sessions>;
DEFINE FIELD title ON plans TYPE string;
DEFINE FIELD status ON plans TYPE string;  -- draft, pending, approved, in_progress, completed
DEFINE FIELD created_at ON plans TYPE datetime DEFAULT time::now();
DEFINE FIELD updated_at ON plans TYPE datetime DEFAULT time::now();
DEFINE INDEX plans_session ON plans FIELDS session;

-- Plan Tasks
DEFINE TABLE plan_tasks SCHEMAFULL;
DEFINE FIELD id ON plan_tasks TYPE string;
DEFINE FIELD plan ON plan_tasks TYPE record<plans>;
DEFINE FIELD title ON plan_tasks TYPE string;
DEFINE FIELD description ON plan_tasks TYPE option<string>;
DEFINE FIELD status ON plan_tasks TYPE string;  -- pending, in_progress, completed, failed
DEFINE FIELD order ON plan_tasks TYPE int;
DEFINE FIELD depends_on ON plan_tasks TYPE array<record<plan_tasks>> DEFAULT [];
DEFINE INDEX tasks_plan ON plan_tasks FIELDS plan;
```

**Tasks**:

- [ ] **4.1.1** Create schema definition file in `ricecoder-db/src/schema.surql`
- [ ] **4.1.2** Implement schema application on connection
- [ ] **4.1.3** Add schema versioning (store version, apply migrations)

### 4.2 Session Service (SurrealDB)

**Target**: `ricecoder-sessions/src/` using `ricecoder-db`

**Tasks**:

- [ ] **4.2.1** Implement session CRUD with SurrealDB queries:
  ```rust
  pub async fn create_session(&self, title: Option<String>) -> Result<Session> {
      let session: Session = self.db
          .query("CREATE sessions SET id = $id, title = $title")
          .bind(("id", Uuid::new_v4().to_string()))
          .bind(("title", title))
          .await?
          .take(0)?;
      Ok(session)
  }
  ```

- [ ] **4.2.2** Implement session listing with pagination
- [ ] **4.2.3** Implement session deletion (cascade to messages, files)
- [ ] **4.2.4** Wire to CLI and TUI

### 4.3 Message Service (SurrealDB)

**Target**: `ricecoder-sessions/src/` or new `ricecoder-messages/`

**Tasks**:

- [ ] **4.3.1** Implement message CRUD with SurrealDB
- [ ] **4.3.2** Implement token/cost tracking with atomic updates:
  ```rust
  pub async fn update_usage(&self, message_id: &str, tokens: i32, cost: f64) -> Result<()> {
      self.db.query("
          UPDATE messages SET tokens = $tokens, cost = $cost WHERE id = $id;
          UPDATE sessions SET 
              total_tokens += $tokens, 
              total_cost += $cost,
              updated_at = time::now()
          WHERE id = (SELECT session FROM messages WHERE id = $id).session;
      ")
      .bind(("id", message_id))
      .bind(("tokens", tokens))
      .bind(("cost", cost))
      .await?;
      Ok(())
  }
  ```

- [ ] **4.3.3** Wire to agent service

### 4.4 Real-time Subscriptions (Optional - Nice to Have)

SurrealDB supports LIVE queries for real-time updates.

**Tasks**:

- [ ] **4.4.1** Implement message stream for TUI:
  ```rust
  pub async fn subscribe_messages(&self, session_id: &str) -> Result<impl Stream<Item = Message>> {
      self.db.query("LIVE SELECT * FROM messages WHERE session = $session")
          .bind(("session", format!("sessions:{}", session_id)))
          .await
  }
  ```

- [ ] **4.4.2** Use subscriptions in TUI for live message updates

---

## Phase 5: TUI - Full OpenCode Experience Parity (P1 - IMPORTANT)

**Goal**: The TUI must be indistinguishable from opencode in both appearance AND behavior. Every keybinding, every interaction, every visual element.

### 5.1 Theme System - Match OpenCode

**OpenCode Design Tokens** (from `context/theme/*.json`):
```json
{
  "primary": "#FF6B35",
  "secondary": "#4A90D9", 
  "background": "#1A1B26",
  "backgroundPanel": "#24283B",
  "backgroundElement": "#414868",
  "text": "#C0CAF5",
  "textMuted": "#565F89",
  "border": "#3B4261",
  "borderActive": "#7AA2F7",
  "success": "#9ECE6A",
  "error": "#F7768E",
  "warning": "#E0AF68"
}
```

**Tasks**:

- [ ] **5.1.1** Update `ricecoder-themes/` JSON schemas to match opencode structure
- [ ] **5.1.2** Port opencode's 30 themes to ricecoder format
- [ ] **5.1.3** Implement three-tier background system (background → panel → element)
- [ ] **5.1.4** Add agent color coding (different colors per agent type)

### 5.2 Layout - Match OpenCode

**OpenCode Layout**:
```
┃ Header (title, context, share URL)
┃ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
┃ 
┃ Scrollable Message Area:
┃   ┃ User Message (bordered left)
┃   ┃ Assistant Message (tools, text)
┃ 
┃ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
┃ Prompt Input (multi-line, bordered)
┃ Footer (directory, MCP/LSP status)
```

**With Sidebar (>120 cols)**:
```
┃ Messages Area ┃ Sidebar (42 cols)
┃               ┃ - Session title
┃               ┃ - Context stats
┃               ┃ - MCP servers
┃               ┃ - Todos
┃               ┃ - Modified files
```

**Tasks**:

- [ ] **5.2.1** Restructure `ricecoder-tui/src/layout.rs` to match
- [ ] **5.2.2** Implement responsive sidebar (auto-hide on narrow terminals)
- [ ] **5.2.3** Add header component with session info
- [ ] **5.2.4** Add footer with status indicators

### 5.3 Components - Match OpenCode Style

**Tasks**:

- [ ] **5.3.1** **Message Rendering**: Left-bordered panels with agent colors
  - Port style from opencode's session/index.tsx message rendering

- [ ] **5.3.2** **Prompt Input**: Multi-line with syntax highlighting
  - Update `ricecoder-tui/src/input_area.rs`
  - Add file attachment indicators

- [ ] **5.3.3** **Tool Output**: Styled tool result display
  - Update `ricecoder-tui/src/components/tool_output.rs`
  - Different renderers per tool type (bash, read, diff, etc.)

- [ ] **5.3.4** **Diff Viewer**: Color-coded additions/deletions
  - Update `ricecoder-tui/src/diff.rs`
  - Match opencode's 12 diff colors

- [ ] **5.3.5** **Code Blocks**: Syntax highlighted with line numbers
  - Verify syntect integration works
  - Match opencode's markdown rendering

- [ ] **5.3.6** **Borders**: Custom Unicode characters (┃, ╹, ▀)
  - Update `ricecoder-tui/src/tui/border.rs`

- [ ] **5.3.7** **Status Indicators**: Colored dots (• ⊙ ◉)
  - MCP server status
  - LSP server status
  - Processing spinner

- [ ] **5.3.8** **Toast Notifications**: Port from crustly or implement fresh

### 5.4 Dialogs

**Tasks**:

- [ ] **5.4.1** **Approval Dialog**: Port from crustly's working implementation
  - File: `crustly/src/tui/app.rs` lines 1246-1295

- [ ] **5.4.2** **Help Dialog**: Keyboard shortcuts overlay

- [ ] **5.4.3** **Session Picker**: List/switch sessions

### 5.5 Keybindings - Full OpenCode Parity (CRITICAL)

**ALL opencode keybindings must work identically**. This is core to UX parity.

**Global Keybindings (always active)**:

| Key | Action | Notes |
|-----|--------|-------|
| `Ctrl+C` | Cancel/Interrupt | Stop generation, cancel dialog |
| `Ctrl+D` | Exit | Clean exit from TUI |
| `Ctrl+L` | Clear screen | Redraw terminal |
| `Ctrl+N` | New session | Start fresh session |
| `Ctrl+O` | Open session | Show session picker |
| `Ctrl+S` | Save session | Explicit save (if not auto) |
| `Ctrl+Z` | Undo | Undo last file change |
| `Ctrl+Y` | Redo | Redo undone change |
| `?` or `F1` | Help | Show keybindings overlay |

**Input Mode Keybindings**:

| Key | Action | Notes |
|-----|--------|-------|
| `Enter` | Send message | When input is non-empty |
| `Shift+Enter` | New line | Multi-line input |
| `Ctrl+Enter` | Send with file | Attach current file context |
| `Up` | History prev | Previous input from history |
| `Down` | History next | Next input from history |
| `Tab` | Autocomplete | File paths, commands |
| `Ctrl+A` | Select all | Select all input text |
| `Ctrl+U` | Clear line | Clear current input |
| `Ctrl+W` | Delete word | Delete word before cursor |
| `Ctrl+Backspace` | Delete word | Same as Ctrl+W |
| `Escape` | Clear/Cancel | Clear input or cancel |

**Navigation Keybindings**:

| Key | Action | Notes |
|-----|--------|-------|
| `Page Up` | Scroll up | Scroll message history |
| `Page Down` | Scroll down | Scroll message history |
| `Home` | Scroll top | Jump to first message |
| `End` | Scroll bottom | Jump to latest message |
| `Ctrl+Up` | Prev message | Navigate to previous message |
| `Ctrl+Down` | Next message | Navigate to next message |
| `j` / `k` | Vim nav | In non-input mode |

**Tool & File Keybindings**:

| Key | Action | Notes |
|-----|--------|-------|
| `Ctrl+E` | Edit file | Quick edit focused file |
| `Ctrl+R` | Read file | Add file to context |
| `Ctrl+T` | Toggle tool | Enable/disable tool |
| `Ctrl+P` | Plan mode | Enter plan mode |
| `Ctrl+A` | Approve | Approve pending action |
| `Ctrl+X` | Reject | Reject pending action |

**Modal Keybindings (in dialogs)**:

| Key | Action | Notes |
|-----|--------|-------|
| `y` | Yes/Approve | Confirm action |
| `n` | No/Reject | Reject action |
| `a` | Approve all | Approve all pending |
| `Escape` | Cancel | Close dialog |
| `Tab` | Next option | Cycle options |
| `Shift+Tab` | Prev option | Cycle options reverse |

**Tasks**:

- [ ] **5.5.1** Audit opencode keybindings from source/docs
- [ ] **5.5.2** Create keybinding parity checklist
- [ ] **5.5.3** Implement all global keybindings
- [ ] **5.5.4** Implement all input mode keybindings
- [ ] **5.5.5** Implement all navigation keybindings
- [ ] **5.5.6** Implement all modal keybindings
- [ ] **5.5.7** Wire `ricecoder-keybinds` crate to TUI event loop
- [ ] **5.5.8** Support custom keybinding overrides via config

### 5.7 Wire Existing Crates

**Use ricecoder's existing crates**:
- `ricecoder-themes` - Theme loading
- `ricecoder-keybinds` - Key binding engine
- `ricecoder-accessibility` - Screen reader support
- `ricecoder-performance` - 60 FPS rendering

**Tasks**:

- [ ] **5.7.1** Verify theme crate loads JSON themes correctly
- [ ] **5.7.2** Wire keybind engine to TUI event loop
- [ ] **5.7.3** Enable accessibility features
- [ ] **5.7.4** Implement 60 FPS rendering with frame budget

---

## Phase 6: CLI & Commands - Full OpenCode Parity (P1 - IMPORTANT)

**Goal**: Every CLI command, flag, option, help text, and output format from opencode MUST be replicated exactly (with branding changes only).

### 6.0 OpenCode CLI Audit (MANDATORY FIRST STEP)

Before implementing, audit opencode's full CLI surface:

**Tasks**:

- [ ] **6.0.1** Run `opencode --help` and capture all commands
- [ ] **6.0.2** Run `opencode <command> --help` for each subcommand
- [ ] **6.0.3** Document all flags, options, and defaults
- [ ] **6.0.4** Document output formats (JSON, plain, colored)
- [ ] **6.0.5** Document error message formats
- [ ] **6.0.6** Create parity checklist from audit

### 6.1 Port CLI Structure

**Source**: OpenCode CLI + `crustly/src/cli/mod.rs`

**Commands to port (match opencode exactly)**:

| Command | Subcommands | Description |
|---------|-------------|-------------|
| `ricecoder` (default) | - | Interactive TUI mode |
| `ricecoder chat` | - | Interactive TUI mode (explicit) |
| `ricecoder run` | - | Single prompt, non-interactive |
| `ricecoder init` | - | Create config file |
| `ricecoder config` | `show`, `edit`, `path` | Config management |
| `ricecoder session` | `list`, `show`, `delete`, `resume` | Session management |
| `ricecoder db` | `init`, `stats`, `clear`, `migrate` | Database management |
| `ricecoder logs` | `status`, `view`, `clean`, `open` | Log management |
| `ricecoder keyring` | `set`, `get`, `delete`, `list` | Secrets management |
| `ricecoder mcp` | `list`, `add`, `remove`, `status` | MCP server management |
| `ricecoder doctor` | - | Diagnose installation issues |
| `ricecoder version` | - | Version info with feature flags |

**Global Flags (must match opencode)**:

| Flag | Short | Description |
|------|-------|-------------|
| `--config` | `-c` | Config file path |
| `--project` | `-p` | Project directory |
| `--model` | `-m` | Override default model |
| `--provider` | | Override default provider |
| `--verbose` | `-v` | Increase verbosity |
| `--quiet` | `-q` | Suppress non-essential output |
| `--json` | | Output as JSON |
| `--no-color` | | Disable colored output |
| `--help` | `-h` | Show help |
| `--version` | `-V` | Show version |

**Tasks**:

- [ ] **6.1.1** Align `ricecoder-cli/src/commands/` with opencode structure
- [ ] **6.1.2** Implement all global flags with same behavior
- [ ] **6.1.3** Port keyring integration for secure API key storage
- [ ] **6.1.4** Port log management commands
- [ ] **6.1.5** Port db management commands
- [ ] **6.1.6** Port mcp server management commands
- [ ] **6.1.7** Implement doctor command for diagnostics

### 6.2 Help Text & Usage Parity

**Every help message must match opencode's style**:

```
ricecoder - AI-powered coding assistant

Usage: ricecoder [OPTIONS] [COMMAND]

Commands:
  chat      Start interactive chat session (default)
  run       Execute a single prompt
  session   Manage chat sessions
  config    View and edit configuration
  ...

Options:
  -c, --config <FILE>    Path to config file
  -m, --model <MODEL>    Override default model
  -v, --verbose          Increase verbosity
  -h, --help             Print help
  -V, --version          Print version

Examples:
  ricecoder                     Start interactive session
  ricecoder run "fix the bug"   Run single prompt
  ricecoder session list        List all sessions

Environment:
  RICECODER_API_KEY    Anthropic API key
  OPENAI_API_KEY       OpenAI API key
  ...
```

**Tasks**:

- [ ] **6.2.1** Match help text structure (sections, ordering, formatting)
- [ ] **6.2.2** Include examples in all command help
- [ ] **6.2.3** Document environment variables in help
- [ ] **6.2.4** Match error message format and suggestions

### 6.3 Output Format Parity

**Match opencode's output exactly**:

| Mode | Format |
|------|--------|
| Default | Colored terminal output with icons |
| `--json` | Structured JSON, one object per line for streaming |
| `--quiet` | Minimal output, errors only to stderr |
| `--no-color` | Plain text, no ANSI codes |

**Tasks**:

- [ ] **6.3.1** Implement colored output with same color choices
- [ ] **6.3.2** Implement JSON output mode for scripting
- [ ] **6.3.3** Implement quiet mode
- [ ] **6.3.4** Test all output modes match opencode

### 6.4 Session Commands

**Tasks**:

- [ ] **6.4.1** `session list` - Show all sessions with timestamps
- [ ] **6.4.2** `session show <id>` - Display session details
- [ ] **6.4.3** `session delete <id>` - Delete session with confirmation
- [ ] **6.4.4** `session resume <id>` - Resume previous session
- [ ] **6.4.5** Wire to session service from Phase 4

### 6.5 Exit Codes

**Match opencode's exit codes**:

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | General error |
| 2 | Invalid arguments |
| 3 | Config error |
| 4 | Provider error |
| 5 | Tool execution error |
| 130 | Interrupted (Ctrl+C) |

**Tasks**:

- [ ] **6.5.1** Document and implement all exit codes
- [ ] **6.5.2** Ensure consistent exit codes across all commands

---

## Phase 7: Plan Mode (P2 - NICE TO HAVE)

### 7.1 Port Plan System

**Source**: `crustly/src/tui/plan.rs` + `crustly/src/services/plan.rs`

**Features**:
- PlanDocument with tasks, dependencies, complexity
- Plan statuses: Draft → PendingApproval → Approved → InProgress → Completed
- Task execution with dependency ordering
- Markdown export

**Tasks**:

- [ ] **7.1.1** Port PlanDocument struct
- [ ] **7.1.2** Port PlanService
- [ ] **7.1.3** Port plan_tool for LLM-driven plan creation
- [ ] **7.1.4** Port TUI plan mode (approval, execution)
- [ ] **7.1.5** Wire Ctrl+P, Ctrl+A, Ctrl+R shortcuts

---

## Phase 8: Polish & Testing (P1 - IMPORTANT)

### 8.1 Error Handling

**Tasks**:

- [ ] **8.1.1** Audit all `unwrap()` calls, replace with proper error handling
- [ ] **8.1.2** Add user-friendly error messages
- [ ] **8.1.3** Implement retry logic for network failures

### 8.2 Logging

**Tasks**:

- [ ] **8.2.1** Port crustly's logging setup with file rotation
- [ ] **8.2.2** Add debug mode flag
- [ ] **8.2.3** Implement log cleanup

### 8.3 Testing

**Tasks**:

- [ ] **8.3.1** Add integration tests for tool execution
- [ ] **8.3.2** Add config loading tests
- [ ] **8.3.3** Add provider tests (mock responses)

### 8.4 Documentation

**Tasks**:

- [ ] **8.4.1** Update README with installation instructions
- [ ] **8.4.2** Document config file format
- [ ] **8.4.3** Document keyboard shortcuts

### 8.5 Release Prep

**Tasks**:

- [ ] **8.5.1** Verify `cargo build --release` works
- [ ] **8.5.2** Test on Windows, macOS, Linux
- [ ] **8.5.3** Create GitHub release workflow

---

## Dependency Graph

```
Phase 0 (Config)
    ↓
Phase 1 (Tools) ←──────────────┐
    ↓                          │
Phase 2 (Providers)            │
    ↓                          │
Phase 3 (Agent) ───────────────┘
    ↓
Phase 4 (Database)
    ↓
Phase 5 (TUI) + Phase 6 (CLI)
    ↓
Phase 7 (Plan Mode)
    ↓
Phase 8 (Polish)
```

---

## Success Criteria for Alpha

### Functional Parity (with crustly)

- [ ] Config loads from `{Documents}/.ricecoder/` and `.rice/`
- [ ] At least 10 core tools working (read, write, edit, bash, ls, glob, grep, web_search, http, context)
- [ ] At least 2 providers working (Anthropic + OpenAI/local)
- [ ] Sessions persist to SurrealDB
- [ ] Messages stream in real-time
- [ ] Tool approval system works

### UI/UX Parity (with opencode)

- [ ] TUI matches opencode's visual design (colors, layout, borders, typography)
- [ ] ALL opencode keybindings work identically
- [ ] CLI commands match opencode (`--help`, flags, subcommands)
- [ ] Help text and usage messages match opencode's style
- [ ] Error messages match opencode's format and suggestions
- [ ] Output formats match (colored, JSON, plain)
- [ ] Status indicators and progress displays match

### Technical Quality

- [ ] `cargo build --release` succeeds on Windows, macOS, Linux
- [ ] `cargo test --workspace` passes with zero failures
- [ ] `cargo clippy --workspace` passes with zero warnings
- [ ] No runtime panics in normal operation
- [ ] Multi-threaded runtime used throughout

### User Experience Verification

- [ ] User familiar with opencode can use ricecoder without learning new keybindings
- [ ] Opencode config files can be adapted with minimal changes (path/name changes only)
- [ ] No "how do I do X in ricecoder?" questions for features opencode has

---

## Files to Port (Quick Reference)

### From Crustly → Ricecoder

| Crustly File | Ricecoder Target | Priority |
|--------------|------------------|----------|
| `src/config/mod.rs` | `ricecoder-storage/src/config/` | P0 |
| `src/llm/tools/*.rs` (17 files) | `ricecoder-tools/src/` | P0 |
| `src/llm/provider/*.rs` (6 files) | `ricecoder-providers/src/` | P0 |
| `src/llm/agent/service.rs` | `ricecoder-agents/src/` | P0 |
| `src/services/*.rs` | `ricecoder-sessions/`, etc. | P0 |
| `src/db/*.rs` | `ricecoder-storage/src/` | P0 |
| `src/tui/app.rs` | `ricecoder-tui/src/app.rs` | P1 |
| `src/tui/render.rs` | `ricecoder-tui/src/render.rs` | P1 |
| `src/tui/plan.rs` | `ricecoder-tui/src/` | P2 |
| `src/cli/mod.rs` | `ricecoder-cli/src/` | P1 |

### From OpenCode (Visual Reference)

| OpenCode File | Purpose | Apply To |
|---------------|---------|----------|
| `context/theme/*.json` | Theme definitions | `ricecoder/config/themes/` |
| `routes/session/index.tsx` | Message rendering patterns | `ricecoder-tui/src/render.rs` |
| `component/prompt/index.tsx` | Prompt input design | `ricecoder-tui/src/input_area.rs` |
| `component/border.tsx` | Border characters | `ricecoder-tui/src/tui/border.rs` |

---

## Next Steps

1. **Review this plan** - Confirm priorities and timeline
2. **Start Phase 0** - Fix config first (everything depends on it)
3. **Port tools incrementally** - Start with `read_file` as template
4. **Test after each phase** - Don't accumulate broken code

---

## ⚠️ CRITICAL: Phase 0.5 - Dynamic Config Parity (P0 - BLOCKER)

**Problem**: RiceCoder has **massive amounts of hardcoded configuration** that OpenCode loads dynamically from files. This violates the "complete OpenCode parity" requirement and makes the codebase inflexible.

**Analysis Date**: 2025-12-27

### Executive Summary: Hardcoded vs Dynamic

| Category | RiceCoder (Hardcoded) | OpenCode (Dynamic) | Fix Priority |
|----------|----------------------|-------------------|--------------|
| **Themes** | 36+ themes in 2 Rust files (~1400 Color::Rgb) | JSON files in `context/theme/*.json` | P0 |
| **Providers** | 11 providers with models in Rust | External `models.dev` API + config overrides | P1 |
| **Agents** | 8 agents with prompts in Rust | Markdown files in `.opencode/agent/*.md` | P0 |
| **Modes** | 3 modes with prompts in Rust | Markdown files in `.opencode/mode/*.md` | P0 |
| **Commands** | 18 slash commands in Rust | Markdown files in `.opencode/command/*.md` | P1 |
| **Tools** | 12+ tools with descriptions in Rust | `.txt` files + `tool/*.ts` plugins | P1 |
| **LSP Servers** | 10 servers in `defaults.rs` | YAML configs + discovery | P1 |
| **Prompts** | 9+ files with hardcoded prompts | External `.txt`/`.md` files | P0 |
| **Keybinds** | ✅ Already config-driven | JSON config | ✅ DONE |

---

### 0.5.1 Themes - CRITICAL (36+ hardcoded, ~1400 color values)

**Current State (BROKEN)**:
- `ricecoder-themes/src/types.rs`: 11 complete Theme structs (~600 Color::Rgb values)
- `ricecoder-tui/src/style.rs`: 25+ DUPLICATE themes (~800 Color::new values)
- `ricecoder-tui/src/accessibility/themes.rs`: 3 high-contrast themes
- 30+ additional files with inline Color::Rgb for UI components

**OpenCode Pattern**:
```
packages/opencode/src/cli/cmd/tui/context/theme/*.json (30+ JSON files)
~/.config/opencode/themes/*.json (custom themes)
.opencode/themes/*.json (project themes)
```

**Theme JSON Format**:
```json
{
  "$schema": "https://opencode.ai/theme.json",
  "defs": {
    "nord0": "#2E3440"
  },
  "theme": {
    "primary": { "dark": "nord8", "light": "nord10" },
    "background": { "dark": "#2E3440", "light": "#ECEFF4" }
  }
}
```

**Tasks**:
- [ ] **0.5.1.1** Create JSON theme schema matching OpenCode format
- [ ] **0.5.1.2** Implement JSON theme loader in `ricecoder-themes/src/loader.rs`
- [ ] **0.5.1.3** Convert all 36 themes from Rust to JSON files in `config/themes/`
- [ ] **0.5.1.4** Delete hardcoded themes from `types.rs` and `style.rs`
- [ ] **0.5.1.5** Refactor inline Color::Rgb in TUI components to use theme references
- [ ] **0.5.1.6** Add custom theme loading from `~/.ricecoder/themes/` and `.rice/themes/`

**Files to Modify**:
| File | Action |
|------|--------|
| `ricecoder-themes/src/types.rs` | Remove 11 hardcoded themes, keep Theme struct |
| `ricecoder-themes/src/loader.rs` | Add JSON loading (currently YAML only) |
| `ricecoder-tui/src/style.rs` | Delete 25+ duplicate themes |
| `ricecoder-tui/src/accessibility/themes.rs` | Move to `config/themes/accessibility/` |
| `config/themes/*.json` | Create 36+ theme JSON files |

---

### 0.5.2 Agents & Modes - CRITICAL (11 hardcoded with prompts)

**Current State (BROKEN)**:

| File | What's Hardcoded |
|------|-----------------|
| `ricecoder-modes/src/code_mode.rs` | System prompt "You are a code generation assistant..." |
| `ricecoder-modes/src/ask_mode.rs` | System prompt "You are a helpful assistant..." |
| `ricecoder-modes/src/vibe_mode.rs` | System prompt "You are a creative coding partner..." |
| `ricecoder-domain-agents/src/domain_agents.rs` | 3 agents (Frontend, Backend, DevOps) with full prompts |
| `ricecoder-agents/src/agents/backend.rs` | BackendAgent with 17 technology recommendations |
| `ricecoder-agents/src/agents/devops.rs` | DevOpsAgent with 14 technology recommendations |
| `ricecoder-agents/src/agents/web.rs` | WebAgent with 10 technology recommendations |
| `ricecoder-agents/src/agents/code_review.rs` | CodeReviewAgent with quality checks |
| `ricecoder-agents/src/tools/session_manager.rs` | Prompts for explore, librarian, oracle, general |
| `ricecoder-storage/src/defaults.rs` | DEFAULT_AGENT_BUILD, DEFAULT_AGENT_PLAN templates |

**OpenCode Pattern**:
```
.opencode/agent/*.md (custom agents with YAML frontmatter)
.opencode/mode/*.md (deprecated, migrated to agents)
~/.config/opencode/agent/*.md (global agents)
```

**Agent Markdown Format**:
```markdown
---
model: opencode/claude-haiku-4-5
mode: primary
tools:
  "*": false
  "github-triage": true
---

You are a triage agent responsible for triaging github issues.
[Rest of prompt...]
```

**Good News**: `AgentLoader` in `ricecoder-storage/src/loaders/agents.rs` already supports this format!

**Tasks**:
- [ ] **0.5.2.1** Create markdown files in `config/agents/` for all 8 agents
- [ ] **0.5.2.2** Create markdown files in `config/modes/` for 3 modes
- [ ] **0.5.2.3** Update agent constructors to use `AgentLoader` instead of hardcoding
- [ ] **0.5.2.4** Move technology recommendations to separate YAML files
- [ ] **0.5.2.5** Add agent discovery from `~/.ricecoder/agents/` and `.rice/agents/`

---

### 0.5.3 Providers - HIGH (11 providers with hardcoded models)

**Current State**:
- 11 provider files in `ricecoder-providers/src/providers/` with hardcoded:
  - Model IDs, names, context windows, pricing
  - API endpoints (anthropic.com, openai.com, etc.)
  - Fallback/priority lists

**Files with Hardcoded Provider Config**:
| File | Hardcoded Content |
|------|------------------|
| `providers/anthropic.rs` | Claude models, pricing, 200K context |
| `providers/openai.rs` | GPT models, pricing, API URL |
| `providers/google.rs` | Gemini models, pricing, API URL |
| `providers/ollama.rs` | Default models (mistral, llama2) |
| `providers/azure_openai.rs` | Azure-specific models |
| `providers/qwen.rs` | DashScope URLs (China/International) |
| `providers/zen.rs` | opencode.ai/zen/v1 URL |
| `providers/cohere.rs` | Cohere models |
| `providers/together.rs` | Together AI models |
| `providers/replicate.rs` | Replicate models |
| `providers/gcp_vertex.rs` | Vertex AI models |
| `fallback.rs` | Priority model list |
| `integration.rs` | Provider display mappings |

**OpenCode Pattern**:
- Fetches provider database from `https://models.dev/api.json` (external, updateable)
- Allows config overrides in `opencode.jsonc`:
```jsonc
{
  "provider": {
    "anthropic": {
      "options": { "apiKey": "sk-..." },
      "models": { "claude-3-opus": { "cost": { "input": 0 } } }
    }
  }
}
```

**Tasks**:
- [ ] **0.5.3.1** Create `config/providers.yaml` with all model definitions
- [ ] **0.5.3.2** Implement provider config loader with merge strategy
- [ ] **0.5.3.3** Move API endpoints to config (allow overrides)
- [ ] **0.5.3.4** Extract priority model list to config
- [ ] **0.5.3.5** Keep SDK implementations in Rust (acceptable)

---

### 0.5.4 Commands/Slash Commands - MEDIUM (18 hardcoded)

**Current State**:
- `ricecoder-commands/src/registry.rs` lines 130-281: 18 hardcoded slash commands
- Commands: /new, /sessions, /rename, /delete, /clear, /help, /models, /themes, /settings, /exit, /quit, /undo, /redo, /compact, /export, /copy, /details, /debug

**Good News**: Config infrastructure exists!
- `ricecoder-commands/src/config.rs` has `ConfigManager` for YAML/JSON loading
- `ricecoder-storage/src/loaders/commands.rs` has `CommandLoader` for markdown files

**OpenCode Pattern**:
```
.opencode/command/*.md (markdown with YAML frontmatter)
```

**Command Markdown Format**:
```markdown
---
description: Create a commit
agent: commit-helper
subtask: true
---

Review the changes and create a commit message.
```

**Tasks**:
- [ ] **0.5.4.1** Move 18 commands from `registry.rs` to `config/commands/*.md`
- [ ] **0.5.4.2** Update `CommandRegistry::with_builtin_commands()` to use loader
- [ ] **0.5.4.3** Add command discovery from `.rice/commands/`

---

### 0.5.5 Tools - MEDIUM (12+ with hardcoded descriptions)

**Current State**:
- Each tool in `ricecoder-tools/src/` has hardcoded `ToolDefinition` with name, description, parameters
- Tools: bash, grep, glob, list, read, edit, write, search, webfetch, lsp, patch, todo

**OpenCode Pattern**:
```typescript
// bash.ts
import DESCRIPTION from "./bash.txt"  // External file!
export const BashTool = Tool.define("bash", { description: DESCRIPTION, ... })
```

- `.txt` files alongside `.ts` files contain tool prompts
- Custom tools loaded from `.opencode/tool/*.ts`

**Tasks**:
- [ ] **0.5.5.1** Create `config/tools/*.txt` files for tool descriptions
- [ ] **0.5.5.2** Implement tool description loader (read .txt at startup)
- [ ] **0.5.5.3** Update tools to load description from external files
- [ ] **0.5.5.4** Keep parameter schemas in Rust (acceptable)

---

### 0.5.6 LSP Servers - MEDIUM (10 hardcoded)

**Current State**:
- `ricecoder-external-lsp/src/registry/defaults.rs`: 10 hardcoded LSP configs
- Servers: rust-analyzer, typescript-language-server, pylsp, gopls, jdtls, kotlin, dart, clangd, OmniSharp, solargraph, intelephense
- Each has: executable, args, extensions, timeouts, restart limits

**OpenCode Pattern**:
- LSP configs in `opencode.jsonc` under `lsp` key
- Supports per-language overrides

**Tasks**:
- [ ] **0.5.6.1** Create `config/lsp-servers.yaml` with all 10 server configs
- [ ] **0.5.6.2** Implement LSP config loader in `ricecoder-external-lsp`
- [ ] **0.5.6.3** Update `DefaultServerConfigs` to load from YAML
- [ ] **0.5.6.4** Keep hardcoded configs as fallback

---

### 0.5.7 Prompts - MEDIUM (9+ files with hardcoded prompts)

**Current State**:
- Prompts embedded in Rust code across multiple files
- Some external prompts exist in `config/prompts/` (good!)

**Good News**: Infrastructure exists!
- `PromptLoader` in `ricecoder-storage/src/loaders/prompts.rs` can load `.txt` files
- 39 external prompt files already exist in `config/prompts/`

**Tasks**:
- [ ] **0.5.7.1** Move remaining hardcoded prompts to `config/prompts/`
- [ ] **0.5.7.2** Update code_mode.rs, ask_mode.rs, vibe_mode.rs to use PromptLoader
- [ ] **0.5.7.3** Update session_manager.rs to use external prompt files

---

### 0.5.8 Keybinds - ✅ ALREADY DONE

**Current State**: Keybinds are already config-driven!
- `config/keybinds/defaults.json`: 64 keybinds defined
- `KeybindEngine` loads from JSON files
- Supports profiles, custom overrides, conflict detection

**No action needed** - this is the model for other categories.

---

### Implementation Priority Order

| Priority | Category | Effort | Blocking? |
|----------|----------|--------|-----------|
| **P0** | Themes | 3-4 days | Yes - visual parity |
| **P0** | Agents/Modes | 2-3 days | Yes - behavior parity |
| **P1** | Providers | 2-3 days | No - works, just inflexible |
| **P1** | Commands | 1-2 days | No - works, just inflexible |
| **P1** | Tools | 1-2 days | No - works, just inflexible |
| **P1** | LSP Servers | 1 day | No - works, just inflexible |
| **P2** | Prompts | 1 day | No - mostly done |

**Total Effort**: 11-16 days additional

---

### Config Directory Structure (Target)

```
~/.ricecoder/                    # Global config
├── config.yaml                  # Main config
├── themes/                      # Custom themes
│   └── my-theme.json
├── agents/                      # Custom agents
│   └── my-agent.md
├── commands/                    # Custom commands
│   └── my-command.md
└── prompts/                     # Custom prompts
    └── session/custom.txt

.rice/                           # Project config (like .opencode/)
├── config.yaml                  # Project overrides
├── agents/                      # Project agents
├── commands/                    # Project commands
└── themes/                      # Project themes

config/                          # Built-in defaults (in repo)
├── themes/                      # 36+ JSON theme files
│   ├── dracula.json
│   ├── nord.json
│   └── ...
├── agents/                      # 8+ agent markdown files
│   ├── frontend.md
│   ├── backend.md
│   └── ...
├── modes/                       # 3 mode markdown files
│   ├── code.md
│   ├── ask.md
│   └── vibe.md
├── commands/                    # 18+ command markdown files
├── tools/                       # Tool descriptions
│   ├── bash.txt
│   ├── read.txt
│   └── ...
├── lsp-servers.yaml             # LSP server configs
├── providers.yaml               # Provider/model configs
├── keybinds/                    # Already exists! ✅
│   └── defaults.json
└── prompts/                     # Already exists! ✅
    └── ...
```

---

### Success Criteria for Phase 0.5

- [ ] All 36+ themes load from JSON files, NOT Rust code
- [ ] All 8 agents load from markdown files, NOT Rust code
- [ ] All 3 modes load from markdown files, NOT Rust code
- [ ] All 18 commands load from config files, NOT Rust code
- [ ] Provider models can be overridden via config
- [ ] LSP server configs load from YAML
- [ ] Tool descriptions load from external files
- [ ] User can customize ANY of the above without recompiling
- [ ] Config discovery matches OpenCode pattern (global → project)

---

## Next Steps

1. **Review this plan** - Confirm priorities and timeline
2. **Start Phase 0** - Fix config first (everything depends on it)
3. **Port tools incrementally** - Start with `read_file` as template
4. **Test after each phase** - Don't accumulate broken code

---

*Created: 2025-12-26*
*Updated: 2025-12-27 (Added Phase 0.5 - Dynamic Config Parity)*
*Target: Alpha release*
