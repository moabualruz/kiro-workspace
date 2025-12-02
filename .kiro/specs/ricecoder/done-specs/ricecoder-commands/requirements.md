# Custom Commands - Requirements

**Status**: ACTIVE DEVELOPMENT

**Date**: December 1, 2025

**Purpose**: Define requirements for user-defined custom commands

**Parent Spec**: `.kiro/specs/ricecoder-cli/`

---

## Overview

Custom Commands enable users to define their own commands with templates, arguments, and shell output injection, allowing automation of repetitive tasks without modifying core code. Custom Commands is implemented as a module within ricecoder-cli, extending the CLI command system.

**Related OpenCode Features**: [OpenCode Commands](https://opencode.ai/docs/commands/)

**Implementation Location**: `projects/ricecoder/crates/ricecoder-cli/src/commands/custom.rs`

---

## Glossary

**Project Context**: All custom command features in this spec refer to the **RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **Custom Command**: User-defined command with template and configuration in `projects/ricecoder/`
- **Command Template**: Prompt template with placeholders for arguments
- **Argument Substitution**: Replacing placeholders with actual arguments
- **Shell Output Injection**: Including shell command output in prompt
- **File Reference**: Including file content in prompt
- **Command Palette**: UI for discovering and executing commands in `projects/ricecoder/`
- **Command Configuration**: Stored in `projects/ricecoder/.agent/config.yaml`

---

## Requirements

### Requirement 1: Command Definition

**User Story**: As a user, I want to define custom commands in configuration, so that I can automate repetitive tasks.

**Acceptance Criteria**

1. WHEN a custom command is defined in JSON THEN the system SHALL parse and register the command
2. WHEN a custom command is defined in Markdown THEN the system SHALL parse and register the command
3. WHEN a command is registered THEN the system SHALL make it available in the command palette
4. WHEN a command is executed THEN the system SHALL use the defined template
5. WHEN a command has invalid configuration THEN the system SHALL report the error

### Requirement 2: Argument Substitution

**User Story**: As a user, I want to pass arguments to commands, so that I can customize command behavior.

**Acceptance Criteria**

1. WHEN a command uses $ARGUMENTS THEN the system SHALL replace it with all provided arguments
2. WHEN a command uses $1, $2, etc. THEN the system SHALL replace with specific arguments
3. WHEN arguments contain special characters THEN the system SHALL escape them properly
4. WHEN insufficient arguments are provided THEN the system SHALL report the error
5. WHEN extra arguments are provided THEN the system SHALL ignore them or use as specified

### Requirement 3: Shell Output Injection

**User Story**: As a user, I want to include shell command output in prompts, so that I can use dynamic information.

**Acceptance Criteria**

1. WHEN a command uses !command THEN the system SHALL execute the command and inject output
2. WHEN shell command succeeds THEN the system SHALL include output in the prompt
3. WHEN shell command fails THEN the system SHALL report the error
4. WHEN shell command times out THEN the system SHALL interrupt and report timeout
5. WHEN shell output is large THEN the system SHALL truncate appropriately

### Requirement 4: File References

**User Story**: As a user, I want to include file content in commands, so that I can reference code in prompts.

**Acceptance Criteria**

1. WHEN a command uses @filename THEN the system SHALL include file content in prompt
2. WHEN file exists THEN the system SHALL read and include content
3. WHEN file doesn't exist THEN the system SHALL report the error
4. WHEN file is large THEN the system SHALL truncate appropriately
5. WHEN multiple files are referenced THEN the system SHALL include all

### Requirement 5: Command Discovery and Help

**User Story**: As a user, I want to discover available commands and understand their usage, so that I can use them effectively.

**Acceptance Criteria**

1. WHEN the user requests command list THEN the system SHALL display all available commands
2. WHEN a command is selected THEN the system SHALL display its description
3. WHEN help is requested for a command THEN the system SHALL display usage information
4. WHEN a command is executed THEN the system SHALL show what it's doing
5. WHEN a command completes THEN the system SHALL display results

---

## Non-Functional Requirements

### Performance

- Command execution SHALL complete in < 30 seconds
- Command discovery SHALL complete in < 1 second
- Argument substitution SHALL complete in < 100ms

### Reliability

- Command failures SHALL not crash the system
- Shell command failures SHALL be handled gracefully
- File read failures SHALL be handled gracefully

### Security

- Shell commands SHALL be executed safely
- File access SHALL be restricted to project directory
- Arguments SHALL be properly escaped

### Usability

- Command definition SHALL be intuitive
- Command discovery SHALL be easy
- Error messages SHALL be helpful

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **OpenCode Commands**: [OpenCode Commands](https://opencode.ai/docs/commands/)
- **Main Spec**: `.kiro/specs/ricecoder/requirements.md`
- **CLI**: `.kiro/specs/ricecoder-cli/requirements.md`

