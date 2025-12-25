# Task 6: Grep Tool - Faithful Translation

**Status:** ✅ FIXED - All Gaps Resolved (Pending Test Verification)
**Priority:** HIGH  
**Source:** `projects/opencode/packages/opencode/src/tool/grep.ts`  
**Target:** `projects/ricecoder/crates/ricegrep/src/bin/mcp/`
**Fixed:** 2025-12-25

---

## OpenCode Features (Complete Reference)

### Parameters
| Parameter | Type | Required | Default | Notes |
|-----------|------|----------|---------|-------|
| `pattern` | string | ✅ | - | Regex pattern for ripgrep |
| `path` | string | ❌ | `Instance.directory` | Search root directory |
| `include` | string | ❌ | - | File glob filter (`--glob`) |

### Ripgrep Invocation
- Binary: `Ripgrep.filepath()`
- Args: `-nH`, `--field-match-separator=|`, `--regexp <pattern>`, optional `--glob <include>`, `<searchPath>`
- Output format: `<filePath>|<lineNum>|<lineText>` (splits on first two `|`)

### Exit Code Handling
| Code | Behavior |
|------|----------|
| `0` | Success with matches |
| `1` | No matches → `{ output: "No files found", matches: 0 }` |
| Other | Throws `"ripgrep failed: <stderr>"` |

### mtime Sorting
- Stats each `filePath` via `Bun.file(filePath).stat()`
- Sorts matches by `mtime` **descending** (newest first)

### Match Limit
- **Hard limit**: 100 matches total
- If exceeded: `truncated = true`, appends `"(Results are truncated...)"`

### Line Truncation
- `MAX_LINE_LENGTH = 2000` chars
- Truncates and appends `...`

### Output Format
```
Found N matches

<path>:
  Line <n>: <text>
  Line <m>: <text>

<path2>:
  Line <x>: <text>

(Results are truncated...)
```

### No Matches Output
```
No files found
```

---

## RiceCoder Current State

### What Exists ✅
- MCP tool: `rice_grep` (different name)
- Parameters: `pattern`, `include`, `path`, `max_results`
- Server mode with local fallback
- Structured `SearchResponse` with scores, metadata, timings
- ignore-aware walking (`ignore::WalkBuilder`)
- Regex fallback to literal match

### What's Missing ❌
- Tool name mismatch: `rice_grep` vs OpenCode's `grep`
- `include` conflated with `path` (`include.or(path)`)
- No mtime sorting
- No 100 match cap (optional `max_results` with no default)
- No 2000-char line truncation
- Output format completely different (no grouping, no header)
- No "No files found" message

---

## Implementation Gaps (8 Subtasks)

### 🟠 HIGH (Feature Parity)

#### GAP-1: OpenCode-compatible tool name/alias ✅ ANALYZED
- **Add**: `grep` tool matching OpenCode schema exactly
- **Keep**: `rice_grep` as RiceCoder-native (ADD NOT SUBTRACT)
- **Current**: Tool registered as `rice_grep` in `src/bin/mcp/mod.rs:136`
- **Fix**: Add second tool `grep` alongside `rice_grep`
- **Files**: `src/bin/mcp/mod.rs`, `src/bin/mcp/types.rs`

#### GAP-2: Fix `include` vs `path` semantics ✅ ANALYZED
- **OpenCode**: `path` = search root, `include` = file glob filter
- **RiceCoder**: Conflates via `include.or(path)` at line 143
- **Current code**: `let file_path_pattern = input.include.clone().or(input.path.clone());`
- **Fix**: Use `path` as search root, `include` as glob filter only
- **Files**: `src/bin/mcp/mod.rs:139-168`

#### GAP-3: Add mtime sorting ✅ ANALYZED
- **Implement**: Stat each file, sort by mtime descending
- **OpenCode**: Sorts ALL matches before limiting (lines 77, 69-74 in grep.ts)
- **Current**: No sorting in `src/bin/mcp/search/mod.rs:collect_local_matches`
- **Fix**: Add mtime field to results, sort by mtime descending before limiting
- **Files**: `src/bin/mcp/search/mod.rs:56-92`, `ricegrep::api::models::SearchResult`

#### GAP-4: Add 100 match cap + truncation flag ✅ ANALYZED
- **Default**: 100 matches maximum
- **Flag**: `truncated = true` when exceeded
- **Message**: `"(Results are truncated. Consider using a more specific path or pattern.)"`
- **OpenCode**: Lines 79-81, 107-109 in grep.ts
- **Current**: Optional `max_results` with no default
- **Fix**: Default limit to 100, add truncation flag to output
- **Files**: `src/bin/mcp/types.rs:GrepToolInput`, `src/bin/mcp/mod.rs:grep()`

#### GAP-5: Add 2000-char line truncation ✅ ANALYZED
- **Truncate**: Lines > 2000 chars
- **Append**: `...` to truncated lines
- **OpenCode**: Line 8 `MAX_LINE_LENGTH = 2000`, lines 102-103
- **Current**: No line truncation in search results
- **Fix**: Truncate line text in output formatting
- **Files**: `src/bin/mcp/response.rs:format_search_lines()`

#### GAP-6: Match OpenCode output format ✅ ANALYZED
- **Header**: `"Found N matches"`
- **Grouping**: By file path with `<path>:` header
- **Lines**: `"  Line <n>: <text>"`
- **No matches**: `"No files found"`
- **OpenCode**: Lines 41-44, 59, 84-105 in grep.ts
- **Current**: Different format in `src/bin/mcp/response.rs`
- **Fix**: Rewrite output formatter to match OpenCode exactly
- **Files**: `src/bin/mcp/response.rs:format_search_lines()`

#### GAP-7: Exit code behavior analog ✅ ANALYZED
- **No matches**: Return "No files found" as success
- **Error**: Propagate ripgrep errors
- **OpenCode**: Lines 40-46, 48-49 in grep.ts
- **Current**: Server/local fallback, but no special "No files found" handling
- **Fix**: Check if results empty, return "No files found" output
- **Files**: `src/bin/mcp/mod.rs:grep()`, `src/bin/mcp/response.rs`

### 🟢 LOW (Optional Enhancement)

#### GAP-8: Timeout/output limits (from oh-my-opencode) ⚠️ DEFERRED
- **Optional**: 60s timeout, 10MB output cap
- **Note**: Not in OpenCode source but in external ecosystem
- **Recommendation**: Add as configurable, not default
- **Defer**: Phase 2 enhancement after core parity achieved

---

## RiceCoder Features to KEEP

| Feature | Notes |
|---------|-------|
| `max_results` parameter | More flexible than fixed 100 |
| Structured `SearchResponse` | Scores, metadata, timings, request_id |
| Server mode + local fallback | Advanced architecture |
| ignore-aware walking | Uses `ignore::WalkBuilder` |
| Regex/literal fallback | Graceful degradation |

---

## Implementation Strategy

**Option A**: Add OpenCode-compatible `grep` tool alongside `rice_grep`
- Pros: Clean separation, exact parity
- Cons: Two tools for same purpose

**Option B**: Enhance `rice_grep` with OpenCode compatibility mode
- Pros: Single tool, unified
- Cons: Complex branching logic

**Recommendation**: Option A - Add separate `grep` tool for faithful OpenCode translation, keep `rice_grep` as-is (ADD NOT SUBTRACT)

---

## Implementation Order

```
1. GAP-1  → Add OpenCode-compatible grep tool
2. GAP-2  → Fix include vs path semantics
3. GAP-3  → Add mtime sorting
4. GAP-4  → Add 100 match cap
5. GAP-5  → Add 2000-char line truncation
6. GAP-6  → Match output format exactly
7. GAP-7  → Exit code behavior
8. GAP-8  → Optional timeout/limits
```

---

## Files to Create/Modify

| File | Changes |
|------|---------|
| `ricegrep/src/bin/mcp/tools/grep.rs` | NEW - OpenCode-compatible grep |
| `ricegrep/src/bin/mcp/types.rs` | Add `GrepInput` struct |
| `ricegrep/src/bin/mcp/mod.rs` | Register grep tool |

---

## Test Cases Required

- [ ] Basic pattern search
- [ ] path parameter sets search root
- [ ] include parameter filters files (glob)
- [ ] Results sorted by mtime desc
- [ ] 100 match limit enforced
- [ ] Truncation message when >100
- [ ] Lines >2000 chars truncated with `...`
- [ ] Output format: header + grouped + line numbers
- [ ] No matches returns "No files found"
- [ ] ripgrep error propagates
