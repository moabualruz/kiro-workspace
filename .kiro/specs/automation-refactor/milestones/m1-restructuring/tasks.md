# Implementation Plan: Milestone 1 - Project Restructuring

## Overview

Milestone 1 focuses on reorganizing the automation project filesystem and extracting embedded test code. This plan breaks down the work into discrete, manageable coding tasks that build incrementally.

## Exit Criteria

- [ ] `cargo check --all-targets` returns exit code 0
- [ ] `cargo build --release` returns exit code 0
- [ ] `cargo test --all` returns exit code 0
- [ ] All 398 files have test code extracted
- [ ] Binary size reduced by 5-10%
- [ ] Updated directory tree documented in `automation/DIRECTORY_STRUCTURE.md`
- [ ] Summary of changes provided

## Implementation Tasks

- [x] 1. Analyze Current Project Structure




  - Understand current filesystem organization and identify all components that need restructuring
  - _Requirements: M1-1, M1-2, M1-3_

  - [x] 1.0 Research Rust Project Layout Standards


    - Review [filesystem-structure/rust/cli-project-layout.md](../../../../filesystem-structure/rust/cli-project-layout.md)
    - Review [filesystem-structure/rust/large-project-layout.md](../../../../filesystem-structure/rust/large-project-layout.md)
    - Review [testing/rust/test-organization.md](../../../../testing/rust/test-organization.md)
    - Review [automation/TEST_EXTRACTION_SPEC.md](../../../../automation/TEST_EXTRACTION_SPEC.md)
    - Document best practices for Rust project organization
    - _Design Sections: Architecture, Components_


  - [x] 1.1 Document Current Directory Structure

    - Create comprehensive map of current `src/` directory organization
    - Identify all modules and their dependencies
    - Document current test organization (embedded tests)
    - Create baseline directory tree in `automation/CURRENT_STRUCTURE.md`
    - _Requirements: M1-1.1_

  - [x] 1.2 Identify Files for Relocation


    - Identify binary entry points (candidates for `src/bin/`)
    - Catalog all configuration files (TOML, YAML, JSON)
    - Identify build scripts and automation files
    - Identify obsolete code for `legacy/` directory
    - Create relocation mapping document
    - _Requirements: M1-1.2, M1-1.3, M1-1.4, M1-1.5_

  - [x] 1.3 Analyze Test Code Distribution


    - Scan all 398 files for `#[cfg(test)]` modules
    - Count total lines of embedded test code
    - Map test modules to their source files
    - Create test extraction plan
    - Measure baseline binary size
    - _Requirements: M1-2.1, M1-2.3, M1-2.5_

  - [x] 1.4 Write Property Test for Directory Structure Compliance


    - **Property 1: Directory Structure Compliance**
    - **Validates: Requirements M1-1.1**
-

- [x] 2. Create New Directory Structure



  - Set up the target directory layout according to Rust conventions
  - _Requirements: M1-1_


  - [x] 2.1 Create Configuration Directory

    - Create `config/` directory
    - Create `config/clippy.toml` placeholder
    - Create `config/rust-toolchain.toml` placeholder
    - Update `.gitignore` for new structure
    - _Requirements: M1-1.3_


  - [x] 2.2 Create Scripts Directory

    - Create `scripts/` directory
    - Create `scripts/build/` subdirectory
    - Create `scripts/legacy/` subdirectory
    - Update `.gitignore` for new structure
    - _Requirements: M1-1.4_


  - [x] 2.3 Create Legacy Directory

    - Create `legacy/` directory
    - Create `legacy/README.md` explaining purpose
    - Update `.gitignore` for new structure
    - _Requirements: M1-1.5_


  - [x] 2.4 Create Tests Directory Structure

    - Create `tests/` directory
    - Create subdirectories mirroring `src/` structure
    - Create `tests/README.md` explaining organization
    - _Requirements: M1-2.2_

  - [x] 2.5 Write Property Test for Binary File Relocation


    - **Property 2: Binary File Relocation**
    - **Validates: Requirements M1-1.2**


  - [x] 2.6 Write Property Test for Configuration File Relocation

    - **Property 3: Configuration File Relocation**
    - **Validates: Requirements M1-1.3**

  - [x] 2.7 Write Property Test for Build Script Relocation


    - **Property 4: Build Script Relocation**
    - **Validates: Requirements M1-1.4**


  - [x] 2.8 Write Property Test for Obsolete Code Preservation


    - **Property 5: Obsolete Code Preservation**
    - **Validates: Requirements M1-1.5**
-

- [x] 3. Extract Test Code from Production Files




  - Move all embedded test code from 398 source files to dedicated test files
  - _Requirements: M1-2_


  - [x] 3.1 Extract Test Code from Core Modules

    - Extract `#[cfg(test)]` modules from `src/core/` files
    - Create corresponding test files in `tests/core/`
    - Verify extracted tests compile and run
    - _Requirements: M1-2.1, M1-2.2_


  - [x] 3.2 Extract Test Code from CLI Modules

    - Extract `#[cfg(test)]` modules from `src/cli/` files
    - Create corresponding test files in `tests/cli/`
    - Verify extracted tests compile and run
    - _Requirements: M1-2.1, M1-2.2_


  - [x] 3.3 Extract Test Code from Commands Modules

    - Extract `#[cfg(test)]` modules from `src/commands/` files
    - Create corresponding test files in `tests/commands/`
    - Verify extracted tests compile and run
    - _Requirements: M1-2.1, M1-2.2_


  - [x] 3.4 Extract Test Code from Infrastructure Modules

    - Extract `#[cfg(test)]` modules from `src/infrastructure/` files
    - Create corresponding test files in `tests/infrastructure/`
    - Verify extracted tests compile and run
    - _Requirements: M1-2.1, M1-2.2_


  - [x] 3.5 Extract Test Code from Utils Modules

    - Extract `#[cfg(test)]` modules from `src/utils/` files
    - Create corresponding test files in `tests/utils/`
    - Verify extracted tests compile and run
    - _Requirements: M1-2.1, M1-2.2_


  - [x] 3.6 Write Property Test for Test Code Extraction Completeness

    - **Property 6: Test Code Extraction Completeness**
    - **Validates: Requirements M1-2.1**

  - [x] 3.7 Write Property Test for Test Directory Structure Mirroring


    - **Property 7: Test Directory Structure Mirroring**
    - **Validates: Requirements M1-2.2**


- [x] 4. Move Configuration and Build Files



  - Relocate configuration and build scripts to appropriate directories
  - _Requirements: M1-1.3, M1-1.4_


  - [x] 4.1 Move Configuration Files

    - Move `clippy.toml` to `config/clippy.toml`
    - Move `rust-toolchain.toml` to `config/rust-toolchain.toml`
    - Update Cargo.toml to reference new config paths
    - Verify configuration is still loaded correctly
    - _Requirements: M1-1.3_


  - [x] 4.2 Move Build Scripts

    - Move PowerShell scripts to `scripts/legacy/`
    - Move build automation scripts to `scripts/build/`
    - Update Cargo.toml build script references
    - Verify scripts are still executed correctly
    - _Requirements: M1-1.4_


  - [x] 4.3 Move Obsolete Code

    - Move deprecated modules to `legacy/` directory
    - Create `legacy/DEPRECATION.md` documenting obsolete code
    - Verify obsolete code is unchanged
    - _Requirements: M1-1.5_





- [ ] 5. Update Import Paths and Module Declarations
  - Fix all import paths and module declarations after file movements
  - _Requirements: M1-3_



  - [ ] 5.1 Update Use Statements in Core Modules
    - Update all `use` statements in `src/core/` to reflect new structure
    - Update all `use` statements in test files


    - Run `cargo check` to verify imports resolve
    - _Requirements: M1-3.1_

  - [x] 5.2 Update Use Statements in CLI Modules


    - Update all `use` statements in `src/cli/` to reflect new structure
    - Update all `use` statements in test files
    - Run `cargo check` to verify imports resolve
    - _Requirements: M1-3.1_



  - [ ] 5.3 Update Use Statements in Commands Modules
    - Update all `use` statements in `src/commands/` to reflect new structure
    - Update all `use` statements in test files


    - Run `cargo check` to verify imports resolve
    - _Requirements: M1-3.1_

  - [x] 5.4 Update Use Statements in Infrastructure Modules


    - Update all `use` statements in `src/infrastructure/` to reflect new structure
    - Update all `use` statements in test files
    - Run `cargo check` to verify imports resolve
    - _Requirements: M1-3.1_



  - [ ] 5.5 Update Use Statements in Utils Modules
    - Update all `use` statements in `src/utils/` to reflect new structure
    - Update all `use` statements in test files
    - Run `cargo check` to verify imports resolve


    - _Requirements: M1-3.1_



  - [ ] 5.6 Update Module Declarations
    - Update all `mod` declarations in parent modules




    - Update `lib.rs` and `main.rs` module declarations

    - Verify module hierarchy is correct
    - _Requirements: M1-3.2_



  - [ ] 5.7 Update Cargo.toml Configuration
    - Update workspace configuration to reference new paths
    - Update binary configurations to reference new paths


    - Update build script references
    - Verify all paths are correct
    - _Requirements: M1-3.3_

  - [x] 5.8 Write Property Test for Import Path Correctness


    - **Property 9: Import Path Correctness**
    - **Validates: Requirements M1-3.1**

  - [ ] 5.9 Write Property Test for Module Declaration Updates
    - **Property 10: Module Declaration Updates**


    - **Validates: Requirements M1-3.2**

  - [ ] 5.10 Write Property Test for Cargo Configuration Correctness
    - **Property 11: Cargo Configuration Correctness**
    - **Validates: Requirements M1-3.3**



- [x] 6. Validate Compilation and Tests



  - Ensure all code compiles and tests pass after restructuring


  - _Requirements: M1-3.4, M1-3.5, M1-2.4_





  - [ ] 6.1 Run Cargo Check
    - Execute `cargo check --all-targets`

    - Fix any compilation errors
    - Verify exit code 0
    - _Requirements: M1-3.4_

  - [x] 6.2 Run Cargo Build

    - Execute `cargo build --release`
    - Fix any build errors
    - Verify exit code 0
    - Measure final binary size
    - _Requirements: M1-3.5_


  - [ ] 6.3 Run All Tests
    - Execute `cargo test --all`
    - Fix any test failures
    - Verify exit code 0
    - Verify all tests pass

    - _Requirements: M1-2.4_

  - [ ] 6.4 Verify Binary Size Reduction
    - Compare baseline binary size with final binary size
    - Calculate percentage reduction
    - Verify reduction is 5-10%
    - Document results
    - _Requirements: M1-2.5_

  - [ ] 6.5 Write Property Test for Test Execution Success
    - **Property 8: Test Execution Success**
    - **Validates: Requirements M1-2.4**

  - [ ] 6.6 Write Property Test for Compilation Success (Check)
    - **Property 12: Compilation Success (Check)**
    - **Validates: Requirements M1-3.4**

  - [ ] 6.7 Write Property Test for Build Success (Release)
    - **Property 13: Build Success (Release)**
    - **Validates: Requirements M1-3.5**

- [ ] 7. Document Changes and Create Summary

  - Create comprehensive documentation of all changes made
  - _Requirements: M1-1.6_

  - [ ] 7.1 Create Directory Structure Documentation
    - Create `automation/DIRECTORY_STRUCTURE.md` with final structure
    - Include explanation of each directory
    - Include migration notes
    - _Requirements: M1-1.6_

  - [ ] 7.2 Create Restructuring Summary
    - Document all files moved and their new locations
    - Document all import path changes
    - Document test extraction statistics (files, lines)
    - Document binary size reduction achieved
    - _Requirements: M1-1.6, M1-2.3, M1-2.5_

  - [ ] 7.3 Create Migration Guide
    - Document how to work with new structure
    - Explain test organization
    - Explain configuration file locations
    - Provide examples of common tasks
    - _Requirements: M1-1.6_


- [ ] 8. Checkpoint - Ensure All Tests Pass
  - Verify all tests pass and project is ready for next milestone
  - Ensure all tests pass, ask the user if questions arise.
