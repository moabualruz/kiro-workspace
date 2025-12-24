# Research Findings: M1.F2 - Directory Reorganization

## Executive Summary

This document presents research findings for reorganizing the automation project directory structure to follow Rust best practices. The analysis covers current state assessment, best practice review, and a detailed reorganization plan.

## Design Sections Reviewed

### From design.md:
- **Target Directory Structure**: Defines the desired layered architecture with clear separation of concerns
- **Module Organization**: Emphasizes logical module hierarchy reflecting domain structure
- **File Organization**: Requires consistent naming conventions and appropriate file sizes
- **Components**: Identifies four key components (Module Organizer, File Manager, Configuration Manager, Documentation Manager)

## Requirements Reviewed

### From requirements.md:

**Requirement F2-1: Module Organization**
- Modules SHALL follow Rust conventions
- Module hierarchy SHALL reflect domain structure
- Public/private boundaries SHALL be clear
- Module purposes SHALL be explained

**Requirement F2-2: Source File Organization**
- Source files SHALL be in appropriate directories
- File naming conventions SHALL be consistent
- Large files SHALL be split appropriately
- Circular dependencies SHALL be eliminated

**Requirement F2-3: Configuration and Resources**
- Configuration files SHALL be in `config/` directory
- Resources SHALL be in `resources/` directory
- Build artifacts SHALL be in `target/` directory
- Documentation SHALL be in `docs/` directory

## Current State Analysis

### Project Structure Overview

The automation project is a complex Rust CLI tool with 20+ major modules:

```
automation/
├── src/
│   ├── boilerplate_management/     (18 files)
│   ├── build/                      (6 files + snapshots)
│   ├── cli/                        (17 files + interactive/)
│   ├── commands/                   (21 files + dataset_builder/)
│   ├── core/                       (10 files)
│   ├── document_management/        (40+ files)
│   ├── generation/                 (50+ files)
│   ├── governance/                 (50+ files)
│   ├── learning/                   (16 files + submodules)
│   ├── llm_integration/            (11 files + submodules)
│   ├── mcp/                        (5 files)
│   ├── metadata/                   (30+ files)
│   ├── migration/                  (7 files)
│   ├── protocol/                   (20+ files)
│   ├── standards/                  (50+ files + exception_management/)
│   ├── storage/                    (6 files)
│   ├── telemetry/                  (7 files)
│   ├── testing/                    (9 files)
│   ├── utils/                      (5 files)
│   ├── workflow/                   (50+ files)
│   ├── lib.rs
│   └── main.rs
├── tests/                          (100+ test files)
├── docs/                           (50+ documentation files)
├── target/                         (build artifacts)
├── Cargo.toml
└── [100+ log files in root]
```

### Current Issues

1. **Log Files in Root**: 100+ log files cluttering the project root
2. **Configuration Files**: Scattered across root (Cargo.toml, rust-toolchain.toml, clippy.toml, insta.yaml)
3. **Documentation**: Exists in `docs/` but could be better organized
4. **Module Organization**: Already follows layered architecture but could be refined
5. **Resource Files**: No dedicated `resources/` directory
6. **Build Artifacts**: `target/` directory exists but not explicitly organized

### Strengths of Current Structure

1. **Clear Module Separation**: 20+ modules with distinct responsibilities
2. **Layered Architecture**: Follows domain-driven design principles
3. **Test Organization**: Tests in separate `tests/` directory with subdirectories
4. **Documentation**: Comprehensive docs in `docs/` directory
5. **Submodule Organization**: Complex modules like `standards/`, `learning/`, `generation/` have submodules

## Best Practices Research

### Rust Conventions (from architecture-patterns/rust/modular-composition.md)

**Key Principles:**
1. Organize by feature/domain, not by layer
2. Keep layers thin with focused responsibility
3. Enforce boundaries using visibility rules
4. Use traits for abstraction at layer boundaries
5. Minimize coupling between modules
6. Document module responsibilities
7. Use workspaces for large projects
8. Test each layer independently

**Recommended Structure:**
```
src/
├── domain/           # Core business logic
├── application/      # Use cases and orchestration
├── infrastructure/   # External services and persistence
├── interface/        # API endpoints and CLI
└── utils/           # Shared utilities
```

### Rust/Axum Best Practices (from best-practices/project-structures/rust-axum.md)

**Directory Organization:**
```
project-root/
├── src/
│   ├── config/       # Configuration management
│   ├── models/       # Domain models and DTOs
│   ├── handlers/     # HTTP handlers
│   ├── services/     # Business logic
│   ├── repositories/ # Data access
│   ├── middleware/   # Request/response middleware
│   ├── utils/        # Utilities
│   ├── db/          # Database utilities
│   ├── main.rs
│   └── lib.rs
├── tests/
│   ├── integration/  # Integration tests
│   ├── unit/        # Unit tests
│   └── fixtures/    # Test data
├── migrations/      # Database migrations
├── Cargo.toml
└── .env.example
```

**Key Recommendations:**
- Separate concerns into distinct modules
- Co-locate tests with source code or in `tests/` directory
- Use consistent naming conventions (snake_case for files/modules, PascalCase for types)
- Organize by feature/resource, not by layer
- Keep modules focused and cohesive

## Target Directory Structure

Based on requirements and best practices, the target structure should be:

```
automation/
├── src/
│   ├── lib.rs                      # Library root
│   ├── main.rs                     # Binary root
│   ├── cli/                        # CLI interface layer
│   ├── commands/                   # Command implementations
│   ├── core/                       # Core domain models
│   ├── domain/                     # Domain layer (entities, value objects)
│   ├── application/                # Application layer (use cases)
│   ├── infrastructure/             # Infrastructure layer
│   │   ├── boilerplate_management/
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
│   ├── utils/                      # Shared utilities
│   ├── build/                      # Build utilities
│   └── config/                     # Configuration
├── tests/                          # Integration tests
│   ├── integration/
│   ├── fixtures/
│   └── common/
├── benches/                        # Benchmarks
├── config/                         # Configuration files
│   ├── Cargo.toml                 # (moved from root)
│   ├── rust-toolchain.toml        # (moved from root)
│   ├── clippy.toml                # (moved from root)
│   └── insta.yaml                 # (moved from root)
├── resources/                      # Resource files
│   ├── templates/
│   ├── schemas/
│   └── examples/
├── docs/                           # Documentation (already exists)
├── logs/                           # Log files (already exists)
├── Cargo.toml                      # Root manifest
├── rust-toolchain.toml             # Rust toolchain
├── .env.example                    # Environment template
└── README.md
```

## Module Organization Plan

### Current Modules → Reorganized Structure

**Interface Layer (CLI & Commands):**
- `cli/` → Remains as CLI interface
- `commands/` → Remains as command implementations
- `mcp/` → MCP server interface

**Domain Layer:**
- `core/` → Core domain models and entities
- New `domain/` → Domain-specific models (if needed)

**Application Layer:**
- New `application/` → Use cases and orchestration
- `workflow/` → Workflow orchestration

**Infrastructure Layer:**
- `boilerplate_management/` → Boilerplate management
- `build/` → Build utilities
- `document_management/` → Document management
- `generation/` → Code generation
- `governance/` → Governance and compliance
- `learning/` → Learning system
- `llm_integration/` → LLM integration
- `metadata/` → Metadata management
- `migration/` → Migration utilities
- `protocol/` → Protocol handling
- `standards/` → Standards enforcement
- `storage/` → Storage layer
- `telemetry/` → Telemetry and monitoring
- `testing/` → Testing utilities

**Utilities:**
- `utils/` → Shared utilities
- `config/` → Configuration management

## Configuration Files Organization

### Files to Move to `config/` Directory

1. `Cargo.toml` → `config/Cargo.toml` (or keep in root, move only secondary configs)
2. `rust-toolchain.toml` → `config/rust-toolchain.toml`
3. `clippy.toml` → `config/clippy.toml`
4. `insta.yaml` → `config/insta.yaml`
5. `.env.example` → `config/.env.example`

**Note**: `Cargo.toml` should remain in root as it's the primary manifest. Secondary configs can be moved to `config/`.

## Resource Files Organization

### Files to Move to `resources/` Directory

1. Templates (if any exist outside `docs/`)
2. Schema files
3. Example files
4. Configuration templates

## Log Files Organization

### Current State
- 100+ log files in root directory
- Should be moved to `logs/` directory (already exists)

### Action
- Move all `.log` files to `logs/` directory
- Update `.gitignore` to exclude `logs/` directory

## Implementation Approach

### Phase 1: Preparation
1. Create new directory structure
2. Identify all files that need to be moved
3. Update import paths and module declarations
4. Verify no circular dependencies

### Phase 2: Module Reorganization
1. Reorganize `src/` modules into layered structure
2. Update `lib.rs` and `main.rs` module declarations
3. Update all import statements
4. Verify compilation

### Phase 3: Configuration & Resources
1. Create `config/` directory
2. Move configuration files
3. Create `resources/` directory
4. Move resource files
5. Update file references in code

### Phase 4: Cleanup
1. Move log files to `logs/` directory
2. Update `.gitignore`
3. Verify directory structure
4. Run tests and build

## Key Considerations

### Circular Dependencies
- Current structure appears to avoid circular dependencies
- Need to verify during reorganization
- May need to introduce abstraction layers if found

### Module Visibility
- Enforce public/private boundaries
- Document module purposes
- Use `pub use` for re-exports where appropriate

### Import Paths
- Update all relative imports
- Ensure consistency across codebase
- Consider using absolute paths for clarity

### Testing
- Maintain test organization
- Ensure tests can still access modules
- Verify integration tests work with new structure

## Risks and Mitigation

### Risk 1: Breaking Imports
**Mitigation**: Systematically update all import statements, verify compilation at each step

### Risk 2: Circular Dependencies
**Mitigation**: Analyze module dependencies before reorganization, introduce abstraction layers if needed

### Risk 3: Build Failures
**Mitigation**: Run `cargo build` and `cargo test` frequently during reorganization

### Risk 4: Lost Functionality
**Mitigation**: Maintain comprehensive test suite, verify all tests pass after reorganization

## Recommendations

1. **Adopt Layered Architecture**: Organize modules into clear layers (CLI, Application, Infrastructure, Domain)
2. **Centralize Configuration**: Move all configuration files to `config/` directory
3. **Organize Resources**: Create `resources/` directory for templates, schemas, examples
4. **Clean Up Root**: Move log files to `logs/` directory
5. **Document Modules**: Add module-level documentation comments
6. **Enforce Boundaries**: Use visibility rules to prevent layer violations
7. **Maintain Tests**: Keep comprehensive test coverage during reorganization

## Conclusion

The automation project has a solid foundation with clear module separation. The proposed reorganization will:

1. **Improve Maintainability**: Clear layered structure makes code easier to navigate
2. **Enforce Boundaries**: Explicit layer separation prevents inappropriate dependencies
3. **Follow Best Practices**: Aligns with Rust conventions and industry standards
4. **Enhance Scalability**: Layered structure supports future growth
5. **Reduce Clutter**: Organized configuration and resources improve project clarity

The reorganization is feasible and low-risk if executed systematically with frequent verification steps.

## Sources

1. **architecture-patterns/rust/modular-composition.md** - Rust modular composition patterns
2. **best-practices/project-structures/rust-axum.md** - Rust/Axum project structure best practices
3. **Current project analysis** - Direct examination of automation project structure
4. **Rust API Guidelines** - https://rust-lang.github.io/api-guidelines/
5. **Cargo Book** - https://doc.rust-lang.org/cargo/

---

**Research Completed**: November 22, 2025
**Status**: Ready for implementation planning
