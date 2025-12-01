# Permissions System - Design

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

---

## Overview

Permissions System implements fine-grained access control with allow/ask/deny levels, per-agent overrides, glob patterns, and audit logging.

**Inspired by**: OpenCode Permissions (https://opencode.ai/docs/agents/#permissions)

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Architecture

Permission Check Flow: Tool Invocation → Permission Lookup → Check Level → Prompt if Ask → Execute or Deny → Log

---

## Components

### Permission Manager
- Store and manage permissions
- Check permissions for tools
- Handle per-agent overrides
- Enforce permission levels

### Permission Prompt
- Display permission prompts
- Collect user decisions
- Handle timeouts
- Log decisions

### Audit Logger
- Log permission checks
- Log permission denials
- Log user decisions
- Provide audit queries

### Glob Matcher
- Match tool names against patterns
- Handle wildcard patterns
- Resolve permission conflicts

---

## Data Models

### Permission
```rust
pub enum PermissionLevel {
    Allow,
    Ask,
    Deny,
}

pub struct ToolPermission {
    pub tool_pattern: String,
    pub level: PermissionLevel,
    pub agent: Option<String>,
}
```

---

## Correctness Properties

### Property 1: Permission Enforcement
*For any* tool with "deny" permission, the system SHALL not execute the tool.
**Validates: Requirements 1.3, 2.2**

### Property 2: Glob Pattern Matching
*For any* glob pattern, matching SHALL be consistent and correct.
**Validates: Requirements 3.1, 3.2**

### Property 3: Audit Log Completeness
*For any* tool execution, the audit log SHALL contain a record.
**Validates: Requirements 5.1, 5.2**

---

## Testing Strategy

### Unit Testing
- Test permission checking
- Test glob pattern matching
- Test permission prompts
- Test audit logging

### Property-Based Testing
- **Property 1**: Permission enforcement
- **Property 2**: Glob pattern matching
- **Property 3**: Audit log completeness

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-permissions/requirements.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

