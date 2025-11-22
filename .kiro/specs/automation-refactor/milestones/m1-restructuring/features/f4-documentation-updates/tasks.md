# Tasks: M1.F4 - Documentation Updates

## Overview

Feature F4 tasks for updating documentation to reflect the new project structure after test extraction and directory reorganization.

## Exit Criteria

- [ ] Module documentation updated with new paths
- [ ] Architecture documentation reflects new structure
- [ ] README updated with current project overview
- [ ] Getting started guide created and accurate
- [ ] All code examples use new module paths
- [ ] Documentation builds successfully with `cargo doc`

## Tasks

- [ ] 1. Research and Plan Documentation Updates
  - Review the new module structure (cli, commands, core, infrastructure, utils)
  - Review existing documentation in docs/ directory
  - Identify documentation gaps and outdated content
  - Create a documentation update plan
  - _Requirements: F4-1, F4-2, F4-3_

- [ ] 2. Update Module Documentation
  - [ ] 2.1 Update lib.rs module documentation
    - Add comprehensive module-level documentation
    - Document the module hierarchy (cli, commands, core, infrastructure, utils)
    - Document public API and re-exports
    - Add examples using new module paths
    - _Requirements: F4-1_
  
  - [ ] 2.2 Update CLI module documentation (src/cli/mod.rs)
    - Document CLI framework structure and responsibilities
    - Document command routing and dispatch
    - Add examples for CLI usage patterns
    - Document error handling in CLI
    - _Requirements: F4-1_
  
  - [ ] 2.3 Update Commands module documentation (src/commands/mod.rs)
    - Document command organization and structure
    - Document each command category (project, entity, generate, etc.)
    - Add examples for common command patterns
    - Document command implementation patterns
    - _Requirements: F4-1_
  
  - [ ] 2.4 Update Core module documentation (src/core/mod.rs)
    - Document core abstractions (Workspace, Project, Entity)
    - Document identity and namespace management
    - Add examples for core types and traits
    - Document versioning and initialization
    - _Requirements: F4-1_
  
  - [ ] 2.5 Update Infrastructure module documentation (src/infrastructure/mod.rs)
    - Document infrastructure layer organization
    - Document each submodule (generation, metadata, governance, workflow, etc.)
    - Add examples for infrastructure usage
    - Document service interfaces and contracts
    - _Requirements: F4-1_
  
  - [ ] 2.6 Update Utils module documentation (src/utils/mod.rs)
    - Document utility functions and organization
    - Add examples with new module paths
    - Document common utility patterns
    - _Requirements: F4-1_

- [ ] 3. Update Architecture Documentation
  - [ ] 3.1 Update ARCHITECTURE.md with new structure
    - Update section 5 (Building Blocks) with new module organization
    - Update component descriptions to match current implementation
    - Update module dependency diagram
    - Document module responsibilities and interfaces
    - _Requirements: F4-2_
  
  - [ ] 3.2 Create MODULES.md documentation
    - Document each module's purpose and responsibilities
    - Create module dependency diagram
    - Document module boundaries and interfaces
    - Add examples for module usage
    - _Requirements: F4-2_
  
  - [ ] 3.3 Update design rationale documentation
    - Document why modules are organized this way
    - Explain module responsibilities and relationships
    - Document design decisions for module structure
    - _Requirements: F4-2_

- [ ] 4. Update README and Getting Started
  - [ ] 4.1 Update README.md
    - Verify project overview is current
    - Update installation instructions if needed
    - Update quick start section with new module structure
    - Add link to GETTING_STARTED.md and MODULES.md
    - _Requirements: F4-3_
  
  - [ ] 4.2 Create GETTING_STARTED.md
    - Add step-by-step setup instructions
    - Document project structure overview with new modules
    - Add examples of common development tasks
    - Document how to navigate the codebase
    - Add troubleshooting section
    - _Requirements: F4-3_
  
  - [ ] 4.3 Update CONTRIBUTING.md
    - Update contribution guidelines
    - Document new module structure for contributors
    - Add examples for adding new features
    - Document module organization conventions
    - _Requirements: F4-3_

- [ ] 5. Update Code Examples
  - [ ] 5.1 Update examples in docs/examples/
    - Review all example code for outdated module paths
    - Update examples to use new module structure
    - Verify examples compile and run
    - Add new examples for new modules if needed
    - _Requirements: F4-1, F4-3_
  
  - [ ] 5.2 Update inline code examples in documentation
    - Review all documentation comments for code examples
    - Update examples to use correct module paths
    - Verify examples use current API
    - Test examples compile with `cargo test --doc`
    - _Requirements: F4-1_

- [ ] 6. Verify and Validate Documentation
  - [ ] 6.1 Run cargo doc and verify output
    - Generate documentation with `cargo doc --no-deps`
    - Verify all modules are documented
    - Check for broken links and missing documentation
    - Verify no documentation warnings
    - _Requirements: F4-1, F4-2_
  
  - [ ] 6.2 Verify documentation accuracy
    - Check all examples compile with `cargo test --doc`
    - Verify module paths are correct throughout
    - Verify descriptions match current implementation
    - Verify all public APIs are documented
    - _Requirements: F4-1, F4-2, F4-3_
  
  - [ ] 6.3 Create documentation index
    - Create index of all documentation files
    - Add navigation guide for finding information
    - Document where to find specific information
    - Link to relevant sections from README
    - _Requirements: F4-3_

## Validation Commands

After feature completion, run:

```bash
# Generate documentation
cargo doc --no-deps

# Verify documentation builds without warnings
cargo doc --no-deps 2>&1 | grep -i "warning" || echo "No warnings found"

# Test that examples compile (if using doc tests)
cargo test --doc

# Verify module structure
cargo tree --depth 2
```
