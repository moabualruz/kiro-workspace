## Section 6: Session Management

This section covers requirements for session CRUD operations, persistence, compaction, export, and undo/redo.

---

### Requirement 18: Session Summarization

**User Story**: As a user, I want sessions to be summarized automatically, so that I can quickly understand session content.

**Priority**: 🟡 Medium | **Crate**: ricecoder-session

**Acceptance Criteria**:

18.1. WHEN a session is created, THE system SHALL generate title

- The system SHALL analyze first few messages
- The system SHALL generate descriptive title
- The system SHALL limit title length (50 chars)
- The system SHALL support manual title override

18.2. WHEN a session grows, THE system SHALL generate summary

- The system SHALL summarize key topics discussed
- The system SHALL summarize files modified
- The system SHALL summarize tools used
- The system SHALL update summary periodically

18.3. WHEN displaying session list, THE system SHALL show summary

- The system SHALL show session title
- The system SHALL show message count
- The system SHALL show last activity time
- The system SHALL show summary preview

18.4. WHEN generating file diffs, THE system SHALL track changes

- The system SHALL track files created
- The system SHALL track files modified
- The system SHALL track files deleted
- The system SHALL generate diff summary

---

### Requirement 19: Undo/Redo Functionality

**User Story**: As a user, I want to undo and redo messages, so that I can correct mistakes without losing context.

**Priority**: 🔴 High | **Crate**: ricecoder-session, ricecoder-undo-redo

**Acceptance Criteria**:

19.1. WHEN the user presses Ctrl+Z, THE system SHALL undo last message

- The system SHALL remove last user message
- The system SHALL remove corresponding assistant response
- The system SHALL restore previous state
- The system SHALL update UI immediately

19.2. WHEN the user presses Ctrl+Y, THE system SHALL redo last undone message

- The system SHALL restore last undone message
- The system SHALL restore corresponding response
- The system SHALL update UI immediately
- The system SHALL clear redo stack on new message

19.3. WHEN undo/redo is performed, THE system SHALL track state

- The system SHALL maintain undo stack
- The system SHALL maintain redo stack
- The system SHALL limit stack size (configurable, default: 50)
- The system SHALL persist stacks with session

19.4. WHEN undo/redo affects files, THE system SHALL handle file changes

- The system SHALL track file modifications
- The system SHALL revert file changes on undo
- The system SHALL reapply file changes on redo
- The system SHALL handle file conflicts

---

### Requirement 42: Undo/Redo System Architecture

**User Story**: As a developer, I want a robust undo/redo system, so that state management is reliable.

**Priority**: 🟡 Medium | **Crate**: ricecoder-undo-redo

**Acceptance Criteria**:

42.1. WHEN an action is performed, THE system SHALL record the action

- The system SHALL record action type and parameters
- The system SHALL record action timestamp
- The system SHALL record action context (file, session, etc.)
- The system SHALL support action grouping (e.g., multi-line edit)
- The system SHALL log action recording via ricecoder-logging

42.2. WHEN state snapshots are created, THE system SHALL optimize storage

- The system SHALL use incremental snapshots
- The system SHALL compress snapshot data
- The system SHALL limit snapshot count
- The system SHALL garbage collect old snapshots

42.3. WHEN patches are applied, THE system SHALL validate

- The system SHALL validate patch applicability
- The system SHALL handle patch conflicts
- The system SHALL support partial patch application
- The system SHALL log patch application via ricecoder-logging

42.4. WHEN undo/redo events occur, THE system SHALL publish events

- The system SHALL publish undo event
- The system SHALL publish redo event
- The system SHALL include affected state
- The system SHALL support event subscribers

---

### Requirement 44: Session Persistence and Recovery

**User Story**: As a user, I want my sessions to persist, so that I can resume work later.

**Priority**: 🔴 High | **Crate**: ricecoder-session

**Acceptance Criteria**:

44.1. WHEN a session is created, THE system SHALL persist session data

- The system SHALL save session metadata (name, created, updated)
- The system SHALL save session messages
- The system SHALL save session state (scroll position, etc.)
- The system SHALL support incremental saves
- The system SHALL log session persistence via ricecoder-logging

44.2. WHEN the system restarts, THE system SHALL recover sessions

- The system SHALL load session list from disk
- The system SHALL restore last active session
- The system SHALL restore scroll position
- The system SHALL restore input state
- The system SHALL log session recovery via ricecoder-logging

44.3. WHEN a session is deleted, THE system SHALL clean up data

- The system SHALL delete session files
- The system SHALL delete session messages
- The system SHALL delete session state
- The system SHALL support undelete (trash, 30 days)
- The system SHALL log session deletion via ricecoder-logging

44.4. WHEN session data is corrupted, THE system SHALL handle gracefully

- The system SHALL detect data corruption
- The system SHALL attempt data recovery
- The system SHALL show error message
- The system SHALL support manual recovery
- The system SHALL log data corruption via ricecoder-logging

---

### FR-6: Session Management (Functional Requirement)

**Description**: The system shall manage multiple sessions with persistence and switching.

**Functional Behavior**:

- Create new sessions
- List all sessions
- Switch between sessions
- Rename sessions
- Delete sessions
- Persist sessions to storage
- Load sessions on startup
- Display session metadata (created, updated, message count)

**Session Storage Format**:

```
~/.ricecoder/sessions/
├── index.json              # Session index
├── {session-id}/
│   ├── metadata.json       # Session metadata
│   ├── messages.json       # Session messages
│   ├── state.json          # Session state
│   └── snapshots/          # Undo/redo snapshots
└── trash/                  # Deleted sessions (30 days)
```

**Related Crates**: ricecoder-session, ricecoder-storage

---

### FR-10: Session Compaction (Functional Requirement)

**Description**: The system shall support session compaction to reduce token usage.

**Functional Behavior**:

- Detect token overflow condition
- Summarize old messages
- Preserve important context
- Display compaction progress
- Update session metadata
- Persist compacted session
- Support compaction cancellation

**Compaction Algorithm (3-Phase)**:

1. **Analysis Phase**: Identify messages to compact based on age and importance
2. **Summarization Phase**: Generate summary of compacted messages using AI
3. **Replacement Phase**: Replace original messages with summary

**Compaction Triggers**:

| Trigger | Threshold | Action |
|---------|-----------|--------|
| Token count | 80% of context window | Warn user |
| Token count | 90% of context window | Auto-compact (if enabled) |
| Manual | `/compact` command | Immediate compaction |
| Session age | 7 days (configurable) | Suggest compaction |

**Related Crates**: ricecoder-session, ricecoder-observability

---

### FR-11: Session Export (Functional Requirement)

**Description**: The system shall support session export to Markdown format.

**Functional Behavior**:

- Export current session to Markdown
- Include all messages and metadata
- Include code blocks with syntax highlighting
- Include tool execution details
- Support file save or clipboard copy
- Display export progress
- Handle export errors gracefully

**Export Format**:

```markdown
# Session: {title}

**Created**: {date}
**Model**: {provider}/{model}
**Messages**: {count}

---

## User

{user message}

## Assistant

{assistant message}

### Tool: {tool_name}

```{language}
{tool output}
```

---

{repeat for all messages}
```

**Related Crates**: ricecoder-session, ricecoder-markdown

---

