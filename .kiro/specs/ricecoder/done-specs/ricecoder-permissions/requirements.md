# Permissions System - Requirements

**Status**: ACTIVE DEVELOPMENT

**Date**: December 1, 2025

**Purpose**: Define requirements for fine-grained tool access control

---

## Overview

Permissions System provides fine-grained control over tool access with allow/ask/deny levels, per-agent overrides, and audit logging.

**Related OpenCode Features**: [OpenCode Permissions](https://opencode.ai/docs/agents/#permissions)

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Glossary

**Project Context**: All permission features in this spec refer to the **RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **Permission**: Access control level (allow/ask/deny) for `projects/ricecoder/`
- **Tool Permission**: Permission for a specific tool in `projects/ricecoder/`
- **Global Permission**: Default permission for all tools
- **Per-Agent Permission**: Permission override for specific agent in `projects/ricecoder/`
- **Glob Pattern**: Wildcard pattern for matching multiple tools
- **Audit Log**: Record of permission checks and denials in `projects/ricecoder/.agent/`

---

## Requirements

### Requirement 1: Permission Levels

**User Story**: As a user, I want to control tool access with allow/ask/deny levels, so that I can balance security and usability.

#### Acceptance Criteria

1. WHEN permission is "allow" THEN the tool SHALL execute without prompting
2. WHEN permission is "ask" THEN the system SHALL prompt user before executing
3. WHEN permission is "deny" THEN the tool SHALL not execute
4. WHEN user approves in prompt THEN the tool SHALL execute
5. WHEN user denies in prompt THEN the tool SHALL not execute

### Requirement 2: Global and Per-Agent Permissions

**User Story**: As a user, I want to set default permissions and override per agent, so that I can have fine-grained control.

#### Acceptance Criteria

1. WHEN global permission is set THEN it SHALL apply to all agents
2. WHEN per-agent permission is set THEN it SHALL override global permission
3. WHEN permission is not explicitly set THEN the system SHALL use default
4. WHEN multiple permission levels apply THEN the system SHALL use most restrictive
5. WHEN permissions are updated THEN the system SHALL apply immediately

### Requirement 3: Glob Pattern Matching

**User Story**: As a user, I want to use patterns to control multiple tools, so that I can manage permissions efficiently.

#### Acceptance Criteria

1. WHEN glob pattern is used THEN the system SHALL match multiple tools
2. WHEN specific rule and pattern both match THEN the system SHALL use specific rule
3. WHEN wildcard * is used THEN the system SHALL match all tools
4. WHEN pattern is invalid THEN the system SHALL report error
5. WHEN pattern matches no tools THEN the system SHALL handle gracefully

### Requirement 4: Permission Prompts

**User Story**: As a user, I want clear prompts when permission is "ask", so that I can make informed decisions.

#### Acceptance Criteria

1. WHEN permission prompt is shown THEN it SHALL display tool name and description
2. WHEN permission prompt is shown THEN it SHALL display what the tool will do
3. WHEN user approves THEN the system SHALL execute the tool
4. WHEN user denies THEN the system SHALL not execute the tool
5. WHEN user cancels THEN the system SHALL not execute the tool

### Requirement 5: Audit Logging

**User Story**: As a user, I want to audit permission checks and denials, so that I can track tool usage.

#### Acceptance Criteria

1. WHEN a tool is executed THEN the system SHALL log the execution
2. WHEN a tool is denied THEN the system SHALL log the denial
3. WHEN a permission prompt is shown THEN the system SHALL log the prompt
4. WHEN audit log is requested THEN the system SHALL display log entries
5. WHEN log is large THEN the system SHALL provide filtering and pagination

---

## Non-Functional Requirements

### Performance

- Permission check SHALL complete in < 100ms
- Permission prompt SHALL display in < 500ms
- Audit log query SHALL complete in < 1 second

### Reliability

- Permission checks SHALL never fail silently
- Audit logs SHALL be persistent
- Permission denials SHALL be enforced

### Security

- Permissions SHALL be enforced for all tool executions
- Audit logs SHALL not contain sensitive data
- Permission overrides SHALL require explicit action

### Usability

- Permission prompts SHALL be clear
- Permission configuration SHALL be intuitive
- Audit logs SHALL be readable

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **OpenCode Permissions**: [OpenCode Agents Documentation](https://opencode.ai/docs/agents/#permissions)
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
- **MCP Integration**: `.kiro/specs/ricecoder-mcp/requirements.md`

