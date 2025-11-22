# Research Findings: Task 1.0 - Rust Project Layout Standards

## Overview

This document summarizes research findings on Rust project layout standards and best practices for organizing large CLI projects. These findings inform the restructuring plan for Milestone 1.

## Design Sections Reviewed

- **Architecture**: Large project workspace structure with multiple crates
- **Components**: Module organization, separation of concerns, clear boundaries
- **Testing**: Test organization patterns, directory structure, naming conventions

## Requirements Reviewed

- **M1-1**: Project restructuring and filesystem organization
- **M1-2**: Test code extraction and organization
- **M1-3**: Import path updates and module declarations

## Best Practices Researched

### 1. CLI Project Layout Standards

**Key Findings**:

- CLI projects benefit from clear separation between:
  - **CLI Layer**: Argument parsing, command dispatch, output formatting
  - **Domain Layer**: Business logic, models, services
  - **Infrastructure Layer**: Configuration, logging, external integrations
  - **Utils Layer**: Shared utilities, error handling

- **Recommended Structure**:
  ```
  src/
  ├── main.rs                 # Entry point
  ├── cli/                    # CLI-specific code
  │   ├── mod.rs
  │   ├── args.rs            # Argument parsing
  │   └── commands/          # Command implementations
  ├── config/                # Configuration management
  ├── output/                # Output formatting
  ├── domain/                # Business logic
  ├── infrastructure/        # External integrations
  └── utils/                 # Shared utilities
  ```

- **Benefits**:
  - Clear module boundaries
  - Easy to test each layer independently
  - Scalable as project grows
  - Follows Rust conventions

### 2. Large Project Workspace Structure

**Key Findings**:

- For projects with 10,000+ lines of code, consider workspace structure:
  - Separates concerns into distinct crates
  - Enables independent testing and versioning
  - Supports team collaboration
  - Clear dependency direction

- **Current Project Characteristics**:
  - 398 files (large project)
  - Multiple modules (cli, commands, core, infrastructure, utils)
  - Embedded tests throughout
  - Candidate for workspace restructuring

- **Workspace Benefits**:
  - Each crate has single responsibility
  - Dependency direction: CLI → Core, API → Core, Core → Nothing
  - Shared utilities in separate crate
  - Easier to maintain and scale

### 3. Test Organization Standards

**Key Findings**:

- **Three levels of tests**:
  1. **Unit Tests**: Co-located with source code using `#[cfg(test)]` modules
  2. **Integration Tests**: In `tests/` directory, testing multiple components
  3. **E2E Tests**: Full system workflows

- **Directory Structure**:
  ```
  src/
  ├── module.rs
  └── #[cfg(test)] mod tests { }    # Unit tests
  
  tests/
  ├── common/
  │   └── mod.rs                    # Shared test utilities
  ├── integration_test.rs           # Integration tests
  └── fixtures/                     # Test data
  ```

- **Naming Conventions**:
  - Test files: `*_test.rs` or `*_tests.rs`
  - Test functions: `test_<function>_<scenario>`
  - Test modules: Organized by functionality

- **Best Practices**:
  - Keep tests close to code (unit tests)
  - Organize by functionality
  - Use meaningful names
  - Keep tests independent
  - Share common utilities

### 4. Test Extraction Strategy

**Key Findings**:

- **Embedded Test Code**:
  - Currently distributed across 398 files
  - Uses `#[cfg(test)]` modules
  - Increases binary size
  - Can be extracted to dedicated test files

- **Extraction Benefits**:
  - Reduces production binary size (5-10% reduction expected)
  - Cleaner source code
  - Easier to maintain tests
  - Better test organization

- **Extraction Process**:
  1. Identify all `#[cfg(test)]` modules
  2. Extract to corresponding `tests/` files
  3. Update imports and module declarations
  4. Verify tests still pass
  5. Measure binary size reduction

- **Mapping Strategy**:
  - `src/cli/mod.rs` tests → `tests/cli/mod_test.rs`
  - `src/commands/create.rs` tests → `tests/commands/create_test.rs`
  - `src/core/mod.rs` tests → `tests/core/mod_test.rs`
  - etc.

### 5. Configuration and Build Files Organization

**Key Findings**:

- **Configuration Files** should be organized in `config/` directory:
  - `config/clippy.toml` - Clippy linting rules
  - `config/rust-toolchain.toml` - Rust version specification
  - `config/insta.yaml` - Snapshot testing configuration

- **Build Scripts** should be organized in `scripts/` directory:
  - `scripts/build/` - Build automation
  - `scripts/legacy/` - Legacy scripts

- **Obsolete Code** should be moved to `legacy/` directory:
  - `legacy/DEPRECATION.md` - Documentation of deprecated code
  - Preserves history while keeping source clean

### 6. Module Declaration and Import Patterns

**Key Findings**:

- **Module Hierarchy**:
  - Parent modules declare children with `mod child_name;`
  - Public items use `pub use` for re-exports
  - Clear visibility boundaries

- **Import Paths**:
  - Absolute paths: `use crate::module::item;`
  - Relative paths: `use super::sibling;`
  - Re-exports: `pub use child::Item;`

- **Best Practices**:
  - Use absolute paths for clarity
  - Minimize re-exports to essential items
  - Document public API clearly
  - Keep module hierarchy shallow (3-4 levels max)

## Current Project Analysis

### Strengths

1. **Clear Module Organization**: Already has cli, commands, core, infrastructure, utils
2. **Embedded Tests**: Tests are co-located with code (good for unit tests)
3. **Modular Design**: Separation of concerns is evident

### Opportunities for Improvement

1. **Test Extraction**: Embedded tests increase binary size
2. **Configuration Organization**: Config files scattered
3. **Build Scripts**: Build automation not centralized
4. **Deprecated Code**: Legacy code mixed with active code
5. **Binary Entry Points**: Multiple binaries not clearly organized

## Recommended Restructuring Approach

### Phase 1: Directory Structure
1. Create `config/` directory for configuration files
2. Create `scripts/` directory for build automation
3. Create `legacy/` directory for deprecated code
4. Create `tests/` directory structure mirroring `src/`

### Phase 2: Test Extraction
1. Scan all 398 files for `#[cfg(test)]` modules
2. Extract tests to `tests/` directory
3. Update imports in test files
4. Verify all tests pass

### Phase 3: File Relocation
1. Move configuration files to `config/`
2. Move build scripts to `scripts/`
3. Move deprecated code to `legacy/`
4. Update Cargo.toml references

### Phase 4: Import Path Updates
1. Update all `use` statements
2. Update module declarations
3. Update Cargo.toml configuration
4. Run `cargo check` to verify

## Expected Outcomes

- **Binary Size Reduction**: 5-10% reduction from test extraction
- **Code Organization**: Cleaner separation of concerns
- **Maintainability**: Easier to find and modify code
- **Scalability**: Better foundation for future growth
- **Test Organization**: Clear test structure for new tests

## Key Metrics to Track

1. **Binary Size**: Baseline vs. final
2. **Test Code Lines**: Total lines extracted
3. **File Count**: Before and after restructuring
4. **Build Time**: Impact on compilation
5. **Test Execution Time**: Impact on test runs

## References

- **CLI Project Layout**: `best-practices/project-structures/rust/cli-project-layout.md`
- **Large Project Layout**: `best-practices/project-structures/rust/large-project-layout.md`
- **Test Organization**: `best-practices/testing/rust/test-organization.md`
- **Rust Code Quality**: `.kiro/steering/rust-code-quality.md`
- **Testing Strategies**: `.kiro/steering/testing-strategies.md`

## Next Steps

1. Document current directory structure (Task 1.1)
2. Identify files for relocation (Task 1.2)
3. Analyze test code distribution (Task 1.3)
4. Create property test for directory structure compliance (Task 1.4)
