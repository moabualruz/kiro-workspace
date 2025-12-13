# Ricecoder Sessions - Requirements

**Status**: REQUIREMENTS PHASE

**Date**: December 1, 2025

**Phase**: Beta (1b)

**Parent Spec**: `.kiro/specs/ricecoder/`

**Reference**: OpenCode, Cursor, Warp

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Introduction

The Sessions module provides multi-session support for running multiple agents in parallel, session persistence, sharing, and background agent execution.

## Glossary

**Project Context**: All terms and features in this spec refer to the **standalone RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **Session**: An isolated agent conversation and execution context
- **Multi-session**: Running multiple sessions simultaneously
- **Background Agent**: Agent running asynchronously without blocking
- **Session Sharing**: Sharing session state via links

---

## Requirements

### Requirement 1: Multi-Session Support

**User Story:** As a developer, I want to run multiple agents in parallel, so that I can work on different tasks simultaneously.

**Acceptance Criteria**

1. WHEN a developer starts multiple sessions THEN the Sessions Manager SHALL create and maintain up to the configured session limit concurrently
2. WHEN a developer switches between sessions THEN the Sessions Router SHALL route subsequent messages to the active session without affecting other sessions
3. WHEN displaying the session list THEN the TUI Agent SHALL render all active sessions with their current status (Active, Paused, Archived)
4. WHEN a developer modifies context in one session THEN the ContextManager SHALL ensure changes do not affect other sessions
5. WHEN the system starts THEN the Sessions Manager SHALL load the configured session limit from configuration and enforce it during session creation

**Priority**: MUST

### Requirement 2: Session Persistence

**User Story:** As a developer, I want my sessions saved, so that I can resume work after closing the terminal.

**Acceptance Criteria**

1. WHEN a developer closes a session THEN the SessionStore SHALL persist the session state (context, history, metadata) to disk in JSON format
2. WHEN the application starts THEN the SessionStore SHALL load all persisted sessions and restore them to their previous state
3. WHEN messages are added to a session THEN the HistoryManager SHALL maintain all messages ordered by timestamp and persist them with the session
4. WHEN a developer requests session deletion THEN the SessionStore SHALL remove the session file and archive it to a backup location
5. WHEN a developer exports a session THEN the SessionStore SHALL write the complete session (context, history, metadata) to a user-specified file in JSON format

**Priority**: MUST

### Requirement 3: Session Sharing

**User Story:** As a developer, I want to share sessions with teammates, so that we can collaborate and debug together.

**Acceptance Criteria**

1. WHEN a developer requests to share a session THEN the ShareService SHALL generate a unique shareable link with a session ID and optional expiration timestamp
2. WHEN a teammate accesses a shared session link THEN the system SHALL display the session in read-only mode with all history and context visible
3. WHEN a developer imports a shared session THEN the system SHALL create a new local session with the shared session's context and history
4. WHEN creating a share THEN the ShareService SHALL support privacy settings (read-only, include_history, include_context) configurable per share
5. WHEN a share link expires THEN the ShareService SHALL reject access attempts and return an error indicating the link has expired

**Priority**: SHOULD

### Requirement 4: Background Agents

**User Story:** As a developer, I want agents to run in the background, so that I can continue working while tasks complete.

**Acceptance Criteria**

1. WHEN a developer starts a background agent THEN the BackgroundAgentManager SHALL execute the agent asynchronously without blocking the active session
2. WHEN a background agent is running THEN the system SHALL display its status (Running, Completed, Failed, Cancelled) in the session UI
3. WHEN a background agent completes THEN the system SHALL emit a notification event that the TUI Agent can display to the developer
4. WHEN a developer requests to pause or cancel a background agent THEN the BackgroundAgentManager SHALL transition the agent to the requested state and stop execution
5. WHEN multiple background agents run THEN the system SHALL isolate each agent's execution context to prevent interference between agents

**Priority**: SHOULD

---

## Dependencies

- `.kiro/specs/ricecoder-tui/` - TUI for session display
- `.kiro/specs/ricecoder-storage/` - Session persistence

## Related Specs

- `.kiro/specs/ricecoder-agents/` - Agent execution
