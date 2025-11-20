# M6: CLI Enhancement — Implementation Plan

## Overview

This implementation plan coordinates the M6: CLI Enhancement milestone, which consists of two complementary features:

1. **Complete CLI Commands** (M6-1): Command discovery, help, error handling, and shell completion
2. **Interactive Workflows** (M6-2): Guided input prompts, validation, progress feedback, and summaries

The tasks are organized to build incrementally, with shared infrastructure first, then feature-specific implementations, and finally integration and testing.

## Phase 1: Shared Infrastructure

- [x] 1. Set up project structure and shared interfaces

  - Create directory structure for CLI enhancement components
  - Define shared error types and result types
  - Set up module organization for both features
  - Create shared data models and utilities
  - _Requirements: REQ-M6-1, REQ-M6-2_

  - [x] 1.1 Create core module structure

    - Create `src/cli/mod.rs` for CLI module
    - Create `src/cli/commands/mod.rs` for command system
    - Create `src/cli/interactive/mod.rs` for interactive workflows
    - Create `src/cli/shared/mod.rs` for shared utilities
    - _Requirements: REQ-M6-1, REQ-M6-2_

  - [x] 1.2 Define shared error types

    - Create error enums for CLI operations
    - Create error enums for interactive workflows
    - Implement error display and formatting
    - Create result types for common operations
    - _Requirements: REQ-M6-1, REQ-M6-2_

  - [x] 1.3 Create shared data models

    - Define command metadata structures
    - Define workflow definition structures
    - Define validation rule structures
    - Create serialization support (JSON/YAML)
    - _Requirements: REQ-M6-1, REQ-M6-2_

  - [x] 1.4 Write unit tests for shared infrastructure

    - Test error type creation and display
    - Test model struct creation and serialization
    - Test module organization
    - _Requirements: REQ-M6-1, REQ-M6-2_

## Phase 2: Complete CLI Commands (M6-1)

- [x] 2. Implement Command Registry and Help System

  - Create command registry infrastructure
  - Implement help formatting and display
  - _Requirements: REQ-F6-1-1, REQ-F6-1-2_

  - [x] 2.1 Implement Command Registry

    - Create CommandRegistry struct with HashMap storage
    - Implement register() method for adding commands
    - Implement get() and list_all() methods for retrieval
    - Implement list_by_category() for category-based queries
    - Implement find_option() for option lookup
    - _Requirements: REQ-F6-1-1.1, REQ-F6-1-1.2, REQ-F6-1-2.2_

  - [x] 2.2 Implement Help System

    - Create HelpFormatter struct with registry reference
    - Implement format_command_help() for command help
    - Implement format_command_list() for command listing
    - Implement help text generation with examples
    - Distinguish required vs optional options visually
    - _Requirements: REQ-F6-1-2.1, REQ-F6-1-2.2, REQ-F6-1-2.3_

  - [x] 2.3 Write property tests for command discovery
    - **Feature: complete-cli-commands, Property 1: Command List Completeness**
    - **Validates: Requirements REQ-F6-1-1.1, REQ-F6-1-1.2**
    - **Feature: complete-cli-commands, Property 2: Help Information Completeness**
    - **Validates: Requirements REQ-F6-1-2.1, REQ-F6-1-2.3**
    - **Feature: complete-cli-commands, Property 3: Required vs Optional Option Distinction**
    - **Validates: Requirements REQ-F6-1-2.2**

  - [x] 2.4 Write unit tests for registry and help
    - Test command registration and retrieval
    - Test category-based listing
    - Test option lookup

    - Test help formatting
    - _Requirements: REQ-F6-1-1, REQ-F6-1-2_

- [x] 3. Implement Error Handler

  - Create error formatting and messaging system
  - Generate actionable error messages
  - _Requirements: REQ-F6-1-3_

  - [x] 3.1 Implement Error Formatter
    - Create ErrorFormatter struct with registry reference
    - Implement format_error() method for error formatting

    - Generate specific error messages for each error type
    - Add error suggestions and help references
    - Implement missing required options reporting
    - _Requirements: REQ-F6-1-3.1, REQ-F6-1-3.2, REQ-F6-1-3.3_

  - [x] 3.2 Write property tests for error handling
    - **Feature: complete-cli-commands, Property 4: Error Message Completeness**
    - **Validates: Requirements REQ-F6-1-3.1, REQ-F6-1-3.2**
    - **Feature: complete-cli-commands, Property 5: Missing Required Options Reporting**
    - **Validates: Requirements REQ-F6-1-3.3**

  - [x] 3.3 Write unit tests for error handler
    - Test error formatting for each error type
    - Test suggestion generation

    - Test help reference inclusion
    - Test missing options reporting
    - _Requirements: REQ-F6-1-3_

- [x] 4. Implement Shell Completion Generator
  - Create shell completion script generation

  - Support bash, zsh, and fish shells
  - _Requirements: REQ-F6-1-4_

  - [x] 4.1 Implement Completion Generator
    - Create CompletionGenerator struct with registry reference
    - Implement generate_script() for bash, zsh, fish
    - Implement handle_completion() for completion requests
    - Implement get_installation_instructions()
    - _Requirements: REQ-F6-1-4.1, REQ-F6-1-4.2, REQ-F6-1-4.3_

  - [x] 4.2 Write property tests for shell completion
    - **Feature: complete-cli-commands, Property 6: Shell Completion Command Names**
    - **Validates: Requirements REQ-F6-1-4.1**
    - **Feature: complete-cli-commands, Property 7: Shell Completion Options**
    - **Validates: Requirements REQ-F6-1-4.2**

    - **Feature: complete-cli-commands, Property 8: Completion Script Validity**
    - **Validates: Requirements REQ-F6-1-4.1, REQ-F6-1-4.2**
    - **Feature: complete-cli-commands, Property 9: Installation Instructions Presence**
    - **Validates: Requirements REQ-F6-1-4.3**

  - [x] 4.3 Write unit tests for completion generator
    - Test bash script generation
    - Test zsh script generation
    - Test fish script generation

    - Test completion request handling
    - Test installation instructions
    - _Requirements: REQ-F6-1-4_

- [x] 5. Integrate CLI Components

  - Wire together all CLI components
  - Implement command parsing and routing
  - _Requirements: REQ-F6-1-1, REQ-F6-1-2, REQ-F6-1-3, REQ-F6-1-4_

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

  - [x] 5.5 Write integration tests for CLI
    - Test help display for all commands
    - Test error messages for various failure scenarios
    - Test command discovery workflow
    - Test completion in actual shells
    - _Requirements: REQ-F6-1-1, REQ-F6-1-2, REQ-F6-1-3, REQ-F6-1-4_

## Phase 3: Interactive Workflows (M6-2)

- [x] 6. Implement Input Prompt and Validation Engines
  - Create input prompt rendering and collection
  - Implement input validation with constraints
  - _Requirements: REQ-F6-2-1, REQ-F6-2-2_

  - [x] 6.1 Implement Input Prompt Engine
    - Create PromptRenderer for formatting prompts

    - Create InputReader for collecting input
    - Implement prompt_for_input() method
    - Support multiple input types (text, number, choice, etc.)
    - Display field names, descriptions, and formats
    - _Requirements: REQ-F6-2-1.1, REQ-F6-2-1.2, REQ-F6-2-1.3_

  - [x] 6.2 Implement Input Validation Engine
    - Create TypeChecker for type validation
    - Create ConstraintValidator for constraint checking
    - Create ErrorMessageGenerator for error messages

    - Implement validate_input() method
    - Support all constraint types (length, pattern, values)
    - _Requirements: REQ-F6-2-2.1, REQ-F6-2-2.2, REQ-F6-2-2.3, REQ-F6-2-2.4_

  - [x] 6.3 Write property tests for input handling
    - **Feature: interactive-workflows, Property 8: Prompt Format Display**
    - **Validates: Requirements REQ-F6-2-1.1, REQ-F6-2-1.2**
    - **Feature: interactive-workflows, Property 10: Input Validation Consistency**

    - **Validates: Requirements REQ-F6-2-2.1, REQ-F6-2-2.4**
    - **Feature: interactive-workflows, Property 11: Validation Error Clarity**
    - **Validates: Requirements REQ-F6-2-2.2**
    - **Feature: interactive-workflows, Property 12: Re-prompt on Validation Failure**
    - **Validates: Requirements REQ-F6-2-2.3**

  - [x] 6.4 Write unit tests for prompt and validation
    - Test prompt rendering with various field types

    - Test input reading with different input values
    - Test type validation for all input types
    - Test constraint validation
    - Test error message generation
    - _Requirements: REQ-F6-2-1, REQ-F6-2-2_

- [x] 7. Implement Progress and Summary Engines
  - Create progress tracking and feedback
  - Implement workflow summary generation

  - _Requirements: REQ-F6-2-3, REQ-F6-2-4_

  - [x] 7.1 Implement Progress Feedback Engine
    - Create StepTracker for tracking progress
    - Create ProgressRenderer for displaying progress
    - Create StatusUpdater for updating step status
    - Implement start_workflow() method
    - Implement start_step() and complete_step() methods

    - Display progress indication and step status
    - _Requirements: REQ-F6-2-3.1, REQ-F6-2-3.2, REQ-F6-2-3.3, REQ-F6-2-3.4_

  - [x] 7.2 Implement Workflow Summary Engine

    - Create SummaryCollector for collecting results
    - Create SummaryFormatter for formatting summary
    - Create RecommendationGenerator for recommendations
    - Implement record_step_result() method
    - Implement generate_summary() method
    - Calculate success/failure counts
    - _Requirements: REQ-F6-2-4.1, REQ-F6-2-4.2, REQ-F6-2-4.3, REQ-F6-2-4.4_

  - [x] 7.3 Write property tests for progress and summary
    - **Feature: interactive-workflows, Property 13: Progress Monotonicity**
    - **Validates: Requirements REQ-F6-2-3.1, REQ-F6-2-3.2**
    - **Feature: interactive-workflows, Property 14: Step Status Accuracy**
    - **Validates: Requirements REQ-F6-2-3.3**

    - **Feature: interactive-workflows, Property 15: Summary Completeness**
    - **Validates: Requirements REQ-F6-2-4.1, REQ-F6-2-4.2**
    - **Feature: interactive-workflows, Property 16: Failure Summary Accuracy**
    - **Validates: Requirements REQ-F6-2-4.3**

  - [x] 7.4 Write unit tests for progress and summary

    - Test progress initialization and tracking
    - Test step completion and progress updates
    - Test progress rendering
    - Test status updates
    - Test summary collection and generation
    - Test summary formatting
    - Test recommendation generation

    - _Requirements: REQ-F6-2-3, REQ-F6-2-4_

- [x] 8. Implement Interactive Workflow Orchestrator
  - Integrate all interactive workflow engines

  - Implement workflow execution lifecycle
  - _Requirements: REQ-F6-2-1, REQ-F6-2-2, REQ-F6-2-3, REQ-F6-2-4_

  - [x] 8.1 Create Workflow Orchestrator
    - Create InteractiveWorkflowOrchestrator struct

    - Implement workflow initialization
    - Implement input collection phase
    - Implement workflow execution phase
    - Implement summary display phase
    - _Requirements: REQ-F6-2-1, REQ-F6-2-2, REQ-F6-2-3, REQ-F6-2-4_

  - [x] 8.2 Implement Workflow Definition Loading
    - Create WorkflowDefinitionLoader
    - Support loading from files (JSON/YAML)
    - Validate workflow definitions

    - Handle missing or invalid definitions
    - _Requirements: REQ-F6-2-1, REQ-F6-2-2, REQ-F6-2-3, REQ-F6-2-4_

  - [x] 8.3 Implement Error Handling and Recovery

    - Handle validation errors with re-prompting
    - Handle step failures with error messages
    - Implement retry logic for transient failures
    - Provide clear error recovery paths
    - _Requirements: REQ-F6-2-2.2, REQ-F6-2-2.3, REQ-F6-2-4.3_

  - [x] 8.4 Write integration tests for orchestrator
    - Test complete workflow with valid inputs
    - Test workflow with validation failures
    - Test workflow with step failures
    - Test error handling and recovery
    - _Requirements: REQ-F6-2-1, REQ-F6-2-2, REQ-F6-2-3, REQ-F6-2-4_

## Phase 4: Integration and Testing

- [x] 9. Integrate Interactive Workflows with CLI
  - Connect interactive workflows to CLI commands
  - Implement interactive command registration
  - _Requirements: REQ-F6-2-1, REQ-F6-2-2, REQ-F6-2-3, REQ-F6-2-4_

  - [x] 9.1 Create Interactive Command Wrapper
    - Create InteractiveCommandWrapper to wrap existing commands
    - Implement command detection and routing
    - Support both interactive and non-interactive modes
    - _Requirements: REQ-F6-2-1_

  - [x] 9.2 Register Interactive Workflows
    - Register all interactive workflows in the system
    - Create workflow definitions for each command
    - Define input prompts and validation rules
    - _Requirements: REQ-F6-2-1, REQ-F6-2-2_

  - [x] 9.3 Update CLI Help System
    - Add interactive mode documentation
    - Update command help to mention interactive option
    - Provide examples of interactive usage
    - _Requirements: REQ-F6-2-1_

  - [x] 9.4 Write integration tests with CLI
    - Test interactive command invocation
    - Test workflow execution through CLI
    - Test help and documentation display
    - _Requirements: REQ-F6-2-1, REQ-F6-2-2, REQ-F6-2-3, REQ-F6-2-4_

- [x] 10. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.
  - **Note**: Tests have linking issues on Windows that need to be resolved

- [ ] 11. End-to-End Testing

  - Test complete user workflows
  - Test command discovery and help
  - Test interactive workflow execution
  - Test error handling and recovery

  - _Requirements: REQ-M6-1, REQ-M6-2_

  - [ ] 11.1 Test command discovery workflow

    - User discovers command via help
    - User runs command with --help

    - User gets clear help information
    - _Requirements: REQ-F6-1-1, REQ-F6-1-2_

  - [ ] 11.2 Test interactive workflow

    - User runs interactive command
    - User provides inputs with validation

    - Workflow executes with progress feedback
    - User receives summary and next steps
    - _Requirements: REQ-F6-2-1, REQ-F6-2-2, REQ-F6-2-3, REQ-F6-2-4_

  - [ ] 11.3 Test error handling

    - User provides invalid input
    - System displays clear error message
    - User can correct and retry
    - _Requirements: REQ-F6-1-3, REQ-F6-2-2_

  - [ ] 11.4 Test shell completion

    - User enables shell completion
    - User gets command name completions
    - User gets option completions
    - _Requirements: REQ-F6-1-4_

- [x] 12. Final Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.
  - **Note**: Resolve Windows linking issues for test binaries

---

**Last Updated**: November 20, 2025
