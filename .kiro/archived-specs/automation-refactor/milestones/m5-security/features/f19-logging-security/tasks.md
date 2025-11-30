# Implementation Plan: F19 - Logging Security

## Overview

This implementation plan breaks down the logging security feature into actionable tasks that build incrementally. The plan follows a bottom-up approach: implement core components first, then integrate them into the logging system, and finally validate with comprehensive testing.

## Milestone Dependencies

F19 depends on:

- M5 security infrastructure foundation (input validation, file security)
- Rust `zeroize` crate (external dependency)
- Existing error handling infrastructure

## Task List

- [x] 1. Set up logging security module structure and dependencies
  - Add zeroize dependency to Cargo.toml
  - Create module files and organize directory structure
  - Define module exports and public API
  - Set up integration with existing infrastructure
  - _Requirements: F19-1, F19-2, F19-3, F19-4_

  - [x] 1.1 Add zeroize dependency to Cargo.toml
    - Add `zeroize = { version = "1.7", features = ["derive"] }` to dependencies
    - Verify dependency compiles without warnings
    - Verify zeroize crate is accessible in project
    - _Requirements: F19-2_

  - [x] 1.2 Create logging security module files and types
    - Create `src/infrastructure/security/logging_review.rs` with `LoggingReview`, `LoggingFinding`, `SensitivePattern`, `RiskLevel` types
    - Create `src/infrastructure/security/secure_string.rs` with `SecretString` type using zeroize
    - Create `src/infrastructure/security/error_sanitizer.rs` with `ErrorSanitizer`, `SanitizedError` types
    - Create `src/infrastructure/security/debug_controller.rs` with debug control macros
    - Update `src/infrastructure/security/mod.rs` with module declarations and re-exports
    - _Requirements: F19-1, F19-2, F19-3, F19-4_

- [x] 2. Implement secure string handling with zeroize
  - Implement `SecretString` type with automatic memory clearing
  - Ensure proper `Debug` and `Drop` implementations
  - Verify memory is zeroed on drop
  - _Requirements: F19-2.1, F19-2.2_

  - [x] 2.1 Implement SecretString type with zeroize
    - Create `SecretString` struct wrapping `String` with `#[derive(ZeroizeOnDrop)]`
    - Implement `new()` constructor
    - Implement `expose_secret()` method for intentional access
    - Implement `Debug` to return `"SecretString(***)"` to prevent accidental logging
    - Implement `Clone` for passing secrets between functions
    - Implement `Drop` with explicit `zeroize()` call
    - _Requirements: F19-2.1, F19-2.2_

  - [x] 2.2 Add unit tests for SecretString
    - Test `SecretString` creation and access via `expose_secret()`
    - Test `Debug` implementation returns masked value `"SecretString(***)"`
    - Test `Clone` creates independent copy
    - Test `SecretString` cannot be accidentally logged via Debug
    - Test `into_inner()` consumes and returns inner string
    - _Requirements: F19-2.1, F19-2.2_

  - [x] 2.3 Write property test for secure string memory clearing
    - **Feature: f19-logging-security, Property 4: Secure String Memory Clearing**
    - **Validates: Requirements F19-2.1, F19-2.2**

- [x] 3. Implement error message sanitization
  - Create error sanitizer that redacts sensitive data
  - Implement pattern-based redaction for common sensitive types
  - Separate user-facing and audit messages
  - _Requirements: F19-3.1, F19-3.2, F19-3.3_

  - [x] 3.1 Implement error sanitizer module with redaction patterns
    - Create `ErrorSanitizer` struct with static methods
    - Implement `sanitize()` method to create `SanitizedError` with user and audit messages
    - Implement `redact_sensitive_data()` for pattern-based redaction
    - Define regex patterns for: passwords, API keys, tokens, credentials, file paths, environment variables, email addresses, IP addresses
    - Implement `create_user_message()` to generate generic but actionable messages
    - Implement `extract_error_code()` to extract machine-readable error codes
    - _Requirements: F19-3.1, F19-3.2, F19-3.3_

  - [x] 3.2 Add unit tests for error sanitizer
    - Test password redaction (various patterns)
    - Test API key redaction (sk_live_, sk_test_ patterns)
    - Test token redaction (JWT, bearer tokens)
    - Test credential redaction (user:password format)
    - Test file path redaction (absolute and relative paths)
    - Test environment variable redaction
    - Test email address redaction
    - Test IP address redaction
    - Test user message is generic but actionable
    - Test audit message contains full context
    - Test correlation ID is included in sanitized error
    - Test error code extraction
    - _Requirements: F19-3.1, F19-3.2, F19-3.3_

  - [x] 3.3 Write property test for error message sanitization
    - **Feature: f19-logging-security, Property 5: Error Message Sanitization**
    - **Validates: Requirements F19-3.1, F19-3.3**

  - [x] 3.4 Write property test for stack trace redaction
    - **Feature: f19-logging-security, Property 6: Stack Trace Redaction**
    - **Validates: Requirements F19-3.2**

  - [x] 3.5 Write property test for user message actionability
    - **Feature: f19-logging-security, Property 7: User Message Actionability**
    - **Validates: Requirements F19-3.3**

- [x] 4. Implement logging review and analysis

  - Create logging review module that scans codebase for sensitive data
  - Implement pattern detection for common sensitive data types
  - Generate detailed findings with remediation guidance
  - _Requirements: F19-1.1, F19-1.2, F19-1.3, F19-1.4_

  - [x] 4.1 Implement logging review scanner module
    - Create `LoggingReview` struct to hold findings, scan timestamp, codebase path
    - Implement `scan_codebase(path: &Path)` to recursively scan all `.rs` files
    - Implement `analyze_log_statements(content: &str)` to identify problematic logging statements
    - Implement pattern matching for sensitive data detection (passwords, API keys, tokens, credentials, file paths)
    - Implement `generate_report()` method to format findings with code examples
    - Implement `export_findings(format)` to export as JSON or markdown
    - _Requirements: F19-1.1, F19-1.2, F19-1.3, F19-1.4_

  - [x] 4.2 Implement finding generation and context extraction
    - Create `LoggingFinding` struct with: file_path, line_number, column, pattern, risk_level, context, remediation, code_example
    - Implement finding creation with all required fields
    - Implement context extraction (surrounding code lines)
    - Implement remediation guidance generation with before/after examples
    - Implement risk level classification (HIGH/MEDIUM/LOW)
    - _Requirements: F19-1.2, F19-1.3_

  - [x] 4.3 Add unit tests for logging review
    - Test pattern detection for passwords in logging statements
    - Test pattern detection for API keys (sk_live_, sk_test_)
    - Test pattern detection for tokens (JWT, bearer)
    - Test pattern detection for credentials (user:password)
    - Test pattern detection for file paths
    - Test finding generation with all required fields populated
    - Test context extraction captures surrounding code
    - Test remediation guidance includes code examples
    - Test report generation with proper formatting
    - Test export to JSON format
    - Test export to markdown format
    - _Requirements: F19-1.1, F19-1.2, F19-1.3, F19-1.4_

  - [x] 4.4 Write property test for logging review pattern detection
    - **Feature: f19-logging-security, Property 1: Logging Review Pattern Detection**
    - **Validates: Requirements F19-1.1, F19-1.2**

  - [x] 4.5 Write property test for logging finding completeness
    - **Feature: f19-logging-security, Property 2: Logging Finding Completeness**
    - **Validates: Requirements F19-1.2**

  - [x] 4.6 Write property test for remediation guidance quality
    - **Feature: f19-logging-security, Property 3: Remediation Guidance Quality**
    - **Validates: Requirements F19-1.3, F19-1.4**

- [x] 5. Implement debug output control
  - Create debug controller with conditional compilation
  - Implement debug macros that disable in release builds
  - Configure build profile to strip debug symbols
  - _Requirements: F19-4.1, F19-4.2, F19-4.3, F19-4.4_

  - [x] 5.1 Implement debug control macros in debug_controller module
    - Create `debug_log!` macro that compiles only in debug mode (expands to nothing in release)
    - Create `debug_assert_eq!` macro for debug assertions (only in debug mode)
    - Create `debug_assert!` macro for debug conditions (only in debug mode)
    - Create `debug_print!` macro for debug output with context (only in debug mode)
    - Ensure all macros expand to nothing in release builds via `#[cfg(debug_assertions)]`
    - _Requirements: F19-4.1, F19-4.2_

  - [x] 5.2 Verify release build profile configuration
    - Verify `debug = false` in `[profile.release]` section of Cargo.toml
    - Verify `strip = true` to remove debug symbols
    - Verify `lto = true` for link-time optimization
    - Verify `opt-level = 3` for optimization
    - Verify `codegen-units = 1` for better optimization
    - _Requirements: F19-4.3_

  - [x] 5.3 Add unit tests for debug output control
    - Test debug macros compile in debug mode
    - Test debug macros expand to nothing in release mode (via cfg! checks)
    - Test debug output is guarded by `#[cfg(debug_assertions)]`
    - Test conditional compilation with `cfg!(debug_assertions)` runtime checks
    - _Requirements: F19-4.1, F19-4.2, F19-4.3, F19-4.4_

  - [x] 5.4 Write property test for debug output disabled in release
    - **Feature: f19-logging-security, Property 8: Debug Output Disabled in Release**
    - **Validates: Requirements F19-4.1, F19-4.3**

  - [x] 5.5 Write property test for debug feature isolation
    - **Feature: f19-logging-security, Property 9: Debug Feature Isolation**
    - **Validates: Requirements F19-4.2**

  - [x] 5.6 Write property test for debug output mode verification
    - **Feature: f19-logging-security, Property 10: Debug Output Mode Verification**
    - **Validates: Requirements F19-4.4**

- [x] 6. Integration and validation
  - Integrate all logging security components
  - Run comprehensive test suite
  - Verify all exit criteria are met
  - _Requirements: F19-1, F19-2, F19-3, F19-4_

  - [x] 6.1 Integrate logging security modules into security module exports
    - Update `src/infrastructure/security/mod.rs` to declare and re-export all logging security modules
    - Add `logging_review`, `secure_string`, `error_sanitizer`, `debug_controller` to module declarations
    - Add all public types to prelude module
    - Verify module compiles without warnings
    - _Requirements: F19-1, F19-2, F19-3, F19-4_


  - [x] 6.2 Run full test suite and verify compilation
    - Run `cargo test --all` and verify all tests pass
    - Run `cargo build --release` and verify no warnings
    - Run `cargo clippy --all` and verify no warnings
    - Run `cargo fmt --check` and verify formatting
    - _Requirements: F19-1, F19-2, F19-3, F19-4_

  - [x] 6.3 Verify exit criteria
    - [x] Logging review module implemented and tested
    - [x] Secure string handling implemented with zeroize
    - [x] Error message sanitization implemented and tested
    - [x] Debug output control implemented and tested
    - [x] `cargo build --release` succeeds with no warnings
    - [x] `cargo test --all` passes with all tests passing
    - [x] All modules properly exported from security module
    - [x] Code compiles without clippy warnings
    - [x] Code is properly formatted
    - _Requirements: F19-1, F19-2, F19-3, F19-4_

- [x] 7. Final checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

## Task Execution Notes

### Core vs. Optional Tasks

- **Core tasks** (no `*` suffix): Required for complete implementation
- **Optional tasks** (with `*` suffix): Property-based tests that validate correctness properties
  - These can be deferred if focusing on MVP
  - All optional tasks are marked with `*` suffix
  - Optional tasks are primarily property-based tests and comprehensive test coverage

### Testing Framework

All property-based tests must use `proptest` crate with:

- Minimum 100 iterations per test
- Proper generators for input data
- Clear failure messages with counterexamples
- Tags referencing the correctness property in format: `**Feature: f19-logging-security, Property N: [Property Name]**`

### Code Quality Standards

All code must:

- Compile without warnings: `cargo build --all`
- Pass linting: `cargo clippy --all`
- Pass formatting: `cargo fmt --check`
- Pass tests: `cargo test --all`
- Have documentation: `cargo doc --no-deps`

### Implementation Order

1. Start with task 1 (dependencies and module setup)
2. Proceed to task 2 (secure strings) - foundational for other components
3. Proceed to task 3 (error sanitization) - uses secure strings
4. Proceed to task 4 (logging review) - independent analysis tool
5. Proceed to task 5 (debug control) - independent feature
6. Proceed to task 6 (integration and validation)
7. Complete task 7 (final checkpoint)
