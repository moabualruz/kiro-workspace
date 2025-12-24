# Requirements - RiceGrep MCP Issues Fix

**Spec ID:** `ricecoder-ricegrep-fix-issues`  
**Version:** 1.0.0  
**Date:** 2025-12-23  
**Status:** ✅ COMPLETE (All requirements implemented, tested, and verified)

## Overview

This specification addresses critical issues in RiceGrep's MCP tool implementation discovered through codebase analysis and user testing. The requirements cover three main areas: edit tool reliability, watch functionality, and output formatting standardization.

## Context

- **Investigation:** `.kiro/specs/ricecoder-ricegrep-fix-issues/context/investigation-findings.md`
- **Standards Analysis:** `.kiro/specs/ricecoder-ricegrep-fix-issues/context/tool-parameter-standards-analysis.md`
- **Corrected Findings:** `.kiro/specs/ricecoder-ricegrep-fix-issues/context/CORRECTED-FINDINGS.md`
- **Target Codebase:** `projects/ricecoder/crates/ricegrep`

---

## Requirement Categories

### Category 1: Critical Reliability (Edit Tool)
### Category 2: Critical Functionality (Watch Tool)
### Category 3: Tool Standardization (MCP Compliance)
### Category 4: Output Formatting (User Experience)

---

## Category 1: Critical Reliability (Edit Tool)

### REQ-EDIT-001: Async File Operations

**ID:** REQ-EDIT-001  
**Priority:** CRITICAL  
**Type:** Functional  
**EARS Format:**

**WHEN** the `rice_edit` tool is invoked with file path, old string, and new string,  
**THE SYSTEM SHALL** use asynchronous file I/O operations via `tokio::fs`  
**SO THAT** the operation does not block the async runtime.

**Acceptance Criteria:**
- Edit operations use `tokio::fs::read_to_string()` instead of `std::fs::read_to_string()`
- Edit operations use `tokio::fs::write()` instead of `std::fs::write()`
- All file I/O is properly awaited
- Async runtime remains responsive during edit operations

**Rationale:**  
Current synchronous file I/O blocks the Tokio runtime, causing tool hangs on large files or slow I/O devices.

**Dependencies:** None  
**Constraints:** Must maintain backward compatibility with existing MCP protocol

**References:**
- Code: `projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:419-430`
- Context: `investigation-findings.md#issue-1-edit-tool-gets-stuck`

---

### REQ-EDIT-002: Operation Timeout

**ID:** REQ-EDIT-002  
**Priority:** CRITICAL  
**Type:** Functional  
**EARS Format:**

**WHEN** an edit operation exceeds the configured timeout duration,  
**THE SYSTEM SHALL** cancel the operation and return a timeout error  
**SO THAT** slow or stuck operations do not freeze the MCP server indefinitely.

**Acceptance Criteria:**
- Default timeout of 30 seconds for edit operations
- Timeout duration configurable via tool parameters (optional)
- Timeout errors include clear error messages
- Partial writes are rolled back on timeout

**Rationale:**  
Provides failsafe mechanism for operations on network-mounted filesystems, large files, or locked files.

**Dependencies:** REQ-EDIT-001  
**Constraints:** Timeout must be long enough for legitimate large file edits

---

### REQ-EDIT-003: Error Recovery

**ID:** REQ-EDIT-003  
**Priority:** HIGH  
**Type:** Functional  
**EARS Format:**

**WHEN** an edit operation encounters an I/O error,  
**THE SYSTEM SHALL** provide detailed error information and recovery suggestions  
**SO THAT** users can diagnose and resolve issues.

**Acceptance Criteria:**
- Distinguish between file not found, permission denied, file locked, and I/O errors
- Error messages include file path and operation context
- Suggest recovery actions (e.g., "check file permissions", "close other applications")
- No partial edits left on disk on error

**Rationale:**  
Improves debugging and user experience when edit operations fail.

**Dependencies:** REQ-EDIT-001, REQ-EDIT-002  
**Constraints:** Must not expose sensitive system information in error messages

---

### REQ-EDIT-004: ReplaceAll Parameter

**ID:** REQ-EDIT-004  
**Priority:** HIGH  
**Type:** Functional  
**EARS Format:**

**WHEN** the `rice_edit` tool is invoked with `replace_all` parameter set to true,  
**THE SYSTEM SHALL** replace all occurrences of the old string instead of just the first  
**SO THAT** users can perform bulk replacements efficiently.

**Acceptance Criteria:**
- `replace_all: Option<bool>` parameter added to `EditToolInput`
- Default behavior (false) replaces only first occurrence
- When true, all occurrences are replaced
- Tool schema reflects the new parameter with proper description

**Rationale:**  
Aligns with OpenCode and industry-standard MCP file operation servers.

**Dependencies:** None  
**Constraints:** Must maintain backward compatibility (parameter is optional)

**References:**
- Standards: `tool-parameter-standards-analysis.md#2-edit-tool`

---

## Category 2: Critical Functionality (Watch Tool)

### REQ-WATCH-001: Index Update on File Change

**ID:** REQ-WATCH-001  
**Priority:** CRITICAL  
**Type:** Functional  
**EARS Format:**

**WHEN** the watch detects a file modification event,  
**THE SYSTEM SHALL** update the index to reflect the changed file content  
**SO THAT** subsequent searches return current results.

**Acceptance Criteria:**
- File change events trigger index update for affected files
- Index updates complete before next search operation
- No full index rebuilds for single file changes
- Modified files are re-indexed with current content

**Rationale:**  
Current implementation only prints file changes without updating the index, causing stale search results.

**Dependencies:** None  
**Constraints:** Must not block other MCP operations during index update

**References:**
- Code: `projects/ricecoder/crates/ricegrep/src/bin/ricegrep.rs:run_watch`
- Context: `CORRECTED-FINDINGS.md#issue-2-watch-corrected-analysis`

---

### REQ-WATCH-002: Incremental Index Updates

**ID:** REQ-WATCH-002  
**Priority:** HIGH  
**Type:** Performance  
**EARS Format:**

**WHEN** watch updates the index for file changes,  
**THE SYSTEM SHALL** perform incremental updates for only the changed files  
**SO THAT** index updates complete quickly without full repository re-indexing.

**Acceptance Criteria:**
- Only modified files are re-indexed
- File modification timestamps tracked
- Index update time proportional to number of changed files, not total files
- Incremental updates preserve existing index entries for unchanged files

**Rationale:**  
Full index rebuilds are slow and wasteful for single file changes.

**Dependencies:** REQ-WATCH-001  
**Constraints:** Incremental updates must maintain index consistency

---

### REQ-WATCH-003: Change Tracking

**ID:** REQ-WATCH-003  
**Priority:** HIGH  
**Type:** Functional  
**EARS Format:**

**WHEN** files are modified while watch is active,  
**THE SYSTEM SHALL** track which files changed and when  
**SO THAT** the system knows which files need re-indexing.

**Acceptance Criteria:**
- Changed files tracked in memory
- Modification timestamps recorded
- Multiple changes to same file deduplicated
- Change tracking survives watch restarts (optional)

**Rationale:**  
Enables intelligent incremental index updates and change auditing.

**Dependencies:** REQ-WATCH-001  
**Constraints:** Memory overhead must be minimal for large codebases

---

### REQ-WATCH-004: Error Handling in Watch Loop

**ID:** REQ-WATCH-004  
**Priority:** MEDIUM  
**Type:** Reliability  
**EARS Format:**

**WHEN** watch encounters an error during file change processing,  
**THE SYSTEM SHALL** log the error and continue watching  
**SO THAT** single file failures don't stop the entire watch system.

**Acceptance Criteria:**
- Index update errors logged with file path and error details
- Watch continues after individual file failures
- Failed files retried on next change event
- Error count tracked and reported

**Rationale:**  
Improves resilience to transient file system errors.

**Dependencies:** REQ-WATCH-001  
**Constraints:** Must not create infinite retry loops

---

### REQ-WATCH-005: Watch Lifecycle Tied to MCP

**ID:** REQ-WATCH-005  
**Priority:** CRITICAL  
**Type:** Reliability  
**EARS Format:**

**WHEN** the MCP server shuts down or is terminated,  
**THE SYSTEM SHALL** gracefully stop all active watch operations  
**SO THAT** no orphaned watch processes remain active.

**Acceptance Criteria:**
- Watch task handle stored and accessible for shutdown
- MCP shutdown signal propagates to watch task
- Watch loop exits cleanly on shutdown signal
- File watcher resources properly released
- No zombie processes after MCP server exits

**Rationale:**  
Current implementation spawns watch as fire-and-forget task that cannot be stopped when MCP server terminates, causing orphaned processes.

**Dependencies:** None  
**Constraints:** Shutdown must complete within 5 seconds

**References:**
- Code: `projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:784-787` (tokio::spawn without handle)
- User Request: "can we always make sure when mcp is turned off the related watcher also turns off?!"

---

## Category 3: Tool Standardization (MCP Compliance)

### REQ-STD-001: Write Tool Implementation

**ID:** REQ-STD-001  
**Priority:** MEDIUM  
**Type:** Functional  
**EARS Format:**

**WHEN** a user invokes the `rice_write` tool with file path and content,  
**THE SYSTEM SHALL** write the content to the specified file  
**SO THAT** RiceGrep provides complete file operation capabilities.

**Acceptance Criteria:**
- `rice_write` tool accepts `file_path: String` and `content: String` parameters
- Creates file if it doesn't exist
- Overwrites existing file content
- Returns success message with file path
- Tool schema follows MCP specification

**Rationale:**  
Write tool is standard across all MCP file operation servers (@modelcontextprotocol/server-filesystem, mcp-file-edit, etc.)

**Dependencies:** None  
**Constraints:** Must respect file permissions and existing file safety checks

**References:**
- Standards: `tool-parameter-standards-analysis.md#3-write-tool`
- MCP Spec: https://modelcontextprotocol.io/specification/2025-06-18/server/tools

---

### REQ-STD-002: Tool Annotations Compliance

**ID:** REQ-STD-002  
**Priority:** LOW  
**Type:** Compliance  
**EARS Format:**

**WHEN** tools are listed via MCP protocol,  
**THE SYSTEM SHALL** include annotations indicating tool safety and behavior  
**SO THAT** clients can make informed decisions about tool usage.

**Acceptance Criteria:**
- All tools include `safe`, `idempotent` annotations
- Destructive operations (`rice_edit`, `rice_write`) marked `safe: false`
- Read-only operations marked `safe: true`, `idempotent: true`
- Annotations match actual tool behavior

**Rationale:**  
MCP specification recommends annotations for trust & safety.

**Dependencies:** REQ-STD-001  
**Constraints:** Annotations must be accurate to avoid misleading clients

**References:**
- Current: `projects/ricecoder/crates/ricegrep/src/bin/mcp/mod.rs:tool_annotations`
- Standards: `tool-parameter-standards-analysis.md#tool-annotations-standard`

---

## Category 4: Output Formatting (User Experience)

### REQ-FMT-001: Structured Output Format

**ID:** REQ-FMT-001  
**Priority:** MEDIUM  
**Type:** Functional  
**EARS Format:**

**WHEN** the `rice_read` tool returns file content,  
**THE SYSTEM SHALL** format output with structured tags and line numbers  
**SO THAT** content is easily parseable and readable.

**Acceptance Criteria:**
- Line numbers formatted as `{:05}|` (5-digit zero-padded)
- Content wrapped in `<file>` tags
- Truncation notice when file has more lines: "(File has more lines...)"
- End marker when complete: "(End of file - total N lines)"

**Rationale:**  
Matches OpenCode formatting convention and improves readability.

**Dependencies:** None  
**Constraints:** Must maintain backward compatibility with parsers expecting current format

**References:**
- OpenCode: `projects/opencode/packages/opencode/src/tool/read.ts:129-146`
- Context: `investigation-findings.md#issue-3-output-formatting-gap`

---

### REQ-FMT-002: Binary File Detection

**ID:** REQ-FMT-002  
**Priority:** MEDIUM  
**Type:** Functional  
**EARS Format:**

**WHEN** the `rice_read` tool is invoked on a binary file,  
**THE SYSTEM SHALL** detect the binary content and return an appropriate error  
**SO THAT** binary data doesn't corrupt terminal output.

**Acceptance Criteria:**
- Files checked for binary content before reading
- Binary detection checks file extension and content heuristics
- Error message indicates file is binary with MIME type if known
- Common binary extensions (.exe, .dll, .so, .bin, .zip, etc.) rejected immediately

**Rationale:**  
Prevents terminal corruption and provides better user feedback.

**Dependencies:** None  
**Constraints:** Detection must be fast (< 10ms for large files)

**References:**
- OpenCode implementation: `projects/opencode/packages/opencode/src/tool/read.ts:75-90`

---

### REQ-FMT-003: Line Truncation

**ID:** REQ-FMT-003  
**Priority:** LOW  
**Type:** Functional  
**EARS Format:**

**WHEN** a line exceeds 2000 characters,  
**THE SYSTEM SHALL** truncate the line with ellipsis  
**SO THAT** extremely long lines don't cause display issues.

**Acceptance Criteria:**
- Lines > 2000 characters truncated to 2000 chars + "..."
- Truncation noted in line (e.g., "...(line truncated)")
- Line count remains accurate regardless of truncation
- First 2000 characters of line preserved

**Rationale:**  
Prevents performance issues with minified files or data files.

**Dependencies:** REQ-FMT-001  
**Constraints:** Truncation threshold configurable (future enhancement)

---

### REQ-FMT-004: ANSI Color Support (Optional)

**ID:** REQ-FMT-004  
**Priority:** LOW  
**Type:** Enhancement  
**EARS Format:**

**WHEN** ANSI color support is enabled,  
**THE SYSTEM SHALL** format output with colors for improved readability  
**SO THAT** different content types are visually distinguished.

**Acceptance Criteria:**
- Line numbers displayed in dim/gray color
- File path/name highlighted
- Error messages in red
- Success messages in green
- Color support toggled via configuration

**Rationale:**  
Improves visual scanning and debugging experience.

**Dependencies:** REQ-FMT-001  
**Constraints:** Must gracefully degrade when ANSI colors not supported

**References:**
- OpenCode colors: `projects/opencode/packages/opencode/src/cli/ui.ts:15-30`

---

## Non-Functional Requirements

### REQ-NFR-001: Performance

**ID:** REQ-NFR-001  
**Type:** Performance  
**EARS Format:**

**WHERE** file operations are performed,  
**THE SYSTEM SHALL** complete operations within acceptable time limits  
**SO THAT** user experience remains responsive.

**Acceptance Criteria:**
- Read operations: < 500ms for files up to 10MB
- Edit operations: < 1000ms for files up to 10MB
- Index updates: < 100ms per file for watch events
- No memory leaks during long-running watch operations

**Dependencies:** REQ-EDIT-001, REQ-WATCH-001  
**Constraints:** Performance measured on reference hardware (SSD, modern CPU)

---

### REQ-NFR-002: Backward Compatibility

**ID:** REQ-NFR-002  
**Type:** Compatibility  
**EARS Format:**

**WHEN** changes are deployed to production,  
**THE SYSTEM SHALL** maintain compatibility with existing MCP clients  
**SO THAT** current integrations continue working.

**Acceptance Criteria:**
- Existing tool signatures remain unchanged (parameters may be added)
- Optional parameters default to current behavior
- Output format changes are additions only (no breaking changes)
- Tool names remain unchanged

**Dependencies:** All requirements  
**Constraints:** Breaking changes require major version bump

---

### REQ-NFR-003: Test Coverage

**ID:** REQ-NFR-003  
**Type:** Quality  
**EARS Format:**

**WHEN** code changes are made,  
**THE SYSTEM SHALL** maintain test coverage above 80%  
**SO THAT** regressions are caught before deployment.

**Acceptance Criteria:**
- Unit tests for all new async functions
- Integration tests for watch index updates
- Timeout tests for slow operations
- Error handling tests for each error path

**Dependencies:** All functional requirements  
**Constraints:** Tests must run in < 30 seconds total

---

## Requirements Traceability

### Critical Path (Must Have - Week 1)
1. REQ-EDIT-001 - Async file operations
2. REQ-EDIT-002 - Operation timeout
3. REQ-WATCH-001 - Index update on change
4. REQ-WATCH-005 - Watch lifecycle tied to MCP

### High Priority (Should Have - Week 2)
5. REQ-EDIT-003 - Error recovery
6. REQ-EDIT-004 - ReplaceAll parameter
7. REQ-WATCH-002 - Incremental updates
8. REQ-WATCH-003 - Change tracking

### Medium Priority (Nice to Have - Week 3)
9. REQ-STD-001 - Write tool
10. REQ-FMT-001 - Structured output
11. REQ-FMT-002 - Binary detection
12. REQ-WATCH-004 - Error handling in watch

### Low Priority (Future)
13. REQ-STD-002 - Tool annotations
14. REQ-FMT-003 - Line truncation
15. REQ-FMT-004 - ANSI colors

---

## Verification Matrix

| Requirement | Verification Method | Success Criteria |
|-------------|-------------------|------------------|
| REQ-EDIT-001 | Unit test | All edit ops use tokio::fs |
| REQ-EDIT-002 | Integration test | Timeout triggers within 30s ± 100ms |
| REQ-EDIT-003 | Error injection test | All error types return proper messages |
| REQ-EDIT-004 | Unit test | replaceAll=true replaces all occurrences |
| REQ-WATCH-001 | Integration test | Index reflects changes < 1s after event |
| REQ-WATCH-002 | Performance test | Index update time linear with changed files |
| REQ-WATCH-003 | Unit test | Change tracking deduplicates correctly |
| REQ-WATCH-004 | Fault injection test | Watch survives 10 consecutive file errors |
| REQ-WATCH-005 | Integration test | Watch stops within 5s of MCP shutdown |
| REQ-STD-001 | Integration test | Write tool creates/overwrites files |
| REQ-STD-002 | Schema validation | All tools have correct annotations |
| REQ-FMT-001 | Output parsing test | Output matches format regex |
| REQ-FMT-002 | Unit test | Binary files rejected with proper error |
| REQ-FMT-003 | Unit test | Long lines truncated at 2000 chars |
| REQ-FMT-004 | Manual test | ANSI codes valid and display correctly |
| REQ-NFR-001 | Benchmark test | Operations meet performance targets |
| REQ-NFR-002 | Compatibility test | Old clients work with new server |
| REQ-NFR-003 | Coverage report | Coverage ≥ 80% across all modules |

---

## Assumptions

1. **Tokio Runtime Available:** The system already uses Tokio async runtime
2. **File System Access:** RiceGrep has appropriate permissions for file operations
3. **MCP Protocol Compliance:** Clients expect MCP 2025-06-18 specification
4. **UTF-8 Encoding:** Files are primarily UTF-8 encoded text
5. **Local File System:** File operations are primarily on local disks (not network)

---

## Constraints

1. **No Breaking Changes:** Must maintain backward compatibility with existing MCP clients
2. **Performance:** File operations must remain fast (< 1s for typical files)
3. **Memory:** Watch must not consume > 100MB for change tracking
4. **Platform:** Must work on Windows, Linux, and macOS
5. **Rust Version:** Limited to stable Rust features (no nightly)

---

## Risks

| Risk | Impact | Mitigation |
|------|--------|------------|
| Async conversion breaks existing code | HIGH | Comprehensive testing before deployment |
| Incremental index updates corrupt index | HIGH | Atomic updates with rollback capability |
| Timeout too short for large files | MEDIUM | Configurable timeout with safe defaults |
| ANSI colors break non-TTY output | LOW | Auto-detect TTY and disable colors |
| Binary detection false positives | LOW | Conservative heuristics, allow override |

---

## Out of Scope

The following are explicitly **NOT** part of this specification:

1. Syntax highlighting in file output
2. Diff-based editing (apply patches)
3. Multi-file batch operations
4. File watching via MCP notifications (future spec)
5. LSP integration for edit validation
6. Undo/redo for edit operations
7. File metadata operations (chmod, chown, etc.)
8. Symbolic link handling
9. Compressed file support
10. Remote file system support

---

## References

- **MCP Specification:** https://modelcontextprotocol.io/specification/2025-06-18/
- **Investigation Findings:** `.kiro/specs/ricecoder-ricegrep-fix-issues/context/investigation-findings.md`
- **Standards Analysis:** `.kiro/specs/ricecoder-ricegrep-fix-issues/context/tool-parameter-standards-analysis.md`
- **Corrected Findings:** `.kiro/specs/ricecoder-ricegrep-fix-issues/context/CORRECTED-FINDINGS.md`
- **OpenCode Implementation:** `projects/opencode/packages/opencode/src/tool/`
- **RiceGrep Source:** `projects/ricecoder/crates/ricegrep/src/`

---

## Approval

**Requirements Author:** AI Agent (Rice)  
**Date:** 2025-12-23  
**Status:** Draft - Awaiting Review

**Review Status:**
- [ ] Technical Review
- [ ] Architecture Review  
- [ ] Security Review
- [ ] User Acceptance

**Approvals:**
- [ ] Product Owner
- [ ] Tech Lead
- [ ] Security Lead

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2025-12-23 | AI Agent | Initial requirements based on investigation |
| 1.1.0 | 2025-12-23 | AI Agent | Added REQ-WATCH-005 for watch lifecycle management |
