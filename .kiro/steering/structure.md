# Project Structure

## Root Level Organization
```
├── projects/             # Independent project implementations
│   ├── ricecoder/       # Main ricecoder CLI and core functionality
│   └── ricecoder.wiki/  # Project documentation and wiki
├── shared/              # Opt-in shared resources (explicit only)
├── .kiro/               # Workspace configuration and specifications
│   ├── specs/           # Feature specifications by project
│   ├── steering/        # Governance and development guidance
│   └── logs/            # Operational logs and audit trails
├── best-practices/      # Comprehensive implementation guides
├── knowledge-base/      # Technical documentation and patterns
├── style-guides/        # Language-specific conventions
├── templates/           # Code generation templates
├── boilerplates/        # Project scaffolding templates
└── scripts/             # Workspace automation and tooling
```

## Project Structure (`projects/<project-name>/`)
- **src/**: Source code organized by functional domains
  - **core/**: Core functionality and shared utilities
  - **interfaces/**: External interfaces (CLI, API, UI)
  - **config/**: Configuration management and validation
  - **storage/**: Data persistence and caching layers
- **tests/**: Integration tests and test utilities
- **docs/**: Project-specific documentation
- **examples/**: Usage examples and demonstrations
- **Project Configuration**: Language-specific project files (package.json, Cargo.toml, pyproject.toml, etc.)

## Specification Structure (`.kiro/specs/`)
Each feature has its own specification directory:
```
.kiro/specs/<feature-name>/
├── context/
│   └── discovery-and-hierarchy.md    # Problem space and research
├── requirements.md                   # User stories and acceptance criteria
├── design.md                        # Architecture and implementation design
├── tasks.md                         # Implementation task breakdown
└── README.md                        # Specification overview and navigation
```

## Steering Structure (`.kiro/steering/`)
Three-tier steering organization:
```
.kiro/steering/
├── product.md                       # Product vision and user experience
├── structure.md                     # This file - workspace organization
├── tech.md                         # Technology standards and tooling
├── detailed-steering/              # Comprehensive implementation guidance (sibling directory)
│   ├── workspace-governance.md      # Project isolation and spec-driven execution
│   ├── architecture-standards.md    # System design and module organization
│   ├── quality-standards.md         # Code quality and testing standards
│   ├── configuration-driven-architecture.md  # Extensible system patterns
│   ├── agent-architecture.md        # Agent design patterns for ricecoder
│   ├── language-steering.md         # Language-specific conventions
│   ├── security-compliance.md       # Security practices and compliance
│   ├── operations.md               # Command execution and maintenance
│   ├── observability.md            # Logging, metrics, and tracing
│   └── [additional detailed guides]
```

## Key Architectural Patterns

### Project Isolation
Each project in `/projects/` is completely independent:
- **Independent Codebase**: No shared dependencies between projects
- **Separate Specifications**: Each project has its own `.kiro/specs/<project>/` directory
- **Isolated Standards**: Project-specific architecture decisions and patterns
- **Explicit Sharing**: Shared resources only in `/shared/` when explicitly requested

### Specification-Driven Development
Development follows structured specification phases:
- **Discovery**: Problem space analysis and feature hierarchy
- **Requirements**: User stories, acceptance criteria, and constraints
- **Design**: Architecture, data models, and implementation approach
- **Tasks**: Hierarchical breakdown with dependencies and exit criteria
- **Execution**: Implementation guided by specifications

### Configuration-Driven Architecture
Extensible systems support unlimited customization:
- **Domain-Agnostic Core**: Generic functionality independent of specific domains
- **Pluggable Providers**: Interface-based providers for domain-specific behavior
- **Configuration Files**: YAML/JSON definitions for languages, rules, and providers
- **Runtime Customization**: Hot-reload support without application restart

### Modular Architecture
Specialized components handle different aspects of development:
- **Interface Components**: User interaction and external interfaces
- **Analysis Components**: Code analysis, review, and insight generation
- **Transformation Components**: Code generation, refactoring, and formatting
- **Workflow Orchestration**: Component composition for complex development tasks

## File Naming Conventions
- **kebab-case**: For directories, configuration files, and documentation
- **Language-Specific**: Follow language conventions for source files (see detailed-steering for specifics)
- **Configuration Files**: Use standard formats (YAML, JSON, TOML) with descriptive names
- **Documentation**: Use markdown with clear, descriptive filenames

## Documentation Organization
- **README.md**: Project overview and quick start guide
- **docs/**: Detailed project documentation
- **best-practices/**: Implementation guides and patterns
- **knowledge-base/**: Technical reference and architecture documentation
- **style-guides/**: Language-specific conventions and standards

## Dependency Management
- **Language-Specific Files**: Use standard dependency files for each language (package.json, Cargo.toml, requirements.txt, etc.)
- **Explicit Dependencies**: All dependencies documented with rationale
- **Security Scanning**: Regular dependency vulnerability assessment across all languages
- **License Compliance**: All dependencies compatible with project license
- **Version Pinning**: Pin versions for reproducible builds

## Conditional Loading

**When to Load Additional Guidance:**
- **New Projects**: Load workspace governance and templates when creating new projects
- **Architecture Decisions**: Load architecture standards and patterns when designing systems
- **Specification Work**: Load specification process guidance when working with specs
- **Project Organization**: Load project structure examples when organizing code

## See Also

### Core Steering
- **[Product Overview](./product.md)** - Product vision and development philosophy
- **[Technology Standards](./tech.md)** - Technical implementation guidelines

### Detailed Steering (Load Conditionally)
- **[Workspace Governance](../detailed-steering/workspace-governance.md)** - Project isolation and governance patterns
- **[Architecture Standards](../detailed-steering/architecture-standards.md)** - System design and module organization
- **[Specification Process](../detailed-steering/specification-process.md)** - Spec-driven development methodology
- **[Configuration-Driven Architecture](../detailed-steering/configuration-driven-architecture.md)** - Extensible system patterns
- **[Templates and Boilerplates](../detailed-steering/templates-boilerplates.md)** - Project scaffolding guidance

---

*This document defines the workspace organization and structural patterns. For detailed implementation guidance, see the linked steering documents.*