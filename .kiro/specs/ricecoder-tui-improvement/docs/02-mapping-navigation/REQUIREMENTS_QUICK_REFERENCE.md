# Requirements Quick Reference

**Date**: December 10, 2025
**Total Requirements**: 21 (11 original + 5 Session 2 + 5 planned)
**Status**: 16 requirements documented

---

## Original 11 Requirements (Session 1)

1. Banner Rendering with Ratatui and SVG Support
2. Enhanced TUI Layout with Responsive Design
3. Slash Commands
4. File References with `@`
5. Bash Commands with `!`
6. Message Formatting and Rendering
7. Keyboard Shortcuts and Keybindings
8. Session Management and Persistence
9. Theme Support and Customization
10. Error Handling and Recovery
11. Awesome Ratatui Widgets Integration

---

## New 5 Requirements (Session 2)

12. ✅ Message Data Model & Storage
    - Crate: ricecoder-session
    - Focus: Message types, parts, metadata
    - Key: Zod schemas, validation

13. ✅ Message Processing Pipeline
    - Crate: ricecoder-session
    - Focus: Stream events, tool calls, doom loop detection
    - Key: Real-time updates, error handling

14. ✅ Bash Command Execution
    - Crate: ricecoder-tools
    - Focus: Permission checking, process management
    - Key: Tree-sitter parsing, timeout handling

15. ✅ File Reading Tool
    - Crate: ricecoder-tools
    - Focus: Line-based reading, binary detection
    - Key: Offset/limit, special files

16. ✅ File Writing Tool
    - Crate: ricecoder-tools
    - Focus: Atomic writes, diagnostics
    - Key: LSP integration, conflict detection

---

## Planned 5 Requirements (Session 3+)

17. Message Extended Types (message-v2.ts)
    - Crate: ricecoder-session
    - Focus: Additional message types, conversions

18. Session Summarization (summary.ts)
    - Crate: ricecoder-session
    - Focus: Token optimization, compaction

19. Undo/Redo Functionality (revert.ts)
    - Crate: ricecoder-session
    - Focus: State snapshots, reversibility

20. File Editing Tool (edit.ts)
    - Crate: ricecoder-tools
    - Focus: 9 replacement strategies, Levenshtein

21. Batch File Editing (multiedit.ts)
    - Crate: ricecoder-tools
    - Focus: Parallel editing, conflict resolution

---

## Crate Coverage

### ricecoder-session (5 requirements)
- Req 12: Message Data Model
- Req 13: Message Processing
- Req 17: Extended Message Types
- Req 18: Session Summarization
- Req 19: Undo/Redo

### ricecoder-tools (5 requirements)
- Req 14: Bash Execution
- Req 15: File Reading
- Req 16: File Writing
- Req 20: File Editing
- Req 21: Batch Editing

### ricecoder-tui (6 requirements)
- Req 1: Banner Rendering
- Req 2: Enhanced Layout
- Req 3: Slash Commands
- Req 6: Message Formatting
- Req 7: Keyboard Shortcuts
- Req 11: Awesome Ratatui Widgets

### ricecoder-providers (1 requirement)
- Req 5: Bash Commands

### ricecoder-sessions (1 requirement)
- Req 8: Session Management

### ricecoder-themes (1 requirement)
- Req 9: Theme Support

### ricecoder-core (1 requirement)
- Req 10: Error Handling

---

## Requirement Status

### Documented ✅ (16)
- Session 1: 11 requirements
- Session 2: 5 requirements

### Planned 📋 (5)
- Session 3: 5 requirements

### Total: 21 requirements

---

## Key Metrics

### Acceptance Criteria
- Session 1: 100+ criteria
- Session 2: 50+ criteria
- **Total**: 150+ criteria

### Documentation
- Session 1: 250+ KB
- Session 2: 50+ KB
- **Total**: 300+ KB

### Files Analyzed
- Session 1: 7 files
- Session 2: 5 files
- **Total**: 12 files (12%)

---

## Next Session Plan

### Session 3 Priority 2 (5 files)
1. message-v2.ts
2. summary.ts
3. revert.ts
4. edit.ts
5. multiedit.ts

**Estimated Time**: 3-4 hours
**Expected Requirements**: 5 new requirements
**Expected Documentation**: 50+ KB

---

*Quick Reference Complete*
*Status: 16/21 requirements documented*

