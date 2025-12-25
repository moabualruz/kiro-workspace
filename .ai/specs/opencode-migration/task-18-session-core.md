# Task 18 — Session Core (Faithful Translation Audit)

**Status:** 🔄 ANALYSIS COMPLETE - 8/31 verified, 23 need architecture  
**Priority:** HIGH  
**Last Updated:** 2025-12-25  
**Blockers:** SESS-011 (Event Bus) + SESS-012 (SessionProcessor) are prerequisites

## Progress Summary

| Category | Status | Notes |
|----------|--------|-------|
| Data model (SESS-001) | ⚠️ PARTIAL | V2 message parts exist |
| CRUD APIs (SESS-002-007) | ❌ NEEDS WORK | Missing parent/child, fork, delete cascade |
| Event Bus (SESS-011) | ❌ **BLOCKER** | No reactive event system |
| SessionProcessor (SESS-012) | ❌ **BLOCKER** | No streaming orchestration |
| Tool lifecycle (SESS-013) | ✅ EXISTS | Status enum present |
| Token tracking (SESS-017-018) | ✅ EXISTS | Cache + reasoning tokens |

> Principle: **ADD NOT SUBTRACT** (OpenCode ∪ RiceCoder feature union)

## Summary

| Metric | Value |
|--------|-------|
| **Total Gaps** | 31 |
| **Critical** | 10 |
| **High** | 12 |
| **Medium** | 7 |
| **Low** | 2 |

---

## Scope & Sources

### OpenCode (source-of-truth behaviors)
- `projects/opencode/packages/opencode/src/session/index.ts`
- `projects/opencode/packages/opencode/src/session/processor.ts`

### RiceCoder (target implementation)
- `projects/ricecoder/crates/ricecoder-sessions/src/manager.rs`
- `projects/ricecoder/crates/ricecoder-sessions/src/session_manager.rs`
- Additional files: `models.rs`, `store.rs`, `router.rs`, `session_integration.rs`, `history.rs`, `background_agent.rs`, `performance_monitor.rs`, `share.rs`, `lib.rs`

---

## OpenCode: Session Core — Observed Behavior

### Session model (`Session.Info`)
Defined in `projects/opencode/packages/opencode/src/session/index.ts:38`:
- Identifiers: `id`, `projectID`, `directory`, optional `parentID`
- Metadata: `title`, `version`, `time.{created,updated,compacting?,archived?}`
- Optional: `summary` with additions/deletions/files/diffs, `revert` data, `share.url`

### CRUD APIs
- **Create**: `Session.create(options?)` with optional `{ parentID?, title? }`
- **Read**: `Session.get(sessionID)`
- **List**: `Session.list()` async generator
- **Delete**: `Session.remove(sessionID)` recursive (children, messages, parts), unshares, emits events

### Events
- `session.created`, `session.updated`, `session.deleted`
- `session.diff`, `session.error`

### Message/Part Persistence
- `Session.updateMessage(msg)` writes and emits event
- `Session.updatePart(part|{part,delta})` with delta support
- `Session.removeMessage/removePart` with events
- `Session.messages({sessionID, limit?})` streams in chronological order

### Token Usage & Cost
- `Session.getUsage({ model, usage, metadata? })`:
  - Cached tokens handling (anthropic/bedrock special-casing)
  - Tracks: `{ input, output, reasoning, cache: { read, write } }`
  - Computes cost with per-model pricing (decimal.js)

### LLM Stream Processing (`SessionProcessor`)
- Consumes `LLM.stream().fullStream`
- Handles: reasoning, text, tool lifecycle, step lifecycle, retry, cleanup
- Tool pipeline: `tool-input-start` → `tool-call` → `tool-result/error`
- Step lifecycle: `start-step` (snapshot) → `finish-step` (usage/cost/patch)

---

## RiceCoder: Session Core — Observed Behavior

### Data Model
- `Session`: `id`, `name`, `created_at`, `updated_at`, `status`, `context`, `history`, `background_agents`
- `SessionContext`: provider/model/mode, project_path, files, tenant_id
- `Message`: `id`, `role`, `parts`, `timestamp`, `metadata`
- Tool parts: `ToolInvocationPart`, `ToolResultPart` with status enum

### Managers (fragmented)
- `manager.rs`: Core CRUD, token tracking, auto-title
- `session_manager.rs`: TUI-facing, separate HashMap
- `router.rs`: Duplicates storage, routes messages
- `store.rs`: JSON persistence (not wired to managers)

---

## Gap Analysis

### SESS-001 (Critical) — Session data model parity missing
- **OpenCode**: `projectID`, `directory`, `parentID`, `version`, timing fields, summary, revert, share
- **RiceCoder**: Missing parent/child, revert, summary, share, version fields
- **Fix**: Extend session metadata for OpenCode fields

### SESS-002 (High) — `create(options)` API mismatch
- **OpenCode**: Default title prefixes, ISO timestamp, parentID support
- **RiceCoder**: Requires explicit name, no parent, no default scheme
- **Fix**: Add OpenCode-compatible create with defaults

### SESS-003 (High) — Parent/child session graph missing
- **OpenCode**: `parentID`, `children()`, recursive delete
- **RiceCoder**: No relationship
- **Fix**: Implement parent-child with cascade delete

### SESS-004 (High) — `fork(sessionID, messageID?)` missing
- **OpenCode**: Creates new session, clones messages to cutoff
- **RiceCoder**: No fork
- **Fix**: Add fork capability

### SESS-005 (High) — Atomic session update missing
- **OpenCode**: `update(id, editor)` with timestamp refresh + events
- **RiceCoder**: Replace entire struct, no events
- **Fix**: Add atomic update with eventing

### SESS-006 (Medium) — `touch(sessionID)` missing
- **Fix**: Add touch helper for activity tracking

### SESS-007 (Critical) — Delete semantics incomplete
- **OpenCode**: Removes children, share, messages, parts, emits events
- **RiceCoder**: Only removes from map
- **Fix**: Full deletion contract with cascade

### SESS-008 (Critical) — No incremental part storage
- **OpenCode**: Parts have IDs, delta updates
- **RiceCoder**: Parts in Vec, no IDs, no delta
- **Fix**: Add stable part IDs + delta protocol

### SESS-009 (High) — Message CRUD gaps
- **OpenCode**: updateMessage, removeMessage with events
- **RiceCoder**: Push to history only
- **Fix**: Add message CRUD with events

### SESS-010 (Critical) — Part CRUD gaps
- **OpenCode**: Part lifecycle updates, tool-call mapping
- **RiceCoder**: No part-level hooks
- **Fix**: Add part CRUD with tool correlation

### SESS-011 (Critical) — No event bus
- **OpenCode**: Bus.publish for all lifecycle events
- **RiceCoder**: Only background agent events
- **Fix**: Implement session/message/part events

### SESS-012 (Critical) — No SessionProcessor
- **OpenCode**: Streaming orchestration, tool execution, retry
- **RiceCoder**: No streaming processor
- **Fix**: Build streaming processor layer

### SESS-013 (Critical) — Tool lifecycle missing
- **OpenCode**: pending → running → completed/error with timing
- **RiceCoder**: Status enum exists but not orchestrated
- **Fix**: Add tool execution pipeline

### SESS-014 (High) — Doom loop detection missing
- **OpenCode**: Threshold=3, permission ask/deny
- **RiceCoder**: No detection
- **Fix**: Add repetition detection + permission flow

### SESS-015 (High) — Snapshot/patch tracking missing
- **OpenCode**: Workspace snapshots on step-start, patch parts
- **RiceCoder**: No concept
- **Fix**: Add snapshot/patch artifacts

### SESS-016 (High) — Step lifecycle parts missing
- **OpenCode**: step-start, step-finish with reason/tokens/cost
- **RiceCoder**: No step concept
- **Fix**: Add step parts + finish reason

### SESS-017 (Medium) — Token usage semantics mismatch
- **OpenCode**: Provider-reported, cached tokens, reasoning tokens
- **RiceCoder**: tiktoken estimation only
- **Fix**: Use provider usage as primary

### SESS-018 (Medium) — Cost accounting mismatch
- **OpenCode**: Cache read/write costs
- **RiceCoder**: Static pricing, no cache costs
- **Fix**: Add full cost model

### SESS-019 (High) — Retry/backoff missing
- **Fix**: Add retry policy with backoff

### SESS-020 (High) — Busy/retry status mismatch
- **OpenCode**: busy, retry states
- **RiceCoder**: Active/Paused/Archived
- **Fix**: Add processing states

### SESS-021 (Medium) — Identifier ordering mismatch
- **OpenCode**: Monotonic IDs for ordering
- **RiceCoder**: UUIDs, no chronological order
- **Fix**: Add ordering keys

### SESS-022 (Medium) — messages() API mismatch
- **OpenCode**: Streaming with limit
- **RiceCoder**: Embedded in session
- **Fix**: Add retrieval API with limit

### SESS-023 (High) — Session diff storage missing
- **Fix**: Add diff artifact storage + events

### SESS-024 (High) — Session initialize missing
- **OpenCode**: Init command injection
- **Fix**: Add initialization hook

### SESS-025 (Medium) — Plugin hooks missing
- **Fix**: Add extension points

### SESS-026 (Critical) — Finalization cleanup missing
- **OpenCode**: Marks incomplete tools as error on exit
- **Fix**: Add guaranteed finalization

### SESS-027 (High) — Multiple overlapping managers
- **Fix**: Consolidate to single source of truth

### SESS-028 (High) — Persistence not wired
- **Fix**: Integrate store into lifecycle

### SESS-029 (Medium) — Tool metadata richness mismatch
- **OpenCode**: attachments, title, raw input
- **Fix**: Extend tool part schemas

### SESS-030 (Critical) — Delta streaming not representable
- **OpenCode**: Reasoning/text deltas
- **RiceCoder**: Whole strings only
- **Fix**: Add streaming-friendly parts

### SESS-031 (High) — Session error event missing
- **Fix**: Add error event emission

---

## RiceCoder-Only Features (KEEP)

- Encrypted persistence + enterprise encryption & backups
- Sharing with RBAC/audit/governance
- Tenant isolation support (`tenant_id`)
- Background agent execution & completion events
- Performance monitoring hooks

---

## Implementation Priority

1. **SESS-012** - SessionProcessor (Critical - core streaming)
2. **SESS-011** - Event bus (Critical - enables reactivity)
3. **SESS-008** - Part storage with IDs (Critical - streaming prereq)
4. **SESS-013** - Tool lifecycle (Critical - tool execution)
5. **SESS-026** - Finalization (Critical - cleanup)
6. **SESS-030** - Delta streaming (Critical - UX)
7. **SESS-001** - Data model parity (Critical - foundation)
8. **SESS-007** - Delete semantics (Critical - data integrity)
9. **SESS-010** - Part CRUD (Critical - incremental updates)
10. **SESS-027** - Consolidate managers (High - architecture)
