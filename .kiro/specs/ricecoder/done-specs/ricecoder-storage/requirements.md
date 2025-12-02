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

**Project Context**: All storage and configuration features in this spec refer to the **RiceCoder project** (`projects/ricecoder/`), not the automation folder.

- **Storage_Module**: The RiceCoder component in `projects/ricecoder/` responsible for managing global and project-local knowledge bases, configuration loading, and data persistence
- **Global Knowledge Base**: User-level resources stored in the OS-specific global location (`~/Documents/.ricecoder/`)
- **Project Knowledge Base**: Project-specific resources stored at `projects/ricecoder/.agent/` within the RiceCoder project directory
- **Configuration Precedence**: Rules for which configuration source takes priority (environment > project > legacy > global > defaults)
- **Steering**: Project-level rules and standards in `projects/ricecoder/.agent/steering/` that override global defaults
- **XDG Base Directory**: Cross-platform standard for config file locations
- **Industry-Standard Files**: Configuration files from other AI coding tools (`.cursorrules`, `CLAUDE.md`, etc.) that RiceCoder can read for compatibility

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

### Project Storage (`projects/ricecoder/.agent/`)

Primary project directory for `projects/ricecoder/` following emerging AI agent standards:

```text
projects/ricecoder/.agent/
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

#### Acceptance Criteria 1

1. WHEN the Storage_Module is installed THEN the Storage_Module SHALL create the OS-specific global config directory at `~/Documents/.ricecoder/`
2. WHEN a user stores global templates THEN the Storage_Module SHALL persist the templates to the `{GLOBAL_CONFIG}/templates/` directory
3. WHEN a user stores global standards THEN the Storage_Module SHALL persist the standards to the `{GLOBAL_CONFIG}/standards/` directory
4. WHEN a user stores global specs THEN the Storage_Module SHALL persist the specs to the `{GLOBAL_CONFIG}/specs/` directory
5. WHEN a user stores steering documents THEN the Storage_Module SHALL persist the steering documents to the `{GLOBAL_CONFIG}/steering/` directory
6. WHEN the Storage_Module initializes for the first time THEN the Storage_Module SHALL generate the knowledge base directory structure dynamically

**Priority**: MUST

### Requirement 2: Project-Local Knowledge Base

**User Story:** As a developer, I want project-specific configuration, so that each project can have its own settings and resources.

#### Acceptance Criteria 2

1. WHEN a user initializes a project THEN the Storage_Module SHALL create the `./.agent/` directory in the project root
2. WHEN a user stores project configuration THEN the Storage_Module SHALL persist the configuration to `./.agent/config.yaml`
3. WHEN a user stores steering documents THEN the Storage_Module SHALL support both YAML format and Markdown format
4. WHEN a user stores specs THEN the Storage_Module SHALL support both YAML format and Markdown format
5. WHEN a user stores project-specific specs THEN the Storage_Module SHALL persist the specs to `./.agent/specs/` directory
6. WHEN a user requests additional folders THEN the Storage_Module SHALL create the requested folders (templates, boilerplates, standards) in `./.agent/`
7. WHEN both project config and global config exist THEN the Storage_Module SHALL apply project config values over global config values

**Priority**: MUST

### Requirement 3: Configuration Modes

**User Story:** As a developer, I want control over configuration scope, so that I can choose between isolated and shared configurations.

#### Acceptance Criteria 3

1. WHEN a user configures project-isolated mode THEN the Storage_Module SHALL read configuration only from `./.agent/` directory
2. WHEN a user configures global-only mode THEN the Storage_Module SHALL read configuration only from the OS-specific global directory
3. WHEN a user configures merged mode THEN the Storage_Module SHALL read configuration from both global and project directories with project values overriding global values
4. WHEN the Storage_Module merges configurations THEN the Storage_Module SHALL log each merge decision to enable user inspection

**Priority**: MUST

### Requirement 4: Configuration Format

**User Story:** As a developer, I want flexible configuration formats, so that I can use my preferred format.

#### Acceptance Criteria 4

1. WHEN the Storage_Module loads a configuration file with `.yaml` or `.yml` extension THEN the Storage_Module SHALL parse the file as YAML format
2. WHEN the Storage_Module loads a configuration file with `.toml` extension THEN the Storage_Module SHALL parse the file as TOML format
3. WHEN the Storage_Module loads a configuration file with `.json` extension THEN the Storage_Module SHALL parse the file as JSON format
4. WHEN environment variables with `RICECODER_` prefix exist THEN the Storage_Module SHALL apply environment variable values over file-based configuration values

**Priority**: SHOULD

### Requirement 5: Industry-Standard File Support

**User Story:** As a developer, I want RiceCoder to respect existing AI agent configurations, so that I can migrate from other tools seamlessly.

#### Acceptance Criteria 5

1. WHEN a `.cursorrules` file exists in the project root THEN the Storage_Module SHALL read and apply Cursor rules to the configuration
2. WHEN a `.windsurfrules` file exists in the project root THEN the Storage_Module SHALL read and apply Windsurf rules to the configuration
3. WHEN a `.clinerules` file exists in the project root THEN the Storage_Module SHALL read and apply Cline rules to the configuration
4. WHEN a `CLAUDE.md` file exists in the project root THEN the Storage_Module SHALL read and apply Claude instructions to the configuration
5. WHEN an `AGENTS.md` file exists in the project root THEN the Storage_Module SHALL read and apply agent instructions to the configuration
6. WHEN an `.aider.conf.yml` file exists in the project root THEN the Storage_Module SHALL read Aider configuration
7. WHEN a `.github/copilot-instructions.md` file exists THEN the Storage_Module SHALL read Copilot instructions
8. WHEN a `.continue/` directory exists in the project root THEN the Storage_Module SHALL read Continue configuration
9. WHEN a `.kiro/` directory exists in the project root THEN the Storage_Module SHALL read Kiro specs and steering
10. WHEN multiple industry-standard config files exist THEN the Storage_Module SHALL merge them following the defined precedence order (environment > project > legacy > global > defaults)

**Priority**: SHOULD

**Phase**: Beta

**Competitive Reference**: Cross-tool compatibility for easy migration

### Requirement 6: Cross-Platform Global Storage

**User Story:** As a developer, I want RiceCoder to store global data in an accessible location, so that I can easily backup, move, or sync my knowledge base.

#### Acceptance Criteria 6

1. WHEN the Storage_Module runs on any operating system THEN the Storage_Module SHALL default the global storage path to `~/Documents/.ricecoder/`
2. WHEN the `RICECODER_HOME` environment variable is set THEN the Storage_Module SHALL use the specified directory as the global storage path
3. WHEN the Documents folder does not exist THEN the Storage_Module SHALL fall back to the user home directory (`~/.ricecoder/`)
4. WHEN the Storage_Module runs for the first time THEN the Storage_Module SHALL prompt the user to confirm or change the global storage location
5. WHEN a user requests to relocate global data THEN the Storage_Module SHALL provide a relocation command that moves all data and updates the configuration pointer
6. WHEN the global storage directory is on external or network storage and is unavailable THEN the Storage_Module SHALL operate in offline mode with cached data and log a warning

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
