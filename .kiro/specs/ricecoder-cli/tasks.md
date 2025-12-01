# Ricecoder CLI Foundation - Tasks

**Status**: TASKS PHASE

**Date**: December 1, 2025

**Phase**: Alpha

---

## Implementation Plan

- [ ] 1. Core CLI Infrastructure
  - Set up crate structure for ricecoder-cli
  - Define command structure and routing
  - _Requirements: 1.1, 1.2, 1.3_

  - [ ] 1.1 Create CLI crate with clap
    - Set up Cargo.toml with dependencies
    - Define main CLI struct with Parser derive
    - Implement subcommand enum
    - _Requirements: 1.1_

  - [ ] 1.2 Implement command router
    - Create command dispatch logic
    - Handle unknown commands with suggestions
    - Implement help system
    - _Requirements: 1.1, 1.2, 1.3_

  - [ ] 1.3 Implement multi-call binary pattern
    - Detect binary name at startup
    - Route to appropriate command
    - Support standalone binaries
    - _Requirements: 6.1, 6.2, 6.3, 6.4_

  - [ ]* 1.4 Write property test for command routing
    - **Property 1: Command Routing Completeness**
    - **Validates: Requirements 1.1, 1.2**

- [ ] 2. Core Commands
  - Implement essential command handlers
  - _Requirements: 2.1-2.7_

  - [ ] 2.1 Implement init command
    - Create project initialization logic
    - Generate .agent/ directory structure
    - Create default configuration
    - _Requirements: 2.1_

  - [ ] 2.2 Implement gen command
    - Parse spec file argument
    - Validate spec exists
    - Delegate to generation engine
    - _Requirements: 2.2_

  - [ ] 2.3 Implement chat command
    - Enter interactive chat mode
    - Support initial message argument
    - Handle provider/model selection
    - _Requirements: 2.5_

  - [ ] 2.4 Implement config command
    - List configuration
    - Get/set configuration values
    - Show configuration sources
    - _Requirements: 2.6_

  - [ ] 2.5 Implement refactor and review commands
    - Stub implementations for refactor
    - Stub implementations for review
    - _Requirements: 2.3, 2.4_

- [ ] 3. Shell Completion
  - Generate completions for all shells
  - _Requirements: 1.4_

  - [ ] 3.1 Implement completion generator
    - Generate bash completions
    - Generate zsh completions
    - Generate fish completions
    - Generate PowerShell completions
    - _Requirements: 1.4_

  - [ ]* 3.2 Write property test for shell completion
    - **Property 2: Shell Completion Consistency**
    - **Validates: Requirements 1.4**

- [ ] 4. Output Formatting
  - Beautiful terminal output
  - _Requirements: 3.1-3.8_

  - [ ] 4.1 Create output formatter
    - Define style configuration
    - Implement colored output
    - Support themes
    - _Requirements: 3.1_

  - [ ] 4.2 Implement syntax highlighting
    - Integrate syntect for code blocks
    - Support common languages
    - _Requirements: 3.6_

  - [ ] 4.3 Implement progress indicators
    - Spinner for operations
    - Progress bar for long tasks
    - Streaming output display
    - _Requirements: 3.7, 5.4_

  - [ ] 4.4 Implement error formatting
    - User-friendly error messages
    - Suggestions for common errors
    - Verbose mode details
    - _Requirements: 3.8, 5.1_

  - [ ]* 4.5 Write property test for output formatting
    - **Property 3: Output Formatting Idempotence**
    - **Validates: Requirements 3.1**

- [ ] 5. User Experience Features
  - Flags and options for control
  - _Requirements: 5.1-5.6_

  - [ ] 5.1 Implement verbosity flags
    - --quiet flag
    - --verbose flag
    - Log level control
    - _Requirements: 5.2, 5.3_

  - [ ] 5.2 Implement dry-run mode
    - Preview changes without applying
    - Show what would be done
    - _Requirements: 5.5_

  - [ ] 5.3 Implement version command
    - Display version information
    - Show build info
    - _Requirements: 5.6_

- [ ] 6. Chat Mode Integration
  - Free-form chat with spec awareness
  - _Requirements: 4.1-4.6_

  - [ ] 6.1 Implement chat mode entry
    - Interactive REPL loop
    - History support
    - Multi-line input
    - _Requirements: 4.1_

  - [ ] 6.2 Implement spec context loading
    - Load project specs into context
    - Load knowledge base
    - _Requirements: 4.2, 4.3_

  - [ ] 6.3 Implement mode switching
    - Switch between chat and task modes
    - Preserve context across switches
    - _Requirements: 4.6_

- [ ] 7. Checkpoint - Ensure all tests pass
  - Ensure all tests pass, ask the user if questions arise.

- [ ]* 8. Testing
  - Unit and integration tests

  - [ ]* 8.1 Unit tests for command parsing
  - [ ]* 8.2 Unit tests for output formatting
  - [ ]* 8.3 Integration tests for commands
