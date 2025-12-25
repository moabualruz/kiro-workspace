# Task 26: Snapshot System - Gap Analysis

## Executive Summary
- Total Gaps: 11
- Critical: 3 | High: 4 | Medium: 3 | Low: 1

## OpenCode Features (Source of Truth)
- **Implementation location**: snapshot system implemented in `projects/opencode/packages/opencode/src/snapshot/index.ts` and integrated from `projects/opencode/packages/opencode/src/session/processor.ts`
- **Snapshot creation triggers**
  - Automatic snapshot tracking via `Snapshot.track()` during session processing step lifecycle (e.g. "start-step")
- **State serialization format**
  - Snapshot identity represented as **git tree hashes** (git object store), not a bespoke JSON snapshot blob
- **Restore mechanisms**
  - `Snapshot.restore(hash)` restores workspace by applying git tree state (e.g. `read-tree` + `checkout-index`-style restore)
  - `Snapshot.revert(...)` supports reverting changes (cleanup/undo) based on computed patches
- **Diff/delta snapshots**
  - `Snapshot.patch(hash)` computes deltas (changed file list) between current workspace and a snapshot
  - `Snapshot.diff(hash)` provides git diff text
  - `Snapshot.diffFull(hash)` provides per-file before/after content + line counts
- **Storage and cleanup policies**
  - Per-project snapshot repository stored under a global data directory: `.../snapshot/<project-id>/`
  - No built-in size limits / safety gates; known to balloon in practice (snapshots can include generated/binary content)
  - Cleanup primarily via revert/restore flows; snapshot repo growth management is not enforced

## Gap Analysis Table

| ID | Severity | Feature | OpenCode | RiceCoder | Fix Required |
|----|----------|---------|----------|-----------|--------------|
| G1 | Critical | Snapshot store backend | Git-backed repo per project (`.../snapshot/<project-id>/`) | **[FIXED]** Implemented `SnapshotManager` with git-backed storage in `ricecoder-sessions/src/snapshot.rs` | Yes |
| G2 | Critical | Automatic snapshot triggers | `Snapshot.track()` invoked during session step processing | **[FIXED]** `track()` method implemented, returns git tree hash | Yes |
| G3 | Critical | Workspace restore | `Snapshot.restore(hash)` restores full workspace state from snapshot | **[FIXED]** `restore(hash)` method using read-tree + checkout-index | Yes |
| G4 | High | Snapshot ID/format | Git tree hash identifiers | **[FIXED]** Uses git SHA-1 tree hashes as snapshot IDs | Yes |
| G5 | High | Delta/patch generation | `Snapshot.patch(hash)` returns changed files list | **[FIXED]** `patch(hash)` returns `SnapshotPatch` with files | Yes |
| G6 | High | Selective revert | `Snapshot.revert(...)` reverts based on patches | **[FIXED]** `revert(patches)` restores files from snapshots | Yes |
| G7 | High | Step-integrated change detection | Session processor uses snapshot patching to detect changes across steps | **[PARTIAL]** API ready, needs session integration | Yes |
| G8 | Medium | Text diff output | `Snapshot.diff(hash)` returns git diff text | **[FIXED]** `diff(hash)` returns unified diff text | Yes |
| G9 | Medium | Full diff with content | `Snapshot.diffFull(hash)` returns before/after per file | **[FIXED]** `diff_full(from,to)` returns `FileDiff` array | Yes |
| G10 | Medium | Config toggle | Snapshots can be disabled (`snapshot: false` in project config) | **[FIXED]** `enabled` flag in `SnapshotManager` constructor | Yes |
| G11 | Low | Storage safety/retention policy | No enforced size limits / ignore rules; known disk blowups | **[PARTIAL]** Storage created, no size/retention policy yet (TODO) | Yes (define policy when implementing) |

## Implementation Priority
- P0: Add snapshot store abstraction in `ricecoder-sessions` (per-project, content-addressed, restorable)
- P0: Wire snapshot triggers into session processing step lifecycle (pre-mutation capture)
- P0: Implement restore (full workspace) + revert (targeted patch) flows
- P1: Add delta computation + `diff`/`diffFull` equivalents for debugging/UX
- P1: Add config toggle parity (`snapshot: false`-style) and default behavior
- P2: Define retention/safety gates (repo size caps, ignore rules) to avoid OpenCode-class disk growth issues
