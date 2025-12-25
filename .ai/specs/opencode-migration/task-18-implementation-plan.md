# Task 18 - Session Core Implementation Plan

## Executive Summary

**Complexity**: HIGH - 31 gaps identified, 10 critical  
**Effort**: 40-60 hours estimated  
**Risk**: MEDIUM - Core architecture changes required  
**Recommendation**: Implement in 5 phases with incremental testing

---

## Gap Categories

### Architectural Gaps (Must Fix First)
- SESS-011: Event bus infrastructure
- SESS-012: SessionProcessor for streaming  
- SESS-027: Consolidate managers
- SESS-008: Part storage with IDs

### Data Model Gaps
- SESS-001: Session data model parity
- SESS-003: Parent/child relationships
- SESS-030: Delta streaming parts

### Lifecycle Gaps  
- SESS-007: Delete cascade
- SESS-026: Finalization cleanup
- SESS-013: Tool lifecycle

### Feature Gaps
- SESS-004: Fork sessions
- SESS-014: Doom loop detection
- SESS-015: Snapshot/patch
- SESS-024: Initialize hook

---

## Implementation Phases

### Phase 1: Foundation (Week 1)

**Goal**: Extend data models and add event bus

**Tasks**:
1. Extend `Session` model with OpenCode fields
   - Add `parent_id`, `version`, `project_id`, `directory`
   - Add timing fields (compacting, archived)
   - Add `summary`, `revert`, `share` structs
   
2. Create event bus system
   - Define `SessionEvent` enum (Created, Updated, Deleted, Diff, Error)
   - Implement `EventBus` with subscribe/publish
   - Add async event handlers

3. Add part IDs to messages
   - Change `MessagePart` to include `id` field
   - Implement `PartId` type (monotonic ascending)
   - Update serialization

**Files**:
- `models.rs` - Extend Session, add events
- `event_bus.rs` - New file for events
- `manager.rs` - Integrate events

**Tests**:
- Session creation emits Created event
- Session update emits Updated event
- Part IDs are monotonic

### Phase 2: SessionProcessor (Week 2)

**Goal**: Implement streaming LLM orchestration

**Tasks**:
1. Create `SessionProcessor` module
   - Process LLM stream events
   - Handle reasoning/text/tool deltas
   - Emit part updates incrementally

2. Implement tool lifecycle
   - Tool states: pending → running → completed/error
   - Track timing (start, end)
   - Emit tool events

3. Add doom loop detection
   - Track last N tool calls
   - Detect repeated calls with same params
   - Trigger permission flow

**Files**:
- `processor.rs` - New SessionProcessor
- `tool_lifecycle.rs` - Tool state machine
- `doom_loop.rs` - Detection logic

**Tests**:
- Stream processing emits correct events
- Tool lifecycle transitions correctly
- Doom loop detected after threshold

### Phase 3: Part CRUD & Delta Streaming (Week 3)

**Goal**: Enable incremental part updates

**Tasks**:
1. Implement part storage
   - Store parts with stable IDs
   - Index parts by message and session
   - Enable part lookup by ID

2. Add delta protocol
   - Support partial text updates
   - Emit delta events
   - Accumulate deltas into full parts

3. Part CRUD operations
   - `updatePart(part)` - Create or update
   - `updatePart({part, delta})` - Incremental update
   - `removePart(partID)` - Delete with events

**Files**:
- `part_store.rs` - Part persistence
- `delta.rs` - Delta accumulation
- `manager.rs` - Add part CRUD methods

**Tests**:
- Parts can be updated incrementally
- Deltas accumulate correctly
- Part removal cascades properly

### Phase 4: Parent/Child & Advanced Features (Week 4)

**Goal**: Session relationships and advanced operations

**Tasks**:
1. Parent/child sessions
   - Add `parent_id` field
   - Implement `children()` query
   - Cascade delete to children

2. Fork operation
   - Clone session to cutoff message
   - Set parent relationship
   - Copy context and initial history

3. Snapshot/patch tracking
   - Capture workspace state on step-start
   - Store diffs as patch parts
   - Enable revert to snapshot

4. Step lifecycle
   - Add step-start/step-finish parts
   - Track finish reason and tokens
   - Compute cost per step

**Files**:
- `relationships.rs` - Parent/child logic
- `fork.rs` - Fork operation
- `snapshot.rs` - Snapshot/patch
- `step.rs` - Step lifecycle

**Tests**:
- Parent delete cascades to children
- Fork copies correct messages
- Snapshots capture state correctly

### Phase 5: Cleanup & Integration (Week 5)

**Goal**: Consolidate, wire persistence, finalize

**Tasks**:
1. Consolidate managers
   - Merge `manager.rs` and `session_manager.rs`
   - Remove `router.rs` duplication
   - Single source of truth for sessions

2. Wire persistence
   - Integrate `store.rs` into lifecycle
   - Auto-save on updates
   - Load on startup

3. Finalization
   - Mark incomplete tools as error on exit
   - Clean up orphaned parts
   - Emit cleanup events

4. Gap verification
   - Review all 31 gaps
   - Mark fixed in gap file
   - Run full test suite

**Files**:
- Refactor existing managers
- Update `store.rs` integration
- Add finalization hooks

**Tests**:
- All managers use same storage
- Persistence survives restart
- Finalization cleans up correctly

---

## Risk Mitigation

### High Risks

**Risk**: Breaking existing session functionality  
**Mitigation**: Comprehensive integration tests before merge

**Risk**: Performance degradation from events  
**Mitigation**: Async event handlers, batch updates

**Risk**: Data migration issues  
**Mitigation**: Version field in Session, migration scripts

### Medium Risks

**Risk**: Event ordering issues  
**Mitigation**: Sequential event bus, ordered IDs

**Risk**: Part ID conflicts  
**Mitigation**: Use monotonic IDs, centralized generator

---

## Success Criteria

- [ ] All 31 gaps marked [FIXED]
- [ ] cargo check passes
- [ ] cargo clippy zero warnings
- [ ] All existing tests pass
- [ ] New tests for all gaps added
- [ ] Performance regression < 10%
- [ ] Documentation updated

---

## Estimated Timeline

| Phase | Duration | Dependencies |
|-------|----------|--------------|
| Phase 1 | 5-7 days | None |
| Phase 2 | 7-10 days | Phase 1 complete |
| Phase 3 | 7-10 days | Phase 2 complete |
| Phase 4 | 7-10 days | Phase 3 complete |
| Phase 5 | 5-7 days | Phase 4 complete |
| **Total** | **31-44 days** | Sequential execution |

**Parallel Option**: Phases 2-4 can be partially parallelized if multiple developers work on separate modules.

---

## Next Steps

1. **Review this plan** with team
2. **Get approval** for scope and timeline
3. **Create subtasks** in tasks.md for each phase
4. **Begin Phase 1** implementation
5. **Daily status updates** in implementation log

---

## Open Questions

1. Should we support both old and new session formats during migration?
2. Do we need a feature flag for SessionProcessor?
3. How should we handle existing sessions without part IDs?
4. Should event bus be synchronous or asynchronous?
5. Do we need event persistence for debugging?

---

## References

- **Gap File**: `.ai/specs/opencode-migration/task-18-session-core.md`
- **OpenCode Source**: `projects/opencode/packages/opencode/src/session/`
- **RiceCoder Target**: `projects/ricecoder/crates/ricecoder-sessions/src/`
- **Steering**: `.ai/control-sack/grains/faithful-translation-steering.md`
