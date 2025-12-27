# Behavioral Contracts

## Purpose

Explicit contracts for ALL functions, modules, and subsystems in OpenCode. Each contract specifies inputs, outputs, side effects, error cases, and test references.

**⚠️ CRITICAL:** If a behavior is not documented here, it may be lost during migration.

## Contract Methodology

- [ ] Source code analysis (static) - In Progress
- [ ] Runtime behavior observation (dynamic) - TBD
- [ ] Characterization tests (golden master, snapshot) - TBD
- [ ] Existing documentation review - Done (AGENTS.md, README.md)

**Last Updated:** 2025-12-26

---

## Subsystem: Tools (`packages/opencode/src/tool/`)

### Function: `BashTool.execute`

**Location:** `src/tool/bash.ts` (to be analyzed)  
**Signature:** `execute(params: BashParams, ctx: ToolContext): Promise<ToolResult>`

**Behavior:**
- Executes shell command in specified working directory
- Captures stdout, stderr, exit code
- Supports timeout cancellation
- Supports environment variable injection

**Inputs:**

| Parameter | Type | Constraints | Default | Notes |
|-----------|------|-------------|---------|-------|
| `command` | `string` | Required, non-empty | - | Shell command |
| `workdir` | `string?` | Optional, valid path | cwd | Working directory |
| `timeout` | `number?` | Optional, > 0 | 120000 | Milliseconds |
| `env` | `Record<string, string>?` | Optional | process.env | Environment |

**Outputs:**

| Return Type | Conditions | Notes |
|-------------|------------|-------|
| `ToolResult` | Always | Contains stdout, stderr, exitCode |

**Side Effects:**
- [ ] Filesystem: May create/modify/delete files
- [ ] Network: May make network requests
- [ ] Process: Spawns child process
- [ ] State: None

**Error Cases:**

| Error Condition | Error Type | Handling |
|----------------|------------|----------|
| Command not found | ProcessError | Return error in result |
| Timeout exceeded | TimeoutError | Kill process, return partial |
| Permission denied | PermissionError | Return error in result |

**Characterization Tests:**
- [ ] `test/tool/bash.test.ts::test_basic_command` - TBD
- [ ] `test/tool/bash.test.ts::test_timeout` - TBD
- [ ] `test/tool/bash.test.ts::test_workdir` - TBD

---

### Function: `ReadTool.execute`

**Location:** `src/tool/read.ts`  
**Signature:** `execute(params: ReadParams): Promise<ToolResult>`

**Behavior:**
- Reads file content from filesystem
- Supports line offset and limit
- Adds line numbers to output
- Handles binary files gracefully

**Inputs:**

| Parameter | Type | Constraints | Default | Notes |
|-----------|------|-------------|---------|-------|
| `path` | `string` | Required, absolute path | - | File path |
| `offset` | `number?` | Optional, >= 0 | 0 | Start line (0-based) |
| `limit` | `number?` | Optional, > 0 | 2000 | Max lines |

**Outputs:**

| Return Type | Conditions | Notes |
|-------------|------------|-------|
| `ToolResult` | Success | File content with line numbers |
| `ToolError` | File not found | Error message |

**Side Effects:**
- [ ] Filesystem: Read only
- [ ] None else

**Characterization Tests:**
- [ ] `test/tool/read.test.ts::*` - Existing tests

---

### Function: `EditTool.execute`

**Location:** `src/tool/edit.ts` (to be analyzed)  
**Signature:** `execute(params: EditParams): Promise<ToolResult>`

**Behavior:**
- Replaces oldString with newString in file
- Supports replaceAll flag
- Validates oldString exists exactly once (unless replaceAll)
- Creates backup/snapshot before edit

**Inputs:**

| Parameter | Type | Constraints | Default | Notes |
|-----------|------|-------------|---------|-------|
| `filePath` | `string` | Required, absolute | - | Target file |
| `oldString` | `string` | Required | - | Text to find |
| `newString` | `string` | Required | - | Replacement |
| `replaceAll` | `boolean?` | Optional | false | Replace all occurrences |

**Error Cases:**

| Error Condition | Error Type | Handling |
|----------------|------------|----------|
| oldString not found | EditError | Return error message |
| Multiple matches (replaceAll=false) | EditError | Return error message |
| File not found | FileError | Return error |

---

## Subsystem: Session (`packages/opencode/src/session/`)

### Function: `SessionManager.create`

**Behavior:**
- Creates new session with unique ID
- Initializes empty message history
- Persists to storage
- Returns session handle

### Function: `SessionManager.addMessage`

**Behavior:**
- Appends message to session
- Updates token count
- Triggers compaction if needed
- Persists changes

### Function: `SessionProcessor.stream`

**Behavior:**
- Sends messages to LLM provider
- Streams response chunks
- Handles tool calls
- Manages retry on failure

---

## Subsystem: Provider (`packages/opencode/src/provider/`)

### Function: `Provider.complete`

**Behavior:**
- Sends completion request to LLM
- Returns streaming response
- Handles authentication
- Manages rate limiting

---

## Edge Cases & Corner Cases

| Edge Case | Location | Behavior | Test Reference |
|-----------|----------|----------|----------------|
| Empty file read | read.ts | Returns empty content with line 1 | TBD |
| Binary file read | read.ts | Returns truncated/escaped | TBD |
| Edit file doesn't exist | edit.ts | Returns error | TBD |
| Bash command with quotes | bash.ts | Proper escaping | TBD |
| Session with 0 messages | session/*.ts | Valid empty session | TBD |
| Provider timeout | provider/*.ts | Retry then fail | TBD |

---

## State Machines & Workflows

### Workflow: Session Lifecycle

**States:**
1. `created` - Session initialized
2. `active` - Messages being exchanged
3. `processing` - LLM response in progress
4. `completed` - Session finished
5. `error` - Error state

**Transitions:**

| From State | Event | To State | Side Effects |
|------------|-------|----------|--------------|
| `created` | addMessage | `active` | Persist message |
| `active` | sendToLLM | `processing` | Start streaming |
| `processing` | responseComplete | `active` | Persist response |
| `processing` | error | `error` | Log error |
| `active` | close | `completed` | Finalize session |

---

## Validation Checklist

- [ ] All public functions documented
- [ ] All side effects listed
- [ ] All error cases documented
- [ ] All characterization tests referenced
- [ ] Edge cases covered

## Coverage Metrics

| Metric | Value | Target | Status |
|--------|-------|--------|--------|
| Functions Documented | ~10 | All public | ⚠️ In Progress |
| Characterization Tests | TBD | 1:1 | ❌ Not Started |
| Test Pass Rate | TBD | 100% | ❌ Not Started |

## Notes

**Phase 1 Action Items:**
1. Run OpenCode test suite to establish baseline
2. Add characterization tests for undocumented behavior
3. Document all tool implementations
4. Document all session operations
5. Document all provider interactions

**Next Steps:**
Complete behavioral extraction during Phase 1 (Reference System).
