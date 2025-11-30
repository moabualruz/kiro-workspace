# Target Directory Structure: M1.F2

## Complete Target Structure

```
automation/
├── src/
│   ├── lib.rs                          # Library root
│   ├── main.rs                         # Binary root
│   ├── cli/                            # CLI interface layer
│   │   ├── mod.rs
│   │   ├── parser.rs
│   │   ├── router.rs
│   │   ├── registry.rs
│   │   ├── help.rs
│   │   ├── error.rs
│   │   ├── completion.rs
│   │   ├── interactive/
│   │   └── ...
│   ├── commands/                       # Command implementations
│   │   ├── mod.rs
│   │   ├── build.rs
│   │   ├── test.rs
│   │   ├── generate.rs
│   │   ├── standards.rs
│   │   ├── dataset_builder/
│   │   └── ...
│   ├── core/                           # Core domain models
│   │   ├── mod.rs
│   │   ├── entity.rs
│   │   ├── identity.rs
│   │   ├── project.rs
│   │   ├── workspace.rs
│   │   ├── namespace.rs
│   │   ├── versioning.rs
│   │   ├── initialization.rs
│   │   └── error.rs
│   ├── infrastructure/                 # Infrastructure layer
│   │   ├── mod.rs
│   │   ├── boilerplate_management/
│   │   ├── build/
│   │   ├── document_management/
│   │   ├── generation/
│   │   ├── governance/
│   │   ├── learning/
│   │   ├── llm_integration/
│   │   ├── metadata/
│   │   ├── migration/
│   │   ├── protocol/
│   │   ├── standards/
│   │   ├── storage/
│   │   ├── telemetry/
│   │   ├── testing/
│   │   ├── workflow/
│   │   └── mcp/
│   ├── utils/                          # Shared utilities
│   │   ├── mod.rs
│   │   ├── fs.rs
│   │   ├── exec.rs
│   │   ├── project.rs
│   │   └── colors.rs
│   ├── build/                          # Build utilities
│   │   ├── mod.rs
│   │   ├── executor.rs
│   │   ├── metrics.rs
│   │   ├── report.rs
│   │   ├── reproducible.rs
│   │   ├── storage.rs
│   │   └── snapshots/
│   └── config/                         # Configuration management
│       ├── mod.rs
│       └── ...
├── tests/                              # Integration tests
│   ├── integration/
│   ├── fixtures/
│   ├── common/
│   ├── snapshots/
│   └── ...
├── benches/                            # Benchmarks
│   └── .gitkeep
├── config/                             # Configuration files
│   ├── rust-toolchain.toml
│   ├── clippy.toml
│   ├── insta.yaml
│   └── .env.example
├── resources/                          # Resource files
│   ├── templates/
│   ├── schemas/
│   ├── examples/
│   └── README.md
├── docs/                               # Documentation
│   ├── api-reference.md
│   ├── cli-commands.md
│   ├── architecture.md
│   └── ...
├── logs/                               # Log files
│   └── .gitkeep
├── Cargo.toml                          # Root manifest
├── Cargo.lock                          # Dependency lock
├── rust-toolchain.toml                 # Rust toolchain
├── .gitignore                          # Git ignore rules
├── README.md                           # Project README
└── ARCHITECTURE.md                     # Architecture documentation
```

## Module Organization Details

### CLI Layer (`src/cli/`)
- Entry point for command-line interface
- Command parsing and routing
- Help system and completion
- Interactive mode support

### Commands Layer (`src/commands/`)
- Command implementations
- Command-specific logic
- Dataset builder submodule

### Core Domain (`src/core/`)
- Entity definitions
- Identity management
- Project and workspace models
- Versioning logic

### Infrastructure Layer (`src/infrastructure/`)
All service implementations organized by domain:
- **boilerplate_management/**: Boilerplate handling
- **build/**: Build execution and reporting
- **document_management/**: Document lifecycle
- **generation/**: Code generation
- **governance/**: Compliance and governance
- **learning/**: Learning system
- **llm_integration/**: LLM integration
- **metadata/**: Metadata management
- **migration/**: Migration utilities
- **protocol/**: Protocol handling
- **standards/**: Standards enforcement
- **storage/**: Storage layer
- **telemetry/**: Monitoring and telemetry
- **testing/**: Testing utilities
- **workflow/**: Workflow orchestration
- **mcp/**: MCP server

### Utilities (`src/utils/`)
- Filesystem utilities
- Execution utilities
- Project utilities
- Color utilities

### Build Utilities (`src/build/`)
- Build execution
- Metrics collection
- Report generation
- Reproducible builds

### Configuration (`src/config/`)
- Configuration management
- Environment handling

## File Organization Principles

1. **Module Files**: Each module has `mod.rs` declaring submodules
2. **Naming**: Files use `snake_case` matching module names
3. **Size**: Large files split into logical submodules
4. **Visibility**: Clear public/private boundaries
5. **Documentation**: Module-level documentation comments

## Configuration Files Location

- `config/rust-toolchain.toml` - Rust version specification
- `config/clippy.toml` - Clippy linting configuration
- `config/insta.yaml` - Snapshot testing configuration
- `config/.env.example` - Environment variables template

## Resource Files Location

- `resources/templates/` - Code templates
- `resources/schemas/` - JSON/YAML schemas
- `resources/examples/` - Example files

## Log Files Location

- `logs/` - All build and test logs

---

**Structure Version**: 1.0
**Last Updated**: November 22, 2025
