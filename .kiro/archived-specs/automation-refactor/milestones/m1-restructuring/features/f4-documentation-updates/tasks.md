# Tasks: M1.F4 - Documentation Updates

## Overview

Feature F4 tasks for updating documentation to reflect the new project structure after test extraction and directory reorganization. This includes module documentation, architecture documentation, README, getting started guides, and code examples.

## Exit Criteria

- [ ] Module documentation updated with new paths and structure
- [ ] Architecture documentation reflects new module organization
- [ ] README updated with current project overview
- [ ] Getting started guide created and accurate
- [ ] All code examples use new module paths
- [ ] Documentation builds successfully with `cargo doc`
- [ ] All doc tests pass with `cargo test --doc`

## Tasks

- [x] 1. Research and Plan Documentation Updates
  - [x] Review the new module structure (cli, commands, core, infrastructure, utils, deprecated)
  - [x] Review existing documentation in docs/ directory and ARCHITECTURE.md
  - [x] Identify documentation gaps and outdated content
  - [x] Map current module organization to documentation needs
  - [x] Create a documentation update plan
  - _Requirements: F4-1, F4-2, F4-3_

- [x] 2. Update Module Documentation

  - [x] 2.1 Update lib.rs module documentation

    - Enhance existing module-level documentation with comprehensive descriptions
    - Document the module hierarchy (cli, commands, core, infrastructure, utils, deprecated)
    - Document public API and re-exports with examples
    - Add examples using new module paths
    - Ensure no doc test warnings
    - _Requirements: F4-1_
  
  - [x] 2.2 Update CLI module documentation (src/cli/mod.rs)

    - Document CLI framework structure and responsibilities
    - Document command routing and dispatch mechanism
    - Add examples for CLI usage patterns
    - Document error handling in CLI layer
    - Document parser, router, and command registry
    - _Requirements: F4-1_
  
  - [x] 2.3 Update Commands module documentation (src/commands/mod.rs)

    - Document command organization and structure
    - Document each command category (project, entity, generate, scaffold, test, lint, etc.)
    - Add examples for common command patterns
    - Document command implementation patterns and traits
    - Document dataset_builder submodule
    - _Requirements: F4-1_
  
  - [x] 2.4 Update Core module documentation (src/core/mod.rs)

    - Document core abstractions (Workspace, Project, Entity)
    - Document identity and namespace management
    - Add examples for core types and traits
    - Document versioning and initialization
    - Document error types and handling
    - _Requirements: F4-1_
  
  - [x] 2.5 Update Infrastructure module documentation (src/infrastructure/mod.rs)

    - Document infrastructure layer organization and purpose
    - Document each submodule (generation, metadata, governance, workflow, standards, testing, build, etc.)
    - Add examples for infrastructure usage patterns
    - Document service interfaces and contracts
    - Document how infrastructure components interact
    - _Requirements: F4-1_
  
  - [x] 2.6 Update Utils module documentation (src/utils/mod.rs)

    - Document utility functions and organization
    - Add examples with new module paths
    - Document common utility patterns (fs, exec, colors, project)
    - Document when to use each utility
    - _Requirements: F4-1_
  
  - [x] 2.7 Update Deprecated module documentation (src/deprecated/mod.rs)

    - Document deprecated code and rationale for deprecation
    - Document migration paths for deprecated items
    - Add examples showing how to migrate from deprecated code
    - Document timeline for removal
    - _Requirements: F4-1_

- [x] 3. Update Architecture Documentation

  - [x] 3.1 Update ARCHITECTURE.md with new structure

    - Verify section 5 (Building Blocks) matches current module organization
    - Update component descriptions to match current implementation
    - Verify module dependency diagram reflects actual structure
    - Document module responsibilities and interfaces
    - Verify all sections reference correct module paths
    - _Requirements: F4-2_
  
  - [x] 3.2 Create MODULES.md documentation

    - Document each module's purpose and responsibilities
    - Create module dependency diagram showing relationships
    - Document module boundaries and public interfaces
    - Add examples for module usage and integration
    - Document module organization conventions
    - _Requirements: F4-2_
  
  - [x] 3.3 Verify design rationale documentation

    - Verify documentation explains why modules are organized this way
    - Verify module responsibilities and relationships are documented
    - Verify design decisions for module structure are documented
    - Verify links to relevant design decisions in ARCHITECTURE.md
    - _Requirements: F4-2_

- [x] 4. Update README and Getting Started

  - [x] 4.1 Update README.md

    - Verify project overview is current and accurate
    - Verify installation instructions are correct
    - Verify quick start section reflects new module structure
    - Add links to GETTING_STARTED.md and MODULES.md
    - Verify all code examples use correct module paths
    - _Requirements: F4-3_
  
  - [x] 4.2 Create GETTING_STARTED.md

    - Add step-by-step setup instructions for new developers
    - Document project structure overview with new modules
    - Add examples of common development tasks
    - Document how to navigate the codebase
    - Add troubleshooting section for common issues
    - Include verification steps to confirm setup
    - _Requirements: F4-3_
  
  - [x] 4.3 Update CONTRIBUTING.md

    - Update contribution guidelines for new structure
    - Document new module structure for contributors
    - Add examples for adding new features to appropriate modules
    - Document module organization conventions
    - Verify all code examples use correct paths
    - _Requirements: F4-3_

-

- [x] 5. Update Code Examples

  - [x] 5.1 Update examples in docs/examples/

    - Review all example code for outdated module paths
    - Update examples to use new module structure
    - Verify examples compile and run correctly
    - Add new examples for new modules if needed
    - Ensure examples follow current best practices
    - _Requirements: F4-1, F4-3_
  
  - [x] 5.2 Update inline code examples in documentation

    - Review all documentation comments for code examples
    - Update examples to use correct module paths
    - Verify examples use current API
    - Test examples compile with `cargo test --doc`
    - Ensure no doc test warnings
    - _Requirements: F4-1_

-

- [x] 6. Verify and Validate Documentation

  - [x] 6.1 Run cargo doc and verify output

    - Generate documentation with `cargo doc --no-deps`
    - Verify all modules are documented
    - Check for broken links and missing documentation
    - Verify no documentation warnings or errors
    - Verify generated HTML is correct and complete
    - _Requirements: F4-1, F4-2_
  
  - [ ] 6.2 Verify documentation accuracy
    - Run `cargo test --doc` to verify all examples compile and work correctly
    - Verify module paths are correct throughout documentation
    - Verify descriptions match current implementation
    - Verify all public APIs are documented with examples
    - Verify no outdated references remain
    - Fix any failing doc tests or broken examples
    - _Requirements: F4-1, F4-2, F4-3_

  - [ ] 6.3 Create documentation index
    - Create DOCUMENTATION_INDEX.md with comprehensive index of all docs
    - Add navigation guide for finding specific information
    - Document where to find information by topic (architecture, modules, setup, etc.)
    - Link to relevant sections from README and GETTING_STARTED
    - Create quick reference table for common tasks and where to find them
    - Organize by audience (new developers, architects, contributors, maintainers)
    - _Requirements: F4-3_

## Validation Commands

After feature completion, run:

```bash
# Generate documentation
cargo doc --no-deps

# Verify documentation builds without warnings
cargo doc --no-deps 2>&1 | grep -i "warning" || echo "No warnings found"

# Test that examples compile
cargo test --doc

# Verify module structure
cargo tree --depth 2

# Check for broken doc links
cargo doc --no-deps --document-private-items 2>&1 | grep -i "unresolved link"
```
