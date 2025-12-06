# Undo/Redo System - Design

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

The Undo/Redo System provides comprehensive change tracking, history management, and rollback capabilities for all file operations and code generation in ricecoder. It enables users to safely experiment with changes, understand what changed, and recover from mistakes through checkpoints and atomic rollback operations.

**Key Capabilities**:
- Automatic change tracking for all file modifications
- Undo/redo operations with clear state boundaries
- Change history display with pagination
- Checkpoint-based rollback with atomic guarantees
- Persistent history across sessions with automatic cleanup

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Architecture

The system follows a layered architecture with clear separation of concerns:

```
┌─────────────────────────────────────────────────────┐
│         User Interface Layer (Commands)             │
│  /undo, /redo, /history, /checkpoint, /rollback    │
└────────────────────┬────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────┐
│      History Management Layer                       │
│  HistoryManager, CheckpointManager, HistoryQuery   │
└────────────────────┬────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────┐
│      Change Tracking Layer                          │
│  ChangeTracker, ChangeRecorder, ChangeValidator    │
└────────────────────┬────────────────────────────────┘
                     │
┌────────────────────▼────────────────────────────────┐
│      Persistence Layer                              │
│  HistoryStore, CheckpointStore, StorageManager     │
└─────────────────────────────────────────────────────┘
```

**Design Rationale**: Layered architecture enables independent testing of each concern, clear separation between tracking, management, and persistence, and easier maintenance and extension.

---

## Components and Interfaces

### Change Tracker

**Responsibility**: Automatically track all file modifications and record state changes.

**Key Operations**:
- `track_change(file_path, before, after, description)` - Record a single change
- `track_batch(changes)` - Record multiple changes atomically
- `get_pending_changes()` - Retrieve unrecorded changes

**Design Decisions**:
- Changes are recorded immediately upon file modification
- Each change includes before/after state for complete reversibility
- Metadata (timestamp, description) enables history understanding
- Batch operations ensure related changes are grouped

### History Manager

**Responsibility**: Manage undo/redo stacks and navigate change history.

**Key Operations**:
- `undo()` - Revert to previous state
- `redo()` - Reapply undone changes
- `can_undo()` - Check if undo is available
- `can_redo()` - Check if redo is available
- `get_history(limit, offset)` - Retrieve paginated history
- `get_change_details(change_id)` - Get full change information

**Design Decisions**:
- Maintains separate undo and redo stacks for efficient navigation
- New changes after undo clear the redo stack (standard behavior)
- History is immutable; changes are never modified after recording
- Pagination supports large histories without memory overhead

### Checkpoint Manager

**Responsibility**: Create and manage named checkpoints for rollback operations.

**Key Operations**:
- `create_checkpoint(name, description)` - Save current state
- `list_checkpoints()` - List all available checkpoints
- `rollback_to(checkpoint_id)` - Revert to checkpoint state
- `delete_checkpoint(checkpoint_id)` - Remove checkpoint

**Design Decisions**:
- Checkpoints capture complete system state at a point in time
- Rollback is atomic: all changes revert or none
- Checkpoints are immutable after creation
- Automatic cleanup removes old checkpoints based on age/count

### History Persistence

**Responsibility**: Save and load history across sessions with automatic cleanup.

**Key Operations**:
- `save_history()` - Persist current history to disk
- `load_history()` - Restore history from disk
- `cleanup_old_entries()` - Remove expired history
- `get_storage_stats()` - Report storage usage

**Design Decisions**:
- History is stored in JSON format for portability
- Automatic save on session end and periodic checkpoints
- Automatic cleanup removes entries older than retention period
- Storage limits prevent unbounded growth

---

## Data Models

### Change

Represents a single modification to a file or system state.

```rust
pub struct Change {
    pub id: String,                    // Unique identifier (UUID)
    pub timestamp: DateTime<Utc>,      // When change occurred
    pub file_path: String,             // Path to modified file
    pub before: String,                // State before change
    pub after: String,                 // State after change
    pub description: String,           // Human-readable description
    pub change_type: ChangeType,       // Type of change (Create, Modify, Delete)
}

pub enum ChangeType {
    Create,
    Modify,
    Delete,
}
```

**Design Rationale**: Complete before/after state enables full reversibility. UUID ensures uniqueness across sessions. Timestamp enables history ordering and cleanup. ChangeType enables specialized handling.

### Checkpoint

Represents a saved state for rollback operations.

```rust
pub struct Checkpoint {
    pub id: String,                    // Unique identifier (UUID)
    pub name: String,                  // User-provided name
    pub description: String,           // Optional description
    pub created_at: DateTime<Utc>,     // Creation timestamp
    pub changes_count: usize,          // Number of changes in checkpoint
    pub file_states: HashMap<String, String>,  // File path → content mapping
}
```

**Design Rationale**: Stores complete file states for atomic rollback. Metadata enables checkpoint discovery and selection. HashMap enables efficient file lookup during rollback.

### HistoryEntry

Represents a single entry in the change history.

```rust
pub struct HistoryEntry {
    pub change: Change,
    pub index: usize,                  // Position in history
    pub is_undone: bool,               // Whether this change is currently undone
}
```

**Design Rationale**: Tracks position and undo state for efficient navigation. Enables pagination and filtering.

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Undo/Redo Consistency

*For any* sequence of changes, performing undo followed by redo SHALL restore the original state exactly.

**Validates: Requirements 2.1, 2.2**

**Rationale**: This property ensures that undo and redo are true inverses of each other. If a user undoes a change and then redoes it, the system must return to the exact state before the undo. This is critical for user confidence in the undo/redo system.

**Test Strategy**: Generate random sequences of changes, apply undo/redo operations, and verify state equality.

### Property 2: History Completeness

*For any* file modification operation, the change SHALL be recorded in the history with complete before/after state.

**Validates: Requirements 1.1, 1.2, 1.3**

**Rationale**: This property ensures no changes are lost or partially recorded. Every modification must be tracked with full state information to enable complete reversibility.

**Test Strategy**: Generate random file modifications, verify each appears in history with correct before/after state.

### Property 3: Rollback Atomicity

*For any* rollback operation to a checkpoint, either all files are reverted to checkpoint state or none are modified.

**Validates: Requirements 4.2, 4.4, 4.5**

**Rationale**: Rollback must be atomic to prevent partial state corruption. If rollback fails partway through, the system must restore the pre-rollback state.

**Test Strategy**: Simulate rollback with injected failures; verify either complete rollback or complete restoration.

### Property 4: Redo Stack Clearing

*For any* new change recorded after an undo operation, the redo stack SHALL be cleared and no previously undone changes SHALL be reapplicable.

**Validates: Requirements 2.5**

**Rationale**: This property implements standard undo/redo semantics. When a user makes a new change after undoing, the undone changes become unreachable (standard behavior in most editors).

**Test Strategy**: Perform undo, record new change, verify redo stack is empty.

### Property 5: Checkpoint Isolation

*For any* checkpoint, rolling back to that checkpoint SHALL not affect other checkpoints or the current history.

**Validates: Requirements 4.1, 4.3**

**Rationale**: Checkpoints must be independent snapshots. Rolling back to one checkpoint must not corrupt other checkpoints or lose the ability to navigate history.

**Test Strategy**: Create multiple checkpoints, rollback to each, verify others remain intact.

### Property 6: Persistence Round-Trip

*For any* history state, saving and loading SHALL produce an equivalent history with all changes intact.

**Validates: Requirements 5.1, 5.2, 5.3**

**Rationale**: This round-trip property ensures history persistence is reliable. Saved history must be completely recoverable without loss or corruption.

**Test Strategy**: Save history, load it, verify all changes and checkpoints are identical.

---

## Error Handling

The system handles errors at multiple levels:

### Change Tracking Errors
- **File Not Found**: Gracefully handle deleted files
- **Permission Denied**: Report access errors without losing history
- **Invalid State**: Validate before/after state consistency

### History Navigation Errors
- **No More Undos**: Report when undo stack is empty
- **No More Redos**: Report when redo stack is empty
- **Invalid History Index**: Handle out-of-bounds access

### Checkpoint Errors
- **Checkpoint Not Found**: Report missing checkpoints
- **Rollback Failed**: Restore pre-rollback state on failure
- **Storage Full**: Gracefully handle storage limits

### Persistence Errors
- **Load Failed**: Fall back to empty history on load failure
- **Save Failed**: Retry with exponential backoff
- **Corruption Detected**: Report and skip corrupted entries

**Design Rationale**: Explicit error handling at each layer enables recovery and prevents cascading failures. Users always receive clear feedback about what went wrong.

---

## Testing Strategy

### Unit Testing

Unit tests verify individual components in isolation:

- **Change Tracker**: Test change recording, validation, and metadata
- **History Manager**: Test undo/redo operations, stack management, pagination
- **Checkpoint Manager**: Test checkpoint creation, listing, deletion
- **Persistence**: Test save/load, cleanup, storage management

**Coverage Target**: 80%+ of public APIs

### Property-Based Testing

Property tests verify universal properties across many inputs:

- **Property 1**: Undo/redo consistency with random change sequences
- **Property 2**: History completeness with random file modifications
- **Property 3**: Rollback atomicity with simulated failures
- **Property 4**: Redo stack clearing with undo/new-change sequences
- **Property 5**: Checkpoint isolation with multiple checkpoints
- **Property 6**: Persistence round-trip with random histories

**Test Framework**: `proptest` for Rust property-based testing

**Configuration**: Minimum 100 iterations per property test

### Integration Testing

Integration tests verify component interactions:

- End-to-end undo/redo workflows
- Checkpoint creation and rollback
- History persistence across sessions
- Concurrent change tracking

---

## Performance Considerations

**Undo/Redo Operations**: Target < 1 second completion time
- Implement efficient stack-based navigation
- Cache frequently accessed history entries
- Use lazy loading for large histories

**Change Tracking**: Minimal performance impact
- Asynchronous change recording where possible
- Batch operations for related changes
- Efficient before/after state comparison

**History Queries**: Target < 500ms completion time
- Index history by timestamp and file path
- Implement pagination for large histories
- Cache query results

**Storage Management**: Automatic cleanup prevents unbounded growth
- Retention policy: Keep last 30 days of history
- Size limit: Maximum 1GB per project
- Automatic cleanup on session start

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-undo-redo/requirements.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
- **Files Spec**: `.kiro/specs/ricecoder-files/requirements.md`

