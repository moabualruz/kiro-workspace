# Ricecoder CLI Foundation - Tasks

**Status**: IN PROGRESS

**Date**: December 1, 2025

**Phase**: Alpha

---

## Implementation Plan

- [x] 1. Core CLI Infrastructure
  - Set up crate structure for ricecoder-cli
  - Define command structure and routing
  - _Requirements: 1.1, 1.2, 1.3_

  - [x] 1.1 Create CLI crate with clap
    - Set up Cargo.toml with dependencies (clap, owo-colors, indicatif, rustyline, syntect, serde, tokio)
    - Define main CLI struct with Parser derive
    - Implement subcommand enum for all commands
    - _Requirements: 1.1_

  - [x] 1.2 Implement command router
    - Create command dispatch logic
    - Handle unknown commands with suggestions
    - Implement help system with comprehensive command documentation
    - _Requirements: 1.1, 1.2, 1.3_

  - [x] 1.3 Implement multi-call binary pattern
    - Detect binary name at startup
    - Route to appropriate command handler
    - Support standalone binaries (rice-gen, rice-chat, etc.)
    - _Requirements: 6.1, 6.2, 6.3, 6.4_

  - [x] 1.4 Write property test for command routing
    - **Property 1: Command Routing Completeness**
    - **Validates: Requirements 1.1, 1.2**

- [x] 2. Core Commands
  - Implement essential command handlers
  - _Requirements: 2.1-2.7_

  - [x] 2.1 Implement init command
    - Create project initialization logic
    - Generate .agent/ directory structure
    - Create default configuration file
    - _Requirements: 2.1_

  - [x] 2.2 Implement gen command
    - Parse spec file argument
    - Validate spec exists
    - Delegate to generation engine
    - _Requirements: 2.2_

  - [x] 2.3 Implement refactor command
    - Stub implementation for refactor functionality
    - Accept file path and refactoring options
    - _Requirements: 2.3_

  - [x] 2.4 Implement review command
    - Stub implementation for code review functionality
    - Accept file path and review options
    - _Requirements: 2.4_

  - [x] 2.5 Implement chat command
    - Enter interactive chat mode
    - Support initial message argument
    - Handle provider/model selection
    - _Requirements: 2.5_

  - [x] 2.6 Implement config command
    - List configuration
    - Get/set configuration values
    - Show configuration sources
    - _Requirements: 2.6_

  - [x] 2.7 Write unit tests for core commands

    - Test init command initialization
    - Test gen command argument parsing
    - Test config command get/set operations
    - _Requirements: 2.1-2.6_

- [x] 3. Shell Completion
  - Generate completions for all shells
  - _Requirements: 1.4_

  - [x] 3.1 Implement completion generator
    - Generate bash completions
    - Generate zsh completions
    - Generate fish completions
    - Generate PowerShell completions
    - _Requirements: 1.4_

  - [x] 3.2 Write property test for shell completion
    - **Property 2: Shell Completion Consistency**
    - **Validates: Requirements 1.4**

- [x] 4. Output Formatting and Styling
  - Beautiful terminal output with colors and formatting
  - _Requirements: 3.1-3.8_

  - [x] 4.1 Create output formatter module
    - Define style configuration (success, error, warning, info, code, prompt)
    - Implement colored output using owo-colors
    - Support theme configuration
    - _Requirements: 3.1_

  - [x] 4.2 Implement syntax highlighting
    - Integrate syntect for code block highlighting
    - Support common languages (Rust, TypeScript, Python, etc.)
    - _Requirements: 3.6_

  - [x] 4.3 Implement progress indicators
    - Spinner for indeterminate operations
    - Progress bar for operations with known duration
    - Streaming output display for agent thinking
    - _Requirements: 3.7, 5.4_

  - [x] 4.4 Implement error formatting
    - User-friendly error messages with context
    - Suggestions for common errors
    - Verbose mode with technical details
    - _Requirements: 3.8, 5.1_

  - [x] 4.5 Write property test for output formatting
    - **Property 3: Output Formatting Idempotence**
    - **Validates: Requirements 3.1**

  - [x] 4.6 Write unit tests for output formatting

    - Test style application
    - Test syntax highlighting
    - Test progress indicator display
    - _Requirements: 3.1-3.8_

- [x] 5. User Experience Features
  - Flags and options for user control
  - _Requirements: 5.1-5.6_

  - [x] 5.1 Implement verbosity flags
    - --quiet flag to minimize output
    - --verbose flag to show detailed output
    - Log level control based on flags
    - _Requirements: 5.2, 5.3_

  - [x] 5.2 Implement dry-run mode
    - --dry-run flag to preview changes
    - Show what would be done without applying
    - _Requirements: 5.5_

  - [x] 5.3 Implement version command
    - Display version information
    - Show build info and branding
    - _Requirements: 5.6_

  - [x] 5.4 Write unit tests for UX features

    - Test verbosity flag behavior
    - Test dry-run mode
    - Test version display
    - _Requirements: 5.1-5.6_

- [x] 6. Chat Mode Integration
  - Free-form chat with spec awareness
  - _Requirements: 4.1-4.6_

  - [x] 6.1 Implement chat mode entry
    - Interactive REPL loop using rustyline
    - History support with persistence
    - Multi-line input handling
    - _Requirements: 4.1_

  - [x] 6.2 Implement spec context loading
    - Load project specs from .kiro/specs/
    - Load global knowledge base
    - Make context available to chat handler
    - _Requirements: 4.2, 4.3_

  - [x] 6.3 Implement mode switching
    - Support @specs reference for spec context
    - Support @kb reference for knowledge base
    - Support /task to switch to task-driven mode
    - Support /exit to exit chat mode
    - _Requirements: 4.6_

  - [x] 6.4 Write property test for spec context loading
    - **Property 5: Spec Context Loading**
    - **Validates: Requirements 4.2, 4.3**

  - [x] 6.5 Write unit tests for chat mode

    - Test REPL loop initialization
    - Test spec context loading
    - Test mode switching commands
    - _Requirements: 4.1-4.6_

- [x] 7. Branding and Visual Identity
  - Display RiceCoder branding throughout CLI
  - _Requirements: 7.1-7.5_

  - [x] 7.1 Load and display ASCII logo
    - Load ASCII logo from .branding/Ascii1.txt
    - Display on CLI startup
    - Display on version command
    - _Requirements: 7.1, 7.2_

  - [x] 7.2 Implement branding manager
    - Detect terminal capabilities
    - Support SVG/PNG logos when available
    - Fallback to ASCII for limited terminals
    - Cache branding for performance
    - _Requirements: 7.3, 7.4, 7.5_

  - [x] 7.3 Write unit tests for branding

    - Test ASCII logo loading
    - Test terminal capability detection
    - Test branding display
    - _Requirements: 7.1-7.5_

- [x] 8. Error Handling and Helpfulness
  - Comprehensive error handling with helpful messages
  - _Requirements: 1.2, 5.1_

  - [x] 8.1 Implement CliError type
    - Include context, suggestions, and documentation links
    - Support error formatting with styling
    - _Requirements: 1.2, 5.1_

  - [x] 8.2 Write property test for error messages
    - **Property 6: Error Message Helpfulness**
    - **Validates: Requirements 1.2, 5.1**

  - [x] 8.3 Write unit tests for error handling

    - Test error message formatting
    - Test suggestion generation
    - Test documentation link inclusion
    - _Requirements: 1.2, 5.1_

- [x] 9. Multi-Call Binary Equivalence
  - Ensure both invocation patterns work identically
  - _Requirements: 6.1-6.4_

  - [x] 9.1 Write property test for multi-call binary equivalence
    - **Property 4: Multi-Call Binary Equivalence**
    - **Validates: Requirements 6.1, 6.2, 6.4**

  - [x] 9.2 Write integration tests for multi-call binary

    - Test rice <command> invocation
    - Test rice-<command> standalone invocation
    - Verify identical behavior
    - _Requirements: 6.1-6.4_

- [ ] 10. Integration Testing
  - End-to-end testing of CLI functionality
  - _Requirements: All_

  - [x] 10.1 Write integration tests for command execution

    - Test end-to-end command execution
    - Test interactive chat mode with spec context
    - Test multi-call binary invocation
    - Test branding display on startup
    - _Requirements: 1.1-7.5_

- [x] 11. Checkpoint - Ensure all tests pass


  - Ensure all tests pass, ask the user if questions arise.
