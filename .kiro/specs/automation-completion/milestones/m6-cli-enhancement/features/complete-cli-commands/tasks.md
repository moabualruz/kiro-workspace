# M6-1: Complete CLI Commands — Implementation Plan

- [x] 1. Set up Command Registry infrastructure

  - Create the core command registry data structures and metadata storage
  - Implement command registration and lookup mechanisms
  - Set up category-based command organization
  - _Requirements: REQ-F6-1-1.1, REQ-F6-1-1.2_

  - [x] 1.1 Define CommandMetadata and OptionMetadata structures

    - Create Rust structs for command and option definitions
    - Implement serialization/deserialization for metadata
    - Add validation for metadata completeness
    - _Requirements: REQ-F6-1-1.1_

  - [x] 1.2 Implement CommandRegistry core functionality

    - Create HashMap-based registry for command storage
    - Implement register() method for adding commands
    - Implement get() and list_all() methods for retrieval
    - Implement list_by_category() for category-based queries

    - _Requirements: REQ-F6-1-1.1, REQ-F6-1-1.2_

  - [x] 1.3 Add option lookup and validation

    - Implement find_option() method for option queries

    - Add validation for required vs optional options
    - Implement option value type checking
    - _Requirements: REQ-F6-1-2.2_

  - [x] 1.4 Write property test for Command List Completeness

    - **Feature: complete-cli-commands, Property 1: Command List Completeness**
    - Generate random command sets, invoke CLI, verify all commands appear in output
    - **Validates: Requirements REQ-F6-1-1.1, REQ-F6-1-1.2**

  - [ ] 1.5 Write unit tests for Command Registry
    - Test command registration and retrieval
    - Test category-based listing

    - Test option lookup
    - Test duplicate registration handling
    - _Requirements: REQ-F6-1-1.1, REQ-F6-1-1.2_

- [x] 2. Implement Help System
  - Create help formatting and display functionality
  - Generate help text for commands and options
  - Display usage syntax and examples
  - _Requirements: REQ-F6-1-2.1, REQ-F6-1-2.2, REQ-F6-1-2.3_

  - [x] 2.1 Create HelpFormatter structure and basic formatting
    - Implement HelpFormatter with registry reference
    - Create HelpOutput data structure
    - Implement basic command help formatting
    - _Requirements: REQ-F6-1-2.1_

  - [x] 2.2 Implement help text generation for commands
    - Generate command description section
    - Generate usage syntax section
    - Generate options section with descriptions
    - Distinguish required vs optional options visually
    - _Requirements: REQ-F6-1-2.1, REQ-F6-1-2.2_

  - [x] 2.3 Implement example display in help
    - Add examples section to help output
    - Format examples with descriptions
    - Include expected output when available
    - _Requirements: REQ-F6-1-2.3_

  - [x] 2.4 Implement command list formatting
    - Create format_command_list() method
    - Display all commands with categories and descriptions
    - Organize output by category
    - _Requirements: REQ-F6-1-1.1, REQ-F6-1-1.2_

  - [x] 2.5 Write property test for Help Information Completeness

    - **Feature: complete-cli-commands, Property 2: Help Information Completeness**
    - Generate random commands with options and examples, request help, verify all sections present
    - **Validates: Requirements REQ-F6-1-2.1, REQ-F6-1-2.3**

  - [x] 2.6 Write property test for Required vs Optional Option Distinction

    - **Feature: complete-cli-commands, Property 3: Required vs Optional Option Distinction**
    - Generate commands with mixed required/optional options, verify distinction in help output
    - **Validates: Requirements REQ-F6-1-2.2**

  - [x] 2.8 Write unit tests for Help System

    - Test help formatting for various command types
    - Test required vs optional option display
    - Test example formatting
    - Test command list generation

    - _Requirements: REQ-F6-1-2.1, REQ-F6-1-2.2, REQ-F6-1-2.3_
-

- [x] 3. Implement Error Handler

  - Create error formatting and messaging system
  - Generate actionable error messages
  - Provide usage suggestions and help references
  - _Requirements: REQ-F6-1-3.1, REQ-F6-1-3.2, REQ-F6-1-3.3_

  - [x] 3.1 Define CliError enum and error types

    - Create enum for different error categories
    - Implement InvalidArgument, MissingRequired, UnknownCommand variants
    - Add InvalidOptionValue and MissingValue variants
    - _Requirements: REQ-F6-1-3.1_

  - [x] 3.2 Implement ErrorFormatter structure

    - Create ErrorFormatter with registry reference
    - Implement format_error() method
    - Generate specific error messages for each error type
    - _Requirements: REQ-F6-1-3.1_

  - [x] 3.3 Add error suggestions and help references

    - Implement suggestion generation for invalid arguments
    - Add help command reference to all error messages
    - Implement fuzzy matching for command suggestions
    - _Requirements: REQ-F6-1-3.2_

  - [x] 3.4 Implement missing required options reporting

    - Detect missing required options
    - List all missing required options in error message
    - Suggest correct usage with required options
    - _Requirements: REQ-F6-1-3.3_

  - [x] 3.5 Write property test for Error Message Completeness

    - **Feature: complete-cli-commands, Property 4: Error Message Completeness**
    - Trigger various CLI errors, verify each includes problem, suggestion, and help reference
    - **Validates: Requirements REQ-F6-1-3.1, REQ-F6-1-3.2**

  - [x] 3.6 Write property test for Missing Required Options Reporting

    - **Feature: complete-cli-commands, Property 5: Missing Required Options Reporting**
    - Omit required options, verify error lists missing options
    - **Validates: Requirements REQ-F6-1-3.3**

  - [x] 3.8 Write unit tests for Error Handler

    - Test error formatting for each error type
    - Test suggestion generation
    - Test help reference inclusion
    - Test missing options reporting
    - _Requirements: REQ-F6-1-3.1, REQ-F6-1-3.2, REQ-F6-1-3.3_

- [ ] 4. Implement Shell Completion Generator

  - Create shell completion script generation
  - Implement completion request handling
  - Support bash, zsh, and fish shells
  - _Requirements: REQ-F6-1-4.1, REQ-F6-1-4.2, REQ-F6-1-4.3_

  - [x] 4.1 Create CompletionGenerator structure

    - Implement CompletionGenerator with registry reference
    - Define Shell enum (Bash, Zsh, Fish)
    - Create CompletionRequest and CompletionResponse structures
    - _Requirements: REQ-F6-1-4.1_

  - [x] 4.2 Implement bash completion script generation

    - Generate valid bash completion script
    - Support command name completion
    - Support option name completion
    - Support option value completion
    - _Requirements: REQ-F6-1-4.1, REQ-F6-1-4.2_

  - [x] 4.3 Implement zsh completion script generation

    - Generate valid zsh completion script
    - Support command name completion with descriptions
    - Support option completion with descriptions
    - Support option value completion
    - _Requirements: REQ-F6-1-4.1, REQ-F6-1-4.2_

  - [x] 4.4 Implement fish completion script generation

    - Generate valid fish completion script
    - Support command name completion with descriptions
    - Support option completion with descriptions
    - Support option value completion
    - _Requirements: REQ-F6-1-4.1, REQ-F6-1-4.2_

  - [x] 4.5 Implement completion request handling

    - Parse completion request from shell environment
    - Determine current word and previous words
    - Generate appropriate completions
    - Return completions with descriptions
    - _Requirements: REQ-F6-1-4.1, REQ-F6-1-4.2_

  - [x] 4.6 Implement installation instructions

    - Create get_installation_instructions() method
    - Provide bash installation steps
    - Provide zsh installation steps
    - Provide fish installation steps
    - _Requirements: REQ-F6-1-4.3_

  - [x] 4.7 Write property test for Shell Completion Command Names

    - **Feature: complete-cli-commands, Property 6: Shell Completion Command Names**
    - Generate completion requests for each shell, verify command names in response
    - **Validates: Requirements REQ-F6-1-4.1**

  - [x] 4.8 Write property test for Shell Completion Options

    - **Feature: complete-cli-commands, Property 7: Shell Completion Options**
    - Generate completion requests for options, verify option names and values in response
    - **Validates: Requirements REQ-F6-1-4.2**

-

- [x] 4.9 Write property test for Completion Script Validity

  - **Feature: complete-cli-commands, Property 8: Completion Script Validity**
  - Generate completion scripts for each shell, verify syntactic validity

  - **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.2**

- [x] 4.10 Write property test for Installation Instructions Presence

  - **Feature: complete-cli-commands, Property 9: Installation Instructions Presence**

  - Verify installation process includes shell-specific completion instructions
  - **Validates: Requirements REQ-F6-1-4.3**

- [x] 4.12 Write unit tests for Completion Generator

  - Test bash script generation
  - Test zsh script generation
  - Test fish script generation
  - Test completion request handling
  - Test installation instructions
  - _Requirements: REQ-F6-1-4.1, REQ-F6-1-4.2, REQ-F6-1-4.3_

- [x] 5. Integrate CLI components

  - Wire together all components into the main CLI entry point

  - Implement command parsing and routing
  - Connect help, error, and completion systems
  - _Requirements: REQ-F6-1-1.1, REQ-F6-1-2.1, REQ-F6-1-3.1, REQ-F6-1-4.1_

  - [x] 5.1 Create CLI argument parser
    - Implement argument parsing logic
    - Validate arguments against command registry
    - Route to appropriate command handler

    - _Requirements: REQ-F6-1-1.1_

  - [x] 5.2 Integrate help system into CLI
    - Connect --help and -h flags to help formatter

    - Display help for commands and options
    - Display command list when no arguments provided
    - _Requirements: REQ-F6-1-2.1_

  - [x] 5.3 Integrate error handler into CLI
    - Catch parsing and validation errors
    - Format and display errors
    - Include help references in error output
    - _Requirements: REQ-F6-1-3.1, REQ-F6-1-3.2, REQ-F6-1-3.3_

  - [x] 5.4 Integrate completion generator into CLI
    - Implement completion command
    - Handle shell completion requests
    - Generate and output completion scripts
    - _Requirements: REQ-F6-1-4.1, REQ-F6-1-4.2, REQ-F6-1-4.3_

  - [x] 5.5 Write integration tests

    - Test help display for all commands
    - Test error messages for various failure scenarios
    - Test command discovery workflow
    - Test completion in actual shells (if possible)
    - _Requirements: REQ-F6-1-1.1, REQ-F6-1-2.1, REQ-F6-1-3.1, REQ-F6-1-4.1_

- [x] 6. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

---

**Last Updated**: November 19, 2025
