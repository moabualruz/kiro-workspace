# Ricecoder CLI Foundation - Requirements

**Status**: REQUIREMENTS PHASE

**Date**: December 1, 2025

**Phase**: Alpha (1a)

**Parent Spec**: `.kiro/specs/ricecoder/`

---

## Introduction

The CLI Foundation provides the command-line interface for ricecoder, including command routing, shell completion, and a beautiful modern terminal UX similar to Claude Coder and OpenCode.

## Code Reuse

**REUSE FIRST**: Copy and adapt from `automation/src/cli/` before writing new code.

| Component | Source |
|-----------|--------|
| Command routing | `automation/src/cli/router.rs` |
| Argument parsing | `automation/src/cli/parser.rs` |
| Interactive prompts | `automation/src/cli/prompts.rs` |
| Shell completion | `automation/src/cli/completion.rs` |
| CLI errors | `automation/src/cli/error.rs` |
| Terminal colors | `automation/src/utils/colors.rs` |

See [ricecoder-reuse.md](../../../steering/ricecoder-reuse.md) for full guidance.

## Naming Convention

| Context | Name | Example |
|---------|------|---------|
| **Binary/Command** | `rice` | `rice init`, `rice chat` |
| **Package/Crate** | `ricecoder` | `cargo install ricecoder` |
| **Branded Prompt** | `r[` | `r[ > What would you like to build?` |
| **Full Name** | `RiceCoder` | Documentation, marketing |

The `r[` branding appears in terminal prompts and visual output, but the actual command is `rice` for ease of typing.

## Glossary

**Project Context**: All CLI features in this spec refer to the **RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **CLI**: Command-line interface for user interaction with `projects/ricecoder/`
- **Command Router**: Dispatches commands to appropriate handlers in `projects/ricecoder/`
- **Shell Completion**: Auto-completion for bash/zsh/fish shells
- **Multi-Call Binary**: Pattern where each command can be invoked as subcommand or standalone binary
- **Branded Prompt**: The `r[` visual identity shown in terminal output
- **Project Configuration**: Configuration stored in `projects/ricecoder/.agent/config.yaml`

---

## Requirements

### Requirement 1: Command Routing

**User Story:** As a developer, I want to run ricecoder commands from my terminal, so that I can generate code and manage my projects efficiently.

#### Acceptance Criteria

1. WHEN a user enters a command THEN the system SHALL route it to the appropriate handler
2. WHEN a user enters an invalid command THEN the system SHALL display a helpful error message with suggestions
3. WHEN a user requests help THEN the system SHALL display comprehensive help for all commands
4. WHEN a user uses shell completion THEN the system SHALL provide completions for bash/zsh/fish

**Priority**: MUST

### Requirement 2: Core Commands

**User Story:** As a developer, I want access to essential commands, so that I can initialize projects, generate code, and manage configuration.

#### Acceptance Criteria

1. WHEN a user runs `rice init` THEN the system SHALL initialize a project with ricecoder configuration
2. WHEN a user runs `rice gen` THEN the system SHALL generate code from specifications
3. WHEN a user runs `rice refactor` THEN the system SHALL refactor existing code
4. WHEN a user runs `rice review` THEN the system SHALL review code for improvements
5. WHEN a user runs `rice chat` THEN the system SHALL enter interactive chat mode
6. WHEN a user runs `rice config` THEN the system SHALL manage configuration settings
7. WHEN a user runs `rice help` THEN the system SHALL display help information

**Priority**: MUST

### Requirement 3: Beautiful Modern CLI UX (OpenCode/Claude Code Style)

**User Story:** As a developer, I want a rich terminal interface like OpenCode and Claude Code, so that I can work efficiently with clear visual feedback.

#### Acceptance Criteria

1. WHEN the system displays output THEN the system SHALL use styled prompts with colors and layout
2. WHEN a user enters multi-line input THEN the system SHALL handle it smoothly
3. WHEN a user works in a session THEN the system SHALL maintain history and context
4. WHEN the system shows project info THEN the system SHALL display contextual information about current scope
5. WHEN a user works interactively THEN the system SHALL support state-aware interactive mode
6. WHEN displaying code THEN the system SHALL use syntax highlighting
7. WHEN showing agent thinking THEN the system SHALL display streaming output with spinners
8. WHEN handling errors THEN the system SHALL show formatted error messages with suggestions

**Priority**: MUST

**Competitive Reference**: OpenCode native TUI, Claude Code terminal experience

### Requirement 4: Chat Mode with Spec Integration

**User Story:** As a developer, I want a free-form chat mode, so that I can get AI assistance for coding tasks outside structured workflows.

#### Acceptance Criteria

1. WHEN a user enters chat mode THEN the system SHALL support free-form interactive conversation
2. WHEN in chat mode THEN the system SHALL have access to current project specs
3. WHEN in chat mode THEN the system SHALL have access to project and global knowledge bases
4. WHEN a user references specs THEN the system SHALL provide context-aware suggestions
5. WHEN a user requests code THEN the system SHALL generate code aligned with project specifications
6. WHEN a user wants to switch modes THEN the system SHALL allow switching between chat and task-driven modes

**Priority**: MUST

### Requirement 5: User Experience

**User Story:** As a developer, I want clear feedback and control, so that I can understand what the system is doing and preview changes.

#### Acceptance Criteria

1. WHEN an error occurs THEN the system SHALL display user-friendly error messages
2. WHEN a user uses --quiet flag THEN the system SHALL minimize output
3. WHEN a user uses --verbose flag THEN the system SHALL show detailed output
4. WHEN a long operation runs THEN the system SHALL show progress indicators
5. WHEN a user uses --dry-run THEN the system SHALL preview changes without applying them
6. WHEN a user requests version THEN the system SHALL display version information

**Priority**: MUST

### Requirement 6: Multi-Call Binary Pattern

**User Story:** As a developer, I want flexible command invocation, so that I can use ricecoder as subcommands or standalone binaries.

#### Acceptance Criteria

1. WHEN a user runs `rice scaffold` THEN the system SHALL execute the scaffold command
2. WHEN a user runs `rice-scaffold` directly THEN the system SHALL execute the same scaffold command
3. WHEN building the project THEN the system SHALL support building individual command binaries
4. WHEN the main binary is used THEN the system SHALL delegate to appropriate sub-command or execute directly

**Priority**: SHOULD

---

### Requirement 7: Branding and Visual Identity

**User Story:** As a developer, I want RiceCoder to have a distinctive visual identity, so that it feels polished and professional.

#### Acceptance Criteria

1. WHEN the CLI starts THEN the system SHALL display the ASCII logo from `.branding/Ascii1.txt`
2. WHEN a user runs `rice --version` THEN the system SHALL display version with branding
3. WHEN the terminal supports images THEN the system SHALL optionally display SVG/PNG logos
4. WHEN generating documentation THEN the system SHALL use SVG assets from `.branding/`
5. WHEN displaying in limited terminals THEN the system SHALL fallback to simple text branding

**Priority**: SHOULD

**Assets Location**: `projects/ricecoder/.branding/`

---

## Dependencies

- None (foundation module)

## Related Specs

- `.kiro/specs/ricecoder-providers/` - AI provider integration for chat mode
- `.kiro/specs/ricecoder-specs/` - Spec system for chat mode integration
- `.kiro/specs/ricecoder-tui/` - TUI uses branding in header/splash
