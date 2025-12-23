# RiceGrep MCP Issues - Executive Summary

**Date:** 2025-12-23  
**Status:** Investigation Complete  
**Priority:** Critical (Edit blocking), High (Watch integration), Medium (Formatting)

## Overview

Three issues have been identified in RiceGrep's MCP tool implementation that impact reliability, functionality, and user experience. All findings are based on direct codebase analysis comparing RiceGrep (`projects/ricecoder/crates/ricegrep`) with OpenCode (`projects/opencode`).

## Critical Issues

### 1. Edit Tool Hangs (Blocking I/O) ⚠️ CRITICAL

**Impact:** Tool can hang indefinitely, freezing entire MCP server  
**Root Cause:** Synchronous `std::fs` calls in async context  
**Location:** `src/bin/mcp/mod.rs:419-430`

```rust
fn apply_edit(input: &EditToolInput) -> Result<String> {
    let content = std::fs::read_to_string(&input.file_path)?;  // BLOCKS
    // ...
    std::fs::write(&input.file_path, &new_content)?;  // BLOCKS
}
```

**Fix:** Convert to `tokio::fs` with timeout wrappers

### 2. Watch Detects Changes But Doesn't Reindex 🔴 **CRITICAL**

**Impact:** Index becomes stale immediately after file changes - searches return outdated results  
**Root Cause:** Watch only prints file change events, never triggers reindexing  
**Location:** `src/bin/mcp/mod.rs:775-788` and `src/bin/ricegrep.rs:run_watch`

```rust
async fn run_watch(...) -> Result<()> {
    ensure_local_index_ready(&args.paths).await?;  // Index built ONCE
    // ... setup watch ...
    
    loop {
        match rx.recv_timeout(recv_timeout) {
            Ok(Ok(event)) => {
                println!("File changed: {:?}", event.paths);  // ONLY PRINTS!
                // NO REINDEXING HAPPENS HERE
            }
        }
    }
}
```

**Critical Problem:** Index never updates when files change - rendering watch completely ineffective

**Fix:** Trigger incremental index updates on file changes + add MCP notifications

### 3. Output Formatting Gap 📊 MEDIUM

**Impact:** Plain text output vs. OpenCode's rich, structured formatting  
**Comparison:**

| Feature | RiceGrep | OpenCode |
|---------|----------|----------|
| Format | `{:6}\t{}` | `{:05}\| {}` |
| Structure | None | `<file>` tags |
| Truncation | None | "File has more lines..." |
| Colors | None | ANSI codes |
| Binary check | None | Full heuristics |

**Fix:** Adopt OpenCode's format + add ANSI colors

## Implementation Roadmap

### Phase 1: Critical Fixes (IMMEDIATE)
- [ ] Convert edit to async (`tokio::fs`)
- [ ] Add timeout mechanism (30s default)
- [ ] Implement basic error recovery

### Phase 2: Watch Integration (NEXT SPRINT)
- [ ] Add MCP notification support
- [ ] Implement incremental index tracking
- [ ] Add watch status query tool

### Phase 3: Formatting (FOLLOW-UP)
- [ ] Adopt OpenCode line format
- [ ] Add `<file>` wrapper tags
- [ ] Implement binary file detection
- [ ] Add ANSI color support

### Phase 4: Enhancements (FUTURE)
- [ ] Syntax highlighting
- [ ] Diff output for edits
- [ ] Theme configuration

## Technical Details

### Dependencies Required

```toml
[dependencies]
# Already have tokio
similar = "2.4"        # For diff generation
syntect = "5.1"        # For syntax highlighting (optional)
```

### Files to Modify

1. `src/bin/mcp/mod.rs` - Edit and watch handlers
2. `src/bin/ricegrep.rs` - Read formatting and watch loop
3. `src/lib.rs` - Export new utilities

### Test Coverage Required

- [ ] Async edit timeout tests
- [ ] File lock handling
- [ ] Watch incremental update tests
- [ ] Binary file detection tests
- [ ] Format output tests

## Risk Assessment

| Issue | Risk Level | User Impact | Workaround Available |
|-------|-----------|-------------|---------------------|
| Edit hanging | **HIGH** | Complete freeze | None - requires restart |
| Watch not working | **MEDIUM** | No auto-updates | Manual reindex |
| Format inconsistency | **LOW** | Poor readability | Parse works, just ugly |

## Success Criteria

1. ✅ Edit operations complete within 30 seconds or timeout gracefully
2. ✅ Watch sends MCP notifications for file changes
3. ✅ Incremental index updates only affect changed files
4. ✅ Read output matches OpenCode format structure
5. ✅ Binary files detected and rejected gracefully
6. ✅ All existing tests pass
7. ✅ New tests achieve >80% coverage

## Related Documents

- **Full Investigation:** `investigation-findings.md` - Complete technical analysis
- **Code References:**
  - RiceGrep: `projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs`
  - OpenCode: `projects/opencode/packages/opencode/src/tool/read.ts`
  - OpenCode: `projects/opencode/packages/opencode/src/tool/edit.ts`

## Next Actions

1. Create detailed specification for each fix
2. Prioritize edit async conversion (critical path)
3. Design watch notification architecture
4. Prototype format improvements
5. Review with team for approval
