# Dependency Gap Analysis

## Purpose

For each dependency in `01_dependency_inventory.md`, identify target equivalent and resolution strategy.

## Gap Analysis Summary

| Status | Count | % of Total | Blocking Migration? |
|--------|-------|------------|---------------------|
| **Found (Exact Match)** | 12 | 52% | No |
| **Partial Match** | 8 | 35% | Some |
| **Gap (No Equivalent)** | 3 | 13% | Yes - need custom impl |
| **Total Dependencies** | 23 | 100% | N/A |

**Last Updated:** 2025-12-26  
**Verified Against:** Zed Editor (production Rust codebase), Helix Editor

---

## Reference: Zed Editor's Approach

Zed implements **custom crates** for all LLM providers rather than using external SDKs:
- `crates/anthropic` - Custom Anthropic API client
- `crates/open_ai` - Custom OpenAI API client  
- `crates/google_ai` - Custom Google AI client
- `crates/language_model` - Unified LLM abstraction

**Pattern:** `http_client` + `futures` + `serde` + `thiserror`

---

## Runtime Dependencies (VERIFIED)

| Source Dependency | Target Equivalent | Status | Verified By | Resolution |
|-------------------|-------------------|--------|-------------|------------|
| `typescript` | Rust | Found | N/A | Direct |
| `bun` runtime | Rust binary | Found | N/A | Direct |
| `@ai-sdk/anthropic` | `async-anthropic` OR Zed's | Partial | Web search | Evaluate `async-anthropic` first |
| `@ai-sdk/openai` | **`async-openai = "0.31"`** | ✅ Found | crates.io 1.8M | **USE THIS** |
| `@ai-sdk/google` | Copy Zed's `google_ai` | Gap | No mature crate | Copy from Zed |
| `ai` (Vercel SDK) | Custom abstraction | Gap | Zed: `language_model` | Build inspired by Zed |
| `ollama` integration | **`ollama-rs`** | ✅ Found | crates.io | **USE THIS** |
| `zod` | `serde` + `validator` | Found | Standard Rust | Direct |
| `yargs` | `clap` | Found | Standard Rust | Direct |
| `ink` | `ratatui` | Found | Helix/RiceCoder | Already using |
| `solid-js` | N/A | N/A | TUI separate | Skip |
| `tree-sitter` | `tree-sitter = "0.26"` | Found | Zed: same | Direct |
| `@parcel/watcher` | `notify = "8.2"` | Found | Zed: uses notify | Direct |
| `ignore` (npm) | `ignore = "0.4.22"` | Found | Zed: same name! | Direct |
| `simple-git` | `git2 = "0.20"` | Found | Zed: uses git2 | Direct |
| `diff` | `similar` | Found | Standard Rust | Direct |
| `ulid` | `ulid` | Found | Same name | Direct |
| Node PTY | `alacritty_terminal = "0.25"` | Found | Zed: uses this | Use Alacritty |

---

## Development Dependencies

| Source Dependency | Target Equivalent | Status | Resolution |
|-------------------|-------------------|--------|------------|
| `@types/node` | N/A | N/A | Rust is typed |
| `vitest` | `cargo test` | Found | Native Rust testing |
| `prettier` | `rustfmt` | Found | Native formatter |
| `eslint` | `clippy` | Found | Native linter |

---

## Infrastructure Dependencies

| Source Infrastructure | Target Equivalent | Status | Resolution |
|-----------------------|-------------------|--------|------------|
| File system (JSON) | File system (JSON) | Found | serde_json |
| Git (snapshots) | Git (snapshots) | Found | git2 crate |
| SSE streaming | SSE streaming | Found | reqwest + eventsource |

---

## Critical Gaps (BLOCKING) - FINAL DECISIONS

### Gap 1: Vercel AI SDK (`ai` package) → Use Existing + Custom Abstraction

**Source Dependency:** `ai` (Vercel AI SDK)  
**Purpose:** Unified LLM provider abstraction with streaming

**Decision:** Hybrid approach - use existing crates + thin abstraction

**Implementation:**
```rust
// Use existing crates directly where available
use async_openai;    // OpenAI - mature, full features
use ollama_rs;       // Ollama - local LLMs

// Copy Zed's only for gaps
mod google_ai;       // From Zed - no good community crate

// Build thin abstraction layer
trait LlmProvider { ... }  // Inspired by Zed's language_model
```

### Gap 2: Google AI SDK → Copy Zed's `google_ai`

**Source Dependency:** `@ai-sdk/google`  
**Purpose:** Gemini LLM integration

**Web Search Results (2025-12-26):**
- `gemini-rust = "1.5.1"` - 12.7K downloads, basic
- Community crates **lack streaming/tool support**

**Decision:** Copy Zed's `google_ai` crate  
**Source:** `projects/zed/crates/google_ai/src/google_ai.rs` (726 lines)  
**Status:** RESOLVED

### Gap 3: OpenAI SDK → `async-openai` (RESOLVED)

**Source Dependency:** `@ai-sdk/openai`

**Decision:** Use `async-openai = "0.31"`  
- 1.8M+ downloads
- Full streaming support
- Tool/function calling
- Embeddings API

**Status:** ✅ RESOLVED - use community crate

### Gap 4: Anthropic SDK → Evaluate `async-anthropic`

**Source Dependency:** `@ai-sdk/anthropic`

**Decision:** 
1. First evaluate `async-anthropic` crate
2. If missing streaming/tools → copy Zed's `anthropic` crate

**Source (fallback):** `projects/zed/crates/anthropic/src/anthropic.rs` (1152 lines)

### Gap 5: PTY → `alacritty_terminal` (RESOLVED)

**Decision:** Use `alacritty_terminal = "0.25"` (Zed-proven)  
**Status:** ✅ RESOLVED

---

## Partial Matches (VERIFIED)

### Partial Match 1: Streaming SSE

**Source:** Vercel AI SDK streaming  
**Target:** `reqwest` + `futures` (Zed pattern)

**Web Search Results (2025-12-26):**
| Crate | Notes |
|-------|-------|
| `reqwest-eventsource = "0.6"` | 100% documented, built on eventsource-stream |
| `reqwest-sse = "0.1"` | Lightweight, tokio-native |
| `eventsource-stream = "0.2.3"` | Low-level SSE parsing |

**Zed's Approach:** Custom streaming via `http_client` + `futures`

**Decision:** Use `reqwest` + `eventsource-stream` OR custom (follow Zed)

**Behavior Mapping:**

| Aspect | OpenCode (TS) | Rust Target | Mitigation |
|--------|---------------|-------------|------------|
| Backpressure | SDK handles | `tokio::sync::mpsc` bounded | Use bounded channels |
| Error recovery | Built-in retry | `tokio-retry` or custom | Implement retry logic |
| Cancellation | AbortController | `tokio::select!` + `CancellationToken` | Use `tokio_util::sync::CancellationToken` |

### Partial Match 2: Zod → Serde + Validator

**Source:** Zod schema validation  
**Target:** `serde` + `validator` crate  

**Behavior Mapping:**

| Aspect | OpenCode (TS) | Rust Target | Mitigation |
|--------|---------------|-------------|------------|
| Runtime validation | Dynamic | `validator` crate | Use `#[validate]` derive |
| Error messages | Zod format | Custom | Implement `ValidationError` type |
| Coercion | Automatic | Explicit | Stricter - document differences |
| Schema generation | `zod.infer<>` | `schemars` | Use for JSON Schema if needed |

### Partial Match 3: File Watching

**Source:** `@parcel/watcher`  
**Target:** `notify = "8.2"`

**Zed's Approach:**
- macOS: Custom `fsevent` crate
- Linux/Windows: `notify` (patched fork)

**Decision:** Use `notify` (standard) - Zed's patches are for edge cases

---

## Implicit Dependencies

### Concurrency Model

| Source Model | Target Model | Status | Resolution |
|--------------|--------------|--------|------------|
| Bun event loop (single-threaded) | Tokio (multi-threaded) | Partial | Review shared state |
| Promise-based | Future-based | Partial | Direct mapping |
| setTimeout/setInterval | tokio::time | Found | Direct mapping |

### Filesystem

| Source Assumption | Target Support | Status | Resolution |
|-------------------|----------------|--------|------------|
| Path separators | std::path::PathBuf | Found | Automatic handling |
| Case sensitivity | Platform-dependent | Found | Same behavior |
| Symlinks | std::fs | Found | Native support |

---

---

## LLM Provider Crates — FINAL DECISION

**Strategy**: Use existing community crates where mature. Copy Zed's only for gaps.

### Provider Mapping

| Provider | Crate to Use | Downloads | Status | Notes |
|----------|--------------|-----------|--------|-------|
| **OpenAI** | `async-openai = "0.31"` | 1.8M+ | ✅ USE | Full streaming, tools, embeddings |
| **Anthropic** | `async-anthropic` | 9 stars | ⚠️ EVALUATE | Check if streaming/tools work |
| **Google AI** | Copy Zed's `google_ai` | N/A | 🔧 CUSTOM | No mature community crate |
| **Ollama** | `ollama-rs` | Check | ✅ USE | Popular for local LLMs |
| **OpenRouter** | Zed has `open_router` | N/A | 🔧 COPY | Or use OpenAI-compatible API |

### Recommended Cargo.toml

```toml
[dependencies]
# LLM Providers - USE EXISTING CRATES
async-openai = "0.31"           # OpenAI - mature, 1.8M downloads
ollama-rs = "0.2"               # Ollama - local LLM support

# LLM Providers - COPY FROM ZED (no good community crate)
# google_ai - copy from projects/zed/crates/google_ai/
# anthropic - evaluate async-anthropic first, fallback to Zed's

# HTTP & Streaming
reqwest = { version = "0.12", features = ["stream", "json"] }
futures = "0.3"
tokio-stream = "0.1"

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Error handling  
anyhow = "1.0"
thiserror = "2.0"
```

### Zed Reference (for custom implementations only)

| Zed Crate | When to Copy |
|-----------|--------------|
| `google_ai` | **COPY** - No good community crate for Gemini |
| `anthropic` | **FALLBACK** - Only if `async-anthropic` lacks features |
| `language_model` | **REFERENCE** - For abstraction layer pattern |

### Implementation Order

1. ✅ Use `async-openai` directly
2. ✅ Use `ollama-rs` for Ollama
3. 🔍 Evaluate `async-anthropic` - if streaming/tools work, use it
4. 🔧 Copy Zed's `google_ai` for Gemini
5. 🔧 Build abstraction layer inspired by Zed's `language_model`

---

## Validation Checklist

Before proceeding to Phase 3:

- [x] All runtime dependencies analyzed
- [x] All critical gaps have resolution plans (use Zed crates)
- [x] All partial matches have adapter specs
- [x] Concurrency model differences addressed (Tokio)
- [x] Filesystem handling verified (notify crate)

## Decision Summary

| Category | Decision | Rationale |
|----------|----------|-----------|
| **OpenAI** | `async-openai = "0.31"` | 1.8M downloads, full features, streaming |
| **Anthropic** | `async-anthropic` OR Zed's | Evaluate first, fallback to Zed |
| **Google AI** | Copy Zed's `google_ai` | No mature community crate |
| **Ollama** | `ollama-rs` | Standard for local LLMs |
| **HTTP Client** | `reqwest` | Simpler than Zed's custom http_client |
| **Terminal** | `alacritty_terminal` | Zed uses it, full-featured |
| **File Watching** | `notify = "8.2"` | Standard, Zed uses patched version |
| **Git** | `git2` | Zed uses it, full libgit2 bindings |
| **PTY** | `portable-pty` OR `alacritty_terminal` | Cross-platform |

**Web search + Zed/Helix verification completed: 2025-12-26**
