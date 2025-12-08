# Conversation Sharing - Implementation Plan

**Status**: IMPLEMENTATION COMPLETE - WIKI DOCUMENTATION PENDING

**Date**: December 8, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/crates/ricecoder-sessions/src/` and `projects/ricecoder/crates/ricecoder-cli/src/`
- ✅ Tests: `projects/ricecoder/crates/ricecoder-sessions/tests/` and `projects/ricecoder/crates/ricecoder-cli/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

Implement conversation sharing with shareable links, read-only access, and permission-based data filtering for team collaboration.

**Related Specs**:

- Requirements: `.kiro/specs/ricecoder-sharing/requirements.md`
- Design: `.kiro/specs/ricecoder-sharing/design.md`

**Current Status**:

- ✅ ShareService fully implemented with all required methods
- ✅ SessionsCommand fully implemented with all share command handlers
- ✅ CLI router has SessionsSubcommand enum with all share subcommands
- ✅ Share viewer display fully implemented
- ✅ Property-based tests implemented for all correctness properties
- ✅ Integration tests implemented for end-to-end workflows
- ⏳ Wiki documentation needs to be updated (Development Roadmap)

---

## Implementation Plan

- [x] 1. Enhance ShareService with Additional Methods

  - [x] 1.1 Add `list_shares_for_session(session_id)` method
    - Filter shares by session_id
    - Return only non-expired, non-revoked shares
    - _Requirements: 1.4, 5.1, 5.2_

  - [x] 1.2 Add `invalidate_session_shares(session_id)` method
    - Mark all shares for a session as invalid when session is deleted
    - Remove shares from registry
    - _Requirements: 5.5_

  - [x] 1.3 Write unit tests for ShareService enhancements
    - Test `list_shares_for_session()` with multiple shares
    - Test `invalidate_session_shares()` removes all session shares
    - Test filtering of expired and revoked shares
    - _Requirements: 1.4, 5.1, 5.2, 5.5_

- [x] 2. Extend CLI Router with Share Subcommands

  - [x] 2.1 Add share subcommand variants to SessionsSubcommand enum in router.rs
    - Add `Share { expires_in: Option<u64>, no_history: bool, no_context: bool }` variant
    - Add `ShareList` variant
    - Add `ShareRevoke { share_id: String }` variant
    - Add `ShareInfo { share_id: String }` variant
    - Add `ShareView { share_id: String }` variant
    - _Requirements: 1.1, 1.4, 1.5, 4.1_

  - [x] 2.2 Update CLI router command parsing for share subcommands
    - Add share subcommand parsing to SessionsSubcommand enum
    - Parse `share [--expires-in <seconds>] [--no-history] [--no-context]` command
    - Parse `share list` command
    - Parse `share revoke <share_id>` command
    - Parse `share info <share_id>` command
    - Parse `share view <share_id>` command
    - Add help text for all share commands
    - _Requirements: 1.1, 1.4, 1.5, 4.1_

  - [x] 2.3 Update CommandRouter to dispatch share subcommands
    - Map SessionsSubcommand variants to SessionsAction variants
    - Route share commands to SessionsCommand handler
    - _Requirements: 1.1, 1.4, 1.5, 4.1_

- [x] 3. Extend SessionsCommand with Share Command Handlers

  - [x] 3.1 Add share action variants to SessionsAction enum
    - Add `Share { expires_in: Option<u64>, no_history: bool, no_context: bool }` variant
    - Add `ShareList` variant
    - Add `ShareRevoke { share_id: String }` variant
    - Add `ShareInfo { share_id: String }` variant
    - Add `ShareView { share_id: String }` variant
    - _Requirements: 1.1, 1.4, 1.5, 4.1_

  - [x] 3.2 Implement `handle_share()` command handler
    - Call `ShareService.generate_share_link()` with permissions
    - Return share ID to user with format: "Share link: <UUID>"
    - Include expiration info if applicable
    - Handle error if no active session
    - _Requirements: 1.1, 1.2_

  - [x] 3.3 Implement `handle_share_list()` command handler
    - Call `ShareService.list_shares()` to get all active shares
    - Display table with: share_id, session_id, created_at, expires_at, permissions
    - Filter out revoked and expired shares
    - _Requirements: 1.4, 5.1, 5.2_

  - [x] 3.4 Implement `handle_share_revoke()` command handler
    - Call `ShareService.revoke_share(share_id)`
    - Return confirmation: "Share <share_id> revoked successfully"
    - Handle error if share not found
    - _Requirements: 1.5, 5.3_

  - [x] 3.5 Implement `handle_share_info()` command handler
    - Call `ShareService.get_share(share_id)`
    - Display: share_id, session_id, created_at, expires_at, permissions
    - Show session information (name, message count, context files)
    - _Requirements: 5.2_

  - [x] 3.6 Implement `handle_share_view()` command handler
    - Validate share exists and is not expired
    - Validate share is not revoked
    - Call `ShareService.get_share(share_id)` to retrieve share metadata
    - Call `ShareService.create_shared_session_view()` to get filtered session
    - Display session with read-only mode enforced
    - _Requirements: 4.1, 2.1, 2.2, 2.3, 2.4_

  - [x] 3.7 Update SessionsCommand.execute() to dispatch share actions
    - Match on SessionsAction variants
    - Call appropriate handler for each action
    - _Requirements: 1.1, 1.4, 1.5, 4.1_

  - [x] 3.8 Write unit tests for CLI command handlers
    - Test share command generation and output format
    - Test share list command output format
    - Test share revoke command execution
    - Test share info command output
    - Test share view command execution
    - Test error cases (no active session, invalid share_id)
    - _Requirements: 1.1, 1.4, 1.5, 5.1, 5.2, 4.1_

- [x] 4. Implement Share Viewer Display

  - [x] 4.1 Implement read-only session display
    - Display header: "Shared Session: <session_name>" with permission indicators
    - Display permission indicators: "[Read-Only] [History: Yes/No] [Context: Yes/No]"
    - Display session metadata: created_at, expires_at (if applicable)
    - Display messages (if include_history=true, otherwise show "History excluded")
    - Display context files (if include_context=true, otherwise show "Context excluded")
    - Apply syntax highlighting to code blocks
    - _Requirements: 4.2, 4.3, 4.4_

  - [x] 4.2 Implement message navigation for long sessions
    - Support pagination or scrolling through messages
    - Display message count and current position (e.g., "Message 1-10 of 50")
    - Support next/previous navigation
    - _Requirements: 4.5_

  - [x] 4.3 Enforce read-only mode in UI
    - Disable message editing UI
    - Disable command execution UI
    - Disable context file addition UI
    - Return `ReadOnlySession` error if user attempts modification
    - Display "Read-Only" indicator in UI
    - _Requirements: 2.1, 2.2, 2.3, 2.4_

  - [x] 4.4 Write unit tests for share viewer
    - Test share validation (exists, not expired, not revoked)
    - Test session retrieval and filtering
    - Test read-only enforcement (modifications fail)
    - Test permission indicators display
    - Test message navigation
    - Test error handling (expired, revoked, deleted session)
    - _Requirements: 2.1, 2.2, 2.3, 2.4, 4.1, 4.2, 4.3, 4.4, 4.5_

- [x] 5. Write Property-Based Tests for Correctness Properties

  - [x] 5.1 Write property test for link uniqueness
    - **Feature: ricecoder-sharing, Property 1: Link Uniqueness**
    - Generate 100+ shares and verify all IDs are unique
    - Verify all IDs follow UUID format
    - **Validates: Requirements 1.1**

  - [x] 5.2 Write property test for link accessibility

    - **Feature: ricecoder-sharing, Property 2: Link Accessibility**
    - Generate share, access with link, verify session returned
    - Verify returned session matches original (with filtering applied)
    - **Validates: Requirements 1.3, 4.1**

  - [x] 5.3 Write property test for share list completeness

    - **Feature: ricecoder-sharing, Property 3: Share List Completeness**
    - Create 10+ shares, verify list contains all
    - Verify each share includes creation date and expiration
    - **Validates: Requirements 1.4, 5.1**

  - [x] 5.4 Write property test for revocation completeness

    - **Feature: ricecoder-sharing, Property 4: Revocation Completeness**
    - Revoke share, verify access fails with ShareRevoked error
    - Verify revoked share no longer appears in list
    - **Validates: Requirements 1.5, 5.3**

  - [x] 5.5 Write property test for history filtering

    - **Feature: ricecoder-sharing, Property 5: History Filtering**
    - Create share with include_history=false, verify history empty
    - Create share with include_history=true, verify history present
    - **Validates: Requirements 3.4, 4.2**

  - [x] 5.6 Write property test for context filtering

    - **Feature: ricecoder-sharing, Property 6: Context Filtering**
    - Create share with include_context=false, verify context empty
    - Create share with include_context=true, verify context present
    - **Validates: Requirements 3.5, 4.3**

  - [x] 5.7 Write property test for expiration enforcement

    - **Feature: ricecoder-sharing, Property 7: Expiration Enforcement**
    - Create share with short expiration, wait for expiration, verify access fails
    - Create share without expiration, verify access always works
    - **Validates: Requirements 3.1, 3.2**

  - [x] 5.8 Write property test for read-only enforcement

    - **Feature: ricecoder-sharing, Property 8: Read-Only Enforcement**
    - Access shared session, verify read_only=true
    - Attempt all modification types (edit, execute, add context), verify all fail
    - **Validates: Requirements 2.1, 2.2, 2.3, 2.4**

  - [x] 5.9 Write property test for metadata visibility

    - **Feature: ricecoder-sharing, Property 9: Metadata Visibility**
    - Access shared session, verify metadata present (name, created_at)
    - Verify metadata matches original session
    - **Validates: Requirements 4.3**

  - [x] 5.10 Write property test for session deletion invalidation

    - **Feature: ricecoder-sharing, Property 10: Session Deletion Invalidation**
    - Delete session, verify all associated shares become invalid
    - Verify access to deleted session's shares fails
    - **Validates: Requirements 5.5**

  - [x] 5.11 Write property test for automatic expiration cleanup

    - **Feature: ricecoder-sharing, Property 11: Automatic Expiration Cleanup**
    - Create expired share, run cleanup, verify share removed
    - Verify access to cleaned-up share fails
    - **Validates: Requirements 5.4**

- [x] 6. Write Integration Tests for End-to-End Workflows

  - [x] 6.1 Write integration test for share creation and access workflow
    - Create session, generate share, access via link, verify session displayed
    - Test with various permission combinations
    - _Requirements: 1.1, 1.2, 1.3, 4.1, 4.2_

  - [x] 6.2 Write integration test for share management workflow
    - Create multiple shares, list them, revoke one, verify list updated
    - _Requirements: 1.4, 1.5, 5.1, 5.3_

  - [x] 6.3 Write integration test for permission enforcement
    - Create shares with different permission combinations
    - Verify each share returns correct filtered data
    - _Requirements: 3.3, 3.4, 3.5, 4.2, 4.3_

  - [x] 6.4 Write integration test for expiration workflow
    - Create share with short expiration, wait, verify access fails
    - Create share without expiration, verify access always works
    - _Requirements: 3.1, 3.2_

  - [x] 6.5 Write integration test for read-only enforcement

    - Access shared session, attempt modifications, verify all fail
    - _Requirements: 2.1, 2.2, 2.3, 2.4_

- [x] 7. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 8. Documentation and Wiki Updates

  - [x] 8.1 Create wiki page for Conversation Sharing feature

    - Document feature overview and key capabilities
    - Provide usage examples for all commands
    - Document permission flags and expiration
    - Add troubleshooting section
    - _Related: ricecoder-wiki-documentation.md steering_

  - [x] 8.2 Update Development Roadmap in wiki



    - Mark Conversation Sharing as complete
    - Update phase completion status
    - _Related: ricecoder-wiki-documentation.md steering_
    - **Note**: This is the only remaining task. All implementation is complete.

- [x] 9. Final Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
- **Sessions Spec**: `.kiro/specs/ricecoder-sessions/requirements.md`
- **Wiki Documentation**: `.kiro/steering/ricecoder-wiki-documentation.md`

---
