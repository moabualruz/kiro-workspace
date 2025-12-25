# Task 22 - Session State Fixes

## Gaps Analysis

### ✅ Already Implemented
- Runtime state (idle/busy/retry) - `runtime_state.rs`
- Retry policy with backoff - `retry_policy.rs`
- Git snapshot system - `snapshot.rs`
- Session encryption - `store.rs`
- OpenCode V2 message parts - `models.rs`

### ❌ Missing Features

**SSTATE-001 (CRITICAL)**: File locking
- Current: No concurrent access control
- Required: In-process + cross-process locks

**SSTATE-002 (CRITICAL)**: Atomic writes
- Current: Direct `fs::write()`
- Required: Temp + fsync + rename

**SSTATE-003 (HIGH)**: Granular persistence
- Current: Monolithic session files
- Required: Separate message/part files (OpenCode style)

**SSTATE-004 (HIGH)**: Migration system
- Current: No schema evolution
- Required: Version tracking + migration runner

**SSTATE-007 (HIGH)**: Revert integration
- Current: Snapshot exists, not integrated with sessions
- Required: SessionRevert model + operations

**SSTATE-008 (MEDIUM)**: Timing fields
- Current: Missing `compacting_at`, `archived_at`
- Required: Add OpenCode timing fields

**SSTATE-009 (MEDIUM)**: Error mapping
- Current: Mixed error types
- Required: Consistent NotFound mapping

**SSTATE-010 (MEDIUM)**: Recovery strategy
- Current: Deletes corrupted files
- Required: Quarantine system

## Implementation Order

1. SSTATE-002 (30 min) - Atomic writes
2. SSTATE-009 (15 min) - Error mapping
3. SSTATE-008 (15 min) - Timing fields
4. SSTATE-010 (30 min) - Quarantine
5. SSTATE-001 (1 hour) - File locking
6. SSTATE-007 (1 hour) - Revert
7. SSTATE-004 (1 hour) - Migrations
8. SSTATE-003 (2 hours) - Granular persistence

Total: ~6 hours
