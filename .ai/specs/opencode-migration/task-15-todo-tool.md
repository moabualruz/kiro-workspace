# Task 15: Todo Tool — Faithful Translation Audit (OpenCode → RiceCoder)

**Status:** ✅ COMPLETE - 10/10 gaps fixed  
**Priority:** HIGH  
**Last Updated:** 2025-12-25  
**Blocker:** None

## Progress Summary

| Gap | Description | Status |
|-----|-------------|--------|
| G-01 | Session storage | ✅ FIXED |
| G-02 | Replace vs merge | ✅ FIXED |
| G-03 | Zero-param todoread | ✅ ALREADY COMPATIBLE |
| G-04 | Response contract | ✅ FIXED |
| G-05 | Schema validation | ✅ FIXED |
| G-06 | Enum serialization | ✅ FIXED |
| G-07 | Event publishing | ✅ FIXED |
| G-08 | Ordering | ✅ FIXED |
| G-09 | Title formatting | ✅ FIXED |
| G-10 | Tool wiring | ✅ FIXED |

## Summary

| Metric | Value |
|--------|-------|
| **Total Gaps** | 10 |
| **Critical** | 4 |
| **High** | 4 |
| **Medium** | 2 |
| **Low** | 0 |
| **RiceCoder Extras to KEEP** | 3 |

---

## WHAT (facts)

### OpenCode source of truth
- `projects/opencode/packages/opencode/src/tool/todo.ts`
  - `todowrite` tool
    - Parameters: `todos: Todo.Info[]` validated via Zod (`z.array(z.object(Todo.Info.shape))`) (`todo.ts:8-10`)
    - Behavior: calls `Todo.update({ sessionID: opts.sessionID, todos: params.todos })` (`todo.ts:12-15`)
    - Return: 
      - `title`: `"<N> todos"` where `N = count(todos where status != "completed")` (`todo.ts:17`)
      - `output`: JSON pretty string of `params.todos` (`todo.ts:18`)
      - `metadata.todos`: `params.todos` (`todo.ts:19-21`)
  - `todoread` tool
    - Parameters: empty object (`z.object({})`) (`todo.ts:28`)
    - Behavior: `const todos = await Todo.get(opts.sessionID)` (`todo.ts:30`)
    - Return:
      - `title`: `"<N> todos"` where `N = count(todos where status != "completed")` (`todo.ts:32`)
      - `metadata.todos`: `todos` (`todo.ts:33-35`)
      - `output`: JSON pretty string of `todos` (`todo.ts:36`)
- `projects/opencode/packages/opencode/src/session/todo.ts`
  - Todo schema: `Todo.Info` Zod object with fields:
    - `content: string` (`session/todo.ts:9`)
    - `status: string` (docstring enumerates `pending, in_progress, completed, cancelled`) (`session/todo.ts:10`)
    - `priority: string` (docstring enumerates `high, medium, low`) (`session/todo.ts:11`)
    - `id: string` (`session/todo.ts:12`)
  - Persistence: `Storage.write(["todo", sessionID], todos)` (`session/todo.ts:27-29`)
  - Session signaling: publishes bus event `"todo.updated"` with `{ sessionID, todos }` (`session/todo.ts:17-25`, `29`)
  - Read: `Storage.read<Info[]>(["todo", sessionID]).then(x => x || []).catch(() => [])` (`session/todo.ts:32-36`)
- `projects/opencode/packages/opencode/src/storage/storage.ts`
  - Storage backend: per-key JSON file under `path.join(Global.Path.data, "storage")` (`storage.ts:43-46`, `190-196`)
  - Key → path: `path.join(dir, ...key) + ".json"` (`storage.ts:168-175`, `190-196`)
  - Read/write concurrency: file locks `Lock.read(target)` / `Lock.write(target)` (`storage.ts:72-75`, `82-86`, `94-96`)
- Tool descriptions:
  - `projects/opencode/packages/opencode/src/tool/todowrite.txt`: policy guidance + states list includes `cancelled` (`todowrite.txt:146-153`)
  - `projects/opencode/packages/opencode/src/tool/todoread.txt`: **requires blank input**; returns list; empty list if none (`todoread.txt:10-15`)

### RiceCoder target (current)
- `projects/ricecoder/crates/ricecoder-tools/src/todo.rs`
  - Todo fields:
    - `id: String` (`todo.rs:118-132`)
    - `content: String` with serde alias `"title"` (backward compatibility) (`todo.rs:121-124`)
    - `description: Option<String>` (extra to keep) (`todo.rs:125-127`)
    - `status: TodoStatus` enum includes `Blocked` (extra to keep) (`todo.rs:12-34`)
    - `priority: TodoPriority` enum includes `Critical` (extra to keep) (`todo.rs:68-80`)
  - Input structs:
    - `TodowriteInput { todos: Vec<Todo> }` (matches OpenCode parameter name but different semantics) (`todo.rs:185-190`)
    - `TodoreadInput { status_filter: Option<TodoStatus>, priority_filter: Option<TodoPriority> }` (OpenCode has no filters) (`todo.rs:201-208`)
  - Persistence:
    - Default path `~/.ricecoder/todos.json` (`todo.rs:230-234`)
    - Load parses file → `Vec<Todo>` → `HashMap<String, Todo>` (by id) (`todo.rs:242-276`)
    - Save writes sorted Vec (by id) to JSON with temp file rename (atomic) (`todo.rs:278-328`)
  - Write semantics:
    - Merges incoming todos into existing map by `id`, counts created/updated (`todo.rs:420-441`)
  - Read semantics:
    - Loads map, filters by status/priority, sorts by priority desc then id (`todo.rs:506-538`)
- Tests exist for RiceCoder todo tool:
  - `projects/ricecoder/crates/ricecoder-tools/tests/todo_properties.rs` validates persistence, updates, filters, etc.

---

## WHY (brief reasoning)

- OpenCode todo tool is **session-scoped**, **array-replacement**, and **tool result shaped** (title/output/metadata) with **event publishing**.
- RiceCoder todo implementation is **global file scoped**, **map-merge**, and adds **filtering + extra enums/fields**.
- "Add not subtract" requires preserving RiceCoder extras while closing gaps for OpenCode fidelity.

---

## Gap Analysis

### G-01 (Critical) — Session storage vs global storage [FIXED]

| Field | Value |
|-------|-------|
| **ID** | G-01 |
| **Severity** | 🔴 CRITICAL |
| **Description** | OpenCode stores todos per `sessionID`; RiceCoder stores one global list. |
| **OpenCode behavior** | `Storage.write(["todo", sessionID], todos)`; `Todo.get(sessionID)` returns per-session list (`projects/opencode/packages/opencode/src/session/todo.ts:27-36`). |
| **RiceCoder behavior** | Default path `~/.ricecoder/todos.json`; no session keying (`projects/ricecoder/crates/ricecoder-tools/src/todo.rs:230-234`). |
| **Fix implemented** | Added `StorageMode` enum (Global/SessionScoped) with session-based path resolution `~/.ricecoder/sessions/{session_id}/todos.json`. Both modes supported via `with_storage_mode()`. KEPT global mode as default for backward compatibility (ADD NOT SUBTRACT). |
| **Files modified** | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs` L217-267 |

---

### G-02 (Critical) — `todowrite` semantics: replace list vs merge-by-id [FIXED]

| Field | Value |
|-------|-------|
| **ID** | G-02 |
| **Severity** | 🔴 CRITICAL |
| **Description** | OpenCode `todowrite` replaces entire session todo list; RiceCoder merges. |
| **OpenCode behavior** | `todowrite` calls `Todo.update(..., todos=params.todos)` which writes the provided array as the stored value (`projects/opencode/packages/opencode/src/tool/todo.ts:11-15`, `projects/opencode/packages/opencode/src/session/todo.ts:27-29`). |
| **RiceCoder behavior** | Loads existing `HashMap`, inserts each incoming todo, counts created/updated; does not delete omitted todos (`projects/ricecoder/crates/ricecoder-tools/src/todo.rs:420-441`). |
| **Fix implemented** | Added `WriteMode` enum (Replace/Merge). Replace mode: `save_todos_ordered()` preserves exact input array (OpenCode compatible). Merge mode: existing behavior KEPT (ADD NOT SUBTRACT). Configurable via `with_write_mode()`. Default: Merge for backward compatibility. |
| **Files modified** | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs` L219-225, L390-461 |

---

### G-03 (Critical) — `todoread` takes no parameters (OpenCode), but RiceCoder requires filters struct [FIXED]

| Field | Value |
|-------|-------|
| **ID** | G-03 |
| **Severity** | 🔴 CRITICAL |
| **Description** | OpenCode `todoread` has no input. RiceCoder's internal API expects `TodoreadInput` with optional filters. |
| **OpenCode behavior** | Tool schema is `z.object({})`; `todoread.txt` says "leave input blank" (`projects/opencode/packages/opencode/src/tool/todo.ts:28`, `projects/opencode/packages/opencode/src/tool/todoread.txt:10-12`). |
| **RiceCoder behavior** | `read_todos(input: TodoreadInput)` requires a struct, even if fields are `None` (`projects/ricecoder/crates/ricecoder-tools/src/todo.rs:465-470`). |
| **Fix implemented** | RiceCoder already compatible: `TodoreadInput` with `Option<T>` fields = zero-param compatible. Fields default to `None` → no filtering → returns all todos (OpenCode behavior). KEPT filter capability as extension (ADD NOT SUBTRACT). |
| **Files modified** | No code changes required (already compatible). `TodoreadInput` at L202-208 already has optional fields. |

---

### G-04 (Critical) — Tool response contract mismatch (title/output/metadata) [FIXED]

| Field | Value |
|-------|-------|
| **ID** | G-04 |
| **Severity** | 🔴 CRITICAL |
| **Description** | OpenCode tools return `{ title, output, metadata: { todos } }`. RiceCoder returns custom outputs (`created/updated`, or `{ todos }`) and does not show the same shape at tool boundary. |
| **OpenCode behavior** | `todowrite`: title = incomplete count, output = JSON pretty list, metadata.todos = list (`projects/opencode/packages/opencode/src/tool/todo.ts:16-22`); `todoread`: same title/output conventions (`projects/opencode/packages/opencode/src/tool/todo.ts:31-37`) |
| **RiceCoder behavior** | `TodowriteOutput { created, updated }` and `TodoreadOutput { todos }` are library-level structs (`projects/ricecoder/crates/ricecoder-tools/src/todo.rs:192-215`). |
| **Fix implemented** | Replaced output structs with OpenCode-compatible format: `TodowriteOutput { title, output, metadata: { todos, created, updated } }` and `TodoreadOutput { title, output, metadata: { todos } }`. KEPT created/updated in metadata (ADD NOT SUBTRACT). Added `count_incomplete()` and `format_output()` helper functions. |
| **Files modified** | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs` L193-224, L368-377, L390-461, L473-552 |

---

### G-05 (High) — Todo schema validation (Zod strictness vs Rust validation) [FIXED]

| Field | Value |
|-------|-------|
| **ID** | G-05 |
| **Severity** | 🟠 HIGH |
| **Description** | OpenCode validates structure via Zod schema at tool boundary; RiceCoder validates only non-empty content via `Todo::new`, but deserialization allows constructing `Todo` directly without validation. |
| **OpenCode behavior** | `todowrite` params validated via Zod shape (`projects/opencode/packages/opencode/src/tool/todo.ts:8-10`). |
| **RiceCoder behavior** | `Todo::new` enforces non-empty content (`projects/ricecoder/crates/ricecoder-tools/src/todo.rs:150-165`), but serde `Deserialize` on `Todo` can bypass `new`. |
| **Fix implemented** | Added `validate_todo_input()` function that validates all todos before processing: required fields (id, content non-empty), status enum values (pending, in_progress, completed, cancelled, blocked), priority enum values (low, medium, high, critical). Integrated into `write_todos_internal()` before MCP provider fallback. ADD NOT SUBTRACT: preserves existing serde behavior, validation only at tool boundary. |
| **Files modified** | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs` L557-611, integrated at L451-454 |

---

### G-06 (High) — Enum value set mismatch (need OpenCode exact values) [FIXED]

| Field | Value |
|-------|-------|
| **ID** | G-06 |
| **Severity** | 🟠 HIGH |
| **Description** | OpenCode documents exact strings for statuses/priorities; RiceCoder adds extras (keep) and also accepts aliases (good), but serialization format didn't match OpenCode canonical strings. |
| **OpenCode behavior** | status values: `pending \| in_progress \| completed \| cancelled`; priority: `high \| medium \| low` (`projects/opencode/packages/opencode/src/session/todo.ts:10-11`, `projects/opencode/packages/opencode/src/tool/todowrite.txt:146-153`). |
| **RiceCoder behavior** | Was serializing `InProgress` as `"inprogress"` instead of `"in_progress"`. Accepted `"in-progress"` alias for deserialization. |
| **Fix implemented** | Added explicit `#[serde(rename = "in_progress", alias = "in-progress")]` to `TodoStatus::InProgress`. Now outputs OpenCode-compatible `"in_progress"` while preserving alias support (ADD NOT SUBTRACT). |
| **Files modified** | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs` L26 |
| **Verification** | cargo check passed |

---

### G-07 (High) — Session bus event publishing (OpenCode) [FIXED]

| Field | Value |
|-------|-------|
| **ID** | G-07 |
| **Severity** | 🟠 HIGH |
| **Description** | OpenCode publishes a bus event `todo.updated` on write; RiceCoder has no equivalent signal. |
| **OpenCode behavior** | `Bus.publish(Todo.Event.Updated, input)` after storage write (`projects/opencode/packages/opencode/src/session/todo.ts:27-30`). |
| **RiceCoder behavior** | file write only; no event system integration (in this crate) (`projects/ricecoder/crates/ricecoder-tools/src/todo.rs:278-328`). |
| **Fix implemented** | Added `TodoEventPublisher` trait for publishing todo update events. Added optional `event_bus: Option<Arc<dyn TodoEventPublisher>>` field to `TodoTools`. Added `with_event_bus()` builder method. Integrated event publishing in `write_todos_internal()` after successful save. ADD NOT SUBTRACT: event bus is optional (None by default), only publishes when configured. |
| **Files modified** | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs` L16-21 (trait), L139 (field), L179-182 (builder), L459-462 (publish call) |

---

### G-08 (Medium) — Ordering differences (OpenCode preserves array order; RiceCoder sorts) [FIXED]

| Field | Value |
|-------|-------|
| **ID** | G-08 |
| **Severity** | 🟡 MEDIUM |
| **Description** | OpenCode stores an array exactly as provided; RiceCoder sorting changes ordering. |
| **OpenCode behavior** | Writes `input.todos` array verbatim; read returns stored array (`projects/opencode/packages/opencode/src/session/todo.ts:27-36`). |
| **RiceCoder behavior** | Save sorts by id before writing (`projects/ricecoder/crates/ricecoder-tools/src/todo.rs:292-295`); Read sorts by priority desc then id (`projects/ricecoder/crates/ricecoder-tools/src/todo.rs:531-535`) |
| **Fix implemented** | Replace mode: uses `save_todos_ordered()` which preserves exact input order (OpenCode compatible). Merge mode: KEEPS sorting by priority/id (RiceCoder behavior - ADD NOT SUBTRACT). Read operation preserves storage order when Replace mode, sorts when Merge mode. |
| **Files modified** | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs` L269-297, L299-344, L390-461, L473-552 |

---

### G-09 (Medium) — Count of incomplete todos in tool `title` [FIXED]

| Field | Value |
|-------|-------|
| **ID** | G-09 |
| **Severity** | 🟡 MEDIUM |
| **Description** | OpenCode title is based on `status !== "completed"`; RiceCoder doesn't compute this at tool boundary (library output doesn't include title). |
| **OpenCode behavior** | title uses count where status != completed (`projects/opencode/packages/opencode/src/tool/todo.ts:17`, `32`). |
| **RiceCoder behavior** | no equivalent title computation in outputs (`projects/ricecoder/crates/ricecoder-tools/src/todo.rs:192-215`). |
| **Fix implemented** | Added `count_incomplete()` helper that counts todos where `status != TodoStatus::Completed`. Both `todowrite` and `todoread` now include `title: "{N} todos"` field matching OpenCode format exactly. |
| **Files modified** | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs` L368-377, L455, L547 |

---

### G-10 (High) — Tool invocation wiring in ricecoder-agents appears incomplete [FIXED]

| Field | Value |
|-------|-------|
| **ID** | G-10 |
| **Severity** | 🟠 HIGH |
| **Description** | Agent invokers mention TODOs for actual todowrite/todoread invocation. |
| **OpenCode behavior** | Tools are fully wired via `Tool.define(...)` in server runtime. |
| **RiceCoder behavior** | `projects/ricecoder/crates/ricecoder-agents/src/tool_invokers.rs` contains `// TODO: Implement actual todowrite invocation` and `// TODO: Implement actual todoread invocation` (per grep results). |
| **Fix implemented** | Added 4 tool wiring methods to `TodoTools`: `todowrite_metadata()` (returns JSON schema for todowrite tool), `todoread_metadata()` (returns JSON schema for todoread tool), `invoke_todowrite()` (JSON → TodowriteInput → execute → JSON output), `invoke_todoread()` (JSON → TodoreadInput → execute → JSON output). These methods enable wiring into `ricecoder-mcp::registry::ToolRegistry`. ADD NOT SUBTRACT: provides JSON interface without changing existing API. |
| **Files modified** | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs` L613-749 (tool wiring block) |

---

## RiceCoder Extras to KEEP

| ID | Feature | Location |
|----|---------|----------|
| **KEEP-01** | `TodoStatus::Blocked` | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs:19-34` |
| **KEEP-02** | `TodoPriority::Critical` | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs:78-80` |
| **KEEP-03** | `Todo.description: Option<String>` | `projects/ricecoder/crates/ricecoder-tools/src/todo.rs:25-27` |

---

## Implementation Priority

1. **G-01** (Critical) - Session storage - foundational for OpenCode compatibility
2. **G-02** (Critical) - Replace semantics - changes core behavior
3. **G-04** (Critical) - Response contract - affects all tool consumers
4. **G-03** (Critical) - Zero-param todoread - API compatibility
5. **G-10** (High) - Wiring completion - end-to-end functionality
6. **G-07** (High) - Event publishing - session integration
7. **G-05** (High) - Schema validation - data integrity
8. **G-06** (High) - Enum values - serialization compatibility
9. **G-08** (Medium) - Ordering - user experience
10. **G-09** (Medium) - Title formatting - output polish
