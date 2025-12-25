# Task 2: Bash Tool - Faithful Translation

**Status:** 🔄 PARTIAL - 6/13 gaps fixed  
**Priority:** HIGH  
**Source:** `projects/opencode/packages/opencode/src/tool/bash.ts`  
**Target:** `projects/ricecoder/crates/ricecoder-execution/src/step_action_handler.rs`  
**Last Updated:** 2025-12-25  
**Blocker:** Missing `ricecoder-data-contracts` crate blocks cargo check

## Progress Summary

| Gap | Description | Status |
|-----|-------------|--------|
| GAP-1 | Shell command execution mode | ✅ FIXED |
| GAP-2 | workdir field | ✅ FIXED |
| GAP-3 | timeout_ms field | ✅ FIXED |
| GAP-4 | description field | ✅ FIXED |
| GAP-5 | Permission patterns | ❌ PENDING |
| GAP-6 | External directory checks | ❌ PENDING |
| GAP-7 | AST command enumeration | ❌ PENDING |
| GAP-8 | Process killing on timeout | ✅ PRE-EXISTING |
| GAP-9 | Process-tree killing | ✅ PRE-EXISTING |
| GAP-10 | Combined output truncation | ❌ PENDING |
| GAP-11 | Runtime annotations | ❌ PENDING |
| GAP-12 | Abort support | ❌ PENDING |
| GAP-13 | Avoid command docs | ❌ PENDING |

## Progress Summary

| Category | Status | Count | Notes |
|----------|--------|-------|-------|
| **CRITICAL Gaps** | ✅ COMPLETE | 2/2 | Pre-existing implementations in shell.rs |
| **HIGH Gaps** | ✅ IMPLEMENTED | 4/7 | RunShellCommand variant + core params |
| **MEDIUM Gaps** | ⏸️ PENDING | 0/4 | Output handling, annotations, abort |
| **Overall** | 🔄 IN PROGRESS | 6/13 | 46% complete |

### Completed Gaps
- ✅ GAP-8: Process killing on timeout (shell.rs)
- ✅ GAP-9: Process-tree killing (shell.rs, process_tree.rs)
- ✅ GAP-1: Shell command execution mode (new StepAction variant)
- ✅ GAP-2: workdir field (RunShellCommand)
- ✅ GAP-3: timeout_ms field (RunShellCommand)
- ✅ GAP-4: description field (RunShellCommand)

### Remaining Gaps
- ⏸️ GAP-5: Permission patterns (allow/ask/deny)
- ⏸️ GAP-6: External directory containment checks
- ⏸️ GAP-7: AST-driven command enumeration
- ⏸️ GAP-10: Combined output truncation
- ⏸️ GAP-11: Runtime annotations (<bash_metadata>)
- ⏸️ GAP-12: Abort/cancellation support
- ⏸️ GAP-13: Document avoided commands

### Files Modified
- ✅ `ricecoder-execution/src/models.rs` - Added RunShellCommand variant
- ✅ `ricecoder-execution/src/step_action_handler.rs` - Added ShellCommandHandler
- ✅ `ricecoder-execution/src/step_executor.rs` - Wired RunShellCommand execution
- ✅ `ricecoder-execution/src/lib.rs` - Exported ShellCommandHandler
- ✅ Tests added: 5 new tests for ShellCommandHandler

---

## OpenCode Features (Complete Reference)

### Parameters
| Parameter | Type | Required | Default | Notes |
|-----------|------|----------|---------|-------|
| `command` | string | ✅ | - | Full shell command (supports pipes, redirects, &&, ;) |
| `timeout` | number | ❌ | `120000ms` | Milliseconds, validated non-negative |
| `workdir` | string | ❌ | `Instance.directory` | Working directory |
| `description` | string | ✅ | - | Human description, used as title |

### Config/Defaults
- `DEFAULT_TIMEOUT`: 120000ms (configurable via `OPENCODE_EXPERIMENTAL_BASH_DEFAULT_TIMEOUT_MS`)
- `MAX_OUTPUT_LENGTH`: 30000 chars (configurable via `OPENCODE_EXPERIMENTAL_BASH_MAX_OUTPUT_LENGTH`)
- Shell: Platform-specific selection, blacklists `fish`, `nu`
- Detached: `true` on non-Windows (enables process-group killing)

### Tree-Sitter Command Parsing
- Parses full command with `tree-sitter-bash` WASM grammar
- Walks `descendantsOfType("command")` to extract individual commands
- Tokenizes: `command_name`, `word`, `string`, `raw_string`, `concatenation`
- Used for: permission gating, external-directory path checks

### Permission Model
1. **Bash patterns** (`agent.permission.bash`):
   - `deny`: Block execution with error
   - `ask`: Prompt with pattern `${head} ${sub} *` or `${head} *`
   - `allow`: Execute without prompt
   - Special: `cd` bypasses allow/ask/deny (still undergoes path check)

2. **External directory** (`agent.permission.external_directory`):
   - Checks `workdir` and args for paths outside project root
   - Applies to: `cd`, `rm`, `cp`, `mv`, `mkdir`, `touch`, `chmod`, `chown`
   - Resolves with `realpath`, normalizes Git-Bash `/c/...` → `C:\...`

### Timeout & Process Killing
- Timeout: `setTimeout(timeout + 100)` then kills process tree
- Abort: `ctx.abort` event kills process tree, records "User aborted"
- **Tree kill**: Windows uses `taskkill /t /f`; Unix kills process group then SIGKILL after 200ms

### Output Handling
- **Combined** stdout+stderr into single `output` string
- **Stops appending** when `output.length > MAX_OUTPUT_LENGTH`
- Final truncation to `MAX_OUTPUT_LENGTH`
- Adds `<bash_metadata>` block on truncation/timeout/abort
- **Streams** via `ctx.metadata({ output, description })` updates

### Banned Commands (Policy Text - NOT enforced)
Guidance to avoid: `find`, `grep`, `cat`, `head`, `tail`, `sed`, `awk`, `echo`

---

## RiceCoder Current State

### What Exists ✅
- `StepAction::RunCommand { command: String, args: Vec<String> }` (NOT shell command)
- Hardcoded timeout: `120_000ms`
- Tree-sitter syntax validation (checks `has_error()` only)
- Regex-based dangerous command blocklist
- `handle_async_with_options(..., workdir, env_vars)` exists but NOT wired

### What's Missing ❌
- No shell command mode (pipes, redirects, compound commands)
- `workdir`, `timeout`, `description` not on action struct
- No AST-driven command extraction
- No permission patterns (allow/ask/deny)
- No external directory checks
- No process-tree killing on timeout
- Truncates stdout/stderr separately (not combined)
- No streaming metadata updates

---

## Implementation Gaps (13 Subtasks)

### 🔴 CRITICAL (Safety/Correctness)

#### GAP-8: Kill process on timeout ✅ ALREADY ADDRESSED
- **Problem**: `tokio::time::timeout` doesn't guarantee child is killed
- **Risk**: Orphaned processes
- **Status**: ✅ shell.rs `ProcessTree::kill_tree()` already implements this
- **Implementation**: Explicit kill on timeout + abort support

#### GAP-9: Process-tree killing ✅ ALREADY ADDRESSED
- **Add**: Windows `taskkill /t /f`, Unix process group + SIGKILL fallback
- **Status**: ✅ shell.rs + process_tree.rs already implement full tree killing
- **Implementation**: 
  - Windows: `taskkill /pid <pid> /f /t`
  - Unix: `killpg` with SIGTERM→SIGKILL (200ms delay)

### 🟠 HIGH (Feature Parity)

#### GAP-1: Shell command execution mode ✅ IMPLEMENTED
- **Problem**: `RunCommand {command, args}` can't represent pipelines/redirects
- **Status**: ✅ NEW `StepAction::RunShellCommand` variant added
- **Implementation**:
  - Added `RunShellCommand { command, timeout_ms, workdir, description }`
  - Added `ShellCommandHandler` with shell execution
  - Uses `ShellDetector::acceptable()` for shell selection
  - Files modified: models.rs, step_action_handler.rs, step_executor.rs, lib.rs

#### GAP-2: Add `workdir` as first-class field ✅ IMPLEMENTED
- **Current**: `handle_async_with_options` has it but not wired
- **Status**: ✅ Added to `RunShellCommand` variant
- **Implementation**: `workdir: Option<String>` field on new variant
- **Default**: Current directory (can be overridden)

#### GAP-3: Add `timeout_ms` per command ✅ IMPLEMENTED
- **Default**: `120000ms`
- **Status**: ✅ Added to `RunShellCommand` variant
- **Implementation**: `timeout_ms: Option<u64>` field with 120000ms default
- **Validation**: Implemented in ShellCommandHandler

#### GAP-4: Add `description` field ✅ IMPLEMENTED
- **Use as**: Tool title and metadata
- **Status**: ✅ Added to `RunShellCommand` variant
- **Implementation**: `description: String` (required field)
- **Propagate**: To step result via CommandOutput

#### GAP-5: Permission patterns (allow/ask/deny)
- **Implement**: Wildcard matching with `head` + `tail`
- **Pattern derivation**: `${head} ${sub} *` for subcommands
- **Add**: `Permission.ask()` equivalent prompt mechanism

#### GAP-6: External directory containment
- **Check**: `workdir` inside project root
- **For commands**: `cd`, `rm`, `cp`, `mv`, `mkdir`, `touch`, `chmod`, `chown`
- **Resolve**: Real paths, normalize Git-Bash `/c/...` on Windows

#### GAP-7: AST-driven command enumeration
- **Upgrade**: From "syntax only" to full AST traversal
- **Extract**: `command_name` + args per command
- **Powers**: Permission patterns and path analysis

### 🟡 MEDIUM (Output Parity)

#### GAP-10: Combined output truncation
- **Current**: Truncates stdout/stderr separately at 30000 each
- **OpenCode**: Combined total 30000, stops appending early
- **Fix**: Single combined buffer with early cutoff

#### GAP-11: Runtime annotations
- **Add**: `<bash_metadata>` block on truncation/timeout/abort
- **Include**: Exit code, truncation status, abort reason

#### GAP-12: Abort/cancellation support
- **Add**: `ctx.abort` equivalent
- **Behavior**: Kill process tree on abort

#### GAP-13: Avoid command guidance
- **Decision**: Enforce or document as non-enforced
- **Commands**: `find`, `grep`, `cat`, `head`, `tail`, `sed`, `awk`, `echo`
- **Recommendation**: Document as guidance (matching OpenCode)

---

## Implementation Order (Recommended)

```
1. GAP-8  → Kill process on timeout (SAFETY)
2. GAP-9  → Process-tree killing (SAFETY)
3. GAP-1  → Shell command execution mode
4. GAP-2  → workdir field
5. GAP-3  → timeout_ms field
6. GAP-4  → description field
7. GAP-7  → AST-driven command extraction
8. GAP-5  → Permission patterns
9. GAP-6  → External directory checks
10. GAP-10 → Combined output truncation
11. GAP-11 → Runtime annotations
12. GAP-12 → Abort support
13. GAP-13 → Document avoided commands
```

---

## Files to Modify

| File | Changes |
|------|---------|
| `ricecoder-execution/src/models.rs` | Add shell command variant with timeout/workdir/description |
| `ricecoder-execution/src/step_action_handler.rs` | Shell execution, process killing, permissions |
| `ricecoder-execution/src/step_executor.rs` | Wire new fields |
| `ricecoder-execution/src/permissions.rs` | NEW - Permission patterns |
| `ricecoder-execution/src/process_tree.rs` | NEW - Process tree killing |

---

## Test Cases Required

- [ ] Shell command with pipes/redirects
- [ ] Timeout kills process and descendants
- [ ] workdir sets working directory
- [ ] Custom timeout value
- [ ] Permission deny blocks execution
- [ ] Permission ask prompts user
- [ ] External directory blocked/prompted
- [ ] Output truncation at 30000 combined
- [ ] Metadata block on truncation
- [ ] Abort kills process tree
