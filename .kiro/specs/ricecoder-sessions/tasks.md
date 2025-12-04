# Ricecoder Sessions - Tasks

**Status**: TASKS PHASE

**Date**: December 4, 2025

**Phase**: Beta (1b)

---

## Implementation Plan

- [x] 1. Create ricecoder-sessions crate and core infrastructure

  - Set up new crate in workspace
  - Define session data models and error types
  - _Requirements: 1.1, 1.2, 1.3, 2.1_

  - [x] 1.1 Create ricecoder-sessions crate structure

    - Add crate to Cargo.toml workspace members
    - Create Cargo.toml with dependencies (serde, chrono, uuid, thiserror)
    - Create lib.rs with module organization
    - _Requirements: 1.1_

  - [x] 1.2 Implement core data models

    - Implement Session, SessionStatus, SessionContext, SessionMode structs
    - Implement Message, MessageRole, MessageMetadata structs
    - Implement BackgroundAgent, AgentStatus structs
    - Add serde serialization/deserialization
    - _Requirements: 1.1, 2.1_

  - [x] 1.3 Implement error types

    - Define SessionError enum with thiserror
    - Implement error context and messages
    - _Requirements: 1.1, 2.1_

  - [x] 1.4 Implement SessionManager

    - Implement session lifecycle management (create, delete, list)
    - Implement session switching logic
    - Implement session limit enforcement
    - _Requirements: 1.1, 1.2, 1.5_

  - [x] 1.5 Write property test for session limit enforcement

    - **Feature: ricecoder-sessions, Property 4: Session Limit Enforcement**
    - **Validates: Requirements 1.1, 1.5**

- [x] 2. Implement session persistence and storage

  - Implement SessionStore for disk persistence
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_

  - [x] 2.1 Implement SessionStore

    - Implement save() method with JSON serialization
    - Implement load() method with deserialization
    - Implement list() method for session discovery
    - Handle session directory structure (~/.ricecoder/sessions/)
    - _Requirements: 2.1, 2.2_

  - [x] 2.2 Implement session file management

    - Create session directory structure on first use
    - Implement session file naming and organization
    - Implement session cleanup and archival
    - _Requirements: 2.4_

  - [x] 2.3 Implement session export functionality

    - Implement export() method to write sessions to user-specified files
    - Support JSON format with all session data
    - _Requirements: 2.5_

  - [x] 2.4 Write property test for persistence round-trip

    - **Feature: ricecoder-sessions, Property 1: Session Persistence Round-Trip**
    - **Validates: Requirements 2.1, 2.2**

- [x] 3. Implement history management

  - Implement HistoryManager for conversation history
  - _Requirements: 2.3_

  - [x] 3.1 Implement HistoryManager

    - Implement add_message() method
    - Implement message ordering by timestamp
    - Implement history search and filtering
    - _Requirements: 2.3_

  - [x] 3.2 Implement history operations

    - Implement get_recent_messages() method
    - Implement search_by_content() method
    - Implement history size limits
    - _Requirements: 2.3_

  - [x] 3.3 Write property test for history ordering

    - **Feature: ricecoder-sessions, Property 2: History Ordering**
    - **Validates: Requirements 2.3**

- [x] 4. Implement context management

  - Implement ContextManager for session context
  - _Requirements: 1.4_

  - [x] 4.1 Implement ContextManager

    - Implement set_context() method
    - Implement get_context() method
    - Implement context isolation between sessions
    - _Requirements: 1.4_

  - [x] 4.2 Implement context operations

    - Implement add_file() and remove_file() methods
    - Implement project switching
    - Implement context persistence with session
    - _Requirements: 1.4_

  - [x] 4.3 Write property test for context isolation

    - **Feature: ricecoder-sessions, Property 3: Context Isolation**
    - **Validates: Requirements 1.4**

- [x] 5. Implement session routing and message handling

  - Implement SessionRouter for message routing
  - _Requirements: 1.2, 1.3_

  - [x] 5.1 Implement SessionRouter

    - Implement route_to_active_session() method
    - Implement session creation and switching
    - Track active session state
    - _Requirements: 1.2_

  - [x] 5.2 Implement message routing logic

    - Route messages to correct session
    - Prevent cross-session message leakage
    - Handle session switching during message processing
    - _Requirements: 1.2_

  - [x] 5.3 Write property test for message routing correctness

    - **Feature: ricecoder-sessions, Property 5: Message Routing Correctness**
    - **Validates: Requirements 1.2**

- [x] 6. Integrate with TUI for session display

  - Implement session list rendering
  - _Requirements: 1.3_

  - [x] 6.1 Update TUI session widget integration

    - Integrate SessionManager with existing TUI session widgets
    - Ensure session status (Active, Paused, Archived) displays correctly
    - Connect session switching to router
    - _Requirements: 1.3_

  - [x] 6.2 Write property test for session list completeness

    - **Feature: ricecoder-sessions, Property 6: Session List Completeness**
    - **Validates: Requirements 1.3**

- [-] 7. Implement session sharing

  - Implement ShareService for session sharing
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

  - [x] 7.1 Implement ShareService

    - Implement generate_share_link() method with unique IDs
    - Implement share expiration logic
    - Implement share permissions enforcement
    - _Requirements: 3.1, 3.5_

  - [x] 7.2 Implement shared session access

    - Implement read-only session view
    - Implement history and context filtering based on permissions
    - _Requirements: 3.2, 3.4_

  - [x] 7.3 Implement session import

    - Implement import_shared_session() method
    - Create new local session from shared session
    - Preserve context and history
    - _Requirements: 3.3_

  - [x] 7.4 Write property test for share link uniqueness

    - **Feature: ricecoder-sessions, Property 7: Share Link Uniqueness**
    - **Validates: Requirements 3.1**

  - [ ] 7.5 Write property test for shared session import round-trip
    - **Feature: ricecoder-sessions, Property 8: Shared Session Import Round-Trip**
    - **Validates: Requirements 3.3**

  - [x] 7.6 Write property test for share privacy settings enforcement

    - **Feature: ricecoder-sessions, Property 9: Share Privacy Settings Enforcement**
    - **Validates: Requirements 3.4**

  - [x] 7.7 Write property test for share link expiration

    - **Feature: ricecoder-sessions, Property 10: Share Link Expiration**
    - **Validates: Requirements 3.5**

- [x] 8. Implement background agent management

  - Implement BackgroundAgentManager for async agent execution
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

  - [x] 8.1 Implement BackgroundAgentManager

    - Implement start_agent() method for async execution
    - Implement agent status tracking
    - Implement agent isolation
    - _Requirements: 4.1, 4.5_

  - [x] 8.2 Implement agent status monitoring

    - Implement get_agent_status() method
    - Track Running, Completed, Failed, Cancelled states
    - Integrate with TUI for status display
    - _Requirements: 4.2_

  - [x] 8.3 Implement agent control operations

    - Implement pause_agent() method
    - Implement cancel_agent() method
    - Implement state transition logic
    - _Requirements: 4.4_

  - [x] 8.4 Implement agent completion notifications

    - Implement notification event emission
    - Integrate with TUI Agent for display
    - _Requirements: 4.3_

  - [x] 8.5 Write property test for background agent async execution

    - **Feature: ricecoder-sessions, Property 11: Background Agent Async Execution**
    - **Validates: Requirements 4.1**

  - [x] 8.6 Write property test for background agent status display
    - **Feature: ricecoder-sessions, Property 12: Background Agent Status Display**
    - **Validates: Requirements 4.2**

  - [x] 8.7 Write property test for background agent completion notification
    - **Feature: ricecoder-sessions, Property 13: Background Agent Completion Notification**
    - **Validates: Requirements 4.3**

  - [x] 8.8 Write property test for background agent state transitions
    - **Feature: ricecoder-sessions, Property 14: Background Agent State Transitions**
    - **Validates: Requirements 4.4**

  - [x] 8.9 Write property test for background agent isolation

    - **Feature: ricecoder-sessions, Property 15: Background Agent Isolation**
    - **Validates: Requirements 4.5**

- [x] 9. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 10. Unit Tests

  - Write unit tests for SessionStore operations
  - Write unit tests for HistoryManager operations
  - Write unit tests for ContextManager operations
  - Write unit tests for ShareService operations
  - Write unit tests for BackgroundAgentManager operations
  - _Requirements: 1.1, 2.1, 2.3, 1.4, 3.1, 4.1_

- [x] 11. Integration Tests

  - Write integration tests for full session lifecycle
  - Write integration tests for multi-session operations
  - Write integration tests for session sharing workflow
  - Write integration tests for background agent execution
  - _Requirements: 1.1, 1.2, 2.1, 3.1, 4.1_

---

## Wiki Documentation Tasks

When this feature is complete, create and update wiki documentation:

- [x] Create Feature Guide Page

  - Location: `projects/ricecoder.wiki/Sessions.md`
  - Content: Overview, usage, configuration, examples, troubleshooting
  - Link from [Home](../../projects/ricecoder.wiki/Home.md)
  - Use template from [WIKI_DOCUMENTATION_TEMPLATE.md](../ricecoder/WIKI_DOCUMENTATION_TEMPLATE.md)
  - _Requirements: Requirement 9_

- [x] Update Development Roadmap

  - File: `projects/ricecoder.wiki/Development-Roadmap.md`
  - Mark feature as complete (✅)
  - Update status from 📋 Planned to ✅ Complete
  - Update timeline if needed
  - Add link to feature guide
  - _Requirements: Requirement 9_

- [x] Update Project Status

  - File: `projects/ricecoder.wiki/Project-Status.md`
  - Update feature status table
  - Update metrics and statistics
  - Update success criteria
  - _Requirements: Requirement 9_

- [x] Update Home Page

  - File: `projects/ricecoder.wiki/Home.md`
  - Add link to feature guide in Phase 2 section
  - Update latest news if applicable
  - _Requirements: Requirement 9_

- [x] Update Main README

  - File: `projects/ricecoder/README.md`
  - Update development status
  - Update feature checklist
  - Update phase completion info
  - _Requirements: Requirement 9_

- [x] Commit Wiki Updates

  - Commit message: "Document Sessions in wiki"
  - Include link to feature guide
  - _Requirements: Requirement 9_
