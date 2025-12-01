# Ricecoder Storage & Configuration - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha (1a) - Basic, Beta (1b) - Full

---

## Overview

The Storage module provides the foundation for all RiceCoder data persistence, configuration management, and cross-tool compatibility. It implements a layered storage architecture with global and project-level knowledge bases, supporting multiple configuration formats and industry-standard file compatibility.

## Code Reuse Strategy

**REUSE FIRST**: This design leverages existing code from `automation/src/infrastructure/` to avoid reinventing the wheel:

| Component | Source | Reuse Strategy |
|-----------|--------|-----------------|
| Config loading | `automation/src/infrastructure/config/` | Copy and adapt configuration manager patterns |
| Storage persistence | `automation/src/infrastructure/storage/` | Reuse filesystem operations and storage provider patterns |
| Cache management | `automation/src/infrastructure/cache/` | Adapt cache manager for embeddings and summaries |
| Error handling | `automation/src/core/error.rs` | Reuse error type patterns and display formatting |

See [ricecoder-reuse.md](../../../steering/ricecoder-reuse.md) for full guidance on code reuse across RiceCoder specs.

## Glossary

- **Storage_Module**: The RiceCoder component responsible for managing global and project-local knowledge bases, configuration loading, and data persistence
- **Global Knowledge Base**: User-level resources stored in the OS-specific global location (`~/Documents/.ricecoder/`)
- **Project Knowledge Base**: Project-specific resources stored at `./.agent/` within a project directory
- **Configuration Precedence**: Rules for which configuration source takes priority (environment > project > legacy > global > defaults)
- **Steering**: Project-level rules and standards that override global defaults
- **Industry-Standard Files**: Configuration files from other AI coding tools (`.cursorrules`, `CLAUDE.md`, etc.) that RiceCoder can read for compatibility

## Architecture

```text
┌─────────────────────────────────────────────────────────┐
│                    Storage Manager                       │
├─────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐ │
│  │   Global    │  │   Project   │  │  Industry File  │ │
│  │   Store     │  │   Store     │  │    Adapter      │ │
│  └─────────────┘  └─────────────┘  └─────────────────┘ │
├─────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐ │
│  │   Config    │  │    Cache    │  │   Migration     │ │
│  │   Loader    │  │   Manager   │  │    Service      │ │
│  └─────────────┘  └─────────────┘  └─────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### StorageManager

- Central coordinator for all storage operations
- Handles OS-specific path resolution (Windows, macOS, Linux)
- Manages configuration precedence and mode selection
- Coordinates between GlobalStore and ProjectStore
- Detects first-run initialization and prompts user for storage location
- Supports `RICECODER_HOME` environment variable override
- Falls back to home directory if Documents folder doesn't exist

### GlobalStore

- Manages `~/Documents/.ricecoder/` directory (or `$RICECODER_HOME` if set)
- Creates and maintains directory structure:
  - `config.yaml` - Global configuration
  - `providers/` - Provider configurations and API keys
  - `templates/` - Reusable templates
  - `boilerplates/` - Reusable boilerplates
  - `standards/` - Global coding standards
  - `specs/` - Reusable spec templates
  - `steering/` - Global steering documents
  - `rules/` - Learned rules from learning system
  - `cache/` - Cached data (embeddings, summaries)
  - `sessions/` - Saved sessions (optional)
- Generates directory structure dynamically on first initialization
- Supports relocation via `RICECODER_HOME` environment variable

### ProjectStore

- Manages `./.agent/` directory in project root
- Creates and maintains directory structure:
  - `config.yaml` - Project configuration (overrides global)
  - `templates/` - Project-specific templates
  - `boilerplates/` - Project-specific boilerplates
  - `standards/` - Project-specific standards
  - `specs/` - Project specifications
  - `steering/` - Project steering documents
  - `rules/` - Project-specific learned rules
  - `history/` - Task and session history
  - `cache/` - Project-specific cache
- Creates folders on-demand when requested
- Project configuration values override global values

### IndustryFileAdapter

- Detects and reads industry-standard configuration files:
  - `.cursorrules` (Cursor)
  - `.windsurfrules` (Windsurf)
  - `.clinerules` (Cline)
  - `CLAUDE.md` (Claude Code)
  - `AGENTS.md` (Generic agent instructions)
  - `.aider.conf.yml` (Aider)
  - `.github/copilot-instructions.md` (GitHub Copilot)
  - `.continue/` (Continue)
  - `.cursor/` (Cursor workspace settings)
  - `.kiro/` (Kiro specs and steering)
- Converts each format to internal configuration representation
- Merges with RiceCoder config following precedence rules
- **Phase**: Beta (Requirement 5)

### ConfigLoader

- Supports multiple configuration formats:
  - YAML (`.yaml`, `.yml` extensions) - default format
  - TOML (`.toml` extension)
  - JSON (`.json` extension)
- Implements configuration precedence:
  1. Environment variables (highest priority, `RICECODER_` prefix)
  2. Project config (`./.agent/config.yaml`)
  3. Legacy project configs (industry-standard files)
  4. Global config (`{GLOBAL_CONFIG}/config.yaml`)
  5. Built-in defaults (lowest priority)
- Logs merge decisions for user inspection
- Supports three storage modes: GlobalOnly, ProjectOnly, Merged

### CacheManager

- Manages file-based cache storage in `{GLOBAL_CONFIG}/cache/`
- Supports caching of:
  - Embeddings cache
  - Summary cache
- Implements cache invalidation strategies:
  - TTL-based expiration
  - Manual invalidation
- Enables offline mode support with cached data
- Gracefully degrades when storage is unavailable

### FirstRunManager

- Detects first-time initialization (checks for marker file or empty directory)
- Prompts user to confirm or customize global storage location
- Creates directory structure only after user confirmation
- Stores initialization marker to prevent repeated prompts

## Data Models

```rust
pub struct StorageConfig {
    pub global_path: PathBuf,
    pub project_path: Option<PathBuf>,
    pub mode: StorageMode,
    pub first_run: bool,  // Track if this is first initialization
}

pub enum StorageMode {
    GlobalOnly,
    ProjectOnly,
    Merged,
}

pub struct Config {
    pub providers: ProvidersConfig,
    pub defaults: DefaultsConfig,
    pub steering: Vec<SteeringRule>,
}

pub struct ProvidersConfig {
    pub api_keys: HashMap<String, String>,
    pub endpoints: HashMap<String, String>,
    pub default_provider: Option<String>,
}

pub struct DefaultsConfig {
    pub model: Option<String>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
}

pub struct SteeringRule {
    pub name: String,
    pub content: String,
    pub format: DocumentFormat,
}

pub enum DocumentFormat {
    Yaml,
    Markdown,
}

pub enum ResourceType {
    Template,
    Standard,
    Spec,
    Steering,
    Boilerplate,
    Rule,
}

pub enum ConfigFormat {
    Yaml,
    Toml,
    Json,
}

/// Represents the storage availability state
pub enum StorageState {
    Available,
    Unavailable { reason: String },
    ReadOnly { cached_at: DateTime<Utc> },
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Global Resource Storage Consistency

*For any* resource type (template, standard, spec, steering) and any valid resource content, storing the resource globally should persist it to the correct subdirectory (`{GLOBAL_CONFIG}/{resource_type}/`) and the resource should be retrievable with identical content.

Validates: Requirements 1.2, 1.3, 1.4, 1.5

### Property 2: Project Resource Storage Consistency

*For any* project configuration or spec, storing it in the project store should persist it to the correct location (`./.agent/config.yaml` or `./.agent/specs/`) and the resource should be retrievable with identical content.

Validates: Requirements 2.2, 2.5

### Property 3: Configuration Format Round-Trip

*For any* valid configuration object, serializing it to YAML, TOML, or JSON format and then deserializing it should produce an equivalent configuration object.

Validates: Requirements 4.1, 4.2, 4.3

### Property 4: Document Format Support

*For any* steering document or spec in either YAML or Markdown format, the Storage_Module should correctly store and retrieve the document preserving its content and format.

Validates: Requirements 2.3, 2.4

### Property 5: Configuration Merge Precedence

*For any* pair of project configuration and global configuration with overlapping keys, merging in Merged mode should produce a configuration where project values override global values for all overlapping keys, while preserving non-overlapping keys from both sources.

Validates: Requirements 2.7, 3.3

### Property 6: Project-Isolated Mode Isolation

*For any* configuration in project-isolated mode, the loaded configuration should contain only values from the `./.agent/` directory and no values from the global configuration.

Validates: Requirements 3.1

### Property 7: Global-Only Mode Isolation

*For any* configuration in global-only mode, the loaded configuration should contain only values from the global directory and no values from any project configuration.

Validates: Requirements 3.2

### Property 8: Environment Variable Override

*For any* environment variable with `RICECODER_` prefix, the corresponding configuration value should be overridden by the environment variable value regardless of file-based configuration.

Validates: Requirements 4.4

### Property 9: Industry File Merge Precedence

*For any* combination of industry-standard configuration files (`.cursorrules`, `CLAUDE.md`, etc.), merging should follow the defined precedence order (environment > project > legacy > global > defaults).

Validates: Requirements 5.10

### Property 10: RICECODER_HOME Override

*For any* valid directory path set in the `RICECODER_HOME` environment variable, the Storage_Module should use that path as the global storage location instead of the default.

Validates: Requirements 6.2

### Property 11: Relocation Round-Trip

*For any* global storage directory with existing data, relocating to a new path should move all data to the new location, update the configuration pointer, and all data should be accessible from the new location with identical content.

Validates: Requirements 6.5

### Property 12: Folder Creation On-Demand

*For any* valid folder request (templates, boilerplates, standards), the Storage_Module should create the requested folder in `./.agent/` if it doesn't exist.

Validates: Requirements 2.6

### Property 13: Merge Decision Logging

*For any* configuration merge operation, the Storage_Module should produce log entries documenting each merge decision (which values were overridden and from which source).

Validates: Requirements 3.4

### Property 14: First-Run Storage Confirmation

*For any* first-time initialization, the Storage_Module should prompt the user to confirm or change the global storage location before creating the directory structure.

Validates: Requirements 6.4

### Property 15: Offline Mode Graceful Degradation

*For any* unavailable global storage directory (external/network storage), the Storage_Module should operate in read-only mode using cached data and produce a warning log entry.

Validates: Requirements 6.6

## Error Handling

### Error Types

```rust
pub enum StorageError {
    /// Directory creation failed
    DirectoryCreationFailed { path: PathBuf, source: std::io::Error },
    
    /// File read/write failed
    IoError { path: PathBuf, operation: IoOperation, source: std::io::Error },
    
    /// Configuration parsing failed
    ParseError { path: PathBuf, format: ConfigFormat, message: String },
    
    /// Invalid configuration value
    ValidationError { field: String, message: String },
    
    /// Path resolution failed
    PathResolutionError { message: String },
    
    /// Environment variable error
    EnvVarError { var_name: String, message: String },
    
    /// Relocation failed
    RelocationError { from: PathBuf, to: PathBuf, message: String },
    
    /// Offline mode - storage unavailable
    StorageUnavailable { path: PathBuf, message: String },
    
    /// First-run confirmation required
    FirstRunConfirmationRequired { suggested_path: PathBuf },
}

pub enum IoOperation {
    Read,
    Write,
    Delete,
    Move,
}
```

### Error Handling Strategy

1. **Directory Creation Failures**: Log error with path, attempt to create parent directories, fail gracefully with clear message
2. **Parse Errors**: Provide line/column information when available, suggest format corrections
3. **Validation Errors**: List all validation failures, not just the first one
4. **Path Resolution**: Fall back to defaults when possible, log warnings
5. **Offline Mode**: Cache last-known-good configuration, operate in read-only mode, log warning
6. **First-Run Confirmation**: Prompt user to confirm storage location; allow customization before creating directories
7. **Documents Folder Fallback**: If Documents folder doesn't exist, fall back to home directory (`~/.ricecoder/`)

## Testing Strategy

### Dual Testing Approach

This module uses both unit tests and property-based tests for comprehensive coverage:

- **Unit tests**: Verify specific examples, edge cases, and error conditions
- **Property-based tests**: Verify universal properties that should hold across all inputs

### Property-Based Testing Framework

**Framework**: `proptest` crate for Rust

**Configuration**: Minimum 100 iterations per property test

### Test Categories

#### Unit Tests

- Directory creation on various platforms
- Configuration file parsing for each format
- Error handling for invalid inputs
- Edge cases (empty configs, missing directories, permission errors)

#### Property-Based Tests

Each correctness property above will be implemented as a property-based test:

- **Property 1-2**: Generate random resources, store, retrieve, verify equality
- **Property 3**: Generate random configs, serialize/deserialize round-trip
- **Property 4**: Generate random documents in both formats, verify storage/retrieval
- **Property 5**: Generate random config pairs, verify merge precedence
- **Property 6-7**: Generate configs with mode set, verify isolation
- **Property 8**: Generate env vars and configs, verify override behavior
- **Property 9**: Generate combinations of industry files, verify precedence
- **Property 10**: Generate valid paths, verify RICECODER_HOME override
- **Property 11**: Generate storage with data, relocate, verify data integrity
- **Property 12**: Generate folder requests, verify creation
- **Property 13**: Generate merge operations, verify log entries
- **Property 14**: Verify first-run prompts user for confirmation
- **Property 15**: Generate unavailable storage scenarios, verify offline mode behavior

#### Integration Tests

- Full storage initialization flow
- Cross-platform path resolution
- Industry file detection and parsing
- Configuration mode switching

### Test Annotation Format

All property-based tests must be annotated with:

```rust
// **Feature: ricecoder-storage, Property {number}: {property_text}**
// **Validates: Requirements X.Y**
```

## Key Decisions

### Alpha Phase (1a) - Basic Storage

1. **Documents folder for global storage** - User-accessible, movable, syncable; falls back to home directory if Documents doesn't exist
   - Rationale: Users can easily find, backup, and move data; works with cloud sync (OneDrive, iCloud, Dropbox); can be relocated to external drives or NAS
   
2. **`.agent/` for project storage** - Generic, not tool-specific
   - Rationale: Follows emerging AI agent standards; not tied to any specific tool; allows future tool integration
   
3. **Environment variable override** - `RICECODER_HOME` for full control over global storage location
   - Rationale: Enables advanced users to customize storage location; supports CI/CD and containerized environments
   
4. **Multiple config formats** - YAML (default), TOML, JSON for flexibility
   - Rationale: Supports user preferences; YAML is human-readable; TOML is structured; JSON is machine-friendly
   
5. **First-run confirmation** - Prompt user to confirm or customize storage location on first initialization
   - Rationale: Prevents silent creation of directories; gives users control over storage location; enables customization before first use
   
6. **Dynamic directory generation** - Create knowledge base structure on first init, not at install time
   - Rationale: Reduces installation complexity; creates structure only when needed; supports multiple storage locations

### Beta Phase (1b) - Full Storage

7. **Industry file support** - Easy migration from other tools (Cursor, Claude, Aider, etc.)
   - Rationale: Reduces friction for users migrating from other tools; enables cross-tool compatibility; supports gradual adoption
   - Supported tools: Cursor, Windsurf, Cline, Claude Code, Aider, GitHub Copilot, Continue, Kiro
   
8. **Offline mode support** - Graceful degradation when storage unavailable; read-only mode with cached data
   - Rationale: Enables work when storage is temporarily unavailable (network issues, external drives disconnected); maintains productivity with cached data

---

## Dependencies

- `dirs` crate for cross-platform paths
- `serde` for serialization
- `serde_yaml`, `toml`, `serde_json` for format support
- `proptest` for property-based testing
- `tracing` for logging
