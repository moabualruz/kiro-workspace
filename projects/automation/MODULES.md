# AutoHelper Module Documentation

## Overview

This document provides comprehensive documentation of all modules in the AutoHelper workspace automation tool. Each module has clear responsibilities, well-defined boundaries, and explicit interfaces.

## Module Organization

AutoHelper is organized into six primary modules, each with distinct responsibilities:

```
src/
├── lib.rs              # Library root - exports public API
├── main.rs             # Binary entry point
├── cli/                # CLI framework and command routing
├── commands/           # Command implementations
├── core/               # Core domain models and abstractions
├── infrastructure/     # Infrastructure layer services
├── utils/              # Shared utilities and helpers
└── deprecated/         # Deprecated code with migration paths
```

## Module Dependency Diagram

```
┌─────────────────────────────────────────────────────────────┐
│                    lib.rs / main.rs                         │
└─────────────────────────────────────────────────────────────┘
         │                    │                    │
         ▼                    ▼                    ▼
    ┌────────┐          ┌──────────┐         ┌──────────┐
    │  CLI   │          │ Commands │         │  Core    │
    └────────┘          └──────────┘         └──────────┘
         │                    │                    │
         └────────┬───────────┘                    │
                  ▼                                │
         ┌──────────────────┐                     │
         │ Infrastructure   │◄────────────────────┘
         └──────────────────┘
                  │
                  ▼
         ┌──────────────────┐
         │     Utils        │
         └──────────────────┘

         ┌──────────────────┐
         │   Deprecated     │ (backward compatibility)
         └──────────────────┘
```

## Module Descriptions

### 1. CLI Module (`src/cli/`)

**Purpose**: Command-line interface framework and routing

**Responsibilities**:
- Parse command-line arguments using clap
- Route commands to appropriate handlers
- Display results to users
- Handle user interaction and prompts
- Generate shell completions
- Manage CLI error handling and display

**Key Components**:

| Component | Purpose |
|-----------|---------|
| `mod.rs` | Module root and public exports |
| `parser.rs` | Command-line argument parsing |
| `router.rs` | Command routing and dispatch |
| `error.rs` | CLI-specific error handling |
| `help.rs` | Help text and documentation |
| `completion.rs` | Shell completion generation |
| `prompts.rs` | Interactive prompts and user input |
| `registry.rs` | Command registry and metadata |
| `interactive/` | Interactive mode implementations |

**Public Interfaces**:

```rust
pub fn parse_args() -> Result<CliArgs>;
pub fn route_command(args: CliArgs) -> Result<()>;
pub fn display_help(command: &str) -> Result<()>;
pub fn generate_completions(shell: Shell) -> Result<String>;
```

**Dependencies**:
- `commands` - Command implementations
- `core` - Domain models
- `infrastructure` - Services
- `utils` - Utilities

**Visibility**: Public API for CLI operations

**Usage Example**:

```rust
use automation::cli;

fn main() -> Result<()> {
    let args = cli::parse_args()?;
    cli::route_command(args)?;
    Ok(())
}
```

---

### 2. Commands Module (`src/commands/`)

**Purpose**: Implementation of all CLI commands

**Responsibilities**:
- Implement project management commands
- Implement entity management commands
- Implement code generation commands
- Implement boilerplate scaffolding commands
- Implement testing and validation commands
- Implement standards management commands
- Implement specification commands
- Implement learning system commands

**Key Components**:

| Component | Purpose |
|-----------|---------|
| `mod.rs` | Module root and command exports |
| `project.rs` | Project management commands |
| `entity.rs` | Entity management commands |
| `generate.rs` | Code generation commands |
| `boilerplate.rs` | Boilerplate scaffolding commands |
| `scaffold.rs` | Project scaffolding commands |
| `test.rs` | Test execution commands |
| `build.rs` | Build commands |
| `lint.rs` | Linting commands |
| `standards.rs` | Standards management commands |
| `spec.rs` | Specification commands |
| `learning.rs` | Learning system commands |
| `document.rs` | Documentation generation commands |
| `dataset_builder/` | Dataset builder submodule |

**Public Interfaces**:

```rust
pub async fn create_project(name: &str, config: ProjectConfig) -> Result<Project>;
pub async fn add_entity(project: &Project, entity: EntityDef) -> Result<Entity>;
pub async fn generate_code(project: &Project, options: GenerateOptions) -> Result<()>;
pub async fn run_tests(project: &Project) -> Result<TestResults>;
```

**Dependencies**:
- `core` - Domain models
- `infrastructure` - Services
- `utils` - Utilities

**Visibility**: Internal to CLI (not exposed in library API)

**Usage Example**:

```rust
use automation::commands;

let project = commands::project::create("my-project", config).await?;
commands::entity::add(&project, entity_def).await?;
commands::generate::code(&project, options).await?;
```

---

### 3. Core Module (`src/core/`)

**Purpose**: Core domain models and abstractions

**Responsibilities**:
- Define workspace abstraction
- Define project abstraction
- Define entity domain model
- Manage identity and namespace
- Manage versioning
- Handle core error types
- Provide core traits and abstractions

**Key Components**:

| Component | Purpose |
|-----------|---------|
| `mod.rs` | Module root and public exports |
| `workspace.rs` | Workspace abstraction and identity |
| `project.rs` | Project abstraction and metadata |
| `entity.rs` | Entity domain model |
| `identity.rs` | Identity and namespace management |
| `namespace.rs` | Namespace handling |
| `versioning.rs` | Version management |
| `initialization.rs` | Workspace initialization |
| `error.rs` | Core error types |

**Public Interfaces**:

```rust
pub trait Workspace {
    fn identity(&self) -> WorkspaceIdentity;
    fn metadata(&self) -> &MetadataStore;
    fn projects(&self) -> Vec<Project>;
}

pub trait Project {
    fn name(&self) -> &str;
    fn metadata(&self) -> &ProjectMetadata;
    fn entities(&self) -> Vec<Entity>;
}

pub struct Entity {
    pub id: EntityId,
    pub name: String,
    pub attributes: Vec<Attribute>,
}
```

**Dependencies**:
- `utils` - Utilities only

**Visibility**: Public API for domain models

**Usage Example**:

```rust
use automation::core::{Workspace, Project, Entity};

let workspace = Workspace::load()?;
for project in workspace.projects() {
    println!("Project: {}", project.name());
    for entity in project.entities() {
        println!("  Entity: {}", entity.name);
    }
}
```

---

### 4. Infrastructure Module (`src/infrastructure/`)

**Purpose**: Infrastructure layer containing all service implementations

**Responsibilities**:
- Implement code generation engine
- Manage metadata storage and retrieval
- Enforce governance rules
- Orchestrate multi-stage workflows
- Implement learning system
- Manage standards and validation
- Provide testing infrastructure
- Provide build infrastructure
- Implement MCP server
- Provide observability and telemetry

**Key Submodules**:

| Submodule | Purpose |
|-----------|---------|
| `generation/` | Code generation engine |
| `metadata/` | Metadata storage and management |
| `governance/` | Governance rules engine |
| `workflow/` | Workflow orchestration |
| `learning/` | Learning system |
| `standards/` | Standards management |
| `testing/` | Testing infrastructure |
| `build/` | Build infrastructure |
| `migration/` | Migration utilities |
| `storage/` | Storage abstraction |
| `boilerplate_management/` | Boilerplate management |
| `document_management/` | Document generation |
| `llm_integration/` | LLM integration |
| `mcp/` | Model Context Protocol |
| `protocol/` | Protocol definitions |
| `telemetry/` | Observability and logging |

**Public Interfaces**:

```rust
pub trait Generator {
    fn generate(&self, context: GenerationContext) -> Result<GeneratedCode>;
    fn validate(&self, code: &GeneratedCode) -> Result<ValidationResult>;
}

pub trait GovernanceRule {
    fn name(&self) -> &str;
    fn validate(&self, context: &ValidationContext) -> Result<()>;
}

pub trait LearningSystem {
    fn analyze(&self, projects: &[Project]) -> Result<Vec<Opportunity>>;
    fn propose_improvements(&self) -> Result<Vec<Proposal>>;
}
```

**Dependencies**:
- `core` - Domain models
- `utils` - Utilities

**Visibility**: Internal to library, exposed through prelude

**Usage Example**:

```rust
use automation::infrastructure::generation::Generator;
use automation::infrastructure::governance::GovernanceEngine;

let generator = Generator::new()?;
let code = generator.generate(context)?;

let governance = GovernanceEngine::new()?;
governance.validate(&code)?;
```

---

### 5. Utils Module (`src/utils/`)

**Purpose**: Shared utilities and helpers

**Responsibilities**:
- Provide file system utilities
- Provide command execution utilities
- Provide terminal formatting utilities
- Provide project utilities
- Provide common helper functions

**Key Components**:

| Component | Purpose |
|-----------|---------|
| `mod.rs` | Module root and public exports |
| `fs.rs` | File system utilities |
| `exec.rs` | Command execution utilities |
| `colors.rs` | Terminal color utilities |
| `project.rs` | Project utilities |

**Public Interfaces**:

```rust
pub fn read_file(path: &Path) -> Result<String>;
pub fn write_file(path: &Path, content: &str) -> Result<()>;
pub fn execute_command(cmd: &str, args: &[&str]) -> Result<Output>;
pub fn format_colored(text: &str, color: Color) -> String;
pub fn discover_projects(root: &Path) -> Result<Vec<ProjectPath>>;
```

**Dependencies**: None (no dependencies on other modules)

**Visibility**: Public API for utilities

**Usage Example**:

```rust
use automation::utils::{fs, exec, colors};

let content = fs::read_file("config.toml")?;
let output = exec::execute_command("cargo", &["build"])?;
println!("{}", colors::format_colored("Success!", colors::Color::Green));
```

---

### 6. Deprecated Module (`src/deprecated/`)

**Purpose**: Deprecated code and legacy implementations with clear migration paths

**Responsibilities**:
- Maintain backward compatibility during transition period
- Provide clear migration paths for legacy code
- Isolate deprecated code for easier cleanup
- Centralize deprecation information
- Document deprecation rationale and timeline

**Key Components**:

| Component | Purpose |
|-----------|---------|
| `mod.rs` | Module root and deprecation documentation |
| `DEPRECATION.md` | Deprecation notices and migration guides |
| `INVENTORY.md` | Inventory of deprecated items |
| `lib.rs` | Legacy library code (deprecated) |
| `modules/` | Deprecated module implementations |

**Deprecation Policy**:

- **When to Deprecate**: When better alternatives exist, design changes, performance issues, maintenance burden, or API improvements
- **Deprecation Notice**: Include migration guidance and timeline
- **Support Level**: Bug fixes only, no new features
- **Migration Period**: 6 months from deprecation announcement
- **Removal**: Items removed in next major version

**Public Interfaces**:

```rust
#[deprecated(since = "0.1.0", note = "Use new_function instead")]
pub fn old_function() {
    // Implementation
}
```

**Dependencies**: None (isolated for cleanup)

**Visibility**: Public API for backward compatibility

**Usage Example**:

```rust
use automation::deprecated::old_function;

// This will generate a deprecation warning
old_function(); // Warning: use new_function instead
```

---

## Module Boundaries and Interfaces

### Clear Separation of Concerns

Each module has a single, well-defined responsibility:

- **CLI**: User interaction and command routing
- **Commands**: Command implementation logic
- **Core**: Domain models and abstractions
- **Infrastructure**: Service implementations
- **Utils**: Shared helpers
- **Deprecated**: Legacy code with migration paths

### Dependency Flow

Dependencies flow in one direction (downward):

```
CLI
  ↓
Commands
  ↓
Core ← Infrastructure
  ↓
Utils
```

This ensures:
- No circular dependencies
- Clear dependency graph
- Easy to understand module relationships
- Testable in isolation

### Public vs. Internal APIs

**Public APIs** (exported from `lib.rs`):
- `core::*` - Domain models
- `utils::*` - Utilities
- `infrastructure::governance` - Governance engine
- `infrastructure::learning` - Learning system
- `infrastructure::standards` - Standards management
- `infrastructure::workflow` - Workflow engine
- `deprecated::*` - Deprecated code (backward compatibility)

**Internal APIs** (not exported):
- `cli::*` - CLI framework (internal to binary)
- `commands::*` - Command implementations (internal to CLI)
- Most `infrastructure::*` submodules (exposed via prelude)

## Module Usage Patterns

### Pattern 1: Using Core Models

```rust
use automation::core::{Workspace, Project};

fn process_workspace() -> Result<()> {
    let workspace = Workspace::load()?;
    for project in workspace.projects() {
        println!("Processing: {}", project.name());
    }
    Ok(())
}
```

### Pattern 2: Using Infrastructure Services

```rust
use automation::infrastructure::generation::Generator;
use automation::infrastructure::governance::GovernanceEngine;

async fn generate_and_validate() -> Result<()> {
    let generator = Generator::new()?;
    let code = generator.generate(context)?;
    
    let governance = GovernanceEngine::new()?;
    governance.validate(&code)?;
    
    Ok(())
}
```

### Pattern 3: Using Utilities

```rust
use automation::utils::{fs, exec, colors};

fn build_project() -> Result<()> {
    let output = exec::execute_command("cargo", &["build"])?;
    if output.status.success() {
        println!("{}", colors::format_colored("Build successful!", colors::Color::Green));
    }
    Ok(())
}
```

### Pattern 4: Handling Deprecated Code

```rust
#[allow(deprecated)]
use automation::deprecated::old_function;

fn legacy_operation() {
    // This will generate a deprecation warning
    old_function(); // Warning: use new_function instead
}
```

## Module Organization Conventions

### Naming Conventions

- **Module names**: `snake_case` (e.g., `generation`, `metadata`)
- **File names**: `snake_case` (e.g., `mod.rs`, `error.rs`)
- **Type names**: `PascalCase` (e.g., `Workspace`, `Project`)
- **Function names**: `snake_case` (e.g., `create_project`, `add_entity`)
- **Constant names**: `SCREAMING_SNAKE_CASE` (e.g., `MAX_RETRIES`)

### Documentation Conventions

- **Module documentation**: Explain purpose and key components
- **Type documentation**: Explain what the type represents
- **Function documentation**: Explain what the function does, parameters, return value, and errors
- **Example documentation**: Include usage examples for public APIs

### Testing Conventions

- **Unit tests**: Co-located with source code in `#[cfg(test)]` modules
- **Integration tests**: In `tests/` directory
- **Test naming**: `test_<function>_<scenario>` (e.g., `test_create_project_success`)

## Module Interaction Examples

### Example 1: Creating a Project

```
User Input (CLI)
    ↓
CLI Parser (cli::parser)
    ↓
CLI Router (cli::router)
    ↓
Command Handler (commands::project)
    ↓
Core Model (core::project)
    ↓
Infrastructure Service (infrastructure::metadata)
    ↓
Utilities (utils::fs)
    ↓
File System
```

### Example 2: Generating Code

```
User Input (CLI)
    ↓
CLI Parser (cli::parser)
    ↓
CLI Router (cli::router)
    ↓
Command Handler (commands::generate)
    ↓
Generation Engine (infrastructure::generation)
    ↓
Template Processing (infrastructure::generation)
    ↓
Governance Validation (infrastructure::governance)
    ↓
Output Writing (utils::fs)
    ↓
File System
```

### Example 3: Learning and Improvement

```
Learning System (infrastructure::learning)
    ↓
Analyze Projects (core::project)
    ↓
Extract Patterns (infrastructure::learning)
    ↓
Generate Proposals (infrastructure::learning)
    ↓
Present to User (cli::prompts)
    ↓
Apply Changes (infrastructure::generation)
    ↓
Update Metadata (infrastructure::metadata)
```

## Module Maintenance Guidelines

### Adding New Functionality

1. **Identify the appropriate module** based on responsibility
2. **Add to existing module** if it fits the module's purpose
3. **Create new submodule** if functionality is substantial and distinct
4. **Update module documentation** to reflect new functionality
5. **Ensure no circular dependencies** are introduced
6. **Add tests** for new functionality

### Deprecating Functionality

1. **Add `#[deprecated]` attribute** with migration guidance
2. **Move to deprecated module** if substantial
3. **Document migration path** in deprecation notice
4. **Update DEPRECATION.md** with timeline
5. **Announce deprecation** to users
6. **Support for 6 months** before removal

### Removing Deprecated Code

1. **Verify migration period has passed** (6 months minimum)
2. **Confirm all users have migrated** to alternatives
3. **Remove deprecated code** from deprecated module
4. **Update DEPRECATION.md** with removal date
5. **Document in release notes** that code was removed

## Related Documentation

- **ARCHITECTURE.md** - System architecture and design decisions
- **README.md** - Project overview and quick start
- **CONTRIBUTING.md** - Contribution guidelines
- **DEPRECATION.md** - Deprecation notices and migration guides

## Quick Reference

| Module | Purpose | Visibility | Dependencies |
|--------|---------|-----------|--------------|
| CLI | Command-line interface | Public | Commands, Core, Infrastructure, Utils |
| Commands | Command implementations | Internal | Core, Infrastructure, Utils |
| Core | Domain models | Public | Utils |
| Infrastructure | Service implementations | Internal | Core, Utils |
| Utils | Shared utilities | Public | None |
| Deprecated | Legacy code | Public | None |

---

**Document Version**: 1.0.0  
**Last Updated**: November 22, 2025  
**Status**: Active
