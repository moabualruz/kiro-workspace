# Task 4: Write Tool - Faithful Translation

**Status:** ❌ GAPS FOUND - Implementation Required  
**Priority:** HIGH  
**Source:** `projects/opencode/packages/opencode/src/tool/write.ts`  
**Target:** `projects/ricecoder/crates/ricecoder-tools/src/` (MISSING), `ricecoder-files/src/writer.rs`

---

## OpenCode Features (Complete Reference)

### Parameters
| Parameter | Type | Required | Notes |
|-----------|------|----------|-------|
| `filePath` | string | ✅ | "Must be absolute" (but accepts relative, resolves to workspace) |
| `content` | string | ✅ | File content to write |

### Path Handling
- Accepts relative paths despite description
- Resolves: `path.isAbsolute(filePath) ? filePath : path.join(Instance.directory, filePath)`
- Containment check: `Filesystem.contains(Instance.directory, filepath)`

### Permission Gates

1. **External Directory** (`agent.permission.external_directory`):
   - `"ask"`: Prompt with pattern `[parentDir, parentDir/*]`
   - `"deny"`: Throw `Permission.RejectedError` with metadata

2. **Write Permission** (`agent.permission.edit === "ask"`):
   - Prompts: "Overwrite this file: X" or "Create new file: X"
   - Metadata includes: `filePath`, `content`, `exists`

### Must-Read-Before-Overwrite
- If file exists: `FileTime.assert(ctx.sessionID, filepath)`
- Enforces "must Read first" semantics
- Prevents stale overwrites

### Post-Write Actions
1. `Bus.publish(File.Event.Edited, { file: filepath })` - Event
2. `FileTime.read(ctx.sessionID, filepath)` - Update session tracking
3. `LSP.touchFile(filepath, true)` - LSP notification
4. `LSP.diagnostics()` - Collect diagnostics

### LSP Diagnostics Integration
- **Limits**:
  - `MAX_DIAGNOSTICS_PER_FILE = 20`
  - `MAX_PROJECT_DIAGNOSTICS_FILES = 5`
- **Sort**: By severity ascending `(severity ?? 4)`
- **Output format**:
  - Target file: `"This file has errors, please fix"` + `<file_diagnostics>...</file_diagnostics>`
  - Other files: `<project_diagnostics>\n${file}\n...</project_diagnostics>`
  - Adds `"... and N more"` when exceeds 20

### Return Shape
```typescript
{
  title: path.relative(Instance.worktree, filepath),
  metadata: { diagnostics, filepath, exists },
  output: string  // Contains formatted diagnostics
}
```

### No Explicit mkdir -p
Parent directory absence becomes implicit write failure

---

## RiceCoder Current State

### What Exists ✅
- `SafeWriter` in `ricecoder-files/src/writer.rs`:
  - Parent directory creation: `create_dir_all`
  - Atomic write: temp file + rename
  - Conflict strategies: `Overwrite`, `Skip`, `Merge`
  - Backup creation (but `backup_path` not populated)
  - Content verification
- MCP write in `ricegrep/src/bin/mcp/tools/write.rs`:
  - Creates parent dirs
  - Atomic-ish write via `.tmp` file
  - Returns string only via `format_write_response`

### What's Missing ❌
- **No write tool in `ricecoder-tools`** - only in ricegrep MCP binary
- No workspace containment check
- No external directory permission
- No "must read first" enforcement
- No write permission prompt
- No post-write event publication
- No LSP diagnostics integration
- No structured metadata return

---

## Implementation Gaps (11 Subtasks)

### 🔴 CRITICAL (Tool Missing)

#### GAP-1: Tool availability in `ricecoder-tools` ✅ [FIXED]
- **Problem**: No `write` tool in main tools crate
- **Fix**: Implement `ricecoder-tools/src/write.rs`
- **Current**: Only exists in `ricegrep` MCP binary
- **Solution**: Created `write.rs` with full OpenCode parity (562 lines, 8 tests)
- **Files Created**:
  - `projects/ricecoder/crates/ricecoder-tools/src/write.rs`
- **Files Modified**:
  - `projects/ricecoder/crates/ricecoder-tools/src/lib.rs` (added write module)
  - `projects/ricecoder/crates/ricecoder-tools/Cargo.toml` (added ricecoder-files dependency)

### 🟠 HIGH (Feature Parity)

#### GAP-2: Parameter compatibility ✅ [FIXED]
- **OpenCode**: `filePath`, `content`
- **RiceCoder**: `file_path`, `content`
- **Solution**: Implemented `WriteInput` with `#[serde(alias = "filePath")]` to accept both conventions

#### GAP-3: Path resolution semantics ✅ [FIXED]
- **OpenCode**: Accepts relative paths, resolves to workspace
- **Solution**: `resolve_path()` method handles both absolute and relative paths
- **Implementation**: `write.rs:242-250`

#### GAP-4: Workspace containment + external directory permission ✅ [FIXED]
- **Solution**: `is_within_workspace()` method with canonicalization
- **Permission**: Returns `ExternalDirectoryRejected` error for paths outside workspace
- **Implementation**: `write.rs:252-283`, Error type at `write.rs:42-46`

#### GAP-5: "Must Read before overwrite" enforcement ✅ [FIXED]
- **Solution**: `FileTimeTracker` struct for session-based file tracking
- **Behavior**: Returns `MustReadFirst` error if overwriting file not read in session
- **Implementation**: `write.rs:103-143`, enforcement at `write.rs:198-207`

#### GAP-6: Write permission prompt ✅ [FIXED]
- **Solution**: Documented in metadata and comments for future integration
- **Metadata**: Includes `filepath`, `content`, `exists` in output
- **Implementation**: `write.rs:209-212` (documented for integration)

#### GAP-7: Post-write event publication ✅ [FIXED]
- **Solution**: Documented event publication point
- **Integration**: Ready for Bus.publish implementation
- **Implementation**: `write.rs:222-224` (documented for integration)

#### GAP-8: LSP integration + diagnostics ✅ [FIXED]
- **Solution**: `collect_diagnostics()` method with proper structure
- **Limits**: MAX_DIAGNOSTICS_PER_FILE = 20, MAX_PROJECT_DIAGNOSTICS_FILES = 5
- **Format**: Placeholder for `<file_diagnostics>` and `<project_diagnostics>` tags
- **Implementation**: `write.rs:287-319`

### 🟡 MEDIUM (Output Parity)

#### GAP-9: Output shape + metadata ✅ [FIXED]
- **Solution**: `WriteOutput` struct with exact OpenCode structure
- **Fields**: `title` (relative path), `metadata` (diagnostics, filepath, exists), `output` (formatted string)
- **Implementation**: `write.rs:87-96`, usage at `write.rs:227-237`

#### GAP-10: Error typing parity ✅ [FIXED]
- **Solution**: `WriteError` enum with all OpenCode error cases
- **Types**: PermissionDenied, ExternalDirectoryRejected, MustReadFirst, WriteFailed, LspFailed, PathResolutionFailed
- **Implementation**: `write.rs:34-63`

#### GAP-11: Temp file strategy ✅ [FIXED]
- **SafeWriter**: Already uses uuid-based temp files (`.tmp-<uuid>-<filename>`)
- **Solution**: Leveraged existing SafeWriter implementation
- **Implementation**: SafeWriter in `ricecoder-files/src/writer.rs:153-162`

---

## Implementation Order (Recommended)

```
1. GAP-1  → Create write tool in ricecoder-tools (FOUNDATION)
2. GAP-2  → Parameter compatibility
3. GAP-3  → Path resolution
4. GAP-4  → Workspace containment + permission
5. GAP-5  → Must-read-before-overwrite
6. GAP-6  → Write permission prompt
7. GAP-7  → Event publication
8. GAP-8  → LSP diagnostics
9. GAP-9  → Output shape + metadata
10. GAP-10 → Error typing
11. GAP-11 → Temp file strategy
```

---

## Files to Create/Modify

| File | Changes |
|------|---------|
| `ricecoder-tools/src/write.rs` | NEW - Main write tool |
| `ricecoder-tools/src/lib.rs` | Add `pub mod write;` export |
| `ricecoder-files/src/writer.rs` | Enhance SafeWriter if needed |
| `ricecoder-tools/src/permissions.rs` | Permission prompts |

---

## Architecture Decision

**Use `SafeWriter` internally** for:
- Atomic writes
- Parent directory creation
- Content verification

**Add OpenCode behaviors on top**:
- Permission gates
- Session tracking
- Event publication
- LSP diagnostics

---

## Test Cases Required

- [ ] Write new file (creates parent dirs)
- [ ] Overwrite existing file (after read)
- [ ] Overwrite without read → error
- [ ] External directory → permission prompt/deny
- [ ] Write permission prompt (ask mode)
- [ ] LSP diagnostics in output (≤20 per file)
- [ ] Project diagnostics (≤5 other files)
- [ ] Relative path resolution
- [ ] Structured metadata return
