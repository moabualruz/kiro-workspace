# Requirements to RiceCoder Crates Mapping

**Date**: December 10, 2025
**Purpose**: Map all 35 requirements to affected ricecoder crates
**Status**: Complete

---

## Overview

This document maps all 35 requirements from the RiceCoder TUI Improvement spec to the affected ricecoder crates. Each requirement is categorized by primary crate and lists all affected crates.

---

## Crate-Based Mapping

### ricecoder-tui (Primary: 14 requirements)

**Requirements**:
- Req 1: Banner Rendering (with ricecoder-storage, ricecoder-themes)
- Req 2: Enhanced TUI Layout (with ricecoder-sessions, ricecoder-files, ricecoder-providers, ricecoder-modes, ricecoder-storage, ricecoder-themes)
- Req 22: TUI Application Architecture (with ricecoder-storage, ricecoder-themes, ricecoder-logging)
- Req 23: Command Palette (with ricecoder-logging)
- Req 25: Message Display and Rendering (with ricecoder-themes)
- Req 26: Input Area and Prompt Management (with ricecoder-files)
- Req 27: Sidebar and File Navigation (with ricecoder-files)
- Req 28: Status Bar (with ricecoder-providers, ricecoder-sessions)
- Req 29: Keyboard Shortcuts (with ricecoder-storage)
- Req 30: Toast Notifications
- Req 31: Dialog System
- Req 32: Event System
- Req 33: Theme System (with ricecoder-themes, ricecoder-storage)
- Req 34: Scrolling and Scroll Management (with ricecoder-storage)

**Affected Crates**: ricecoder-storage, ricecoder-themes, ricecoder-sessions, ricecoder-files, ricecoder-providers, ricecoder-modes, ricecoder-logging

---

### ricecoder-session (Primary: 8 requirements)

**Requirements**:
- Req 12: Message Data Model (with ricecoder-tokens)
- Req 13: Message Processing Pipeline (with ricecoder-logging)
- Req 14: Session Summarization (with ricecoder-tokens, ricecoder-providers)
- Req 15: Undo/Redo Functionality
- Req 24: Session Management and Navigation (with ricecoder-tui)
- Req 35: Permission System (with ricecoder-tui, ricecoder-tools)

**Affected Crates**: ricecoder-tokens, ricecoder-providers, ricecoder-logging, ricecoder-tui, ricecoder-tools

---

### ricecoder-tools (Primary: 7 requirements)

**Requirements**:
- Req 3: Slash Commands (with ricecoder-commands, ricecoder-sessions, ricecoder-providers, ricecoder-themes, ricecoder-storage, ricecoder-undo-redo, ricecoder-logging)
- Req 4: File References (with ricecoder-files, ricecoder-storage, ricecoder-logging)
- Req 5: Bash Commands (with ricecoder-logging)
- Req 16: Bash Execution (with ricecoder-logging)
- Req 17: File Reading (with ricecoder-logging, ricecoder-lsp)
- Req 18: File Writing (with ricecoder-logging, ricecoder-lsp)
- Req 19: File Editing (with ricecoder-logging, ricecoder-lsp)
- Req 20: Batch File Editing (with ricecoder-logging)
- Req 21: Batch File Editing (with ricecoder-logging)

**Affected Crates**: ricecoder-commands, ricecoder-sessions, ricecoder-providers, ricecoder-themes, ricecoder-storage, ricecoder-undo-redo, ricecoder-logging, ricecoder-files, ricecoder-lsp

---

### ricecoder-files (Primary: 2 requirements)

**Requirements**:
- Req 4: File References (with ricecoder-tools, ricecoder-storage, ricecoder-logging)
- Req 27: Sidebar and File Navigation (with ricecoder-tui)

**Affected Crates**: ricecoder-tools, ricecoder-storage, ricecoder-logging, ricecoder-tui

---

### ricecoder-providers (Primary: 1 requirement)

**Requirements**:
- Req 6: Model Selection (with ricecoder-storage, ricecoder-logging)

**Affected Crates**: ricecoder-storage, ricecoder-logging

---

### ricecoder-themes (Primary: 1 requirement)

**Requirements**:
- Req 7: Theme Support (with ricecoder-storage, ricecoder-logging)

**Affected Crates**: ricecoder-storage, ricecoder-logging

---

### ricecoder-storage (Primary: 1 requirement)

**Requirements**:
- Req 8: Configuration Management (with ricecoder-logging)

**Affected Crates**: ricecoder-logging

---

### ricecoder-logging (Primary: 1 requirement)

**Requirements**:
- Req 9: Error Handling and Logging

**Affected Crates**: None (core utility)

---

### ricecoder-lsp (Primary: 1 requirement)

**Requirements**:
- Req 10: LSP Integration (with ricecoder-tools, ricecoder-logging)

**Affected Crates**: ricecoder-tools, ricecoder-logging

---

### ricecoder-undo-redo (Primary: 1 requirement)

**Requirements**:
- Req 11: Undo/Redo Support (with ricecoder-logging)

**Affected Crates**: ricecoder-logging

---

## Requirement-Based Mapping

### User-Facing Requirements (1-11)

| Req | Title | Primary Crate | Affected Crates |
|-----|-------|---------------|-----------------|
| 1 | Banner Rendering | ricecoder-tui | ricecoder-storage, ricecoder-themes |
| 2 | Enhanced TUI Layout | ricecoder-tui | ricecoder-sessions, ricecoder-files, ricecoder-providers, ricecoder-modes, ricecoder-storage, ricecoder-themes |
| 3 | Slash Commands | ricecoder-tools | ricecoder-commands, ricecoder-sessions, ricecoder-providers, ricecoder-themes, ricecoder-storage, ricecoder-undo-redo, ricecoder-logging |
| 4 | File References | ricecoder-tools | ricecoder-files, ricecoder-storage, ricecoder-logging |
| 5 | Bash Commands | ricecoder-tools | ricecoder-logging |
| 6 | Model Selection | ricecoder-providers | ricecoder-storage, ricecoder-logging |
| 7 | Theme Support | ricecoder-themes | ricecoder-storage, ricecoder-logging |
| 8 | Configuration Management | ricecoder-storage | ricecoder-logging |
| 9 | Error Handling | ricecoder-logging | None |
| 10 | LSP Integration | ricecoder-lsp | ricecoder-tools, ricecoder-logging |
| 11 | Undo/Redo Support | ricecoder-undo-redo | ricecoder-logging |

### Technical Requirements (12-21)

| Req | Title | Primary Crate | Affected Crates |
|-----|-------|---------------|-----------------|
| 12 | Message Data Model | ricecoder-session | ricecoder-tokens |
| 13 | Message Processing | ricecoder-session | ricecoder-logging |
| 14 | Session Summarization | ricecoder-session | ricecoder-tokens, ricecoder-providers |
| 15 | Undo/Redo Functionality | ricecoder-session | None |
| 16 | Bash Execution | ricecoder-tools | ricecoder-logging |
| 17 | File Reading | ricecoder-tools | ricecoder-logging, ricecoder-lsp |
| 18 | File Writing | ricecoder-tools | ricecoder-logging, ricecoder-lsp |
| 19 | File Editing | ricecoder-tools | ricecoder-logging, ricecoder-lsp |
| 20 | Batch File Editing | ricecoder-tools | ricecoder-logging |
| 21 | Batch File Editing | ricecoder-tools | ricecoder-logging |

### Architecture and Feature Requirements (22-35)

| Req | Title | Primary Crate | Affected Crates |
|-----|-------|---------------|-----------------|
| 22 | TUI Application Architecture | ricecoder-tui | ricecoder-storage, ricecoder-themes, ricecoder-logging |
| 23 | Command Palette | ricecoder-tui | ricecoder-logging |
| 24 | Session Management | ricecoder-tui | ricecoder-sessions |
| 25 | Message Display | ricecoder-tui | ricecoder-themes |
| 26 | Input Area | ricecoder-tui | ricecoder-files |
| 27 | Sidebar Navigation | ricecoder-tui | ricecoder-files |
| 28 | Status Bar | ricecoder-tui | ricecoder-providers, ricecoder-sessions |
| 29 | Keyboard Shortcuts | ricecoder-tui | ricecoder-storage |
| 30 | Toast Notifications | ricecoder-tui | None |
| 31 | Dialog System | ricecoder-tui | None |
| 32 | Event System | ricecoder-tui | ricecoder-logging |
| 33 | Theme System | ricecoder-tui | ricecoder-themes, ricecoder-storage |
| 34 | Scrolling | ricecoder-tui | ricecoder-storage |
| 35 | Permission System | ricecoder-session | ricecoder-tui, ricecoder-tools |

---

## Crate Dependency Summary

### ricecoder-tui
- **Depends on**: ricecoder-storage, ricecoder-themes, ricecoder-sessions, ricecoder-files, ricecoder-providers, ricecoder-modes, ricecoder-logging
- **Requirements**: 14 primary, 8 affected
- **Total Acceptance Criteria**: ~80

### ricecoder-session
- **Depends on**: ricecoder-tokens, ricecoder-providers, ricecoder-logging, ricecoder-tui, ricecoder-tools
- **Requirements**: 6 primary, 2 affected
- **Total Acceptance Criteria**: ~40

### ricecoder-tools
- **Depends on**: ricecoder-commands, ricecoder-sessions, ricecoder-providers, ricecoder-themes, ricecoder-storage, ricecoder-undo-redo, ricecoder-logging, ricecoder-files, ricecoder-lsp
- **Requirements**: 9 primary, 0 affected
- **Total Acceptance Criteria**: ~50

### ricecoder-files
- **Depends on**: ricecoder-tools, ricecoder-storage, ricecoder-logging, ricecoder-tui
- **Requirements**: 2 primary, 0 affected
- **Total Acceptance Criteria**: ~10

### ricecoder-providers
- **Depends on**: ricecoder-storage, ricecoder-logging
- **Requirements**: 1 primary, 0 affected
- **Total Acceptance Criteria**: ~5

### ricecoder-themes
- **Depends on**: ricecoder-storage, ricecoder-logging
- **Requirements**: 1 primary, 0 affected
- **Total Acceptance Criteria**: ~5

### ricecoder-storage
- **Depends on**: ricecoder-logging
- **Requirements**: 1 primary, 0 affected
- **Total Acceptance Criteria**: ~5

### ricecoder-logging
- **Depends on**: None
- **Requirements**: 1 primary, 0 affected
- **Total Acceptance Criteria**: ~5

### ricecoder-lsp
- **Depends on**: ricecoder-tools, ricecoder-logging
- **Requirements**: 1 primary, 0 affected
- **Total Acceptance Criteria**: ~5

### ricecoder-undo-redo
- **Depends on**: ricecoder-logging
- **Requirements**: 1 primary, 0 affected
- **Total Acceptance Criteria**: ~5

---

## Implementation Priority by Crate

### Phase 1 (Foundation)
1. ricecoder-logging (Req 9)
2. ricecoder-storage (Req 8)
3. ricecoder-themes (Req 7)
4. ricecoder-providers (Req 6)
5. ricecoder-tokens (Req 12)

### Phase 2 (Core Session)
1. ricecoder-session (Req 12-15)
2. ricecoder-undo-redo (Req 11)
3. ricecoder-lsp (Req 10)

### Phase 3 (Tools)
1. ricecoder-tools (Req 3-5, 16-21)
2. ricecoder-files (Req 4, 27)

### Phase 4 (TUI)
1. ricecoder-tui (Req 1-2, 22-35)

---

## Cross-Crate Dependencies

### ricecoder-tui depends on:
- ricecoder-storage (configuration, preferences)
- ricecoder-themes (styling)
- ricecoder-sessions (session data)
- ricecoder-files (file tree)
- ricecoder-providers (model info)
- ricecoder-modes (mode info)
- ricecoder-logging (logging)

### ricecoder-session depends on:
- ricecoder-tokens (token counting)
- ricecoder-providers (model info)
- ricecoder-logging (logging)
- ricecoder-tui (UI updates)
- ricecoder-tools (tool execution)

### ricecoder-tools depends on:
- ricecoder-commands (command registry)
- ricecoder-sessions (session context)
- ricecoder-providers (provider info)
- ricecoder-themes (styling)
- ricecoder-storage (configuration)
- ricecoder-undo-redo (undo/redo)
- ricecoder-logging (logging)
- ricecoder-files (file operations)
- ricecoder-lsp (LSP integration)

---

## Acceptance Criteria Count by Crate

| Crate | Requirements | Acceptance Criteria | Avg per Req |
|-------|--------------|-------------------|------------|
| ricecoder-tui | 14 | ~80 | 5.7 |
| ricecoder-session | 6 | ~40 | 6.7 |
| ricecoder-tools | 9 | ~50 | 5.6 |
| ricecoder-files | 2 | ~10 | 5.0 |
| ricecoder-providers | 1 | ~5 | 5.0 |
| ricecoder-themes | 1 | ~5 | 5.0 |
| ricecoder-storage | 1 | ~5 | 5.0 |
| ricecoder-logging | 1 | ~5 | 5.0 |
| ricecoder-lsp | 1 | ~5 | 5.0 |
| ricecoder-undo-redo | 1 | ~5 | 5.0 |
| **TOTAL** | **35** | **~210** | **6.0** |

---

## Next Steps

1. **Requirements Review**: User reviews all 35 requirements and provides feedback
2. **Design Phase**: Create design.md with architecture, components, data models, and correctness properties
3. **Task Planning**: Create tasks.md with implementation plan and task breakdown
4. **Implementation**: Execute tasks in priority order

---

*Mapping created: December 10, 2025*
*Status: Complete - Ready for design phase*
