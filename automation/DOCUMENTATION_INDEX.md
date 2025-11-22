# Documentation Index

This document provides a comprehensive index of all documentation files and guides for the Workspace Automation Tool.

## Quick Navigation

- [API Documentation](#api-documentation)
- [Getting Started](#getting-started)
- [Architecture](#architecture)
- [Modules](#modules)
- [CLI Commands](#cli-commands)
- [Development Guides](#development-guides)
- [Examples](#examples)
- [Troubleshooting](#troubleshooting)

## API Documentation

### Generated Documentation

The complete API documentation is generated from source code comments using `cargo doc`:

```bash
cargo doc --no-deps --open
```

This generates HTML documentation for all public APIs, including:
- Module hierarchies and organization
- Type definitions and traits
- Function signatures and examples
- Error types and handling

**Location**: `target/doc/workspace_tools/index.html` (after running `cargo doc`)

### Key API Sections

- **Core Module** (`workspace_tools::core`): Core abstractions and domain models
- **CLI Module** (`workspace_tools::cli`): Command-line interface framework
- **Commands Module** (`workspace_tools::commands`): Command implementations
- **Infrastructure Module** (`workspace_tools::infrastructure`): Service implementations
- **Utils Module** (`workspace_tools::utils`): Shared utility functions
- **Deprecated Module** (`workspace_tools::deprecated`): Deprecated code

## Getting Started

### For New Developers

1. **[GETTING_STARTED.md](./GETTING_STARTED.md)** - Step-by-step setup instructions
   - Environment setup
   - Building the project
   - Running tests
   - Verification steps

2. **[README.md](./README.md)** - Project overview
   - Quick start
   - Installation
   - Basic usage
   - Links to detailed guides

### For Contributors

1. **[CONTRIBUTING.md](./CONTRIBUTING.md)** - Contribution guidelines
   - Code style and standards
   - Module organization
   - Adding new features
   - Pull request process

## Architecture

### Design Documents

- **[ARCHITECTURE.md](./ARCHITECTURE.md)** - System architecture overview
  - Building blocks and components
  - Module organization
  - Design decisions
  - Dependency relationships

- **[MODULES.md](./MODULES.md)** - Module documentation
  - Module purposes and responsibilities
  - Module boundaries and interfaces
  - Module dependency diagram
  - Integration patterns

### Design Patterns

The codebase follows several architectural patterns:

- **Layered Architecture**: Separation of concerns across CLI, commands, core, and infrastructure layers
- **Modular Design**: Clear module boundaries with well-defined interfaces
- **Trait-Based Polymorphism**: Extensive use of Rust traits for extensibility
- **Error Handling**: Comprehensive error types and recovery strategies

## Modules

### Core Modules

#### Core (`src/core/`)
- **Purpose**: Core abstractions and domain models
- **Key Types**: Workspace, Project, Entity
- **Responsibilities**: Identity management, versioning, initialization
- **Documentation**: See `src/core/mod.rs`

#### CLI (`src/cli/`)
- **Purpose**: Command-line interface framework
- **Key Components**: Parser, Router, Registry, Help system
- **Responsibilities**: Argument parsing, command routing, help generation
- **Documentation**: See `src/cli/mod.rs`

#### Commands (`src/commands/`)
- **Purpose**: Command implementations
- **Key Commands**: project, entity, generate, build, test, standards, etc.
- **Responsibilities**: Command logic and execution
- **Documentation**: See `src/commands/mod.rs`

#### Infrastructure (`src/infrastructure/`)
- **Purpose**: Service implementations and infrastructure
- **Key Services**: Generation, Governance, Standards, Workflow, Learning, etc.
- **Responsibilities**: Business logic implementation
- **Documentation**: See `src/infrastructure/mod.rs`

#### Utils (`src/utils/`)
- **Purpose**: Shared utility functions
- **Key Utilities**: Colors, Execution, Filesystem, Project utilities
- **Responsibilities**: Common functionality
- **Documentation**: See `src/utils/mod.rs`

#### Deprecated (`src/deprecated/`)
- **Purpose**: Deprecated code scheduled for removal
- **Migration**: See `src/deprecated/DEPRECATION.md`
- **Timeline**: 6 months from deprecation announcement

## CLI Commands

### Command Categories

The CLI is organized into the following command categories:

- **Project Management**: `project` - Create, list, and manage projects
- **Entity Management**: `entity` - Create and manage domain entities
- **Code Generation**: `generate` - Generate code from templates
- **Boilerplate**: `boilerplate` - Manage boilerplate templates
- **Build & Test**: `build`, `test` - Build and test commands
- **Standards**: `standards` - Standards enforcement and validation
- **Validation**: `validate_schemas` - Schema validation
- **Specification**: `spec` - Specification management
- **Learning**: `learning` - Learning system commands
- **Linting**: `lint` - Code linting
- **Scaffolding**: `scaffold` - Project scaffolding
- **Snapshots**: `snapshot` - Snapshot testing
- **Documents**: `document` - Document management
- **Migration**: `migrate` - Data migration
- **Dataset**: `dataset_builder` - Dataset building

### Command Help

Get help for any command:

```bash
wst <command> --help
```

Get help for subcommands:

```bash
wst <command> <subcommand> --help
```

## Development Guides

### Building and Testing

- **Build**: `cargo build`
- **Test**: `cargo test`
- **Doc Tests**: `cargo test --doc`
- **Linting**: `cargo clippy`
- **Formatting**: `cargo fmt`
- **Documentation**: `cargo doc --no-deps --open`

### Code Quality

- **Linting**: All code must pass `cargo clippy` with no warnings
- **Formatting**: Code must be formatted with `cargo fmt`
- **Testing**: All public APIs should have tests
- **Documentation**: All public items should be documented

### Adding New Features

1. Create a new module in the appropriate layer
2. Define public interfaces and types
3. Implement the functionality
4. Add tests (unit and integration)
5. Document the module and public APIs
6. Update relevant documentation files

## Examples

### Code Examples

Example code is located in `docs/examples/`:

- **Basic Usage**: Simple examples of common tasks
- **Advanced Usage**: Complex scenarios and patterns
- **Integration**: Examples of integrating with other systems

### Running Examples

Examples are included in documentation and can be run with:

```bash
cargo test --doc
```

## Troubleshooting

### Common Issues

See [TROUBLESHOOTING.md](./docs/TROUBLESHOOTING.md) for solutions to common problems:

- Build failures
- Test failures
- Runtime errors
- Configuration issues

### Getting Help

1. Check the relevant documentation file
2. Search the codebase for similar patterns
3. Review the API documentation
4. Check the troubleshooting guide
5. Open an issue with detailed information

## Documentation Files

### Root Level

- `README.md` - Project overview and quick start
- `GETTING_STARTED.md` - Setup and getting started guide
- `CONTRIBUTING.md` - Contribution guidelines
- `ARCHITECTURE.md` - System architecture
- `MODULES.md` - Module documentation
- `DOCUMENTATION_INDEX.md` - This file

### Source Code Documentation

- `src/lib.rs` - Library overview and module hierarchy
- `src/core/mod.rs` - Core module documentation
- `src/cli/mod.rs` - CLI framework documentation
- `src/commands/mod.rs` - Commands module documentation
- `src/infrastructure/mod.rs` - Infrastructure module documentation
- `src/utils/mod.rs` - Utils module documentation
- `src/deprecated/mod.rs` - Deprecated code documentation

### Docs Directory

- `docs/` - Additional documentation and guides
- `docs/examples/` - Code examples
- `docs/api-reference.md` - API reference guide

## Quick Reference

### Common Tasks

#### Building the Project
```bash
cargo build
```

#### Running Tests
```bash
cargo test
```

#### Generating Documentation
```bash
cargo doc --no-deps --open
```

#### Running a Command
```bash
cargo run -- <command> [options]
```

#### Checking Code Quality
```bash
cargo clippy
cargo fmt --check
```

#### Formatting Code
```bash
cargo fmt
```

### Module Imports

```rust
// Core abstractions
use workspace_tools::core::workspace::Workspace;
use workspace_tools::core::project::Project;

// CLI framework
use workspace_tools::cli::parser::CliParser;
use workspace_tools::cli::router::CommandRouter;

// Commands
use workspace_tools::commands::project;

// Infrastructure
use workspace_tools::infrastructure::generation::CodeGenerator;

// Utils
use workspace_tools::utils::colors::*;
use workspace_tools::utils::exec::*;
use workspace_tools::utils::fs::*;
use workspace_tools::utils::project::*;

// Prelude
use workspace_tools::prelude::*;
```

## Documentation Maintenance

### Updating Documentation

When making changes to the codebase:

1. Update relevant source code documentation comments
2. Update module-level documentation if structure changes
3. Update architecture documentation if design changes
4. Update examples if APIs change
5. Update this index if new documentation is added

### Documentation Standards

- Use clear, concise language
- Include examples where helpful
- Link to related documentation
- Keep documentation up-to-date with code
- Use consistent formatting and style

## Related Resources

- **Rust Documentation**: https://doc.rust-lang.org/
- **Cargo Documentation**: https://doc.rust-lang.org/cargo/
- **Clippy Lints**: https://doc.rust-lang.org/clippy/
- **Rust API Guidelines**: https://rust-lang.github.io/api-guidelines/

## Document Version

- **Last Updated**: 2024-11-22
- **Version**: 1.0.0
- **Status**: Complete

