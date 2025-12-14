# Architecture Overview for workspace-tools

This document provides a high-level overview of the workspace-tools architecture, design decisions, and component organization.

## Table of Contents

1. [System Architecture](#system-architecture)
2. [Layered Architecture](#layered-architecture)
3. [Core Components](#core-components)
4. [Module Organization](#module-organization)
5. [Design Patterns](#design-patterns)
6. [Data Flow](#data-flow)
7. [Error Handling](#error-handling)
8. [Performance Considerations](#performance-considerations)

## System Architecture

workspace-tools follows a **layered architecture** pattern with clear separation of concerns:

```
┌─────────────────────────────────────────────────────────────┐
│                    Interface Layer (CLI)                     │
│  - Command parsing (clap)                                   │
│  - User interaction (dialoguer)                             │
│  - Output formatting (colored, indicatif)                   │
└─────────────────────────────────────────────────────────────┘
                            ↓
┌─────────────────────────────────────────────────────────────┐
│                  Application Layer                           │
│  - Command handlers                                         │
│  - Workflow orchestration                                   │
│  - Business logic coordination                              │
└─────────────────────────────────────────────────────────────┘
                            ↓
┌─────────────────────────────────────────────────────────────┐
│                    Domain Layer                              │
│  - Core domain models                                       │
│  - Business rules                                           │
│  - Domain services                                          │
└─────────────────────────────────────────────────────────────┘
                            ↓
┌─────────────────────────────────────────────────────────────┐
│                Infrastructure Layer                          │
│  - File system operations                                   │
│  - External service adapters                                │
│  - Repository implementations                               │
│  - Configuration management                                 │
└─────────────────────────────────────────────────────────────┘
```

## Layered Architecture

### Interface Layer

**Responsibility**: Handle user interaction and command-line interface

**Key Components**:
- `main.rs` - CLI entry point
- Command parsers (using `clap`)
- Output formatters
- User prompts and dialogs

**Dependencies**: Application layer only

**Key Libraries**:
- `clap` - Command-line argument parsing
- `colored` - Colored output
- `indicatif` - Progress bars
- `dialoguer` - Interactive prompts

### Application Layer

**Responsibility**: Orchestrate workflows and coordinate domain logic

**Key Components**:
- Command handlers
- Workflow managers
- Use case implementations
- Business logic coordination

**Dependencies**: Domain layer, Infrastructure layer

**Patterns**:
- Command pattern for CLI commands
- Handler pattern for command processing
- Orchestration pattern for workflows

### Domain Layer

**Responsibility**: Encapsulate core business logic and domain models

**Key Components**:
- Domain entities
- Value objects
- Domain services
- Business rules

**Dependencies**: None (no external dependencies)

**Characteristics**:
- Pure business logic
- No framework dependencies
- Testable in isolation
- Language-agnostic concepts

### Infrastructure Layer

**Responsibility**: Implement technical concerns and external integrations

**Key Components**:
- File system operations
- Configuration management
- External service adapters
- Repository implementations
- Caching mechanisms

**Dependencies**: Domain layer

**Key Libraries**:
- `walkdir` - Directory traversal
- `serde` - Serialization
- `tokio` - Async runtime
- `reqwest` - HTTP client

## Core Components

### 1. Scaffold Module

**Purpose**: Create new projects from boilerplate templates

**Components**:
- `ScaffoldCommand` - CLI command handler
- `ScaffoldService` - Business logic
- `TemplateRepository` - Template access
- `ProjectGenerator` - Project creation

**Flow**:
1. User selects technology and project name
2. Template is loaded from boilerplate directory
3. Placeholders are replaced with project-specific values
4. Project structure is created
5. Dependencies are installed (optional)
6. Initial tests are run (optional)

### 2. Generate Module

**Purpose**: Generate code from templates with placeholder replacement

**Components**:
- `GenerateCommand` - CLI command handler
- `GenerateService` - Business logic
- `TemplateEngine` - Template processing
- `PlaceholderResolver` - Placeholder substitution

**Supported Placeholders**:
- `{{Name}}` - PascalCase
- `{{name}}` - lowercase
- `{{NAME}}` - UPPERCASE
- `{{name-kebab}}` - kebab-case
- `{{name_snake}}` - snake_case
- `{{NamePascal}}` - PascalCase
- `{{nameCamel}}` - camelCase

### 3. Test Module

**Purpose**: Run tests across all projects and aggregate results

**Components**:
- `TestCommand` - CLI command handler
- `TestRunner` - Test execution
- `ProjectDiscovery` - Find projects
- `TechnologyDetector` - Detect test framework
- `ResultAggregator` - Combine results

**Supported Technologies**:
- Node.js (npm test)
- Rust (cargo test)
- Go (go test)
- Python (pytest/unittest)
- Java/Kotlin (gradle/maven)
- PHP (phpunit)
- Flutter (flutter test)

### 4. Lint Module

**Purpose**: Run linters across all projects

**Components**:
- `LintCommand` - CLI command handler
- `LinterRunner` - Linter execution
- `LinterDetector` - Detect linter
- `AutoFixer` - Auto-fix issues
- `ResultAggregator` - Combine results

**Supported Linters**:
- ESLint (Node.js)
- Clippy (Rust)
- golangci-lint (Go)
- pylint/flake8 (Python)
- ktlint (Kotlin)
- checkstyle (Java)
- php-cs-fixer (PHP)
- dart analyze (Flutter)

### 5. Validate Schemas Module

**Purpose**: Validate shared schemas and check for breaking changes

**Components**:
- `ValidateSchemasCommand` - CLI command handler
- `SchemaValidator` - Validation logic
- `SchemaParser` - Parse schema files
- `BreakingChangeDetector` - Detect breaking changes
- `SDKGenerator` - Generate SDK guidance

**Supported Formats**:
- JSON Schema
- OpenAPI/Swagger
- GraphQL
- Protocol Buffers

### 6. Dataset Builder Module

**Purpose**: Generate training datasets from workspace files

**Components**:
- `DatasetBuilderCommand` - CLI command handler
- `DatasetBuilder` - Dataset generation
- `FileScanner` - Scan workspace
- `FileClassifier` - Classify files
- `InstructionGenerator` - Generate instructions
- `DatasetWriter` - Write JSONL files

**Output Formats**:
- Combined mode: Single `training-data.jsonl`
- Split mode: `shared.jsonl`, `planner.jsonl`, `coder.jsonl`

### 7. Profile Module

**Purpose**: Profile execution paths and identify bottlenecks

**Components**:
- `ProfileCommand` - CLI command handler
- `Profiler` - Profiling logic
- `FlameGraphGenerator` - Generate flamegraphs
- `BaselineManager` - Manage baselines
- `ReportGenerator` - Generate reports

**Output**:
- Markdown summary report
- Interactive HTML report
- Flamegraph visualization
- Detailed metrics

## Module Organization

```
src/
├── main.rs                          # CLI entry point
├── lib.rs                           # Library root
├── domain/                          # Domain layer
│   ├── mod.rs
│   ├── models/                      # Domain models
│   ├── services/                    # Domain services
│   └── errors.rs                    # Domain errors
├── application/                     # Application layer
│   ├── mod.rs
│   ├── commands/                    # Command handlers
│   ├── services/                    # Application services
│   └── errors.rs                    # Application errors
├── infrastructure/                  # Infrastructure layer
│   ├── mod.rs
│   ├── file_system/                 # File operations
│   ├── repositories/                # Repository implementations
│   ├── adapters/                    # External adapters
│   ├── config/                      # Configuration
│   └── errors.rs                    # Infrastructure errors
└── interfaces/                      # Interface layer
    ├── mod.rs
    ├── cli/                         # CLI commands
    ├── formatters/                  # Output formatters
    └── errors.rs                    # Interface errors
```

## Design Patterns

### 1. Command Pattern

Used for CLI command handling:

```rust
pub trait Command {
    fn execute(&self) -> Result<()>;
}

pub struct ScaffoldCommand { ... }
impl Command for ScaffoldCommand { ... }
```

### 2. Repository Pattern

Used for data access:

```rust
pub trait Repository<T> {
    fn find(&self, id: &str) -> Result<T>;
    fn save(&self, item: &T) -> Result<()>;
}
```

### 3. Service Pattern

Used for business logic:

```rust
pub struct ScaffoldService {
    template_repo: Arc<dyn TemplateRepository>,
    project_generator: Arc<ProjectGenerator>,
}

impl ScaffoldService {
    pub fn scaffold(&self, config: &ScaffoldConfig) -> Result<()> { ... }
}
```

### 4. Factory Pattern

Used for creating complex objects:

```rust
pub struct CommandFactory;

impl CommandFactory {
    pub fn create_command(name: &str) -> Result<Box<dyn Command>> { ... }
}
```

### 5. Strategy Pattern

Used for different implementations:

```rust
pub trait TestRunner {
    fn run(&self, project: &Project) -> Result<TestResults>;
}

pub struct CargoTestRunner;
pub struct NpmTestRunner;
```

### 6. Adapter Pattern

Used for external integrations:

```rust
pub trait FileSystemAdapter {
    fn read_file(&self, path: &Path) -> Result<String>;
    fn write_file(&self, path: &Path, content: &str) -> Result<()>;
}
```

## Data Flow

### Scaffold Workflow

```
User Input
    ↓
ScaffoldCommand (Interface)
    ↓
ScaffoldService (Application)
    ↓
TemplateRepository (Infrastructure)
    ↓
ProjectGenerator (Infrastructure)
    ↓
FileSystem (Infrastructure)
    ↓
Project Created
```

### Test Workflow

```
User Input
    ↓
TestCommand (Interface)
    ↓
ProjectDiscovery (Infrastructure)
    ↓
TechnologyDetector (Infrastructure)
    ↓
TestRunner (Application)
    ↓
ResultAggregator (Application)
    ↓
Output Formatter (Interface)
    ↓
Test Results
```

### Generate Workflow

```
User Input
    ↓
GenerateCommand (Interface)
    ↓
TemplateEngine (Application)
    ↓
PlaceholderResolver (Application)
    ↓
FileSystem (Infrastructure)
    ↓
Code Generated
```

## Error Handling

### Error Hierarchy

```
Error (trait)
├── DomainError
│   ├── ValidationError
│   ├── NotFoundError
│   └── BusinessRuleError
├── ApplicationError
│   ├── CommandError
│   ├── ServiceError
│   └── WorkflowError
├── InfrastructureError
│   ├── FileSystemError
│   ├── ConfigurationError
│   └── ExternalServiceError
└── InterfaceError
    ├── CLIError
    ├── FormatError
    └── UserInputError
```

### Error Propagation

```rust
// Using Result type
pub fn scaffold(config: &ScaffoldConfig) -> Result<Project> {
    let template = self.load_template(&config.technology)?;
    let project = self.generate_project(&template, config)?;
    self.install_dependencies(&project)?;
    Ok(project)
}

// Using context for better error messages
pub fn load_template(&self, name: &str) -> Result<Template> {
    self.template_repo
        .find(name)
        .context(format!("Failed to load template: {}", name))
}
```

## Performance Considerations

### 1. Async/Await

Used for I/O-bound operations:

```rust
pub async fn run_tests_parallel(projects: Vec<Project>) -> Result<Vec<TestResults>> {
    let futures = projects.into_iter().map(|p| run_test(&p));
    futures::future::join_all(futures).await
}
```

### 2. Caching

Used for frequently accessed data:

```rust
pub struct CachedTemplateRepository {
    cache: Arc<Mutex<LruCache<String, Template>>>,
    inner: Arc<dyn TemplateRepository>,
}
```

### 3. Lazy Loading

Used for expensive operations:

```rust
pub struct LazyProjectDiscovery {
    projects: OnceCell<Vec<Project>>,
}

impl LazyProjectDiscovery {
    pub fn projects(&self) -> Result<&Vec<Project>> {
        self.projects.get_or_try_init(|| self.discover_projects())
    }
}
```

### 4. Streaming

Used for large file processing:

```rust
pub fn process_large_file(path: &Path) -> Result<()> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    for line in reader.lines() {
        process_line(&line?)?;
    }
    Ok(())
}
```

## Testing Strategy

### Unit Tests

- Test individual components in isolation
- Mock external dependencies
- Located in `src/` with `#[cfg(test)]` modules

### Integration Tests

- Test component interactions
- Use real file system and external services
- Located in `tests/` directory

### Property-Based Tests

- Test universal properties across many inputs
- Use `proptest` library
- Verify correctness properties

### Snapshot Tests

- Test CLI output and generated files
- Use `insta` library
- Capture and approve snapshots

## See Also

- [Module Documentation](./MODULES.md) - Detailed module documentation
- [Design Decisions](./ARCHITECTURE.md) - Design decision rationale
- [API Reference](./api-reference.md) - Public API documentation
- [Contributing Guidelines](../CONTRIBUTING.md) - How to contribute
