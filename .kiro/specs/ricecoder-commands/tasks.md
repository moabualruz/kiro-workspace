# Custom Commands - Implementation Plan

**Status**: IMPLEMENTATION IN PROGRESS

**Date**: December 1, 2025

**Parent Spec**: `.kiro/specs/ricecoder-cli/`

---

## Overview

Implement custom commands as a module within ricecoder-cli. Custom commands extend the CLI command system with template engine, argument substitution, shell output injection, and file references.

**Implementation Location**: `ricecoder-cli/src/commands/custom.rs`

**Dependency**: Requires ricecoder-cli to be implemented first. Custom commands is a specific command module that uses the CLI command system.

**Related Specs**:

- Requirements: `.kiro/specs/ricecoder-commands/requirements.md`
- Design: `.kiro/specs/ricecoder-commands/design.md`
- CLI Spec: `.kiro/specs/ricecoder-cli/requirements.md`

---

## Implementation Plan

- [x] 1. Set up custom commands module structure

  - [x] 1.1 Create custom.rs module with data models
    - Create `ricecoder-cli/src/commands/custom.rs` file
    - Define `CommandDef` struct with name, description, template, agent, model, subtask fields
    - Define `ExecutionContext` struct with command, arguments, working_dir, timeout_secs
    - Define `ExecutionResult` struct with status, output, error, duration_ms
    - Define `ExecutionStatus` enum (Success, ArgumentError, FileNotFound, ShellCommandFailed, Timeout, InvalidTemplate)
    - Add module declaration to `ricecoder-cli/src/commands/mod.rs`
    - Re-export types from commands module
    - _Requirements: 1.1_

  - [x] 1.2 Implement command parser for JSON and Markdown
    - Parse JSON configuration files into `CommandDef` structs
    - Parse Markdown code blocks with command metadata
    - Validate command structure (required fields: name, description, template)
    - Report parsing errors with clear context
    - _Requirements: 1.1, 1.2, 1.5_

  - [x] 1.3 Implement command registry
    - Create registry to store command definitions in memory
    - Implement command registration and lookup
    - Provide command discovery (list all commands)
    - Implement command lifecycle management (register, unregister, update)
    - _Requirements: 5.1, 5.2, 5.3_

- [x] 2. Implement template engine with argument substitution

  - [x] 2.1 Implement argument substitution engine
    - Support `$ARGUMENTS` placeholder (replace with all arguments joined)
    - Support `$1`, `$2`, etc. positional placeholders
    - Validate that all placeholders are replaced (no partial substitutions)
    - Escape special characters in arguments (shell-safe escaping)
    - Report errors for missing or invalid placeholders
    - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_

  - [x] 2.2 Write property test for argument substitution
    - **Feature: ricecoder-commands, Property 1: Argument Substitution Correctness**
    - **Validates: Requirements 2.1, 2.2, 2.3**

  - [x] 2.3 Write property test for argument validation
    - **Feature: ricecoder-commands, Property 2: Argument Validation**
    - **Validates: Requirements 2.4, 2.5**

- [x] 3. Implement shell output injection

  - [x] 3.1 Implement shell command executor
    - Execute shell commands safely with timeout protection (default 30 seconds)
    - Capture stdout and stderr
    - Handle command failures gracefully (return error status)
    - Prevent shell injection attacks (proper escaping)
    - _Requirements: 3.1, 3.2, 3.3, 3.4_

  - [x] 3.2 Implement shell output truncation
    - Truncate large outputs (>10KB) with indication
    - Preserve output quality for typical use cases
    - _Requirements: 3.5_

  - [x] 3.3 Write property test for shell output injection safety
    - **Feature: ricecoder-commands, Property 3: Shell Output Injection Safety**
    - **Validates: Requirements 3.1, 3.2, 3.3, 3.4**

  - [x] 3.4 Write property test for shell output truncation
    - **Feature: ricecoder-commands, Property 4: Shell Output Truncation**
    - **Validates: Requirements 3.5**

- [x] 4. Implement file reference inclusion

  - [x] 4.1 Implement file content reader
    - Read file content from project directory
    - Restrict file access to project directory (no path traversal)
    - Handle missing or unreadable files with clear errors
    - _Requirements: 4.1, 4.2, 4.3_

  - [x] 4.2 Implement file content truncation
    - Truncate large files (>50KB) with indication
    - Preserve file quality for typical use cases
    - _Requirements: 4.4_

  - [x] 4.3 Implement multiple file reference support
    - Support multiple `@filename` references in single template
    - Include all files in order they appear
    - _Requirements: 4.5_

  - [x] 4.4 Write property test for file reference inclusion
    - **Feature: ricecoder-commands, Property 5: File Reference Inclusion**
    - **Validates: Requirements 4.1, 4.2, 4.3**

  - [x] 4.5 Write property test for file content truncation
    - **Feature: ricecoder-commands, Property 6: File Content Truncation**
    - **Validates: Requirements 4.4**

  - [x] 4.6 Write property test for multiple file references
    - **Feature: ricecoder-commands, Property 7: Multiple File References**
    - **Validates: Requirements 4.5**

- [x] 5. Implement command execution and discovery

  - [x] 5.1 Implement command executor
    - Execute registered commands with provided arguments
    - Apply template substitution (arguments, shell output, file references)
    - Handle timeouts and errors gracefully
    - Return execution results with status and output
    - _Requirements: 1.4, 3.3, 3.4_

  - [x] 5.2 Implement command discovery and help
    - Display all available commands with descriptions
    - Display command usage information
    - Show execution progress and results
    - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

  - [x] 5.3 Write property test for command discovery completeness
    - **Feature: ricecoder-commands, Property 8: Command Discovery Completeness**
    - **Validates: Requirements 5.1, 5.2, 5.3**

  - [x] 5.4 Write property test for command execution feedback
    - **Feature: ricecoder-commands, Property 9: Command Execution Feedback**
    - **Validates: Requirements 5.4, 5.5**

- [x] 6. Implement configuration parsing and validation

  - [x] 6.1 Implement configuration round-trip testing
    - Parse configuration from JSON/Markdown
    - Serialize back to equivalent format
    - Ensure no data loss in round-trip
    - _Requirements: 1.1, 1.2_

  - [x] 6.2 Implement invalid configuration detection
    - Detect missing required fields
    - Detect invalid field values
    - Report errors with clear context
    - _Requirements: 1.5_

  - [x] 6.3 Write property test for configuration parsing round-trip
    - **Feature: ricecoder-commands, Property 10: Configuration Parsing Round-Trip**
    - **Validates: Requirements 1.1, 1.2**

  - [x] 6.4 Write property test for invalid configuration detection
    - **Feature: ricecoder-commands, Property 11: Invalid Configuration Detection**
    - **Validates: Requirements 1.5**

- [ ] 7. Integration with CLI and storage

  - [ ] 7.1 Integrate with ricecoder-cli
    - Register custom commands in CLI command router
    - Add custom command to command palette
    - Implement command execution through CLI
    - _Requirements: 5.1, 5.2_

  - [ ] 7.2 Integrate with ricecoder-storage
    - Load command definitions from storage on startup
    - Persist user-defined commands
    - Support command configuration updates
    - _Requirements: 1.1_

- [x] 8. Write unit tests for core functionality

  - [x] 8.1 Write unit tests for argument substitution
    - Test `$ARGUMENTS` placeholder replacement
    - Test positional placeholders ($1, $2, etc.)
    - Test special character escaping
    - Test error cases (missing arguments, invalid placeholders)
    - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_

  - [x] 8.2 Write unit tests for shell command execution
    - Test successful command execution
    - Test command failure handling
    - Test timeout handling
    - Test output capture
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

  - [x] 8.3 Write unit tests for file reference handling
    - Test file reading
    - Test missing file handling
    - Test file truncation
    - Test multiple file references
    - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

  - [x] 8.4 Write unit tests for command discovery
    - Test command listing
    - Test command description display
    - Test help information
    - _Requirements: 5.1, 5.2, 5.3_

  - [x] 8.5 Write unit tests for configuration parsing
    - Test JSON parsing
    - Test Markdown parsing
    - Test validation
    - Test error reporting
    - _Requirements: 1.1, 1.2, 1.5_

- [ ] 9. Verify compilation and run tests

  - [ ] 9.1 Ensure custom.rs compiles without errors
    - Run `cargo check` on ricecoder-cli crate
    - Fix any compilation errors
    - Verify all dependencies are available

  - [ ] 9.2 Run all unit tests
    - Run `cargo test --lib custom` to execute all custom command tests
    - Verify all tests pass
    - Check test coverage

  - [ ] 9.3 Verify module integration
    - Ensure custom module is properly exported from commands/mod.rs
    - Verify types are accessible from CLI layer
    - Check for any missing dependencies (regex, serde, tempfile)

- [ ] 10. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

---

## Related Documents

- **Project Structure**: `.kiro/specs/ricecoder-development/PROJECT_STRUCTURE.md`
- **Main Tasks**: `.kiro/specs/ricecoder/tasks.md`
- **CLI**: `.kiro/specs/ricecoder-cli/tasks.md`
