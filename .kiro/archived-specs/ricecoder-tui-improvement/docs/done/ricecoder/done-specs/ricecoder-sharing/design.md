# Conversation Sharing - Design

**Status**: DESIGN COMPLETE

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

Conversation Sharing enables users to share sessions with team members via shareable links with read-only access and permission-based data filtering. The feature leverages the existing `ShareService` in `ricecoder-sessions` crate and extends the CLI with share management commands.

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

**Existing Components**:

- `ShareService`: Core service managing session shares (link generation, expiration, permissions)
- `SessionShare`: Data model for share metadata (id, session_id, created_at, expires_at, permissions)
- `SharePermissions`: Permission flags (read_only, include_history, include_context)
- `Session`: Session data model with context, history, and metadata
- `SessionsCommand`: CLI command handler for session operations
- `CLI Router`: Command routing and dispatch system

---

## Architecture

```
CLI Router
  ↓
SessionsCommand (with Share subcommands)
  ↓
ShareService (existing)
  ├─ Link Generation (UUID-based)
  ├─ Permission Enforcement (read_only, include_history, include_context)
  ├─ Expiration Management (optional TTL)
  ├─ Share Registry (in-memory HashMap)
  └─ Lifecycle Management (cleanup, revocation)
  ↓
Session Data Model
  ├─ Messages (filtered by include_history)
  ├─ Context (filtered by include_context)
  └─ Metadata (name, created_at, etc.)
```

**Data Flow**:

1. User executes `/share` command via CLI with optional expiration and permissions
2. SessionsCommand routes to ShareService
3. ShareService generates unique link (UUID) and stores metadata with permissions
4. User shares link with team members
5. Viewer accesses link via `rice share view <share_id>`
6. ShareService validates link (checks expiration, existence, revocation status)
7. ShareService creates filtered session view based on permissions
8. Viewer sees read-only session with permitted data (messages, context based on flags)

---

## Components

### ShareService (Existing - Enhanced)

Located in `ricecoder-sessions/src/share.rs`

**Responsibilities**:

- Generate unique shareable links (UUID-based)
- Store share metadata (session_id, permissions, expiration)
- Validate share access (check expiration, existence, revocation)
- Create filtered session views based on permissions
- Revoke shares and clean up expired shares
- Manage share lifecycle (creation, expiration, deletion)

**Key Methods**:

- `generate_share_link(session_id, permissions, expires_in)`: Create new share with optional expiration
  - Generates UUID-based share ID (Requirement 1.1)
  - Stores metadata with creation timestamp
  - Returns share ID to caller (Requirement 1.2)
  - Supports optional expiration time (Requirement 3.1)
  
- `get_share(share_id)`: Retrieve share, checking expiration and revocation status
  - Validates share exists (Requirement 1.3)
  - Checks if share is expired (Requirement 3.2)
  - Checks if share is revoked (Requirement 1.5)
  - Returns error if any validation fails
  
- `create_shared_session_view(session, permissions)`: Filter session based on permissions
  - Filters message history if `include_history=false` (Requirement 3.4)
  - Filters context files if `include_context=false` (Requirement 3.5)
  - Always sets `read_only=true` (Requirement 2.1)
  - Returns filtered session with metadata (Requirement 4.3)
  
- `revoke_share(share_id)`: Remove share from registry immediately
  - Marks share as revoked (Requirement 1.5)
  - Prevents future access (Requirement 5.3)
  - Returns confirmation to caller
  
- `list_shares(user_id)`: Get all active shares for user
  - Returns all non-revoked, non-expired shares (Requirement 1.4)
  - Includes creation date and expiration (Requirement 5.1)
  - Includes permissions for each share (Requirement 5.2)
  
- `cleanup_expired_shares()`: Remove expired shares (background task)
  - Runs periodically to clean up expired shares (Requirement 5.4)
  - Removes shares where `expires_at < now()`
  - Can be called manually or scheduled
  
- `invalidate_session_shares(session_id)`: Invalidate all shares for a session when it's deleted
  - Called when session is deleted (Requirement 5.5)
  - Marks all associated shares as invalid
  - Prevents access to deleted session via share link

**Data Structures**:

- `SessionShare`: Contains id, session_id, created_at, expires_at, permissions, revoked_at
  - `id`: UUID (unique, unpredictable)
  - `session_id`: Reference to shared session
  - `created_at`: Timestamp of share creation
  - `expires_at`: Optional expiration timestamp
  - `permissions`: SharePermissions struct
  - `revoked_at`: Optional revocation timestamp
  
- `SharePermissions`: Flags for controlling shared data
  - `read_only`: Always true (Requirement 2.1)
  - `include_history`: Whether to include message history (Requirement 3.4)
  - `include_context`: Whether to include project context (Requirement 3.5)

### CLI Share Commands

Extend `ricecoder-cli/src/commands/sessions.rs` with share subcommands

**Commands**:

1. `/share [--expires-in <seconds>] [--no-history] [--no-context]`: Generate link for current session
   - **Requirement 1.1**: Generates unique shareable link
   - **Requirement 1.2**: Returns shareable link to user
   - **Requirement 3.1**: Supports optional expiration time (default: no expiration)
   - **Requirement 3.3**: Supports permission flags (--no-history, --no-context)
   - Output: "Share link: <UUID>" with optional expiration info
   - Error: SessionNotActive if no active session

2. `/share list`: List all active shares
   - **Requirement 1.4**: Displays all active shares for user
   - **Requirement 5.1**: Shows creation date and expiration for each share
   - **Requirement 5.2**: Shows session_id, permissions, and expiration details
   - Output: Table with columns: share_id, session_id, created_at, expires_at, permissions
   - Filters out revoked and expired shares

3. `/share revoke <share_id>`: Revoke a share
   - **Requirement 1.5**: Immediately invalidates the share
   - **Requirement 5.3**: Removes share from registry
   - Output: "Share <share_id> revoked successfully"
   - Error: ShareNotFound if share doesn't exist

4. `/share info <share_id>`: Show share details
   - **Requirement 5.2**: Displays full share metadata
   - Shows: share_id, session_id, created_at, expires_at, permissions, revocation status
   - Shows session information (name, message count, context files)
   - Output: Formatted details with permission indicators

**Integration Points**:

- Extend `SessionsAction` enum with share variants (Share, ShareList, ShareRevoke, ShareInfo)
- Add share subcommand parsing to CLI router
- Integrate with existing SessionsCommand handler
- Use existing session context for current session
- Reuse existing session display formatting for consistency

### Share Viewer

Extend `ricecoder-cli` to support viewing shared sessions

**Responsibilities**:

- Accept share link/ID as input
- Retrieve session from ShareService
- Display session with read-only mode enforced
- Show session metadata and messages
- Support navigation through long sessions
- Prevent modifications (message editing, command execution, context additions)

**Commands**:

- `rice share view <share_id>`: View a shared session
  - **Requirement 4.1**: Validates share exists and retrieves session data
  - **Requirement 4.2**: Displays all permitted messages (filtered by include_history)
  - **Requirement 4.3**: Displays session metadata (name, created_at, context if permitted)
  - **Requirement 4.4**: Properly formats code blocks with syntax highlighting
  - **Requirement 4.5**: Supports message navigation for long sessions
  - **Requirement 2.1**: Enforces read-only mode (no modifications allowed)
  - **Requirement 2.2, 2.3, 2.4**: Prevents message editing, command execution, context additions
  
  **Validation Steps**:
  1. Check share exists (ShareNotFound error if not)
  2. Check share not expired (ShareExpired error if expired)
  3. Check share not revoked (ShareRevoked error if revoked)
  4. Check session still exists (SessionNotFound error if deleted)
  
  **Display Format**:
  - Header: "Shared Session: <session_name>" with permission indicators
  - Permission indicators: "[Read-Only] [History: Yes/No] [Context: Yes/No]"
  - Session metadata: Created at, expires at (if applicable)
  - Messages: Display all messages if include_history=true, otherwise show "History excluded"
  - Context: Display context files if include_context=true, otherwise show "Context excluded"
  - Navigation: Support scrolling/pagination for long sessions
  
  **Read-Only Enforcement**:
  - Disable message editing UI
  - Disable command execution
  - Disable context file additions
  - Show "Read-Only" indicator in UI
  - Return error if user attempts modification

**Integration Points**:

- New CLI command: `rice share view <share_id>`
- Reuse existing session display logic
- Enforce read-only mode in UI (disable editing, command execution)
- Display permission indicators (e.g., "History excluded" if include_history=false)
- Use existing message formatting and syntax highlighting

---

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Link Uniqueness

*For any* two shares generated, the share IDs SHALL be unique and follow UUID format.

**Validates: Requirements 1.1**

**Rationale**: Ensures each share has a unique, unpredictable identifier. UUIDs provide cryptographic randomness and prevent collisions.

### Property 2: Link Accessibility

*For any* generated share link, accessing the session with that link SHALL return the session data.

**Validates: Requirements 1.3, 4.1**

**Rationale**: Verifies that shared links work correctly and viewers can access shared sessions.

### Property 3: Share List Completeness

*For any* set of active shares, the `/share list` command SHALL return all active shares with creation date and expiration.

**Validates: Requirements 1.4, 5.1, 5.2**

**Rationale**: Ensures users can see all their active shares with complete metadata and manage them effectively.

### Property 4: Revocation Completeness

*For any* revoked share, subsequent access attempts SHALL return an error (ShareRevoked).

**Validates: Requirements 1.5, 5.3**

**Rationale**: Verifies that revocation immediately prevents access to shared sessions.

### Property 5: History Filtering

*For any* shared session with `include_history=false`, the returned session SHALL have an empty message history.

**Validates: Requirements 3.4, 4.2**

**Rationale**: Ensures privacy control - users can share sessions without conversation history.

### Property 6: Context Filtering

*For any* shared session with `include_context=false`, the returned session SHALL have empty context files and custom data.

**Validates: Requirements 3.5, 4.3**

**Rationale**: Ensures privacy control - users can share sessions without project context.

### Property 7: Expiration Enforcement

*For any* share with expiration time set, accessing the share after expiration SHALL return an error (ShareExpired).

**Validates: Requirements 3.1, 3.2**

**Rationale**: Ensures time-based access control - shares automatically expire after specified time.

### Property 8: Read-Only Enforcement

*For any* shared session, the `read_only` permission flag SHALL be set to true, preventing modifications.

**Validates: Requirements 2.1, 2.2, 2.3, 2.4, 2.5**

**Rationale**: Ensures viewers cannot modify shared sessions - all modification attempts fail and permitted content is viewable.

### Property 9: Metadata Visibility

*For any* shared session, session metadata (name, created_at) SHALL be visible to viewers.

**Validates: Requirements 4.3**

**Rationale**: Ensures viewers can understand context of shared sessions.

### Property 10: Session Deletion Invalidation

*For any* session that is deleted, all associated shares SHALL become invalid (return error on access).

**Validates: Requirements 5.5**

**Rationale**: Ensures shares are cleaned up when sessions are deleted - no orphaned shares.

### Property 11: Automatic Expiration Cleanup

*For any* share that has expired, it SHALL be automatically cleaned up and no longer accessible.

**Validates: Requirements 5.4**

**Rationale**: Ensures expired shares are removed from registry - prevents stale data accumulation.

### Property 12: Link Return on Generation

*For any* `/share` command execution, the generated share ID SHALL be returned to the user.

**Validates: Requirements 1.2**

**Rationale**: Ensures users receive the shareable link immediately after generation for distribution.

---

## Error Handling

**Share Access Errors** (when accessing shared sessions):

- `ShareNotFound`: Share ID does not exist (Requirement 1.3)
- `ShareExpired`: Share has expired (Requirement 3.2)
- `ShareRevoked`: Share has been revoked (Requirement 1.5)
- `SessionNotFound`: Session associated with share no longer exists (Requirement 5.5)
- `InvalidShareId`: Share ID format is invalid

**Command Errors** (when executing share commands):

- `SessionNotActive`: No active session to share (Requirement 1.1)
- `InvalidExpiration`: Expiration time is in the past or invalid
- `PermissionDenied`: User does not have permission to revoke share
- `ShareAlreadyRevoked`: Attempting to revoke already-revoked share

**Modification Prevention Errors** (when attempting modifications on read-only sessions):

- `ReadOnlySession`: Cannot modify messages (Requirement 2.2)
- `ReadOnlySession`: Cannot execute commands (Requirement 2.3)
- `ReadOnlySession`: Cannot add context files (Requirement 2.4)

**All errors SHALL include context** (share_id, reason, timestamp) for debugging and user feedback.

**Error Propagation**:

- All errors are explicit and typed (not generic strings)
- Errors include actionable messages for users
- Errors include technical details for debugging

---

## Testing Strategy

### Unit Testing

**ShareService Tests**:

- Test link generation (uniqueness, format, UUID compliance)
- Test permission-based filtering (history, context combinations)
- Test expiration validation (expired, not expired, no expiration)
- Test revocation logic (revoke, access after revoke)
- Test share metadata storage and retrieval
- Test error handling (ShareNotFound, ShareExpired, ShareRevoked)
- Test session deletion invalidation
- Test cleanup of expired shares

**CLI Command Tests**:

- Test `/share` command parsing and execution
- Test `/share list` command output format
- Test `/share revoke` command execution
- Test `/share info` command output
- Test error cases (no active session, invalid share_id)

**Share Viewer Tests**:

- Test `rice share view` command parsing
- Test read-only enforcement (modifications fail)
- Test permission indicators display
- Test message navigation for long sessions
- Test error handling (expired, revoked, deleted session)

### Property-Based Testing

- **Property 1**: Link uniqueness - Generate 100+ shares, verify all IDs are unique
- **Property 2**: Link accessibility - Generate share, access with link, verify session returned
- **Property 3**: Share list completeness - Create 10+ shares, verify list contains all
- **Property 4**: Revocation completeness - Revoke share, verify access fails
- **Property 5**: History filtering - Create share with include_history=false, verify history empty
- **Property 6**: Context filtering - Create share with include_context=false, verify context empty
- **Property 7**: Expiration enforcement - Create share with short expiration, wait, verify access fails
- **Property 8**: Read-only enforcement - Access shared session, verify all modification types fail
- **Property 9**: Metadata visibility - Access shared session, verify metadata present
- **Property 10**: Session deletion invalidation - Delete session, verify shares become invalid
- **Property 11**: Automatic expiration cleanup - Create expired share, verify cleanup removes it

### Integration Testing

- Test `/share` command generates valid link and returns to user
- Test `/share list` displays all active shares with metadata
- Test `/share revoke` invalidates link immediately
- Test `rice share view` displays shared session correctly
- Test permission combinations (history + context, history only, context only, neither)
- Test expiration with various time values (1 second, 1 hour, 1 day)
- Test concurrent share access (multiple viewers)
- Test share lifecycle (create → list → view → revoke)
- Test session deletion invalidates all shares
- Test expired shares are cleaned up automatically

---

## Requirements Traceability

| Requirement | Acceptance Criteria | Design Component | Implementation |
|-------------|-------------------|------------------|-----------------|
| **Req 1: Share Command Integration** | 1.1 Generate unique link | ShareService.generate_share_link() | UUID generation |
| | 1.2 Return link to user | CLI `/share` command | Output link to stdout |
| | 1.3 Access via link | ShareService.get_share() | Link validation |
| | 1.4 List active shares | CLI `/share list` command | Query ShareService |
| | 1.5 Revoke share | CLI `/share revoke` command | ShareService.revoke_share() |
| **Req 2: Read-Only Access** | 2.1 Enforce read_only flag | SharePermissions.read_only | Always true |
| | 2.2 Prevent message modification | Share Viewer | Disable edit UI |
| | 2.3 Prevent command execution | Share Viewer | Disable command UI |
| | 2.4 Prevent context additions | Share Viewer | Disable context UI |
| | 2.5 View permitted content | Share Viewer | Display filtered session |
| **Req 3: Permissions & Expiration** | 3.1 Optional expiration | ShareService.generate_share_link() | expires_in parameter |
| | 3.2 Enforce expiration | ShareService.get_share() | Check expires_at |
| | 3.3 Permission flags | SharePermissions struct | include_history, include_context |
| | 3.4 Filter history | ShareService.create_shared_session_view() | Filter messages |
| | 3.5 Filter context | ShareService.create_shared_session_view() | Filter context files |
| **Req 4: Shared Session Viewing** | 4.1 Retrieve session data | ShareService.get_share() | Return session |
| | 4.2 Display permitted messages | Share Viewer | Show filtered messages |
| | 4.3 Display metadata | Share Viewer | Show name, created_at, context |
| | 4.4 Format code | Share Viewer | Syntax highlighting |
| | 4.5 Navigate long sessions | Share Viewer | Pagination/scrolling |
| **Req 5: Share Management** | 5.1 List with metadata | CLI `/share list` | Show dates, expiration |
| | 5.2 Show share details | CLI `/share info` | Display full metadata (session_id, permissions, expiration) |
| | 5.3 Revoke removes share | ShareService.revoke_share() | Mark revoked_at |
| | 5.4 Auto cleanup expired | ShareService.cleanup_expired_shares() | Background task |
| | 5.5 Delete invalidates shares | ShareService.invalidate_session_shares() | Mark invalid |

---

## Performance Considerations

- Link generation: < 1 second (UUID generation is fast) - **Requirement: < 1 second**
- Share lookup: O(1) with HashMap registry - **Requirement: < 500ms**
- Session filtering: O(n) where n = number of messages/context items - **Requirement: < 2 seconds**
- Cleanup task: Run periodically (e.g., every 5 minutes) to remove expired shares
- Share list: O(m) where m = number of shares for user - **Requirement: < 500ms**

---

## Security Considerations

- Share IDs are UUIDs (cryptographically random, unpredictable)
- Read-only enforcement prevents modifications
- Expiration prevents indefinite access
- Revocation provides immediate access control
- Session deletion invalidates all shares
- No authentication required for viewing (shares are unlisted, only accessible via link)

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-sharing/requirements.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Sessions Spec**: `.kiro/specs/ricecoder-sessions/requirements.md`
