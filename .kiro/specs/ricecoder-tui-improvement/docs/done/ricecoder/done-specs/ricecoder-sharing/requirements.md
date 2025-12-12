# Conversation Sharing - Requirements

**Status**: ACTIVE DEVELOPMENT

**Date**: December 8, 2025

**Purpose**: Define requirements for sharing sessions with team members via shareable links

**Implementation Location**: `projects/ricecoder/crates/ricecoder-sessions/` and `projects/ricecoder/crates/ricecoder-cli/`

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

Conversation Sharing enables users to share sessions with team members via shareable links with read-only access and access control. The feature builds on the existing `ShareService` in `ricecoder-sessions` crate and integrates with the CLI command system.

**Existing Infrastructure**:
- `ricecoder-sessions/src/share.rs`: Core `ShareService` with link generation, expiration, and permissions
- `ricecoder-sessions/src/models.rs`: `Session` and `SessionShare` data models
- `ricecoder-cli/src/commands/sessions.rs`: Sessions command handler
- `ricecoder-cli/src/router.rs`: CLI command routing and dispatch

**Integration Points**:
- Extend `SessionsCommand` with share subcommands (`/share`, `/share list`, `/share revoke`)
- Leverage existing `ShareService` for link management
- Use `SessionContext` and `Message` models for shared session data
- Integrate with CLI router for command dispatch

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

## Glossary

**Project Context**: All terms and features in this spec refer to the **standalone RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **Session**: A conversation with context, history, and metadata (from `ricecoder-sessions`)
- **Session Sharing**: Sharing sessions with team members via shareable links
- **Shareable Link**: Unique identifier for accessing shared sessions (UUID-based)
- **Read-Only Access**: Viewing sessions without modification capability
- **Share Permissions**: Controls over what data is included in shared sessions (history, context)
- **Share Expiration**: Optional time-based expiration for shared links
- **ShareService**: Core service managing session shares (already exists in `ricecoder-sessions`)

---

## Requirements

### Requirement 1: Share Command Integration

**User Story**: As a user, I want to share sessions with `/share` command, so that I can collaborate with team members.

#### Acceptance Criteria

1. WHEN `/share` command is executed on a session THEN the system SHALL generate a unique shareable link
2. WHEN link is generated THEN it SHALL be returned to the user
3. WHEN link is shared THEN others can access the session via the link
4. WHEN `/share list` is executed THEN all active shares for the user SHALL be displayed
5. WHEN `/share revoke <share_id>` is executed THEN the link SHALL become invalid immediately

### Requirement 2: Read-Only Access Enforcement

**User Story**: As a user, I want shared sessions to be read-only, so that viewers can't modify my work.

#### Acceptance Criteria

1. WHEN a shared session is accessed THEN the `read_only` permission SHALL be enforced
2. WHEN a viewer attempts to modify messages THEN the system SHALL prevent the action
3. WHEN a viewer attempts to execute commands THEN the system SHALL prevent the action
4. WHEN a viewer attempts to add context files THEN the system SHALL prevent the action
5. WHEN a viewer accesses the session THEN they can view all permitted content

### Requirement 3: Share Permissions and Expiration

**User Story**: As a user, I want to control what data is shared and when access expires, so that I can manage privacy.

#### Acceptance Criteria

1. WHEN a share is created THEN the system SHALL support optional expiration time
2. WHEN a share expires THEN the link SHALL become invalid
3. WHEN a share is created THEN the system SHALL support permission flags for history and context
4. WHEN `include_history` is false THEN the shared session SHALL not include conversation history
5. WHEN `include_context` is false THEN the shared session SHALL not include project context and files

### Requirement 4: Shared Session Viewing

**User Story**: As a team member, I want to view shared sessions, so that I can understand decisions and learn from others.

#### Acceptance Criteria

1. WHEN a shared link is accessed THEN the session data SHALL be retrieved and displayed
2. WHEN a shared session is viewed THEN all permitted messages SHALL be visible
3. WHEN a shared session is viewed THEN session metadata (name, created_at, context) SHALL be displayed
4. WHEN a shared session includes code THEN it SHALL be properly formatted
5. WHEN a shared session is long THEN the viewer SHALL be able to navigate through messages

### Requirement 5: Share Management and Lifecycle

**User Story**: As a user, I want to manage my shared sessions, so that I can control sharing and clean up old shares.

#### Acceptance Criteria

1. WHEN `/share list` is executed THEN all active shares SHALL be displayed with creation date and expiration
2. WHEN a share is selected THEN details including session_id, permissions, and expiration SHALL be shown
3. WHEN `/share revoke <share_id>` is executed THEN the share SHALL be removed from the registry
4. WHEN a share expires THEN it SHALL be automatically cleaned up
5. WHEN a session is deleted THEN all associated shares SHALL be invalidated

---

## Non-Functional Requirements

### Performance

- Link generation SHALL complete in < 1 second
- Shared conversation loading SHALL complete in < 2 seconds
- Share management queries SHALL complete in < 500ms

### Reliability

- Shared links SHALL be persistent
- Access control SHALL be enforced
- Share revocation SHALL be immediate

### Security

- Shared links SHALL be secure and unpredictable
- Access control SHALL prevent unauthorized access
- Passwords SHALL be hashed

### Usability

- Sharing SHALL be intuitive
- Shared conversations SHALL be readable
- Share management SHALL be easy

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
- **Sessions**: `.kiro/specs/ricecoder-sessions/requirements.md`

