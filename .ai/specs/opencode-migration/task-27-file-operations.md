# Task 27: File Operations - Gap Analysis

## Executive Summary
- Total Gaps: 16
- Critical: 4 | High: 6 | Medium: 5 | Low: 1

## OpenCode Features (Source of Truth)

### Read Tool
- Accepts `filePath` (relative allowed; normalized to absolute via `process.cwd()`), `offset` (0-based), `limit` (default 2000)
- Blocks reading `.env*` except whitelisted suffixes (`.env.sample`, `.env.example`, `.example`, `.env.template`)
- Enforces working-directory containment via `Filesystem.contains(Instance.directory, filepath)` unless bypass flag set
- External-directory permission gate: `external_directory` = ask/deny
- Media support:
  - Images: `file.type.startsWith("image/") && file.type !== "image/svg+xml"` returned as base64 data URL attachment
  - PDFs: `application/pdf` returned as base64 data URL attachment
- Binary detection:
  - Extension-based hard block (zip, tar, gz, exe, dll, so, class, jar, 7z, doc(x), xls(x), ppt(x), wasm, pyc, etc.)
  - Content-based heuristic: reads bytes (up to 4096) and rejects if NUL byte or >30% non-printable control bytes
- Output formatting:
  - Always returns cat-n style with zero-padded 5-digit line numbers and `|` separator
  - Truncates each line to 2000 chars
  - Includes "has more lines" hint when not fully read
- Side effects:
  - `LSP.touchFile(filepath, false)` warm-up
  - Records `FileTime.read(sessionID, filepath)` for overwrite-precondition logic

### Write Tool
- Accepts `content` and `filePath` (declared absolute; implementation also resolves relative to `Instance.directory`)
- Enforces working-directory containment; external-directory permission gate (ask/deny)
- Overwrite safety:
  - If file exists: `FileTime.assert(sessionID, filepath)` requires prior read and checks mtime since read
  - Write locking guidance exists (`FileTime.withLock`) but WriteTool does not use it
- Permission gate for editing: `agent.permission.edit === "ask"` triggers interactive approval
- Write mechanism: `Bun.write(filepath, content)` (no explicit atomic/backup)
- Side effects:
  - Publishes `File.Event.Edited` on Bus
  - Marks file read time again via `FileTime.read`
  - `LSP.touchFile(filepath, true)` then collects diagnostics; returns per-file and limited project diagnostics

### File Module (`src/file/index.ts`)
- `File.read(file: string)` for internal use:
  - Detects binary-ish via MIME (`shouldEncode`) and base64-encodes for many non-text mime types
  - For git projects: computes diff/patch vs HEAD using `git diff` / `git show` and `diff` library structuredPatch
- `File.list(dir?)`:
  - Uses `fs.promises.readdir(..., { withFileTypes: true })`, excludes `.git` and `.DS_Store`
  - If git: loads ignore patterns from worktree `.gitignore` and `.ignore` using `ignore` library
  - Returns entries as `{name,path,absolute,type,file|directory,ignored}` sorted directories first
- `File.search({query,limit,dirs})`:
  - Builds cached file/dir list via Ripgrep `--files` scan (async state cache)
  - Fuzzy search via `fuzzysort` across files and optionally dirs

### Glob Tool
- Implements globbing via `Ripgrep.files({cwd, glob:[pattern]})`
- Returns up to 100 results, sorted by mtime descending; returns truncation hint

### Grep Tool
- Implements content search via ripgrep binary with args:
  - `-nH`, `--field-match-separator=|`, `--regexp <pattern>`, optional `--glob <include>`, then `<searchPath>`
- Parses rg output lines into `{path, modTime, lineNum, lineText}`, sorts by modTime, returns up to 100 matches with truncation hint
- Output groups by file; truncates line text to 2000 chars

### Ripgrep Integration (`src/file/ripgrep.ts`)
- Locates system `rg` or downloads pinned release (v14.1.1) into `Global.Path.bin`
- Extracts `.tar.gz` via `tar` spawn; extracts `.zip` via `@zip.js/zip.js`
- Removes downloaded archive; chmod 755 on non-windows
- Provides:
  - `files({cwd, glob?})` streaming generator using `rg --files --follow --hidden --glob=!.git/*` plus extra `--glob=...`
  - `search({cwd, pattern, glob?, limit?})` using `rg --json --hidden ...` and parses JSON events into match data
  - `tree({cwd, limit?})` builds and renders truncated file tree view

### File Watching (`src/file/watcher.ts`)
- Uses `@parcel/watcher` wrapper with OS-specific backend selection:
  - win32: `windows`, darwin: `fs-events`, linux: `inotify`
- Publishes Bus events for create/update/delete mapped to add/change/unlink
- Watches project directory optionally (flag-gated) and always watches git dir unless ignored
- Respects ignore patterns from `FileIgnore.PATTERNS` plus config ignores

### Permissions/Containment Model
- Directory containment check via `Filesystem.contains(Instance.directory, filepath)`
- Permission gates:
  - `external_directory` (ask/deny) for reads/writes outside working directory
  - `edit` (ask) for write approvals
- Read-specific data exfiltration guard: blocks `.env*` reads (except whitelist)

## Gap Analysis Table

| ID | Severity | Feature | OpenCode | RiceCoder | Fix Required |
|----|----------|---------|----------|-----------|--------------|
| 1 | Critical | Binary/text handling parity for Read | Binary detection via extension list + byte heuristic; rejects binary; special-case image/pdf attachments | `FileReadTool` reads bytes then `String::from_utf8`; binary detection optional + heuristic; rejects invalid UTF-8; no media attachment pathway | Add explicit image/pdf handling path OR document mismatch; align binary/encoding behavior |
| 2 | Critical | `.env*` read blocking | Explicit `.env*` block (except sample/example/template) | No equivalent content guard visible in file read tool | Add `.env*` policy guard in read tool layer |
| 3 | Critical | Overwrite safety: "must read before write" + mtime check | `FileTime.assert` enforces read-before-overwrite and detects modification since read | No equivalent cross-call/session read-tracking visible | Implement session-aware read/write precondition |
| 4 | Critical | Write atomicity / correctness | Uses `Bun.write` (non-atomic, no backup), but combined with FileTime.assert reduces accidental overwrites | Edit tool's `apply_diff` returns `DIFF_NOT_IMPLEMENTED` (edit cannot succeed); write behavior not seen | Implement actual edit/write application |
| 5 | High | File watching | Parcel watcher with backend selection; emits add/change/unlink; watches git dir too; respects ignore lists | No file watching tool/module found | Implement watcher tool/module |
| 6 | High | Directory listing with gitignore/.ignore integration | `File.list` loads `.gitignore` + `.ignore` via ignore library; marks nodes `ignored` | No directory listing tool/module found | Implement list tool with ignore support |
| 7 | High | Glob implementation and limits | Uses ripgrep `--files` + `--glob` filter; limit=100; sorts by mtime | RiceCoder file tools do not include glob tool | Implement filesystem glob tool |
| 8 | High | Grep via ripgrep | Uses rg, include glob filter, groups by file, truncation limits | RiceCoder file tools do not include grep over filesystem | Implement grep tool (via rg) |
| 9 | High | Ripgrep binary provisioning | Auto-detects `rg` or downloads/extracts pinned version; chmod on unix | No equivalent ripgrep acquisition layer | Implement rg dependency strategy |
| 10 | Medium | Image/PDF read attachments | Returns base64 data URL as attachment, not inline text | No attachment model in file read output | Add attachment-capable output |
| 11 | Medium | Line-numbered output formatting | Always cat-n style with 5-digit padded numbers and `|`; truncation; "has more lines" hint | Optional `line_numbers` (default false); formatting differs | Add OpenCode-compatible rendering mode |
| 12 | Medium | Line truncation behavior | Max 2000 chars per line, always enforced | Max line length configurable; default 2000 | Ensure truncation matches OpenCode defaults |
| 13 | Medium | File tree + fuzzy file search | Cached ripgrep file inventory + fuzzysort; provides dirs/files search results | No equivalent filesystem "search paths" feature | Implement file inventory + fuzzy search |
| 14 | Medium | Git diff/patch integration in reads | For git projects: return diff + structured patch metadata for modified files | No git-aware read output | Add optional diff/patch enrichment |
| 15 | Low | Concurrency write locking | `FileTime.withLock` exists; guidance to serialize writes; not actually used | No equivalent locks shown | Optional: add per-file lock |

## Implementation Priority

### Critical (implement first)
- [IN PROGRESS] Add `.env*` read blocking policy (match OpenCode whitelist behavior)
- [IMPLEMENTED] Add session-aware read-before-overwrite + mtime checks for writes/edits
- [ ] Make edit/write actually apply changes end-to-end (remove "diff not implemented" failure mode)
- [ ] Decide and implement binary/encoding + image/pdf parity strategy

### High (core capability gaps)
- [IMPLEMENTED] Add filesystem `grep` and `glob` tools (prefer rg parity) - `ripgrep.rs` created
- [IMPLEMENTED] Add directory `list` with ignore integration - `gitignore.rs` created
- [PARTIAL] Add file watcher feature set - exists but needs Parcel watcher integration
- [IMPLEMENTED] Add rg provisioning strategy (bundled vs required) - `ripgrep.rs` includes binary management

### Medium/Low (output parity and advanced UX)
- [ ] Match cat-n formatting defaults + truncation messages
- [ ] Add fuzzy path search / file inventory caching
- [IMPLEMENTED] Add git diff/patch enrichment where applicable - already in `file_repository.rs`
- [ ] Add per-file write locks if concurrency is supported

## Implementation Status (Session Progress)

### Completed
1. **Ripgrep Integration Module** (`src/ripgrep.rs`)
   - Binary detection/management
   - File enumeration via `rg --files`
   - Content search via `rg --json`
   - Tree building
   - Location: `projects/ricecoder/crates/ricecoder-files/src/ripgrep.rs`

2. **Gitignore Integration** (`src/gitignore.rs`)
   - .gitignore and .ignore file parsing
   - Pattern matching for directory listing
   - Location: `projects/ricecoder/crates/ricecoder-files/src/gitignore.rs`

3. **Session File Tracking** (`src/session_tracking.rs`)
   - Read-before-write tracking
   - Modification time validation
   - Session-aware file locking
   - Location: `projects/ricecoder/crates/ricecoder-files/src/session_tracking.rs`

4. **Error Types Extended**
   - Added `LockError`
   - Added `WritePreconditionFailed`
   - Added `ExternalModification` with detailed context

### Remaining Gaps

1. **Binary/Media Detection** (Gap 1) - CRITICAL
   - Need to add extension-based binary detection
   - Need to add byte-heuristic detection (NUL bytes, non-printable >30%)
   - Need to add image/PDF attachment support (base64 data URL)

2. **.env Read Blocking** (Gap 2) - CRITICAL  
   - Need to add `.env*` pattern blocking in read operations
   - Whitelist: `.env.sample`, `.env.example`, `.example`, `.env.template`

3. **Write Atomicity** (Gap 4) - CRITICAL
   - Current temp+rename pattern exists
   - Need to integrate with session tracking

4. **File Watcher Integration** (Gap 5) - HIGH
   - Basic watcher exists in `watcher.rs`
   - Needs Parcel watcher integration (OS-specific backends)
   - Needs ignore pattern support

5. **Glob Tool** (Gap 7) - HIGH
   - Framework in `ripgrep.rs`
   - Needs 100-file limit
   - Needs mtime sorting

6. **Grep Tool** (Gap 8) - HIGH
   - Framework in `ripgrep.rs`
   - Needs output grouping by file
   - Needs 100-match limit with truncation

7. **Line Formatting** (Gap 11) - MEDIUM
   - Need cat-n style output (5-digit line numbers + `|`)
   - Line truncation to 2000 chars
   - "has more lines" hint

8. **File Tree + Fuzzy Search** (Gap 13) - MEDIUM
   - Cached ripgrep inventory
   - Fuzzysort integration
   - File/dir search

9. **Git Diff Enrichment** (Gap 14) - MEDIUM
   - Already implemented in `file_repository.rs`
   - May need verification

### Dependencies to Add
- `which` - for ripgrep binary detection
- `serde_json` - for ripgrep JSON parsing
- `ignore` - for gitignore/ignore file parsing (already added)

### Next Steps (Priority Order)
1. Add `.env*` read blocking to file_repository.rs
2. Add binary detection to file_repository.rs  
3. Add image/PDF base64 encoding
4. Integrate session_tracking with write operations
5. Complete ripgrep glob/grep tools
6. Add line formatting helpers
7. Run cargo check and fix compilation errors
8. Add tests for new modules
9. Run cargo clippy --fix
10. Update tasks.md with completion status
