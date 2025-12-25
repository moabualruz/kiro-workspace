---
inclusion: always
---

# RiceCoder: Refactoring & Dependency Reuse Policy

**Category:** RiceCoder / Quality / Refactoring  
**Version:** 1.0  
**Date:** 2025-12-25  
**Authority:** AGENTS.md, ricecoder-steering.md, refactoring-dependency-reuse-steering.md  
**Learning Reference:** [learning/best-practices/refactoring/dependency-reuse-policy.md](../../../learning/best-practices/refactoring/dependency-reuse-policy.md)

---

## Executive Summary

**Core Principle**: When working on ricecoder, always operate in **refactor-first mode**. Treat the entire codebase as eligible for continuous refactoring. Strongly prefer well-maintained crates.io dependencies over custom implementations.

---

## RiceCoder-Specific Rules

### Rule 1: Refactor-First Mode (ALWAYS)

When modifying, extending, reviewing, or debugging ANY part of ricecoder:

1. **Systematically evaluate surrounding implementation** for improvement opportunities
2. **Check if custom code can be replaced** with existing crates.io crates
3. **Research if better crates exist** since original implementation

```rust
// NOT just new code — ALL existing ricecoder code is refactoring-eligible
```

### Rule 2: Dependency Preference Hierarchy

```
1. crates.io well-maintained crates  ← PREFER
2. Existing ricecoder shared crates (ricecoder-common, ricecoder-domain)
3. Custom implementation in feature crate  ← LAST RESORT
```

### Rule 3: Crate Selection Criteria

**Must-Have for RiceCoder:**

| Criterion | Check |
|-----------|-------|
| **Active maintenance** | Last commit < 6 months |
| **Rust edition compatibility** | 2021 or later |
| **async-runtime compatible** | tokio-based preferred |
| **No conflicting dependencies** | Check Cargo.lock impact |
| **Permissive license** | MIT, Apache-2.0, BSD |

**Preferred Ecosystem Crates:**

| Domain | Preferred Crates |
|--------|------------------|
| Async | tokio, futures |
| Serialization | serde, serde_json |
| HTTP | reqwest, hyper |
| CLI | clap |
| TUI | ratatui, crossterm |
| Logging | tracing, tracing-subscriber |
| Error handling | thiserror, anyhow |
| Config | config, serde_yaml, toml |
| Testing | proptest, criterion |

### Rule 4: Internal Code Has No Preservation Priority

If a suitable crate exists, refactor ricecoder to use it even if this requires:

- ✅ Deleting existing internal code
- ✅ Replacing custom implementations
- ✅ Reorganizing modules or APIs
- ✅ Updating type definitions across crates
- ✅ Modifying Cargo.toml dependencies

**Internal code may be removed freely** as long as:
- No features are lost
- Behavior remains correct or improves
- `cargo check --workspace` passes
- `cargo test --workspace` passes

### Rule 5: Custom Code Only After Research

Writing new custom code is acceptable only after determining:

1. No appropriate crate exists on crates.io
2. Existing crates are incompatible with ricecoder's:
   - Rust edition (2021)
   - Async runtime (tokio)
   - Target platforms (cross-platform)
3. Existing crates are unmaintained (no commits > 1 year)
4. Crate introduces unacceptable trade-offs

**Document the decision:**

```rust
// Custom implementation: [functionality]
// Reason: No suitable crate found
// Searched: crates.io, lib.rs
// Terms: [search terms]
// Candidates evaluated: [list]
// Why not: [specific reasons per candidate]
```

---

## Quality Bar for Refactoring

All refactoring MUST:

| Requirement | Verification |
|-------------|--------------|
| Preserve functionality | All tests pass |
| Maintain API compatibility | No breaking public API changes (or documented) |
| Pass workspace checks | `cargo check --workspace` |
| Pass clippy | `cargo clippy --workspace` |
| Reduce complexity | Fewer lines of custom code |
| Improve maintainability | External team maintains dependency |

---

## Research Workflow for RiceCoder

### Step 1: Identify Functionality

```
What problem does this code solve?
Is this a common problem with existing solutions?
What are the exact requirements?
```

### Step 2: Search crates.io

```bash
# Primary search
cargo search [terms]

# Also check
https://crates.io/search?q=[terms]
https://lib.rs/search?q=[terms]
```

### Step 3: Evaluate Candidates

For each candidate crate:

1. Check last commit date
2. Check download statistics
3. Review open issues (especially security)
4. Check Rust edition compatibility
5. Check tokio compatibility
6. Review API design
7. Estimate integration effort

### Step 4: Verify Compatibility

```bash
# Add to Cargo.toml temporarily
cargo check --workspace

# Check for dependency conflicts
cargo tree -d
```

---

## Common Refactoring Opportunities in RiceCoder

### High-Value Targets

| Area | Custom Code | Potential Replacement |
|------|-------------|----------------------|
| JSON Schema validation | Custom validators | `jsonschema`, `valico` |
| String similarity | Custom algorithms | `strsim`, `fuzzy-matcher` |
| File watching | Custom impl | `notify` |
| Path manipulation | Custom utils | `pathdiff`, `walkdir` |
| Date/time formatting | Custom | `chrono`, `time` |
| UUID generation | Custom | `uuid` |
| Base64 encoding | Custom | `base64` |
| Glob patterns | Custom | `glob`, `globset` |
| Markdown parsing | Custom | `pulldown-cmark` |
| YAML parsing | Custom | `serde_yaml` |
| TOML parsing | Custom | `toml` |
| Argument parsing | Custom | `clap` |
| HTTP client | Custom | `reqwest` |
| Process management | Custom | `tokio::process` |
| Signal handling | Custom | `signal-hook`, `ctrlc` |

### TUI-Specific

| Area | Custom Code | Potential Replacement |
|------|-------------|----------------------|
| Text area | Custom widget | `ratatui-textarea` |
| Tree view | Custom widget | `tui-tree-widget` |
| Scrollable views | Custom | `tui-scrollview` |
| Popups | Custom | `tui-popup` |
| Logging widget | Custom | `tui-logger` |

---

## Verification Checklist

Before completing any ricecoder task:

- [ ] Searched crates.io for relevant functionality
- [ ] No suitable crates available (if using custom code)
- [ ] Decision documented if going custom
- [ ] Surrounding code evaluated for refactoring
- [ ] `cargo check --workspace` passes
- [ ] `cargo clippy --workspace` passes  
- [ ] `cargo test --workspace` passes (if applicable)

---

## Anti-Patterns (BLOCKING)

### NIH (Not Invented Here)

```rust
// BAD: Custom JSON schema validator
fn validate_schema(value: &Value, schema: &Schema) -> Result<()> { ... }

// GOOD: Use jsonschema crate
use jsonschema::JSONSchema;
let compiled = JSONSchema::compile(&schema)?;
compiled.validate(&value)?;
```

### Reinventing Standard Library

```rust
// BAD: Custom path utilities
fn join_paths(a: &str, b: &str) -> String { ... }

// GOOD: Use std::path or pathdiff
use std::path::Path;
Path::new(a).join(b)
```

### Not Checking Ecosystem First

```rust
// BAD: Custom fuzzy search implementation
fn fuzzy_match(needle: &str, haystack: &str) -> bool { ... }

// GOOD: Use strsim or fuzzy-matcher
use strsim::jaro_winkler;
jaro_winkler(needle, haystack) > 0.8
```

---

## Integration with Other Steering

- **rust-code-quality.md** - Apply after refactoring
- **branding-code-standards.md** - Ensure no OpenCode branding in refactored code
- **faithful-translation-steering.md** - When migrating, prefer crates over custom
