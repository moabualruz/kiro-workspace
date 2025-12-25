# Task 8: Ls Tool - Faithful Translation Audit

## Source Analysis

### OpenCode Implementation
- **File**: `projects/opencode/packages/opencode/src/tool/ls.ts`
- **Lines**: 8-109

**Key Features:**
1. Built-in ignore patterns (`IGNORE_PATTERNS`): `node_modules/`, `__pycache__/`, `.git/`, `dist/`, `build/`, `target/`, `.idea/`, `.vscode/`, `.venv/`, etc. (L8-L33)
2. Hard cap `LIMIT = 100` enumerated files (L35, L49-L51)
3. Parameters:
   - `path?: string` - absolute path
   - `ignore?: string[]` - additional ignore globs
4. Ripgrep-powered recursive enumeration (`Ripgrep.files`)
5. Tree rendering output (hierarchical, 2-space indent)
6. Sorting: dirs first, then files, alphabetical
7. Title relative to worktree
8. Metadata: `count`, `truncated`

### RiceCoder Implementation
- **File**: `projects/ricecoder/crates/ricegrep/src/bin/mcp/types.rs` (L34-38)
- **File**: `projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs` (L232-248)
- **File**: `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs` (L559-587)

**Current Features:**
1. Tool name: `rice_list` (not `list`)
2. Input: `path`, `pattern`, `ignore_case`
3. Non-recursive: `std::fs::read_dir(root)?`
4. Output: flat `"d|f <full path>"` per entry
5. No limit, no sorting, no tree rendering

## Gap Analysis

| # | Feature | OpenCode | RiceCoder | Gap Type | Status |
|---|---------|----------|-----------|----------|--------|
| 1 | Tool name | `list` | `rice_list` | MISMATCH | ⚠️ DEFERRED (MCP layer) |
| 2 | Path must be absolute | ✅ | ✅ now resolves | [FIXED] file_repository.rs:268-274 |
| 3 | `ignore: string[]` param | ✅ | ✅ supported | [FIXED] file_repository.rs:217 |
| 4 | Built-in ignore patterns | ✅ 15+ patterns | ✅ 23 patterns | [FIXED] file_repository.rs:245-267 |
| 5 | Recursive enumeration | ✅ ripgrep | ✅ WalkBuilder | [FIXED] file_repository.rs:327-359 |
| 6 | Limit 100 + `truncated` | ✅ | ✅ supported | [FIXED] file_repository.rs:244, 279, 291 |
| 7 | Tree rendering | ✅ hierarchical | ✅ hierarchical | [FIXED] file_repository.rs:363-389, 391-433 |
| 8 | Sorting (dirs then files) | ✅ | ✅ BTreeSet/BTreeMap | [FIXED] file_repository.rs:371, 375 |
| 9 | Title relative to worktree | ✅ | ✅ supported | [FIXED] file_repository.rs:284-290 |
| 10 | Metadata (count, truncated) | ✅ | ✅ ListResult | [FIXED] file_repository.rs:435-445, 292-296 |
| 11 | Windows line endings | ✅ handled | ✅ cross-platform | [FIXED] Rust handles automatically |
| 12 | `.git` exclusion | ✅ always | ✅ in built-in list | [FIXED] file_repository.rs:247 |

## Implementation Subtasks

### [COMPLETE] 8.1 Align Tool Identity + Parameters ✅
- **Source**: OpenCode `ls.ts` L37-L42
- **Target**: `ricecoder-files/src/file_repository.rs` L209-224
- **Implemented**: 
  - Added `ignore: &[String]` parameter (L217)
  - Added `worktree: Option<&PathBuf>` for title (L218)
  - Path resolution (absolute or relative) (L268-274)
  - Preserves existing RiceCoder functionality (ADD NOT SUBTRACT)

### [COMPLETE] 8.2 Implement Recursive Enumeration with Ignores ✅
- **Source**: OpenCode `ls.ts` L46-L51 + `ripgrep.ts`
- **Target**: `ricecoder-files/src/file_repository.rs` L327-359
- **Implemented**:
  - Replaced `std::fs::read_dir` with `ignore::WalkBuilder` (L332-336)
  - Applied built-in + user ignore patterns (L338-358)
  - 100 file limit enforcement (L330-331, 340-342)

### [COMPLETE] 8.3 Implement Tree Rendering ✅
- **Source**: OpenCode `ls.ts` L53-L100
- **Target**: `ricecoder-files/src/file_repository.rs` L363-433
- **Implemented**:
  - Built dirs set (BTreeSet) and filesByDir map (BTreeMap) (L368-384)
  - Hierarchical tree rendering with 2-space indent (L391-433)
  - Directories first, then files, sorted (L411-420, 423-429)
  - Root path with `/` suffix (L378-380)

### [COMPLETE] 8.4 Add Structured Result Metadata ✅
- **Source**: OpenCode `ls.ts` L101-L108
- **Target**: `ricecoder-files/src/file_repository.rs` L435-445, L292-296
- **Implemented**: 
  - `ListResult` struct with title, count, truncated, output (L435-445)
  - Populated in `list_directory_tree` return (L292-296)

### [COMPLETE] 8.5 Built-in Ignore Patterns ✅
- **Source**: OpenCode `IGNORE_PATTERNS` L8-L33
- **Target**: `ricecoder-files/src/file_repository.rs` L244-267
- **Implemented**: 
  - Defined constant array matching all OpenCode patterns (23 patterns)
  - Always excludes `.git` (L247)

### [COMPLETE] 8.6 Sorting Behavior ✅
- **Source**: OpenCode `ls.ts` L81-L94
- **Target**: `ricecoder-files/src/file_repository.rs` L371, L375, L424-425
- **Implemented**: 
  - BTreeSet for dirs → automatic sorting (L371)
  - BTreeMap for filesByDir → sorted iteration (L375)
  - Explicit file sorting per directory (L424-425)

## Critical Issues

1. **Different contract** - RiceCoder implements flat listing, OpenCode implements tree
2. **Non-recursive** - RiceCoder only lists immediate children
3. **No ignores** - Security risk (exposes .git, node_modules, etc.)
4. **No limit** - Can return unbounded results

## Verification Checklist

- [x] All OpenCode features documented
- [x] All RiceCoder features documented
- [x] All gaps identified with line numbers
- [x] Each gap has implementation subtask

## Priority Order

1. **8.2** Recursive enumeration (core functionality)
2. **8.5** Built-in ignore patterns (security)
3. **8.3** Tree rendering (output format)
4. **8.6** Sorting (consistency)
5. **8.1** Parameter alignment
6. **8.4** Metadata
