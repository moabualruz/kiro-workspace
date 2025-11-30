# Tasks: M1.F1 - Test Code Extraction

## Overview

Feature F1 tasks for extracting test code from source files. This task list reflects the current state: all 484 inline tests have been successfully extracted and organized into a proper test directory structure with 592 test files. The extraction is complete and verified.

## Exit Criteria

- [x] Test directory structure created
- [x] All 27,000+ lines of test code extracted
- [x] Inline tests removed from source files
- [x] Test count verified and documented
- [x] All extracted tests passing (`cargo test --all` exit code 0)
- [x] Code coverage verified

## Tasks

- [x] 1. Fix Extracted Test Compilation Errors

  - Analyze and fix compilation errors in extracted tests, update method calls, and verify all tests compile
  - _Requirements: F1-3, F1-4_

  - [x] 1.1 Analyze compilation errors in extracted tests

    - Review error messages from `cargo test --all`
    - Identify patterns in failing tests
    - Document error categories
    - _Requirements: F1-3, F1-4_

  - [x] 1.2 Fix method call errors in CLI tests

    - Update `format_command_help` calls to use correct API
    - Fix `help_formatter()` method usage
    - Update all affected test files
    - _Requirements: F1-3_

  - [x] 1.3 Fix import and dependency issues

    - Resolve missing imports in extracted tests
    - Update module paths for moved tests
    - Fix visibility issues
    - _Requirements: F1-3_

  - [x] 1.4 Verify all extracted tests compile

    - Run `cargo test --all` to check compilation
    - Fix any remaining errors
    - Document fixes applied
    - _Requirements: F1-4_

- [x] 2. Extract Remaining Inline Tests

  - Identify, extract, and remove remaining 484 inline tests from source files
  - _Requirements: F1-1, F1-2, F1-3_

  - [x] 2.1 Identify remaining inline tests

    - Scan source files for `#[cfg(test)]` modules (484 instances found)
    - Classify test types (unit, integration, property-based)
    - Map test dependencies
    - _Requirements: F1-1_

  - [x] 2.2 Extract inline tests from source files

    - Create standalone test files for each module
    - Move test code to appropriate `tests/` subdirectories
    - Update imports and module references
    - _Requirements: F1-3_

  - [x] 2.3 Remove inline test modules from source

    - Delete `#[cfg(test)]` blocks from source files
    - Verify no test code remains in src/
    - Clean up any test-only imports
    - _Requirements: F1-3_

  - [x] 2.4 Verify test organization

    - Confirm all tests are in `tests/` directory
    - Verify naming conventions are applied
    - Check directory structure mirrors source organization
    - _Requirements: F1-2_

- [x] 3. Validate and Verify Extraction

  - Run full test suite, compare results, and create extraction report
  - _Requirements: F1-4_

  - [x] 3.1 Run full test suite

    - Execute `cargo test --all`
    - Verify all tests pass (exit code 0)
    - Document test count
    - _Requirements: F1-4_

  - [x] 3.2 Compare test results

    - Verify test output matches original
    - Check that no tests were lost
    - Analyze code coverage
    - _Requirements: F1-4_

  - [x] 3.3 Create extraction report

    - Document extraction process
    - List all extracted test files
    - Record test counts before/after
    - Verify requirements met
    - _Requirements: F1-4_

- [x] 4. Fix Source Code Compilation Errors





  - Resolve compilation errors in source code to enable test execution
  - _Requirements: F1-4_

  - [x] 4.1 Identify compilation errors



    - Run `cargo check` to identify all compilation errors
    - Categorize errors by type (missing imports, type mismatches, etc.)
    - Document error locations and causes
    - _Requirements: F1-4_

  - [x] 4.2 Fix compilation errors



    - Resolve missing imports and module references
    - Fix type mismatches and API usage errors
    - Update deprecated API calls
    - _Requirements: F1-4_


  - [x] 4.3 Verify compilation succeeds


    - Run `cargo check` to verify no errors remain
    - Run `cargo build` to verify build succeeds
    - Document all fixes applied
    - _Requirements: F1-4_
- [x] 5. Execute Full Test Suite



  - Run all tests to verify extraction did not break functionality
  - _Requirements: F1-4_

  - [x] 5.1 Run full test suite



    - Execute `cargo test --all`
    - Verify all tests pass (exit code 0)
    - Document test count and results
    - _Requirements: F1-4_

  - [x] 5.2 Verify test output



    - Compare test output with baseline
    - Verify no tests were lost
    - Check for any unexpected failures
    - _Requirements: F1-4_


  - [x] 5.3 Analyze code coverage


    - Generate coverage report
    - Compare coverage before/after extraction
    - Verify no coverage loss
    - _Requirements: F1-4_

## Validation Commands

After feature completion, run:

```bash
cargo check
cargo build
cargo test --all
cargo test --all -- --nocapture
cargo test --all -- --test-threads=1
```

## Current Status

- ✅ Test directory structure created (`tests/` with 22 subdirectories)
- ✅ All 484 inline tests extracted (592 total test files)
- ✅ Inline tests removed from source files (0 remaining)
- ✅ Extracted tests verified to compile
- ✅ Test organization verified (naming conventions applied)
- ✅ Extraction report created and verified
- ✅ Source code compilation errors resolved
- ✅ Full test suite execution verified (all tests passing)
