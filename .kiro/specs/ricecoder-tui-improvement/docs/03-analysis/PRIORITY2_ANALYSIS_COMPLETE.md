# Priority 2 Analysis - Complete

**Date**: December 10, 2025
**Files Analyzed**: 5
**Requirements Derived**: 5 new requirements

---

## ✅ Files Analyzed

1. ✅ message-v2.ts - Extended message types
2. ✅ summary.ts - Session summarization
3. ✅ revert.ts - Undo/redo functionality
4. ✅ edit.ts - File editing (9 strategies)
5. ✅ multiedit.ts - Batch file editing

---

## 📋 Requirement 6: Extended Message Types

**Crate**: ricecoder-session

**User Story**: As a developer, I want extended message types that support all content types, so that I can handle complex message structures.

**Technical Requirements**:

1. WHEN a message is created, THE system SHALL support 12 part types: Text, Reasoning, File, Tool, StepStart, StepFinish, Snapshot, Patch, Agent, Compaction, Subtask, Retry

2. WHEN a tool part is created, THE system SHALL track 4 states: pending, running, completed, error

3. WHEN a tool completes, THE system SHALL store input, output, title, metadata, timing, and attachments

4. WHEN a file part is created, THE system SHALL support file sources (file path, symbol with LSP range)

5. WHEN a snapshot part is created, THE system SHALL store snapshot hash for file change tracking

6. WHEN a patch part is created, THE system SHALL store file list and hash for change tracking

7. WHEN a compaction part is created, THE system SHALL mark if it was automatic or manual

8. WHEN a subtask part is created, THE system SHALL store prompt, description, and agent name

9. WHEN a retry part is created, THE system SHALL store attempt number, error, and timing

10. WHEN messages are converted to model messages, THE system SHALL transform parts to AI provider format

11. WHEN messages are filtered for compaction, THE system SHALL stop at first compaction marker

12. WHEN errors occur, THE system SHALL classify as OutputLength, Aborted, Auth, or API error

---

## 📋 Requirement 7: Session Summarization

**Crate**: ricecoder-session

**User Story**: As a user, I want automatic session summarization, so that I can understand what was accomplished without reading entire history.

**Technical Requirements**:

1. WHEN a message completes, THE system SHALL trigger session summarization

2. WHEN summarizing a session, THE system SHALL compute file diffs from snapshots

3. WHEN computing diffs, THE system SHALL track additions, deletions, and file count

4. WHEN summarizing a message, THE system SHALL generate a title using a small model

5. WHEN generating a title, THE system SHALL use max 20 tokens (or 1500 if reasoning enabled)

6. WHEN a message has tool outputs, THE system SHALL generate a summary of the conversation

7. WHEN generating summary, THE system SHALL prune tool outputs to "[TOOL OUTPUT PRUNED]"

8. WHEN generating summary, THE system SHALL use max 100 tokens

9. WHEN summarization fails, THE system SHALL use last text part as fallback

10. WHEN diffs exist, THE system SHALL always generate summary (not use fallback)

11. WHEN summarizing, THE system SHALL use provider-specific options and small model

12. WHEN summarizing, THE system SHALL include OpenTelemetry metadata (user, session)

---

## 📋 Requirement 8: Undo/Redo Functionality

**Crate**: ricecoder-session

**User Story**: As a user, I want to undo/redo changes, so that I can revert mistakes without losing work.

**Technical Requirements**:

1. WHEN a revert is requested, THE system SHALL verify session is not busy

2. WHEN reverting, THE system SHALL identify the message or part to revert

3. WHEN reverting a message, THE system SHALL remove all messages after it

4. WHEN reverting a part, THE system SHALL remove all parts after it in the message

5. WHEN reverting, THE system SHALL track snapshot before revert for unrevert

6. WHEN reverting, THE system SHALL apply patches to restore file state

7. WHEN reverting, THE system SHALL compute diff between snapshot and current state

8. WHEN unreverting, THE system SHALL restore the snapshot

9. WHEN unreverting, THE system SHALL remove revert state

10. WHEN cleaning up revert, THE system SHALL remove reverted messages from storage

11. WHEN cleaning up revert, THE system SHALL remove reverted parts from storage

12. WHEN cleaning up revert, THE system SHALL publish removal events for UI updates

---

## 📋 Requirement 9: File Editing Tool (9 Strategies)

**Crate**: ricecoder-tools

**User Story**: As a user, I want robust file editing with multiple fallback strategies, so that edits work even with formatting differences.

**Technical Requirements**:

1. WHEN editing a file, THE system SHALL try 9 replacement strategies in order:
   - Strategy 1: SimpleReplacer - Exact string match
   - Strategy 2: LineTrimmedReplacer - Line-by-line trimmed match
   - Strategy 3: BlockAnchorReplacer - First/last line anchors with Levenshtein
   - Strategy 4: WhitespaceNormalizedReplacer - Normalize all whitespace
   - Strategy 5: IndentationFlexibleReplacer - Remove indentation
   - Strategy 6: EscapeNormalizedReplacer - Unescape escape sequences
   - Strategy 7: TrimmedBoundaryReplacer - Trim boundaries
   - Strategy 8: ContextAwareReplacer - Context-aware matching
   - Strategy 9: MultiOccurrenceReplacer - Find all occurrences

2. WHEN using BlockAnchorReplacer, THE system SHALL use Levenshtein distance for similarity

3. WHEN using BlockAnchorReplacer with single candidate, THE system SHALL use threshold 0.0

4. WHEN using BlockAnchorReplacer with multiple candidates, THE system SHALL use threshold 0.3

5. WHEN editing, THE system SHALL generate diff before and after

6. WHEN editing, THE system SHALL request permission if edit permission is "ask"

7. WHEN editing, THE system SHALL track file changes (additions, deletions)

8. WHEN editing, THE system SHALL generate LSP diagnostics

9. WHEN editing, THE system SHALL display only error-level diagnostics

10. WHEN editing fails, THE system SHALL throw error with specific reason

11. WHEN multiple matches found, THE system SHALL throw error asking for more context

12. WHEN oldString equals newString, THE system SHALL throw error

---

## 📋 Requirement 10: Batch File Editing

**Crate**: ricecoder-tools

**User Story**: As a user, I want to edit multiple files in one operation, so that I can make coordinated changes efficiently.

**Technical Requirements**:

1. WHEN batch editing, THE system SHALL accept array of edit operations

2. WHEN batch editing, THE system SHALL execute edits sequentially on the same file

3. WHEN batch editing, THE system SHALL apply each edit to the result of previous edit

4. WHEN batch editing, THE system SHALL collect results from all edits

5. WHEN batch editing, THE system SHALL return metadata from all edits

6. WHEN batch editing, THE system SHALL return output from last edit

7. WHEN batch editing, THE system SHALL use same file path for all edits

8. WHEN batch editing, THE system SHALL support replaceAll flag per edit

9. WHEN batch editing fails, THE system SHALL stop and return error

10. WHEN batch editing completes, THE system SHALL return relative file path in title

---

## 🔗 Crate Integration

### ricecoder-session (3 requirements)
- Req 6: Extended Message Types
- Req 7: Session Summarization
- Req 8: Undo/Redo Functionality

### ricecoder-tools (2 requirements)
- Req 9: File Editing Tool (9 Strategies)
- Req 10: Batch File Editing

---

## 📊 Total Requirements Summary

**Session 1**: 11 requirements
**Session 2 Priority 1**: 5 requirements
**Session 2 Priority 2**: 5 requirements
**Total**: 21 requirements

**Acceptance Criteria**: 200+ total

---

## 🎯 Key Algorithms

### Extended Message Types
- Message part discrimination (12 types)
- Tool state transitions (4 states)
- Message conversion to AI format
- Compaction filtering

### Session Summarization
- File diff computation from snapshots
- Title generation with small model
- Summary generation with tool output pruning
- Fallback handling

### Undo/Redo
- State snapshot tracking
- Patch application for file restoration
- Diff computation for state changes
- Event publishing for UI updates

### File Editing (9 Strategies)
- Levenshtein distance calculation
- Line-by-line matching with trimming
- Block anchor matching with similarity
- Whitespace normalization
- Indentation removal
- Escape sequence handling
- Context-aware matching
- Multi-occurrence handling

### Batch Editing
- Sequential edit application
- Result aggregation
- Error handling

---

## 📈 Progress Update

**Total Files Analyzed**: 17 (17%)
- Session 1: 7 files
- Session 2 Priority 1: 5 files
- Session 2 Priority 2: 5 files

**Total Requirements**: 21 documented

**Remaining**: 83 files (83%)

---

*Priority 2 Analysis Complete*
*Ready for Priority 3*

