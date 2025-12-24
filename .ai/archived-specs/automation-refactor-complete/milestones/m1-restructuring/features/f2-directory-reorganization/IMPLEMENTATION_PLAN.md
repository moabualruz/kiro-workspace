# Implementation Plan: M1.F2 - Directory Reorganization

## Overview

This document provides a detailed step-by-step implementation plan for reorganizing the automation project directory structure according to Rust best practices and the requirements defined in F2-1, F2-2, and F2-3.

## Target Structure Summary

```
automation/
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── cli/                    # CLI interface
│   ├── commands/               # Command implementations
│   ├── core/                   # Core domain models
│   ├── infrastructure/         # Infrastructure layer (all services)
│   ├── utils/                  # Shared utilities
│   ├── build/                  # Build utilities
│   └── config/                 # Configuration management
├── tests/                      # Integration tests
├── benches/                    # Benchmarks
├── config/                     # Configuration files
├── resources/                  # Resource files
├── docs/                       # Documentation
├── logs/                       # Log files
├── Cargo.toml
├── rust-toolchain.toml
└── README.md
```

## Phase 1: Analysis and Preparation

### Step 1.1: Dependency Analysis
- Analyze module dependencies to identify circular dependencies
- Map out import relationships
- Identify modules that depend on each other
- Document findings in dependency graph

### Step 1.2: File Inventory
- List all files in `src/` directory
- Categorize by module
- Identify large files that should be split
- Identify configuration files in root
- Identify resource files

### Step 1.3: Test Coverage Assessment
- Verify all modules have corresponding tests
- Identify test files that need to be moved
- Ensure test organization aligns with new structure

### Step 1.4: Documentation Review
- Review existing module documentation
- Identify modules lacking documentation
- Plan documentation updates

## Phase 2: Directory Structure Creation

### Step 2.1: Create New Directories
```bash
mkdir -p automation/config
mkdir -p automation/resources
mkdir -p automation/benches
mkdir -p automation/src/infrastructure
```

### Step 2.2: Verify Directory Creation
- Confirm all directories exist
- Verify permissions are correct
- Check `.gitignore` includes appropriate patterns

## Phase 3: Module Reorganization

### Step 3.1: Reorganize Infrastructure Layer
Move all service modules into `src/infrastructure/`:

```
src/infrastructure/
├── boilerplate_management/
├── build/
├── document_management/
├── generation/
├── governance/
├── learning/
├── llm_integration/
├── metadata/
├── migration/
├── protocol/
├── standards/
├── storage/
├── telemetry/
├── testing/
├── workflow/
└── mcp/
```

**Actions:**
1. Create `src/infrastructure/mod.rs`
2. Move each module directory into `src/infrastructure/`
3. Update module declarations in `src/infrastructure/mod.rs`
4. Update imports in `src/lib.rs`

### Step 3.2: Update Module Declarations
- Update `src/lib.rs` to declare infrastructure module
- Update `src/infrastructure/mod.rs` to declare all submodules
- Verify all modules are properly exported

### Step 3.3: Update Import Paths
- Search for all imports from moved modules
- Update relative paths to absolute paths
- Verify no broken imports

### Step 3.4: Verify Compilation
```bash
cargo check
cargo build
```

## Phase 4: Configuration Files Organization

### Step 4.1: Move Configuration Files
Move secondary configuration files to `config/` directory:

```bash
# Move configuration files
mv automation/rust-toolchain.toml automation/config/
mv automation/clippy.toml automation/config/
mv automation/insta.yaml automation/config/
```

**Note**: Keep `Cargo.toml` in root as it's the primary manifest.

### Step 4.2: Update Configuration References
- Update `Cargo.toml` to reference moved config files if needed
- Update build scripts to reference new locations
- Verify all configuration is still accessible

### Step 4.3: Create Configuration Documentation
- Document configuration file locations
- Document how to update configuration
- Add comments to configuration files

## Phase 5: Resource Files Organization

### Step 5.1: Identify Resource Files
- Identify template files
- Identify schema files
- Identify example files
- Identify other resource files

### Step 5.2: Create Resource Directory Structure
```
resources/
├── templates/
├── schemas/
├── examples/
└── README.md
```

### Step 5.3: Move Resource Files
- Move identified resource files to `resources/` directory
- Update file references in code
- Verify all resources are accessible

## Phase 6: Log Files Cleanup

### Step 6.1: Move Log Files
```bash
# Move all log files to logs directory
mv automation/*.log automation/logs/
```

### Step 6.2: Update .gitignore
- Ensure `logs/` directory is in `.gitignore`
- Verify log files are not tracked by git

## Phase 7: Module Documentation

### Step 7.1: Add Module Documentation
Add documentation comments to each module:

```rust
//! # Module Name
//! 
//! Brief description of module purpose.
//! 
//! ## Responsibilities
//! - Responsibility 1
//! - Responsibility 2
//! 
//! ## Dependencies
//! - Dependency 1
//! - Dependency 2
```

### Step 7.2: Document Public API
- Document all public types and functions
- Add examples where appropriate
- Ensure documentation is clear and complete

### Step 7.3: Create Module README
- Create `ARCHITECTURE.md` documenting module structure
- Document layer responsibilities
- Document module dependencies

## Phase 8: Testing and Verification

### Step 8.1: Compilation Verification
```bash
cargo check
cargo build
cargo build --release
```

### Step 8.2: Test Execution
```bash
cargo test --all
cargo test --all --release
```

### Step 8.3: Linting and Formatting
```bash
cargo fmt --check
cargo clippy -- -D warnings
```

### Step 8.4: Documentation Build
```bash
cargo doc --no-deps
```

## Phase 9: Final Cleanup and Documentation

### Step 9.1: Verify Directory Structure
- Confirm all files are in correct locations
- Verify no files were accidentally deleted
- Check for any orphaned files

### Step 9.2: Update Project Documentation
- Update `README.md` with new structure
- Update `ARCHITECTURE.md` with new organization
- Add migration notes for developers

### Step 9.3: Create Migration Guide
- Document changes made
- Provide examples of updated imports
- Explain new module organization

## Detailed Task Breakdown

### Task 1: Dependency Analysis
**Estimated Time**: 2-3 hours
**Deliverables**: 
- Dependency graph
- List of circular dependencies (if any)
- Import relationship documentation

### Task 2: Create Directory Structure
**Estimated Time**: 30 minutes
**Deliverables**:
- New directories created
- `.gitignore` updated

### Task 3: Move Infrastructure Modules
**Estimated Time**: 4-6 hours
**Deliverables**:
- All modules moved to `src/infrastructure/`
- Module declarations updated
- Compilation verified

### Task 4: Update Import Paths
**Estimated Time**: 3-4 hours
**Deliverables**:
- All imports updated
- No broken imports
- Compilation successful

### Task 5: Move Configuration Files
**Estimated Time**: 1-2 hours
**Deliverables**:
- Configuration files moved
- References updated
- Configuration still accessible

### Task 6: Organize Resources
**Estimated Time**: 1-2 hours
**Deliverables**:
- Resource directory created
- Resource files organized
- File references updated

### Task 7: Cleanup Log Files
**Estimated Time**: 30 minutes
**Deliverables**:
- Log files moved
- `.gitignore` updated

### Task 8: Add Documentation
**Estimated Time**: 2-3 hours
**Deliverables**:
- Module documentation added
- Public API documented
- Architecture documentation created

### Task 9: Testing and Verification
**Estimated Time**: 2-3 hours
**Deliverables**:
- All tests passing
- No compilation warnings
- Documentation builds successfully

### Task 10: Final Documentation
**Estimated Time**: 1-2 hours
**Deliverables**:
- Project documentation updated
- Migration guide created
- README updated

## Risk Mitigation Strategies

### Risk: Breaking Imports
**Mitigation**:
- Use IDE refactoring tools to update imports
- Verify compilation after each major change
- Use `cargo check` frequently

### Risk: Circular Dependencies
**Mitigation**:
- Analyze dependencies before moving
- Introduce abstraction layers if needed
- Use traits for decoupling

### Risk: Lost Functionality
**Mitigation**:
- Run full test suite after each phase
- Maintain backup of original structure
- Use version control to track changes

### Risk: Build Failures
**Mitigation**:
- Build frequently during reorganization
- Fix issues immediately
- Use CI/CD to catch problems early

## Success Criteria

1. ✓ All modules organized into layered structure
2. ✓ Configuration files in `config/` directory
3. ✓ Resource files in `resources/` directory
4. ✓ Log files in `logs/` directory
5. ✓ `cargo build` succeeds without warnings
6. ✓ `cargo test --all` passes
7. ✓ No circular dependencies
8. ✓ All modules documented
9. ✓ No functionality lost
10. ✓ Project structure follows Rust best practices

## Timeline

- **Phase 1**: 1 day (analysis and preparation)
- **Phase 2**: 0.5 days (directory creation)
- **Phase 3**: 2 days (module reorganization)
- **Phase 4**: 0.5 days (configuration files)
- **Phase 5**: 0.5 days (resource files)
- **Phase 6**: 0.5 days (log files cleanup)
- **Phase 7**: 1 day (documentation)
- **Phase 8**: 1 day (testing and verification)
- **Phase 9**: 0.5 days (final cleanup)

**Total Estimated Time**: 7-8 days

## Next Steps

1. Review and approve this implementation plan
2. Begin Phase 1: Analysis and Preparation
3. Execute phases sequentially
4. Verify success criteria at each phase
5. Document any deviations from plan
6. Update this plan based on findings

---

**Plan Created**: November 22, 2025
**Status**: Ready for execution
