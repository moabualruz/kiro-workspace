# Implementation Plan: M9.F29 - Legal Compliance

## Overview

This implementation plan breaks down the legal compliance feature into discrete, manageable tasks. The plan follows a layered approach: implement core data models and utilities first, then implement each of the four compliance checkers, integrate them into a unified compliance system, and finally add comprehensive testing.

## Task Dependencies

```
1. Module Setup & Core Types (1.1-1.2)
   ↓
2. Data Models & Utilities (2.1-2.3)
   ↓
3. License Checker (3.1-3.3)
   ↓
4. Header Validator (4.1-4.3)
   ↓
5. Dependency Checker (5.1-5.3)
   ↓
6. Private Reference Scanner (6.1-6.3)
   ↓
7. Report Generator (7.1-7.2)
   ↓
8. Integration & Testing (8.1-8.4)
   ↓
9. Final Validation (9.1)
```

## Tasks

- [x] 1. Set up module structure and core types

  - [x] 1.1 Create legal compliance module structure

    - Create `src/infrastructure/legal/` directory
    - Create `mod.rs` with module organization
    - Create `error.rs` for legal compliance errors
    - Create `types.rs` for core type definitions
    - _Requirements: F29-1, F29-2, F29-3, F29-4_

  - [x] 1.2 Define core trait interfaces
    - Define `LicenseChecker` trait with `check_license_file()` method
    - Define `HeaderValidator` trait with `scan_headers()` method
    - Define `DependencyChecker` trait with `extract_dependencies()` and `check_license_compatibility()` methods
    - Define `PrivateRefScanner` trait with `scan_private_refs()` and `remove_private_refs()` methods
    - Define `ReportGenerator` trait with `generate_report()` method

    - _Requirements: F29-1, F29-2, F29-3, F29-4_

- [x] 2. Implement data models and utilities

  - [x] 2.1 Create data structures for compliance results

    - Implement `LicenseCheckResult` struct with `exists`, `license_type`, `format_valid`, `message` fields
    - Implement `HeaderScanResult` struct with coverage statistics
    - Implement `Dependency` struct with name, version, license fields
    - Implement `CompatibilityReport` struct with compatibility details
    - Implement `PrivateReference` struct with location and context

    - Implement `ComplianceResults` struct aggregating all check results
    - Add serde serialization support to all structs
    - _Requirements: F29-1, F29-2, F29-3, F29-4_

  - [x] 2.2 Implement license type detection

    - Create `LicenseType` enum with MIT, Apache2, GPL2, GPL3, BSD2, BSD3, ISC, MPL2, AGPL3, LGPL2, LGPL3, Unknown variants
    - Implement `LicenseType::from_str()` for parsing license names
    - Implement license name matching logic (case-insensitive, handle variations)
    - _Requirements: F29-1.2_

  - [x] 2.3 Create file scanning utilities

    - Implement `FileScanner` struct for recursive directory traversal

    - Implement file type detection by extension (`.rs`, `.ts`, `.py`, `.go`, etc.)
    - Implement text file detection and encoding validation
    - Implement path filtering to skip common non-source directories (target, node_modules, etc.)
    - _Requirements: F29-2.1, F29-4.1_

- [x] 3. Implement LICENSE file checker

  - [x] 3.1 Create license file checker implementation

    - Implement `LicenseChecker` trait for LICENSE file verification
    - Implement `check_license_file()` to verify LICENSE exists at project root
    - Implement file existence check with clear error messages

    - _Requirements: F29-1.1_

  - [x] 3.2 Implement license format validation
    - Implement format validation (plain text or markdown only)
    - Detect and reject binary files
    - Validate file encoding (UTF-8)

    - Return format validation status in result
    - _Requirements: F29-1.3_

  - [x] 3.3 Implement license type identification

    - Parse LICENSE file content
    - Identify recognized open-source licenses from content
    - Return identified license type and validity status
    - Provide suggestions for unrecognized licenses
    - _Requirements: F29-1.2, F29-1.4_

  - [x] 3.4 Write property test for license checker

    - **Feature: f29-legal, Property 1: License File Existence and Validity**
    - **Validates: Requirements F29-1.1, F29-1.2**

- [x] 4. Implement copyright header validator

  - [x] 4.1 Create header validator implementation

    - Implement `HeaderValidator` trait for copyright header verification
    - Implement `scan_headers()` to scan all source code files by extension
    - Support scanning `.rs`, `.ts`, `.tsx`, `.js`, `.jsx`, `.py`, `.go`, `.kt`, `.java`, `.php`, `.dart`, `.c`, `.cpp`, `.h`, `.hpp`, `.cs` files

    - _Requirements: F29-2.1_

  - [x] 4.2 Implement header format validation
    - Implement copyright header presence check

    - Validate standard format: `// Copyright [YEAR] [HOLDER]. Licensed under [LICENSE]`
    - Support multiple comment styles (`//`, `#`, `/*`, `<!--`)
    - Detect and report malformed headers
    - _Requirements: F29-2.2, F29-2.3_

  - [x] 4.3 Implement header scanning and reporting
    - Scan all source files in project
    - Collect coverage statistics (total files, files with headers, files without)
    - Flag missing or malformed headers with file paths and line numbers
    - Generate human-readable coverage report
    - _Requirements: F29-2.4_

  - [x] 4.4 Write property test for header validator

    - **Feature: f29-legal, Property 2: Header Coverage Consistency**
    - **Validates: Requirements F29-2.2, F29-2.3**

- [x] 5. Implement dependency license checker

  - [x] 5.1 Create dependency extractor

    - Implement `DependencyChecker` trait for dependency analysis
    - Implement `extract_dependencies()` to parse dependency manifests
    - Support parsing `Cargo.toml`, `package.json`, `requirements.txt`, `go.mod`, `pom.xml`, `build.gradle`, `composer.json`, `pubspec.yaml`
    - Extract both direct and transitive dependencies with versions
    - _Requirements: F29-3.1_

  - [x] 5.2 Implement license lookup
    - Implement license information retrieval from package metadata
    - Support fallback to license databases or defaults
    - Handle missing license information gracefully
    - _Requirements: F29-3.2_

  - [x] 5.3 Implement compatibility checking
    - Define license compatibility rules (permissive, copyleft, weak copyleft, strong copyleft)

    - Implement `check_license_compatibility()` to verify all dependencies
    - Check all dependencies against project's primary license
    - Flag incompatible combinations with clear explanations
    - Generate detailed compatibility report

    - _Requirements: F29-3.3, F29-3.4_

  - [x] 5.4 Write property test for dependency checker
    - **Feature: f29-legal, Property 3: Dependency License Compatibility**
    - **Validates: Requirements F29-3.2, F29-3.3**

- [x] 6. Implement private reference scanner

  - [x] 6.1 Create pattern definitions

    - Define regex patterns for private references (internal URLs, private IPs, endpoints, service names, proprietary identifiers)
    - Compile patterns for: `internal.*.com`, `10.x.x.x`, `/internal/`, `/admin/`, `/private/`, internal service names
    - Store patterns in configuration for easy maintenance

    - _Requirements: F29-4.1_

  - [x] 6.2 Implement private reference detection
    - Implement `PrivateRefScanner` trait for private reference detection
    - Implement `scan_private_refs()` to scan source and configuration files
    - Match against private reference patterns
    - Flag locations with file path, line number, and context
    - _Requirements: F29-4.1, F29-4.2_

  - [x] 6.3 Implement private reference removal
    - Implement `remove_private_refs()` to replace private references with generic placeholders
    - Support removal or replacement modes
    - Verify removal completeness after remediation
    - Report removed references with locations

    - _Requirements: F29-4.3, F29-4.4_

  - [x] 6.4 Write property test for private reference scanner
    - **Feature: f29-legal, Property 4: Private Reference Detection Completeness**
    - **Validates: Requirements F29-4.1, F29-4.2**

- [x] 7. Implement report generator

  - [x] 7.1 Create report formatter

    - Implement `ReportGenerator` trait for report generation
    - Implement `generate_report()` to aggregate results from all four checks
    - Format results for human consumption (text format)
    - Include summary section with overall compliance status
    - Include detailed sections for each check with findings
    - _Requirements: F29-1.4, F29-2.4, F29-3.4, F29-4.4_

  - [x] 7.2 Implement recommendations engine
    - Provide actionable recommendations for remediation
    - Suggest specific fixes for common issues
    - Include links to documentation where applicable
    - _Requirements: F29-1.4, F29-2.4, F29-3.4, F29-4.4_

  - [x] 7.3 Write property test for report generator

    - **Feature: f29-legal, Property 5: Report Accuracy**
    - **Validates: Requirements F29-1.4, F29-2.4, F29-3.4, F29-4.4**

- [x] 8. Integration and comprehensive testing

  - [x] 8.1 Create unified compliance checker

    - Implement main entry point that runs all four checks
    - Coordinate check execution in proper order
    - Aggregate results into `ComplianceResults` struct
    - Handle errors from individual checks gracefully
    - _Requirements: F29-1, F29-2, F29-3, F29-4_

  - [x] 8.2 Create test fixtures and sample projects

    - Create sample project with valid licenses and headers
    - Create sample project with missing LICENSE file
    - Create sample project with missing copyright headers
    - Create sample project with incompatible dependencies
    - Create sample project with private references
    - _Requirements: F29-1, F29-2, F29-3, F29-4_

  - [x] 8.3 Write integration tests

    - Test full compliance check on sample projects
    - Verify report generation with real data
    - Test error handling for missing files and parse errors
    - Test graceful handling of edge cases
    - _Requirements: F29-1, F29-2, F29-3, F29-4_

  - [x] 8.4 Write unit tests for error handling

    - Test all identified error scenarios (missing files, invalid formats, parse errors)
    - Verify graceful error handling with clear messages
    - Verify error messages are actionable and helpful
    - _Requirements: F29-1, F29-2, F29-3, F29-4_

- [x] 9. Final validation and checkpoint

  - [x] 9.1 Ensure all tests pass, ask the user if questions arise.

    - Run full test suite (unit, property, integration)
    - Verify all correctness properties pass with 100+ iterations
    - Verify code compiles without warnings
    - Verify documentation is complete

## Exit Criteria

- [x] All four compliance checks implemented and tested
- [x] Report generator produces clear, actionable output
- [x] All correctness properties pass with 100+ iterations
- [x] Error handling covers all identified failure modes
- [x] Integration tests pass on sample projects
- [x] Code compiles without warnings
- [x] All tests pass
