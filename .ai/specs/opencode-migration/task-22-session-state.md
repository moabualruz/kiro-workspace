# Task 22 — Session State (Faithful Translation Audit)

**Status:** 🔄 PARTIAL - 83% pre-existing, 8 critical gaps remain  
**Priority:** HIGH  
**Last Updated:** 2025-12-25

## Progress Summary

| Gap | Description | Status |
|-----|-------------|--------|
| SSTATE-001 | File locking | ❌ PENDING |
| SSTATE-002 | Atomic writes | ❌ PENDING |
| SSTATE-003 | Granular persistence | ❌ PENDING |
| SSTATE-004 | Migrations | ❌ PENDING |
| SSTATE-005 | Runtime state (busy/retry) | ✅ EXISTS (runtime_state.rs) |
| SSTATE-006 | Retry policy | ✅ EXISTS (retry_policy.rs) |
| SSTATE-007 | Revert integration | ❌ PENDING |
| SSTATE-008 | Timing fields | ❌ PENDING |
| SSTATE-009 | Error mapping | ❌ PENDING |
| SSTATE-010 | Recovery (quarantine) | ❌ PENDING |
| SSTATE-011 | File naming | ✅ N/A |

**Pre-existing features (83%):**
- Runtime state manager with Idle/Busy/Retry
- Retry policy with exponential backoff + header parsing
- Git snapshot system (track/restore/diff/revert)
- Session encryption (standard + enterprise)
- OpenCode V2 message parts

> Principle: **ADD NOT SUBTRACT** (OpenCode ∪ RiceCoder feature union)

## Scope & Sources

### OpenCode (source-of-truth behaviors)
- `projects/opencode/packages/opencode/src/session/index.ts` (session persistence integration)
- `projects/opencode/packages/opencode/src/storage/storage.ts` (storage/persistence layer)
- Supporting state files (used by session loop / state machine):
  - `projects/opencode/packages/opencode/src/session/status.ts`
  - `projects/opencode/packages/opencode/src/session/retry.ts`
  - `projects/opencode/packages/opencode/src/session/revert.ts`
  - `projects/opencode/packages/opencode/src/util/lock.ts`
  - `projects/opencode/packages/opencode/src/global/index.ts`
  - `projects/opencode/packages/opencode/src/session/prompt.ts`

### RiceCoder (target implementation)
- Requested but **missing in repo**:
  - `projects/ricecoder/crates/ricecoder-sessions/src/persistence.rs` (NOT FOUND)
- Present and relevant:
  - `projects/ricecoder/crates/ricecoder-sessions/src/store.rs`
  - `projects/ricecoder/crates/ricecoder-sessions/src/models.rs`
  - `projects/ricecoder/crates/ricecoder-sessions/src/manager.rs`

## OpenCode — Observed Behavior

### A) Persistence directory + layout

- Base dir: `Global.Path.data` via XDG (`projects/opencode/packages/opencode/src/global/index.ts`).
- Storage root: `path.join(Global.Path.data, "storage")`.
- Files are JSON on disk; storage API uses **array keys** mapped to a path with `.json` suffix.

**Key → file mapping** (from `Storage.read/write/update/remove`):
- `target = <storage_dir>/<key[0]>/<key[1]>/.../<key[n]>.json`

**Known key prefixes (Session uses these)**
- Session info: `['session', projectID, sessionID]`
- Session diffs: `['session_diff', sessionID]`
- Messages: `['message', sessionID, messageID]`
- Parts: `['part', messageID, partID]`
- Shares: `['share', sessionID]`

### B) Storage semantics (write/update/read/remove/list)

**Locking (in-process only)**
- `Storage.read()` acquires `Lock.read(target)`.
- `Storage.write()` and `Storage.update()` acquire `Lock.write(target)`.
- `Lock` is implemented as an in-memory map (no OS file locks), so it coordinates access **within one OpenCode process**, not across multiple processes.
- Writers are prioritized over readers.

**Atomicity / durability**
- `Storage.update()` performs read-modify-write on a single JSON file.
- There is no explicit temp-file + rename strategy in `storage.ts`.
- There is no multi-file transaction model.

**Error mapping**
- ENOENT in read/update/write/remove is translated to `Storage.NotFoundError`.

**Listing**
- `Storage.list(prefix)` scans the filesystem under `<storage_dir>/<prefix...>` and returns keys for `*.json` files.

### C) Migrations and recovery

**Migration runner**
- Storage has a `MIGRATIONS[]` array and a `migration` marker file stored at `<storage_dir>/migration`.
- On first call to storage, it:
  - reads current migration index (defaults to 0)
  - runs each migration sequentially
  - writes the new migration index back
- If a migration fails, it logs and continues; it still advances the migration file.

**Observed migrations in `storage.ts`**
- Migration 0: migrates earlier “project storage/session/info/message/part” layout into new `session/`, `message/`, `part/` under the new storage dir; derives `projectID` from git root commit.
- Migration 1: extracts `session.summary.diffs` into `session_diff/<session_id>.json` and normalizes session summary additions/deletions.

### D) Session model persistence and transitions

**Persistent session record (`Session.Info`)**
Stored at `['session', projectID, sessionID]`.
Fields include:
- identity: `id`, `projectID`, `directory`, `parentID?`
- metadata: `title`, `version`
- time: `created`, `updated`, optional `compacting`, optional `archived`
- optional: `summary{additions,deletions,files,diffs?}`, `share{url}`, `revert{messageID,partID?,snapshot?,diff?}`

**Create**
- `Session.createNext()` constructs a new `Session.Info` and `Storage.write()`s it.
- It publishes `session.created`, then publishes `session.updated`.
- It may auto-share (config/flag dependent), and if it succeeds it updates `session.share`.

**Update**
- `Session.update(id, editor)` calls `Storage.update()` and always refreshes `time.updated = Date.now()`.
- It publishes `session.updated`.

**Delete**
- `Session.remove(sessionID)`:
  - recursively deletes child sessions (by scanning all sessions in project)
  - unshares
  - deletes all messages and all parts
  - removes the session record
  - emits `session.deleted`

**Fork**
- `Session.fork({sessionID, messageID?})` creates a new session then copies messages/parts up to a cutoff.

### E) Busy state, retry state, and revert state

**Busy/idle/retry state (ephemeral, per-process)**
- `SessionStatus.Info` is an in-memory record keyed by `sessionID` via `Instance.state()`.
- Status values:
  - `idle`
  - `busy`
  - `retry { attempt, message, next }`
- `SessionStatus.set()` publishes `session.status` events, and deletes state entry when set to idle.

**Retry policy (pure functions + sleep)**
- Delay rules in `SessionRetry.delay(attempt, error?)`:
  - respects response headers: `retry-after-ms` or `retry-after` (seconds or HTTP date)
  - otherwise exponential backoff: initial 2000ms, factor 2
  - capped at 30 seconds when no headers
- `SessionRetry.retryable(error)` detects retryable provider errors and returns a user-facing message.

**Revert (workspace state + message/part truncation)**
- `SessionRevert.revert({sessionID, messageID, partID?})`:
  - asserts not busy
  - walks all session messages/parts to compute a revert point
  - collects subsequent `patch` parts for `Snapshot.revert(patches)`
  - ensures a tracked snapshot exists (`Snapshot.track()`), then computes a diff (`Snapshot.diff(snapshot)`)
  - persists revert metadata to `session.revert` via `Session.update()`
- `SessionRevert.cleanup(session)`:
  - removes messages after `session.revert.messageID`
  - optionally removes parts after `session.revert.partID` in the final preserved message
  - clears `session.revert`
- `SessionPrompt.prompt()` calls `SessionRevert.cleanup(session)` before accepting a new user prompt.

## RiceCoder — Observed Behavior

### A) Persistence directory + layout

**SessionStore directories**
- Sessions: `~/.ricecoder/sessions/` (each session is a single file: `<id>.json`)
- Archive: `~/.ricecoder/sessions/archive/` (archived/deleted sessions)
- Backup: `~/.ricecoder/sessions/backup/` (enterprise backups)

**On-disk file granularity**
- A single session file contains the entire session object:
  - session metadata
  - full message history (`Vec<Message>`)
  - background agent list

### B) Session file format

**Plaintext (no encryption)**
- The session file is `serde_json::to_string_pretty(&session)`.

**Standard encryption**
- The session file is JSON-serialized `EncryptedData`.

**Enterprise encryption (customer-managed keys)**
- The session file is a JSON object:
  - `encrypted_session: EncryptedData`
  - `encrypted_key: EncryptedData` (customer key encrypted with master key)

### C) Write/update/delete semantics

- `SessionStore.save(session)`:
  - serializes then calls `std::fs::write(path, data_to_write)`.
  - No explicit temp-file+rename.
  - No lock (neither in-memory nor OS-level).
- `SessionStore.load(session_id)`:
  - reads file to string; decrypts (if configured); deserializes.
- `SessionStore.delete(session_id)`:
  - copies file content into archive path, then removes original.

### D) Recovery / cleanup / backups

- `SessionStore.list()`:
  - reads all `*.json` in sessions_dir and attempts to deserialize `Session` (note: this path does not attempt decryption unless session store was configured with encryption; deserialization failures are logged and skipped).
- `cleanup_stale_sessions()`:
  - loads each session and checks `session.updated_at` against threshold.
  - on load errors, it *may delete* the file (best-effort cleanup of “corrupted session file”).

**Enterprise backup / restore**
- Can create a tar.gz snapshot of sessions + archive + metadata, optionally encrypting the archive payload.
- Uses `tokio::process::Command` with external `tar` binary.
- Restore copies extracted files back into the sessions/archive directories.

### E) Session “state” model

**Persisted state**
- `Session.status` is a persisted enum: `Active | Paused | Archived`.

**Tool state**
- `ToolStatus` exists (`Pending | Running | Complete | Error | Cancelled`) in the persisted message-part model.

**Missing parity**
- No persisted equivalent of OpenCode’s `Session.Info.time.{compacting,archived}` timestamps.
- No ephemeral `busy/retry/idle` state model used to coordinate prompt loops.
- No revert metadata model or workspace snapshot integration.

## Gap Analysis (ADD NOT SUBTRACT)

> Each gap documents: severity, OpenCode behavior, RiceCoder behavior, fix required.

### SSTATE-001 (Critical) — File locking / concurrent access control
- **OpenCode**: In-process RW lock per file path (`Lock.read/write`), writer-prioritized.
- **RiceCoder**: No locks; concurrent writers can corrupt or interleave writes.
- **Fix required**:
  - Add lock strategy for session persistence operations.
  - Minimum parity: in-process lock (like OpenCode).
  - Recommended: add **cross-process** locking (OpenCode does not have it, but RiceCoder should add it without breaking OpenCode parity).

### SSTATE-002 (Critical) — Atomic write strategy
- **OpenCode**: Single-file writes guarded by in-process lock; no explicit temp+rename in `storage.ts`.
- **RiceCoder**: `std::fs::write()` directly to final path; can produce partial files on crash.
- **Fix required**:
  - Implement write-atomic (write temp file + fsync if needed + rename) for session files (and archive/metadata as applicable).
  - Preserve existing encryption behavior (encrypt then atomically write ciphertext JSON).

### SSTATE-003 (High) — Persistence granularity mismatch (session vs message/part)
- **OpenCode**: Session info, messages, and parts are stored as separate files, enabling incremental updates.
- **RiceCoder**: Entire session history is stored in one file; any small update rewrites the full file.
- **Fix required**:
  - Add support for OpenCode-style granular persistence OR a compatible abstraction that can emulate:
    - `updateMessage`
    - `updatePart` (with delta)
    - `removeMessage/removePart`
  - Keep RiceCoder’s “single-file session export” as an additional capability.

### SSTATE-004 (High) — Schema evolution / migration
- **OpenCode**: Explicit migrations with a monotonic migration index file.
- **RiceCoder**: No migration index; schema changes rely on serde compatibility.
- **Fix required**:
  - Add a migration mechanism for persisted sessions (at least for breaking changes).
  - Ensure migrations can run without losing encrypted sessions.

### SSTATE-005 (High) — Session status model parity (busy/retry/idle)
- **OpenCode**: Ephemeral status (`idle|busy|retry`) per session, emitted on bus.
- **RiceCoder**: Persisted status (`Active|Paused|Archived`) but no busy/retry state.
- **Fix required**:
  - Add a parallel “runtime state” channel (in-memory) that supports `idle/busy/retry`.
  - Do not remove existing persisted `SessionStatus` (keep both).

### SSTATE-006 (High) — Retry policy parity
- **OpenCode**: Retry delay honors `retry-after-ms`/`retry-after` headers and applies exponential backoff.
- **RiceCoder**: No equivalent retry policy in sessions persistence layer.
- **Fix required**:
  - Add retry policy utilities compatible with OpenCode semantics.
  - Ensure the runtime state can enter `retry { attempt, message, next }`.

### SSTATE-007 (High) — Revert (snapshot + patch) parity
- **OpenCode**: Revert is a first-class flow that combines:
  - workspace snapshot tracking
  - patch application/reversion
  - truncation of messages/parts after a revert point
  - persistence of revert metadata in the session record
- **RiceCoder**: No revert mechanism in sessions persistence.
- **Fix required**:
  - Add a revert model to session persistence (revert point + optional snapshot/diff identifiers).
  - Integrate with RiceCoder’s workspace diff/snapshot facilities (must support OpenCode’s behavior; can also support additional RiceCoder undo/redo).

### SSTATE-008 (Medium) — Session timing fields
- **OpenCode**: `time.created`, `time.updated`, optional `time.compacting`, optional `time.archived` (all numbers).
- **RiceCoder**: `created_at`, `updated_at` as chrono DateTime; no compaction/archived timestamps.
- **Fix required**:
  - Add fields or derived representations to preserve OpenCode semantics.
  - Keep DateTime fields as well (support both).

### SSTATE-009 (Medium) — NotFound / error typing parity
- **OpenCode**: Missing file produces `Storage.NotFoundError` (ENOENT mapped).
- **RiceCoder**: Uses `SessionError::NotFound` and various storage errors.
- **Fix required**:
  - Provide consistent “not found” classification across all persistence calls (load/save/delete/list).
  - Ensure list/cleanup behavior does not silently drop sessions without surfacing metrics/events.

### SSTATE-010 (Medium) — Recovery behavior differences
- **OpenCode**: Migration failures are logged but migration index advances; revert cleanup is invoked pre-prompt.
- **RiceCoder**: Cleanup may delete “corrupted” session files on load error.
- **Fix required**:
  - Add a safer recovery strategy (quarantine/bucket corrupted files rather than deleting by default).
  - Preserve existing cleanup APIs but introduce a “quarantine mode” aligned with ADD-NOT-SUBTRACT.

### SSTATE-011 (Low) — Requested file naming mismatch
- **OpenCode**: No `persistence.rs`; session and storage are split.
- **RiceCoder**: Requested `persistence.rs` does not exist; `store.rs` currently implements persistence.
- **Fix required**:
  - Align spec references or refactor RiceCoder module layout (optional) to reduce confusion.

## RiceCoder-Only Features (KEEP)

- Session encryption (standard + enterprise customer-managed key flow)
- Enterprise backups/restore of sessions + archive
- Compliance/audit + sharing infrastructure (present in crate)

## Notes (translation constraints)

- OpenCode’s locking is in-process only; matching that is a minimum. RiceCoder should add OS-level locking for correctness without removing OpenCode-compatible behavior.
- OpenCode persists session info separately from messages/parts; RiceCoder currently persists a monolith. Achieving parity likely requires an abstraction that supports both representations.
