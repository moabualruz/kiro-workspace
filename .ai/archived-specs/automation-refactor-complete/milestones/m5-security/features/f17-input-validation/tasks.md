# Implementation Plan: M5.F17 - Input Validation Audit

## Overview

This implementation plan breaks down the input validation audit feature into discrete, manageable tasks. The plan follows a four-phase approach: audit, sanitization, path validation, and CLI security. Each phase builds on previous work and includes both core implementation and optional testing tasks.

---

## Phase 1: Input Audit and Gap Analysis

- [x] 1. Create security module structure and core types

  - [x] Create `src/infrastructure/security/` directory
  - [x] Create `src/infrastructure/security/mod.rs` with module exports
  - [x] Define core types: `InputEntryPoint`, `CodeLocation`, `InputType`, `ValidationGap`, `VulnerabilityType`, `Severity`
  - [x] Define `AuditReport` and `Recommendation` types
  - [x] Ensure all types are properly documented with examples
  - _Requirements: F17-1.1, F17-1.2, F17-1.3, F17-1.4_

  - [x] 1.1 Define input entry point data structures

    - [x] Create `src/infrastructure/security/types.rs` with core types
    - [x] Implement `InputEntryPoint` struct with location, type, and validation info
    - [x] Implement `CodeLocation` struct with file, line, and function
    - [x] Implement `InputType` enum (CliArgument, FilePath, ApiParameter, ConfigurationValue)
    - [x] Implement `ValidationApproach` struct
    - [x] Add `Display` and `Debug` implementations
    - _Requirements: F17-1.1_

  - [x] 1.2 Define validation gap and vulnerability types

    - [x] Implement `ValidationGap` struct with entry point, vulnerability type, severity, and remediation
    - [x] Implement `VulnerabilityType` enum (SqlInjection, CommandInjection, PathTraversal, XssInjection, BufferOverflow, FormatString, Other)
    - [x] Implement `Severity` enum (Critical, High, Medium, Low)
    - [x] Add serialization support (serde) for JSON/YAML export
    - _Requirements: F17-1.3_

  - [x] 1.3 Define audit report types

    - [x] Implement `AuditReport` struct with summary and detailed findings
    - [x] Implement `Recommendation` struct with priority, description, and implementation steps
    - [x] Implement `Priority` enum (Critical, High, Medium, Low)
    - [x] Add methods for report generation and export
    - _Requirements: F17-1.4_

- [x] 2. Implement input auditor component

  - [x] Create `src/infrastructure/security/input_auditor.rs` module
  - [x] Implement `InputAuditor` struct with methods for scanning and analysis
  - [x] Implement entry point scanning for CLI, file paths, API parameters, and configuration
  - [x] Implement validation analysis to document current validation approach
  - [x] Implement gap identification and classification
  - [x] Implement audit report generation
  - _Requirements: F17-1.1, F17-1.2, F17-1.3, F17-1.4_

  - [x] 2.1 Implement entry point scanning

    - [x] Implement `scan_entry_points()` to identify all user input sources
    - [x] Scan CLI argument parsing code in `src/cli/parser.rs`
    - [x] Scan file path handling code in `src/infrastructure/storage/`
    - [x] Scan API parameter processing code in `src/interface/`
    - [x] Scan configuration value loading code in `src/infrastructure/config/`
    - [x] Document each entry point with location and current validation
    - _Requirements: F17-1.1_

  - [x] 2.2 Implement validation analysis
    - [x] Implement `analyze_validation()` to document current validation approach
    - [x] Analyze current validation rules for each entry point
    - [x] Document sanitization methods used (if any)
    - [x] Document error handling approach
    - [x] Identify gaps in validation coverage
    - _Requirements: F17-1.2_

  - [x] 2.3 Implement gap identification and classification

    - [x] Implement `identify_gaps()` to classify vulnerabilities
    - [x] Classify each gap by vulnerability type and severity
    - [x] Determine remediation priority based on severity
    - [x] Generate remediation recommendations
    - _Requirements: F17-1.3_

  - [x] 2.4 Implement audit report generation
    - [x] Implement `generate_report()` to create comprehensive audit report
    - [x] Generate report with all entry points, gaps, and recommendations
    - [x] Export report in structured format (JSON and YAML)
    - [x] Create human-readable summary
    - _Requirements: F17-1.4_

  - [x] 2.5 Write unit tests for input auditor
    - [x] Test entry point scanning accuracy
    - [x] Test validation analysis correctness
    - [x] Test gap identification and classification
    - [x] Test report generation format and completeness
    - _Requirements: F17-1_

- [x] 3. Generate input validation audit report

  - [x] Run input auditor on entire codebase
  - [x] Document all identified entry points
  - [x] Catalog all validation gaps with severity levels
  - [x] Create remediation recommendations for each gap
  - [x] Export audit report to `docs/security/input-validation-audit.md`
  - _Requirements: F17-1.1, F17-1.2, F17-1.3, F17-1.4_

---

## Phase 2: Input Sanitization Implementation

- [x] 4. Implement input sanitizer component

  - [x] Create `src/infrastructure/security/input_sanitizer.rs` module
  - [x] Define `ValidationRules` struct with allowlist patterns and constraints
  - [x] Define `SanitizationContext` enum (Html, Sql, Shell, Filesystem, Json)
  - [x] Implement allowlist-based validation (not blocklist)
  - [x] Implement context-specific sanitization methods
  - _Requirements: F17-2.1, F17-2.2_

  - [x] 4.1 Implement allowlist-based validation

    - [x] Create `ValidationRules` struct with allowed patterns and constraints
    - [x] Implement `validate_string()` with allowlist pattern matching
    - [x] Implement length validation (min/max)
    - [x] Implement character set validation
    - [x] Return descriptive errors for validation failures
    - _Requirements: F17-2.2_

  - [x] 4.2 Implement HTML sanitization

    - [x] Implement `sanitize_html()` to escape HTML special characters
    - [x] Escape `<`, `>`, `&`, `"`, `'` characters
    - [x] Preserve safe HTML structure while removing dangerous content
    - [x] Document HTML sanitization approach
    - _Requirements: F17-2.1_

  - [x] 4.3 Implement shell sanitization
    - [x] Implement `sanitize_shell()` for shell context
    - [x] Detect shell metacharacters: `$`, `;`, `|`, `&`, `>`, `<`, `` ` ``, `(`, `)`, `{`, `}`, `*`, `?`, `[`, `]`
    - [x] Implement `escape_shell_metacharacters()` for escaping if needed
    - [x] Document that argument arrays prevent shell interpretation
    - _Requirements: F17-2.1_

  - [x] 4.4 Implement edge case handling
    - [x] Implement `handle_edge_cases()` for empty strings, null values, max length
    - [x] Handle special characters safely without panicking
    - [x] Return appropriate errors for invalid edge cases
    - [x] Document edge case handling strategy
    - _Requirements: F17-2.3_

  - [x]* 4.5 Write unit tests for input sanitizer
    - [x] Test allowlist validation with valid and invalid inputs
    - [x] Test HTML sanitization with dangerous characters
    - [x] Test shell sanitization with metacharacters
    - [x] Test edge case handling
    - _Requirements: F17-2_

- [x] 5. Integrate sanitization into CLI argument parsing

  - [x] Update `src/cli/parser.rs` to use sanitization for all arguments
  - [x] Add value validators to all string arguments
  - [x] Enforce type and format constraints
  - [x] Verify all inputs are sanitized before processing
  - _Requirements: F17-2.1, F17-2.2, F17-2.3_

  - [x] 5.1 Add sanitization to project name arguments

    - [x] Add validation for project names (alphanumeric, hyphens, underscores)
    - [x] Enforce length constraints (min 1, max 255)
    - [x] Sanitize before use in file operations
    - _Requirements: F17-2.2_

  - [x] 5.2 Add sanitization to file path arguments

    - [x] Add validation for file paths
    - [x] Enforce path constraints (no traversal sequences)
    - [x] Sanitize before use in file operations
    - _Requirements: F17-2.2_

  - [x] 5.3 Add sanitization to filter and pattern arguments

    - [x] Add validation for filter patterns
    - [x] Enforce regex pattern constraints
    - [x] Sanitize before use in searches
    - _Requirements: F17-2.2_

- [x] 6. Checkpoint: Verify compilation and basic tests

  - [x] Run `cargo build` and verify zero warnings
  - [x] Run `cargo clippy --all-targets --all-features` and verify no security issues
  - [x] Run `cargo test --all` and verify all tests pass
  - [x] Address any compilation errors or warnings
  - _Requirements: F17-2_

---

## Phase 3: Path Validation and Directory Traversal Prevention

- [x] 7. Implement path validator component

  - [x] Create `src/infrastructure/security/path_validator.rs` module
  - [x] Define `PathValidator` struct with base directory
  - [x] Implement path canonicalization and boundary checking
  - [x] Implement traversal detection
  - [x] Implement symlink resolution
  - _Requirements: F17-3.1, F17-3.2, F17-3.3_

  - [x] 7.1 Implement path canonicalization

    - [x] Implement `validate_path()` to canonicalize paths to absolute form
    - [x] Use `std::fs::canonicalize()` for normalization
    - [x] Handle path resolution errors gracefully
    - [x] Return canonical path or error
    - _Requirements: F17-3.1_

  - [x] 7.2 Implement boundary checking
    - [x] Implement `is_within_boundaries()` to verify path is within base directory
    - [x] Compare canonical paths to ensure containment
    - [x] Handle edge cases (root directory, relative paths)
    - [x] Return clear error messages for boundary violations
    - _Requirements: F17-3.1, F17-3.3_

  - [x] 7.3 Implement traversal detection
    - [x] Implement `detect_traversal_attempt()` to identify traversal sequences
    - [x] Detect `../` and `..\\` sequences in raw paths
    - [x] Detect symlink escape attempts
    - [x] Log detected attempts with full context
    - _Requirements: F17-3.2_

  - [x] 7.4 Implement symlink resolution

    - [x] Implement `resolve_symlinks()` to safely resolve symbolic links
    - [x] Verify resolved path is within boundaries
    - [x] Detect symlink loops and escape attempts
    - [x] Return error for unsafe symlinks
    - _Requirements: F17-3.1_

  - [x] 7.5 Write unit tests for path validator
    - [x] Test path canonicalization with various formats
    - [x] Test boundary checking with paths inside and outside boundaries
    - [x] Test traversal detection with various attack vectors
    - [x] Test symlink handling and escape detection
    - _Requirements: F17-3_

  - [x] 7.6 Write property-based test for path traversal prevention

    - [x] Property 1: Path Canonicalization Prevents Traversal
    - [x] Validates: Requirements F17-3.1, F17-3.3
    - [x] Generate random paths with traversal sequences
    - [x] Verify no combination of paths can escape boundaries
    - [x] Test with various traversal techniques
    - _Requirements: F17-3.1, F17-3.3_

- [x] 8. Integrate path validation into file operations

  - [x] Update file reading operations to validate paths
  - [x] Update file writing operations to validate paths
  - [x] Update directory listing operations to validate paths
  - [x] Update file deletion operations to validate paths
  - [x] Verify all file operations use validated paths
  - _Requirements: F17-3.1, F17-3.3_

  - [x] 8.1 Update storage layer to use path validation

    - [x] Update `src/infrastructure/storage/` to use `PathValidator`
    - [x] Validate all file paths before operations
    - [x] Return clear errors for invalid paths
    - _Requirements: F17-3.1_

  - [x] 8.2 Update document management to use path validation

    - [x] Update `src/infrastructure/document_management/` to use `PathValidator`
    - [x] Validate all document paths before operations
    - [x] Return clear errors for invalid paths
    - _Requirements: F17-3.1_

- [x] 9. Checkpoint: Verify path validation

  - [x] Run `cargo build` and verify zero warnings
  - [x] Run `cargo clippy --all-targets --all-features` and verify no security issues
  - [x] Run `cargo test --all` and verify all tests pass
  - [x] Test path validation with real file operations
  - _Requirements: F17-3_

---

## Phase 4: CLI Argument Parsing and Command Injection Prevention

- [x] 10. Implement CLI argument securer component

  - [x] Create `src/infrastructure/security/cli_argument_securer.rs` module
  - [x] Define `ArgumentValidator` struct with validation rules
  - [x] Define `ArgumentType` enum (String, Integer, Path, Enum, Custom)
  - [x] Implement secure argument parsing with clap validators
  - [x] Implement safe command execution
  - _Requirements: F17-4.1, F17-4.2, F17-4.3_

  - [x] 10.1 Implement clap-based argument validation

    - [x] Implement `build_parser()` to create secure CLI parser
    - [x] Add value validators for all arguments
    - [x] Enforce type constraints (String, Integer, Path, Enum)
    - [x] Enforce format constraints (regex patterns, allowed values)
    - [x] Enforce length constraints (min/max)
    - _Requirements: F17-4.1_

  - [x] 10.2 Implement argument validation

    - [x] Implement `validate_argument()` to validate individual arguments
    - [x] Check argument type matches expected type
    - [x] Check argument matches allowed pattern
    - [x] Check argument length is within bounds
    - [x] Return descriptive errors for validation failures
    - _Requirements: F17-4.1_

  - [x] 10.3 Implement safe command execution
    - [x] Implement `execute_command_safe()` to execute commands safely
    - [x] Use `std::process::Command` with separate arguments (not concatenation)
    - [x] Never construct command strings through concatenation
    - [x] Pass arguments as separate parameters
    - [x] Capture and return command output
    - _Requirements: F17-4.2_

  - [x] 10.4 Implement shell metacharacter detection
    - [x] Implement `has_shell_metacharacters()` to detect dangerous characters
    - [x] Detect shell metacharacters: `$`, `;`, `|`, `&`, `>`, `<`, `` ` ``, `(`, `)`, `{`, `}`, `*`, `?`, `[`, `]`
    - [x] Document that argument arrays prevent shell interpretation
    - _Requirements: F17-4.3_

  - [x] 10.5 Write unit tests for CLI argument securer

    - [x] Test argument validation with valid and invalid inputs
    - [x] Test safe command execution with various arguments
    - [x] Test shell metacharacter detection
    - [x] Test that command injection attempts are prevented
    - _Requirements: F17-4_

  - [x] 10.6 Write property-based test for command injection prevention

    - [x] Property 4: CLI Arguments Cannot Inject Commands
    - [x] Validates: Requirements F17-4.2, F17-4.4
    - [x] Generate random strings with shell metacharacters
    - [x] Verify they cannot cause unintended command execution
    - [x] Test with various command injection techniques
    - _Requirements: F17-4.2, F17-4.4_

- [x] 11. Update CLI argument parsing to use secure validators

  - [x] Review all CLI command definitions in `src/cli/parser.rs`
  - [x] Add value validators to all arguments
  - [x] Enforce type and format constraints
  - [x] Update command execution to use safe methods
  - [x] Verify no string concatenation for commands
  - _Requirements: F17-4.1, F17-4.2, F17-4.3_

  - [x] 11.1 Add validators to project commands

    - [x] Add validators to project name arguments
    - [x] Add validators to architecture and technology arguments
    - [x] Enforce allowed values for workspace type
    - _Requirements: F17-4.1_

  - [x] 11.2 Add validators to entity commands

    - [x] Add validators to entity name arguments
    - [x] Add validators to project name arguments
    - _Requirements: F17-4.1_

  - [x] 11.3 Add validators to file path arguments

    - [x] Add validators to file path arguments in document commands
    - [x] Add validators to output path arguments
    - [x] Enforce path constraints
    - _Requirements: F17-4.1_

- [x] 12. Checkpoint: Verify CLI security

  - [x] Run `cargo build` and verify zero warnings
  - [x] Run `cargo clippy --all-targets --all-features` and verify no security issues
  - [x] Run `cargo test --all` and verify all tests pass
  - [x] Test CLI with various injection attempts
  - _Requirements: F17-4_

---

## Phase 5: Edge Cases and Comprehensive Testing

- [x] 13. Implement comprehensive edge case handling

  - Handle empty strings safely
  - Handle null/None values safely
  - Handle maximum length inputs
  - Handle special characters
  - Handle Unicode and multi-byte characters
  - Verify no panics or unhandled exceptions
  - _Requirements: F17-2.3_

  - [x] 13.1 Write property-based test for edge case handling

    - Property 5: Edge Cases Are Handled Safely
    - Validates: Requirements F17-2.3
    - Generate edge case inputs (empty, max length, special chars, unicode)
    - Verify they are handled without panics
    - Verify they are accepted or rejected based on rules
    - _Requirements: F17-2.3_

-

- [x] 14. Verify validation idempotence

  - Ensure validating same input multiple times produces same result
  - Test with various input types and validation rules
  - Document idempotence guarantee
  - _Requirements: F17-2_

  - [x] 14.1 Write property-based test for validation idempotence

    - Property 6: Validation Is Idempotent
    - Validates: Requirements F17-2.1
    - Generate random inputs
    - Validate them multiple times
    - Verify results are consistent

    - _Requirements: F17-2.1_
-

- [x] 15. Verify allowlist validation works correctly

  - Test that valid inputs pass validation
  - Test that invalid inputs fail validation
  - Test that allowlist patterns are enforced
  - _Requirements: F17-2.2_

  - [x] 15.1 Write property-based test for allowlist validation

    - Property 2: Allowlist Validation Rejects Invalid Input
    - Validates: Requirements F17-2.2
    - Generate random strings
    - Verify only allowlist-matching strings are accepted
    - Verify non-matching strings are rejected
    - _Requirements: F17-2.2_

---

## Phase 6: Additional Property-Based Tests

- [x] 16. Write property-based tests for additional properties

  - [x] 16.1 Write property-based test for traversal detection

    - Property 7: Traversal Attempts Are Detected and Rejected
    - Validates: Requirements F17-3.2
    - Generate paths with various traversal techniques
    - Verify they are all detected and rejected
    - _Requirements: F17-3.2_

  - [x] 16.2 Write property-based test for context-appropriate sanitization
    - [x] Property 8: Context-Appropriate Sanitization Is Applied
    - [x] Validates: Requirements F17-2.1
    - [x] Generate random inputs for each context
    - [x] Verify correct sanitization is applied for each context type
    - _Requirements: F17-2.1_

---

## Phase 7: Security Logging and Monitoring

- [x] 17. Implement security event logging

  - Log all validation failures with context
  - Log all traversal attempts with full details
  - Log all command injection attempts with full details
  - Log all sanitization failures
  - Include timestamp, source, and attempted input in logs
  - _Requirements: F17-1, F17-2, F17-3, F17-4_

  - [x] 17.1 Add logging to input auditor

    - Log all entry points scanned
    - Log all gaps identified
    - Log audit report generation
    - _Requirements: F17-1_

  - [x] 17.2 Add logging to input sanitizer

    - Log all validation failures
    - Log all sanitization operations
    - Include context and attempted input
    - _Requirements: F17-2_

  - [x] 17.3 Add logging to path validator

    - Log all traversal attempts
    - Log all boundary violations
    - Log symlink escape attempts
    - _Requirements: F17-3_

  - [x] 17.4 Add logging to CLI argument securer

    - Log all command injection attempts
    - Log all argument validation failures
    - Log all command executions
    - _Requirements: F17-4_

---

## Phase 8: Final Verification and Documentation

-

- [x] 18. Final compilation and testing

  - Run `cargo build` and verify zero warnings
  - Run `cargo clippy --all-targets --all-features` and verify no security issues
  - Run `cargo test --all` and verify all tests pass
  - Run `cargo test --all -- --test-threads=1` for deterministic testing
  - _Requirements: F17-2, F17-3, F17-4_

- [x] 19. Generate final security audit report

  - Document all input entry points reviewed
  - Document all validation gaps identified and remediated
  - Document all security improvements implemented
  - Document test coverage and verification results
  - Export report to `docs/security/input-validation-audit-final.md`
  - _Requirements: F17-1.4_
-

- [x] 20. Create comprehensive security documentation

  - Document input validation architecture and design
  - Document validation rules for each input type
  - Document sanitization approach for each context
  - Document path validation and traversal prevention
  - Document CLI security and command execution
  - Create developer guide for adding new validated inputs
  - _Requirements: F17-1, F17-2, F17-3, F17-4_

  - [x] 20.1 Create input validation architecture guide

    - Document the four-layer validation architecture
    - Explain each component and its responsibilities
    - Provide integration examples
    - _Requirements: F17-1_

  - [x] 20.2 Create sanitization guide

    - Document allowlist-based validation approach
    - Document context-specific sanitization techniques
    - Provide examples for each context
    - _Requirements: F17-2_

  - [x] 20.3 Create path validation guide

    - Document path canonicalization approach
    - Document boundary checking and traversal detection
    - Provide examples and best practices
    - _Requirements: F17-3_

  - [x] 20.4 Create CLI security guide

    - Document secure argument parsing with clap
    - Document safe command execution patterns
    - Provide examples and best practices
    - _Requirements: F17-4_
    
- [x] 21. Final checkpoint - All tests pass
  - [x] Ensure all tests pass
  - [x] Ensure all code compiles with zero warnings
  - [x] Ensure all clippy checks pass
  - [x] Verify security audit report is complete
  - _Requirements: F17-1, F17-2, F17-3, F17-4_

---

## Summary

This implementation plan provides a structured approach to implementing comprehensive input validation and security hardening:

- **Phase 1**: Audit existing inputs and identify gaps (COMPLETED)
- **Phase 2**: Implement sanitization with allowlist validation (COMPLETED)
- **Phase 3**: Implement path validation and traversal prevention (COMPLETED)
- **Phase 4**: Implement CLI security and command injection prevention (COMPLETED)
- **Phase 5**: Handle edge cases and verify properties (COMPLETED)
- **Phase 6**: Additional property-based tests (COMPLETED)
- **Phase 7**: Implement security logging and monitoring (COMPLETED)
- **Phase 8**: Final verification and documentation (COMPLETED)

All phases have been completed. The implementation includes:

- Comprehensive input validation audit with gap analysis
- Context-appropriate input sanitization (HTML, SQL, Shell, Filesystem, JSON)
- Path validation with canonicalization and directory traversal prevention
- Secure CLI argument parsing with clap validators
- Property-based tests verifying all correctness properties
- Security event logging and monitoring
- Complete documentation and security audit reports

Each phase builds on previous work and includes both core implementation tasks and optional testing tasks (marked with `*`). The plan ensures all requirements are addressed and all correctness properties are verified through property-based testing.
