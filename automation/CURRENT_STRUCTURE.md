# Current Directory Structure - Automation Project

## Overview

This document provides a comprehensive map of the current `automation/src/` directory organization, identifying all modules, their dependencies, and current test organization.

## Project Statistics

- **Total Files**: 398 (as per requirements)
- **Main Modules**: 6 (cli, commands, core, deprecated, infrastructure, utils)
- **Infrastructure Sub-modules**: 16 major categories
- **Entry Points**: 2 (main.rs, lib.rs)

## Directory Tree

```
automation/
├── Cargo.toml                          # Project manifest
├── Cargo.lock                          # Dependency lock file
├── src/
│   ├── main.rs                         # CLI entry point
│   ├── lib.rs                          # Library entry point
│   │
│   ├── cli/                            # CLI layer (17 files)
│   │   ├── mod.rs                      # CLI module root
│   │   ├── args.rs                     # Argument parsing
│   │   ├── parser.rs                   # CLI parser
│   │   ├── router.rs                   # Command routing
│   │   ├── registry.rs                 # Command registry
│   │   ├── prompts.rs                  # Interactive prompts
│   │   ├── help.rs                     # Help system
│   │   ├── help_command.rs             # Help command
│   │   ├── error.rs                    # Error handling
│   │   ├── error_command.rs            # Error command
│   │   ├── completion.rs               # Shell completion
│   │   ├── completion_command.rs       # Completion command
│   │   ├── integration.rs              # CLI integration
│   │   ├── compliance_commands.rs      # Compliance commands
│   │   ├── standards_commands.rs       # Standards commands
│   │   ├── validation_commands.rs      # Validation commands
│   │   │
│   │   └── interactive/                # Interactive CLI (16 files)
│   │       ├── mod.rs
│   │       ├── orchestrator.rs         # Workflow orchestrator
│   │       ├── command_wrapper.rs      # Command wrapper
│   │       ├── prompt_engine.rs        # Prompt engine
│   │       ├── progress_engine.rs      # Progress tracking
│   │       ├── summary_engine.rs       # Summary generation
│   │       ├── validation_engine.rs    # Validation engine
│   │       ├── workflow_registry.rs    # Workflow registry
│   │       ├── loader.rs               # Workflow loader
│   │       ├── error_handler.rs        # Error handling
│   │       ├── errors.rs               # Error types
│   │       ├── models.rs               # Data models
│   │       ├── help_integration.rs     # Help integration
│   │       ├── cli_integration_tests.rs # Integration tests
│   │       ├── orchestrator_tests.rs   # Orchestrator tests
│   │       └── property_based_tests.rs # Property tests
│   │
│   ├── commands/                       # Command implementations (21 files)
│   │   ├── mod.rs
│   │   ├── build.rs                    # Build command
│   │   ├── test.rs                     # Test command
│   │   ├── lint.rs                     # Lint command
│   │   ├── generate.rs                 # Generate command
│   │   ├── generation.rs               # Generation logic
│   │   ├── spec.rs                     # Spec command
│   │   ├── scaffold.rs                 # Scaffold command
│   │   ├── entity.rs                   # Entity command
│   │   ├── project.rs                  # Project command
│   │   ├── boilerplate.rs              # Boilerplate command
│   │   ├── document.rs                 # Document command
│   │   ├── migrate.rs                  # Migration command
│   │   ├── snapshot.rs                 # Snapshot command
│   │   ├── validate_schemas.rs         # Schema validation
│   │   ├── standards.rs                # Standards command
│   │   ├── standards_cli.rs            # Standards CLI
│   │   ├── standards_validation_cli.rs # Standards validation CLI
│   │   ├── compliance_commands.rs      # Compliance commands
│   │   ├── learning.rs                 # Learning command
│   │   ├── archival.rs                 # Archival command
│   │   ├── portability.rs              # Portability command
│   │   │
│   │   └── dataset_builder/            # Dataset builder (7 files)
│   │       ├── mod.rs
│   │       ├── config.rs               # Configuration
│   │       ├── models.rs               # Data models
│   │       ├── scanner.rs              # File scanner
│   │       ├── classifier.rs           # Data classifier
│   │       ├── writer.rs               # Data writer
│   │       └── error.rs                # Error types
│   │
│   ├── core/                           # Core domain (10 files)
│   │   ├── mod.rs
│   │   ├── entity.rs                   # Entity definitions
│   │   ├── identity.rs                 # Identity management
│   │   ├── project.rs                  # Project model
│   │   ├── workspace.rs                # Workspace model
│   │   ├── namespace.rs                # Namespace model
│   │   ├── versioning.rs               # Version management
│   │   ├── initialization.rs           # Initialization logic
│   │   ├── error.rs                    # Error types
│   │   └── tests.rs                    # Core tests
│   │
│   ├── deprecated/                     # Deprecated code (3 files)
│   │   ├── mod.rs
│   │   ├── DEPRECATION.md              # Deprecation notes
│   │   │
│   │   └── modules/                    # Deprecated modules (3 files)
│   │       ├── mod.rs
│   │       ├── backward_compat.rs      # Backward compatibility
│   │       └── MIGRATION.md            # Migration guide
│   │
│   ├── infrastructure/                 # Infrastructure layer (16 sub-modules)
│   │   ├── mod.rs
│   │   │
│   │   ├── boilerplate_management/     # Boilerplate management (18 files)
│   │   ├── build/                      # Build system (6 files)
│   │   ├── document_management/        # Document management (50 files)
│   │   ├── generation/                 # Code generation (50+ files)
│   │   ├── governance/                 # Governance & compliance (60+ files)
│   │   ├── learning/                   # Learning system (16 files)
│   │   ├── llm_integration/            # LLM integration (11 files)
│   │   ├── mcp/                        # MCP protocol (5 files)
│   │   ├── metadata/                   # Metadata management (30+ files)
│   │   ├── migration/                  # Migration tools (7 files)
│   │   ├── protocol/                   # Protocol handling (24 files)
│   │   ├── standards/                  # Standards enforcement (60+ files)
│   │   ├── storage/                    # Storage layer (6 files)
│   │   ├── telemetry/                  # Telemetry & metrics (7 files)
│   │   ├── testing/                    # Testing utilities (9 files)
│   │   └── workflow/                   # Workflow engine (80+ files)
│   │
│   └── utils/                          # Utilities (4 files)
│       ├── mod.rs
│       ├── fs.rs                       # Filesystem utilities
│       ├── exec.rs                     # Execution utilities
│       ├── project.rs                  # Project utilities
│       └── colors.rs                   # Color utilities
│
├── tests/                              # Integration tests directory
│   ├── common/                         # Shared test utilities
│   ├── fixtures/                       # Test data
│   └── *.rs                            # Integration test files
│
├── config/                             # Configuration files
│   ├── clippy.toml                     # Clippy configuration
│   ├── rust-toolchain.toml             # Rust version
│   └── insta.yaml                      # Snapshot testing config
│
└── docs/                               # Documentation
    └── *.md                            # Various documentation files
```

## Module Responsibilities

### CLI Module (`src/cli/`)
- **Purpose**: Command-line interface and user interaction
- **Responsibilities**:
  - Argument parsing and validation
  - Command routing and dispatch
  - Interactive prompts and workflows
  - Help system and completion
  - Error presentation to users
- **Key Files**: parser.rs, router.rs, registry.rs
- **Sub-modules**: interactive/ (workflow orchestration)

### Commands Module (`src/commands/`)
- **Purpose**: Command implementations
- **Responsibilities**:
  - Build, test, lint, generate commands
  - Spec, scaffold, entity commands
  - Standards and compliance commands
  - Document and migration commands
- **Key Files**: build.rs, test.rs, generate.rs, spec.rs
- **Sub-modules**: dataset_builder/ (data collection)

### Core Module (`src/core/`)
- **Purpose**: Core domain models and business logic
- **Responsibilities**:
  - Entity definitions and identity management
  - Project and workspace models
  - Namespace management
  - Version management
  - Initialization logic
- **Key Files**: entity.rs, project.rs, workspace.rs
- **Dependencies**: Minimal, no external dependencies

### Deprecated Module (`src/deprecated/`)
- **Purpose**: Legacy code preservation
- **Responsibilities**:
  - Backward compatibility layer
  - Migration guides
  - Deprecated functionality
- **Key Files**: DEPRECATION.md, MIGRATION.md
- **Status**: Marked for removal in future versions

### Infrastructure Module (`src/infrastructure/`)
- **Purpose**: Cross-cutting concerns and external integrations
- **Responsibilities**:
  - Boilerplate management and generation
  - Build system and execution
  - Document management and storage
  - Code generation and templates
  - Governance, compliance, and standards
  - Learning system and pattern extraction
  - LLM integration
  - Metadata management
  - Protocol handling
  - Workflow orchestration
  - Testing utilities
  - Telemetry and metrics
- **Sub-modules**: 16 major categories
- **Dependencies**: External services, databases, LLMs

### Utils Module (`src/utils/`)
- **Purpose**: Shared utilities
- **Responsibilities**:
  - Filesystem operations
  - Process execution
  - Project utilities
  - Color output
- **Key Files**: fs.rs, exec.rs, project.rs, colors.rs
- **Dependencies**: Minimal

## Test Organization (Current)

### Embedded Tests
- **Location**: `#[cfg(test)]` modules within source files
- **Pattern**: Tests co-located with implementation
- **Examples**:
  - `src/core/tests.rs` - Core module tests
  - `src/cli/interactive/cli_integration_tests.rs` - CLI tests
  - `src/cli/interactive/orchestrator_tests.rs` - Orchestrator tests
  - `src/cli/interactive/property_based_tests.rs` - Property tests
  - Various `*_property_tests.rs` files throughout infrastructure

### Integration Tests
- **Location**: `tests/` directory
- **Pattern**: Separate test files for integration scenarios
- **Coverage**: API integration, end-to-end workflows

### Test Files Identified
- Embedded tests in ~50+ files (estimated)
- Property-based tests in ~20+ files
- Integration tests in `tests/` directory
- Test fixtures and utilities

## Dependencies and Module Relationships

### Dependency Direction
```
main.rs → cli → commands → core
         ↓
      infrastructure (all layers)
         ↓
      utils
```

### Key Dependencies
- **CLI** depends on: commands, infrastructure, utils
- **Commands** depend on: core, infrastructure, utils
- **Core** depends on: nothing (pure domain)
- **Infrastructure** depends on: core, utils, external services
- **Utils** depends on: nothing (pure utilities)

## Configuration Files

### Current Locations
- `config/clippy.toml` - Clippy linting rules
- `config/rust-toolchain.toml` - Rust version specification
- `config/insta.yaml` - Snapshot testing configuration

### Cargo Configuration
- `Cargo.toml` - Project manifest
- `Cargo.lock` - Dependency lock file

## Build Artifacts

### Current Locations
- `target/` - Build output directory
- `target/debug/` - Debug builds
- `target/release/` - Release builds

## Documentation

### Current Locations
- `docs/` - Documentation files
- `README.md` - Project overview
- `ARCHITECTURE.md` - Architecture documentation
- Various `.md` files throughout

## Issues and Opportunities

### Current Issues
1. **Embedded Tests**: Tests increase binary size
2. **Scattered Configuration**: Config files not centralized
3. **No Binary Organization**: Multiple binaries not clearly separated
4. **Deprecated Code**: Legacy code mixed with active code
5. **Test Extraction**: No clear separation of test code

### Restructuring Opportunities
1. **Extract Tests**: Move embedded tests to `tests/` directory
2. **Centralize Configuration**: Move config files to `config/` directory
3. **Organize Binaries**: Create `src/bin/` for multiple entry points
4. **Clean Deprecated**: Move legacy code to `legacy/` directory
5. **Improve Organization**: Better module boundaries and dependencies

## Next Steps

1. **Task 1.2**: Identify files for relocation (binaries, config, deprecated)
2. **Task 1.3**: Analyze test code distribution and extraction plan
3. **Task 1.4**: Create property test for directory structure compliance
4. **Task 2.x**: Create new directory structure
5. **Task 3.x**: Extract test code
6. **Task 4.x**: Move configuration and build files
7. **Task 5.x**: Update import paths and module declarations
