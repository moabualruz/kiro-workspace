# Ricecoder Storage & Configuration - Requirements

**Status**: REQUIREMENTS PHASE

**Date**: December 1, 2025

**Phase**: Alpha (1a) - Basic, Beta (1b) - Full

**Parent Spec**: `.kiro/specs/ricecoder/`

---

## Introduction

The Storage & Configuration module manages global and project-local knowledge bases, configuration precedence, and persistent storage for ricecoder data.

## Code Reuse

**REUSE FIRST**: Copy and adapt from `automation/src/infrastructure/` before writing new code.

| Component | Source |
|-----------|--------|
| Config loading | `automation/src/infrastructure/config/` |
| Storage persistence | `automation/src/infrastructure/storage/` |
| Cache management | `automation/src/infrastructure/cache/` |

See [ricecoder-reuse.md](../../../steering/ricecoder-reuse.md) for full guidance.

## Glossary

- **Global Knowledge Base**: User-level resources (OS-specific location)
- **Project Knowledge Base**: Project-specific resources at `./.agent/`
- **Configuration Precedence**: Rules for which config takes priority (project > global)
- **Steering**: Project-level rules and standards that override global defaults
- **XDG Base Directory**: Cross-platform standard for config file locations

---

## Directory Structure

### Global Storage (User-Accessible Locations)

RiceCoder stores global data in user-accessible, easily movable locations:

| Platform | Primary Location | Alternative |
|----------|------------------|-------------|
| **Linux** | `~/Documents/.ricecoder/` | `$RICECODER_HOME` |
| **macOS** | `~/Documents/.ricecoder/` | `$RICECODER_HOME` |
| **Windows** | `%USERPROFILE%\Documents\.ricecoder\` | `%RICECODER_HOME%` |

**Design Rationale:**
- Documents folder is user-accessible and easily backed up
- Can be moved to external drives, cloud sync folders, or NAS
- Not hidden in system folders like AppData or Library
- Environment variable `RICECODER_HOME` allows full customization

```text
{GLOBAL_CONFIG}/
├── config.yaml              # Global configuration
├── providers/               # Provider configurations and API keys
├── templates/               # Reusable templates
├── boilerplates/            # Reusable boilerplates
├── standards/               # Global coding standards
├── specs/                   # Reusable spec templates
├── steering/                # Global steering documents
├── rules/                   # Learned rules (from learning system)
├── cache/                   # Cached data (embeddings, summaries)
└── sessions/                # Saved sessions (optional)
```

### Project Storage (`./.agent/`)

Primary project directory following emerging AI agent standards:

```text
./.agent/
├── config.yaml              # Project configuration (overrides global)
├── templates/               # Project-specific templates
├── boilerplates/            # Project-specific boilerplates
├── standards/               # Project-specific standards
├── specs/                   # Project specifications
├── steering/                # Project steering documents
├── rules/                   # Project-specific learned rules
├── history/                 # Task and session history
└── cache/                   # Project-specific cache
```

### Industry-Standard File Support

RiceCoder SHALL read and respect these common AI agent configuration files:

| File/Directory | Tool Origin | Purpose |
|----------------|-------------|---------|
| `.cursorrules` | Cursor | Project rules and instructions |
| `.windsurfrules` | Windsurf | Project rules |
| `.clinerules` | Cline | Project rules |
| `CLAUDE.md` | Claude Code | Project instructions |
| `AGENTS.md` | Generic | Agent instructions |
| `.aider.conf.yml` | Aider | Aider configuration |
| `.github/copilot-instructions.md` | GitHub Copilot | Copilot instructions |
| `.continue/` | Continue | Continue configuration |
| `.cursor/` | Cursor | Cursor workspace settings |
| `.kiro/` | Kiro | Kiro specs and steering |

### Configuration Precedence

1. Environment variables (highest priority)
2. Project config (`./.agent/config.yaml`)
3. Legacy project configs (`.cursorrules`, `CLAUDE.md`, etc.)
4. Global config (`{GLOBAL_CONFIG}/config.yaml`)
5. Built-in defaults (lowest priority)

---

## Requirements

### Requirement 1: Global Knowledge Base

**User Story:** As a developer, I want a global knowledge base, so that I can share templates, standards, and specs across all my projects.

#### Acceptance Criteria

1. WHEN installed THEN the system SHALL create the OS-specific global config directory
2. WHEN storing global resources THEN the system SHALL support global templates
3. WHEN storing global resources THEN the system SHALL support global standards
4. WHEN storing global resources THEN the system SHALL support global specs
5. WHEN storing global resources THEN the system SHALL support steering documents
6. WHEN initializing THEN the system SHALL generate knowledge base dynamically (not bundled)

**Priority**: MUST

### Requirement 2: Project-Local Knowledge Base

**User Story:** As a developer, I want project-specific configuration, so that each project can have its own settings and resources.

#### Acceptance Criteria

1. WHEN initializing project THEN the system SHALL create `./.agent/` directory
2. WHEN storing project resources THEN the system SHALL support project configuration
3. WHEN storing steering THEN the system SHALL support both YAML (default) and Markdown formats
4. WHEN storing specs THEN the system SHALL support both YAML (default) and Markdown formats
5. WHEN storing project resources THEN the system SHALL support project-specific specs
6. WHEN requested THEN the system SHALL create additional folders (templates, boilerplates, standards)
7. WHEN both exist THEN the system SHALL apply project config over global config

**Priority**: MUST

### Requirement 3: Configuration Modes

**User Story:** As a developer, I want control over configuration scope, so that I can choose between isolated and shared configurations.

#### Acceptance Criteria

1. WHEN configured THEN the system SHALL support project-isolated mode (only `./.agent/`)
2. WHEN configured THEN the system SHALL support global-only mode (only OS-specific global dir)
3. WHEN configured THEN the system SHALL support merged mode (global + project with overrides)
4. WHEN merging THEN the system SHALL make merge behavior explicit and configurable

**Priority**: MUST

### Requirement 4: Configuration Format

**User Story:** As a developer, I want flexible configuration formats, so that I can use my preferred format.

#### Acceptance Criteria

1. WHEN loading config THEN the system SHALL support YAML format
2. WHEN loading config THEN the system SHALL support TOML format
3. WHEN loading config THEN the system SHALL support JSON format
4. WHEN environment variables exist THEN the system SHALL support environment overrides

**Priority**: SHOULD

### Requirement 5: Industry-Standard File Support

**User Story:** As a developer, I want RiceCoder to respect existing AI agent configurations, so that I can migrate from other tools seamlessly.

#### Acceptance Criteria

1. WHEN `.cursorrules` exists THEN the system SHALL read and apply Cursor rules
2. WHEN `.windsurfrules` exists THEN the system SHALL read and apply Windsurf rules
3. WHEN `.clinerules` exists THEN the system SHALL read and apply Cline rules
4. WHEN `CLAUDE.md` exists THEN the system SHALL read and apply Claude instructions
5. WHEN `AGENTS.md` exists THEN the system SHALL read and apply agent instructions
6. WHEN `.aider.conf.yml` exists THEN the system SHALL read Aider configuration
7. WHEN `.github/copilot-instructions.md` exists THEN the system SHALL read Copilot instructions
8. WHEN `.continue/` exists THEN the system SHALL read Continue configuration
9. WHEN `.kiro/` exists THEN the system SHALL read Kiro specs and steering
10. WHEN multiple configs exist THEN the system SHALL merge them with clear precedence

**Priority**: SHOULD

**Phase**: Beta

**Competitive Reference**: Cross-tool compatibility for easy migration

### Requirement 6: Cross-Platform Global Storage

**User Story:** As a developer, I want RiceCoder to store global data in an accessible location, so that I can easily backup, move, or sync my knowledge base.

#### Acceptance Criteria

1. WHEN running on any OS THEN the system SHALL default to `~/Documents/.ricecoder/`
2. WHEN `RICECODER_HOME` is set THEN the system SHALL use that directory instead
3. WHEN the Documents folder doesn't exist THEN the system SHALL fall back to home directory
4. WHEN first run THEN the system SHALL prompt user to confirm or change the location
5. WHEN moving data THEN the system SHALL provide a command to relocate the global directory
6. WHEN the directory is on external/network storage THEN the system SHALL handle offline gracefully

**Priority**: MUST

**Phase**: Alpha

**Design Rationale**: Using Documents folder instead of hidden system folders (AppData, Library, .config) because:
- User can easily find, backup, and move the data
- Works with cloud sync (OneDrive, iCloud, Dropbox)
- Can be relocated to external drives or NAS
- Templates, specs, and knowledge files can grow large

---

## Dependencies

- None (foundation module)

## Related Specs

- All other specs depend on storage for configuration and data persistence
