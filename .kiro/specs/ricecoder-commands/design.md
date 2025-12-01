# Custom Commands - Design

**Status**: DESIGN COMPLETE

**Date**: December 1, 2025

---

## Overview

Custom Commands provides a template-based system for defining user commands with argument substitution, shell output injection, and file references.

**Inspired by**: OpenCode Commands (https://opencode.ai/docs/commands/)

**Project Structure**: See `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

---

## Architecture

Command execution pipeline: Parse → Substitute → Execute → Return

---

## Components

### Command Parser
- Parse JSON and Markdown configurations
- Validate command definitions
- Extract metadata

### Template Engine
- Substitute arguments ($ARGUMENTS, $1, $2)
- Inject shell output (!command)
- Include file content (@filename)

### Command Executor
- Execute shell commands safely
- Handle timeouts and errors
- Return results

### Command Registry
- Store command definitions
- Provide command discovery
- Manage command lifecycle

---

## Data Models

### Command Definition
```rust
pub struct CommandDef {
    pub name: String,
    pub description: String,
    pub template: String,
    pub agent: Option<String>,
    pub model: Option<String>,
    pub subtask: Option<bool>,
}
```

---

## Correctness Properties

### Property 1: Argument Substitution Correctness
*For any* command with arguments, substitution SHALL replace all placeholders correctly.
**Validates: Requirements 2.1, 2.2**

### Property 2: Shell Output Injection Safety
*For any* shell command injection, output SHALL be properly escaped and included.
**Validates: Requirements 3.1, 3.2**

### Property 3: File Reference Completeness
*For any* file reference, content SHALL be included or error reported.
**Validates: Requirements 4.1, 4.2**

---

## Testing Strategy

### Unit Testing
- Test argument substitution
- Test shell output injection
- Test file reference inclusion
- Test error handling

### Property-Based Testing
- **Property 1**: Argument substitution correctness
- **Property 2**: Shell output injection safety
- **Property 3**: File reference completeness

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-commands/requirements.md`
- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`

