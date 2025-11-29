# M6-2: Interactive Workflows — Implementation Plan

## Overview

This implementation plan breaks down the Interactive Workflows feature into actionable coding tasks. Each task builds incrementally on previous tasks, starting with core infrastructure and progressing through component implementation, integration, and testing.

## Implementation Tasks

- [x] 1. Set up project structure and core interfaces

  - Create directory structure for interactive workflows components
  - Define trait interfaces for all engines (Prompt, Validation, Progress, Summary)
  - Set up error types and result types
  - Create module organization
  - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

  - [x] 1.1 Create core module structure

    - Create `src/cli/interactive/mod.rs`
    - Create `src/cli/interactive/prompt_engine.rs`
    - Create `src/cli/interactive/validation_engine.rs`
    - Create `src/cli/interactive/progress_engine.rs`
    - Create `src/cli/interactive/summary_engine.rs`
    - Create `src/cli/interactive/errors.rs`
    - Create `src/cli/interactive/models.rs`
    - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

  - [x] 1.2 Define trait interfaces

    - Define `InputPromptEngine` trait with methods for prompting and input reading
    - Define `InputValidationEngine` trait with validation methods
    - Define `ProgressFeedbackEngine` trait for progress tracking
    - Define `WorkflowSummaryEngine` trait for summary generation
    - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

  - [x] 1.3 Define error types and models

    - Create error enums: `PromptError`, `ValidationError`, `ProgressError`, `SummaryError`
    - Create data models: `InputPrompt`, `ValidationRules`, `ProgressState`, `WorkflowSummary`
    - Create `InputType` enum for different input types
    - Create `Constraints` struct for validation constraints
    - _Requirements: F6-2-2, F6-2-3, F6-2-4_

  - [x] 1.4 Write unit tests for module structure

    - Test that all modules compile and export correctly
    - Test error type creation and display
    - Test model struct creation and serialization
    - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

- [x] 2. Implement Input Prompt Engine

  - Implement the prompt rendering and input collection functionality
  - Support multiple input types (text, number, choice, etc.)
  - Display clear prompts with descriptions and formats
  - Handle optional fields and default values
  - _Requirements: F6-2-1.1, F6-2-1.2, F6-2-1.3_

  - [x] 2.1 Implement prompt rendering

    - Create `PromptRenderer` struct to format and display prompts
    - Implement display of field name, description, and format
    - Implement display of optional indicator and default values
    - Support different terminal output styles
    - _Requirements: F6-2-1.1, F6-2-1.2_

  - [x] 2.2 Implement input reading

    - Create `InputReader` struct to read user input from stdin
    - Handle different input types (text, number, choice)
    - Support multiline input for text fields
    - Handle EOF and interrupt signals gracefully
    - _Requirements: F6-2-1.1_

  - [x] 2.3 Implement InputPromptEngine

    - Implement `prompt_for_input` method combining renderer and reader
    - Implement `display_prompt` method for showing prompts
    - Implement `read_input` method for collecting input
    - Handle input type conversions
    - _Requirements: F6-2-1.1, F6-2-1.2, F6-2-1.3_

  - [x] 2.4 Write unit tests for prompt engine

    - Test prompt rendering with various field types
    - Test input reading with different input values
    - Test optional field handling
    - Test default value application
    - **Property 8: Prompt Format Display**
    - **Validates: Requirements F6-2-1.1, F6-2-1.2**

- [x] 3. Implement Input Validation Engine

  - Implement validation logic for all constraint types
  - Generate clear error messages for validation failures
  - Support re-prompting on validation failure
  - _Requirements: F6-2-2.1, F6-2-2.2, F6-2-2.3, F6-2-2.4_

  - [x] 3.1 Implement type checking

    - Create `TypeChecker` struct for validating input types
    - Implement type checking for Text, Number, Path, Choice, Email, Url
    - Generate type-specific error messages
    - _Requirements: F6-2-2.4_

  - [x] 3.2 Implement constraint validation

    - Create `ConstraintValidator` struct for checking constraints
    - Implement length constraint checking (min/max)
    - Implement pattern matching for format validation
    - Implement allowed values checking
    - _Requirements: F6-2-2.4_

  - [x] 3.3 Implement error message generation

    - Create `ErrorMessageGenerator` for user-friendly error messages
    - Generate messages explaining what is wrong
    - Provide suggestions for correction
    - Support multiple languages (future enhancement)
    - _Requirements: F6-2-2.2_

  - [x] 3.4 Implement InputValidationEngine

    - Implement `validate_input` method combining all validators
    - Implement `check_type` method for type validation
    - Implement `check_constraints` method for constraint validation
    - Implement `format_error_message` method
    - _Requirements: F6-2-2.1, F6-2-2.2, F6-2-2.3, F6-2-2.4_

  - [x] 3.5 Write unit tests for validation engine

    - Test type validation for all input types
    - Test constraint validation (length, pattern, values)
    - Test error message generation
    - Test validation idempotence
    - **Property 1: Input Validation Consistency**
    - **Validates: Requirements F6-2-2.1, F6-2-2.4**
    - **Property 2: Validation Error Clarity**
    - **Validates: Requirements F6-2-2.2**

- [x] 4. Implement Progress Feedback Engine

  - Implement progress tracking and display
  - Show current step and progress indication
  - Display step status (success/failure)
  - Provide periodic updates for long-running operations
  - _Requirements: F6-2-3.1, F6-2-3.2, F6-2-3.3, F6-2-3.4_

  - [x] 4.1 Implement step tracker

    - Create `StepTracker` struct to track workflow progress
    - Maintain state of current step and completed steps
    - Track step start/end times
    - Store step results
    - _Requirements: F6-2-3.1, F6-2-3.2_

  - [x] 4.2 Implement progress renderer

    - Create `ProgressRenderer` struct to display progress
    - Implement progress bar or step indicator display
    - Show current step name and number
    - Show completed/total steps
    - _Requirements: F6-2-3.1, F6-2-3.2_

  - [x] 4.3 Implement status updater

    - Create `StatusUpdater` struct to update step status
    - Display success/failure status for each step
    - Show status messages and details
    - Handle status transitions
    - _Requirements: F6-2-3.3_

  - [x] 4.4 Implement ProgressFeedbackEngine

    - Implement `start_workflow` method to initialize progress
    - Implement `start_step` method to begin step tracking
    - Implement `update_step_status` method to update status
    - Implement `complete_step` method to mark step complete
    - Implement `complete_workflow` method to finalize progress
    - _Requirements: F6-2-3.1, F6-2-3.2, F6-2-3.3, F6-2-3.4_

  - [x] 4.5 Write unit tests for progress engine

    - Test progress initialization and tracking
    - Test step completion and progress updates
    - Test progress rendering
    - Test status updates
    - **Property 4: Progress Monotonicity**
    - **Validates: Requirements F6-2-3.1, F6-2-3.2**
    - **Property 5: Step Status Accuracy**
    - **Validates: Requirements F6-2-3.3**

- [x] 5. Implement Workflow Summary Engine

  - Implement summary collection and generation
  - Calculate success/failure counts
  - Format summary for display
  - Generate recommendations
  - _Requirements: F6-2-4.1, F6-2-4.2, F6-2-4.3, F6-2-4.4_

  - [x] 5.1 Implement summary collector

    - Create `SummaryCollector` struct to collect step results
    - Record step name, status, duration, and details
    - Calculate overall workflow status
    - _Requirements: F6-2-4.1, F6-2-4.2, F6-2-4.3_

  - [x] 5.2 Implement summary formatter

    - Create `SummaryFormatter` struct to format summary for display
    - Format workflow name, start/end time, duration
    - Format step results with status and details
    - Format success/failure counts
    - _Requirements: F6-2-4.1, F6-2-4.2_

  - [x] 5.3 Implement recommendation generator

    - Create `RecommendationGenerator` struct to generate next steps
    - Generate recommendations based on workflow status
    - Provide troubleshooting suggestions for failures
    - Suggest related workflows or actions
    - _Requirements: F6-2-4.4_

  - [x] 5.4 Implement WorkflowSummaryEngine

    - Implement `record_step_result` method to collect results
    - Implement `generate_summary` method to create summary
    - Implement `format_summary` method to format for display
    - Implement `generate_recommendations` method
    - _Requirements: F6-2-4.1, F6-2-4.2, F6-2-4.3, F6-2-4.4_

  - [x] 5.5 Write unit tests for summary engine

    - Test summary collection and generation
    - Test summary formatting
    - Test recommendation generation
    - Test success and failure scenarios
    - **Property 6: Summary Completeness**
    - **Validates: Requirements F6-2-4.1, F6-2-4.2**
    - **Property 7: Failure Summary Accuracy**
    - **Validates: Requirements F6-2-4.3**

- [x] 6. Implement Interactive Workflow Orchestrator

  - Integrate all engines into a cohesive workflow system
  - Implement workflow definition loading
  - Orchestrate the complete interactive workflow
  - Handle errors and edge cases
  - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

  - [x] 6.1 Create workflow orchestrator

    - Create `InteractiveWorkflowOrchestrator` struct
    - Implement workflow initialization
    - Implement input collection phase
    - Implement workflow execution phase
    - Implement summary display phase
    - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

  - [x] 6.2 Implement workflow definition loading

    - Create `WorkflowDefinitionLoader` to load workflow definitions
    - Support loading from files (JSON/YAML)
    - Validate workflow definitions
    - Handle missing or invalid definitions
    - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

  - [x] 6.3 Implement error handling and recovery

    - Handle validation errors with re-prompting
    - Handle step failures with error messages
    - Implement retry logic for transient failures
    - Provide clear error recovery paths
    - _Requirements: F6-2-2.2, F6-2-2.3, F6-2-4.3_

  - [x] 6.4 Write integration tests for orchestrator

    - Test complete workflow with valid inputs
    - Test workflow with validation failures
    - Test workflow with step failures
    - Test error handling and recovery
    - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

- [x] 7. Integrate with CLI Command System

  - Connect interactive workflows to CLI commands
  - Implement interactive command registration
  - Add interactive mode to existing commands
  - Update help and documentation
  - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

  - [x] 7.1 Create interactive command wrapper

    - Create `InteractiveCommandWrapper` to wrap existing commands
    - Implement command detection and routing
    - Support both interactive and non-interactive modes
    - _Requirements: F6-2-1_

  - [x] 7.2 Register interactive workflows

    - Register all interactive workflows in the system
    - Create workflow definitions for each command
    - Define input prompts and validation rules
    - _Requirements: F6-2-1, F6-2-2_

  - [x] 7.3 Update CLI help system

    - Add interactive mode documentation
    - Update command help to mention interactive option
    - Provide examples of interactive usage
    - _Requirements: F6-2-1_

  - [x] 7.4 Write integration tests with CLI

    - Test interactive command invocation
    - Test workflow execution through CLI
    - Test help and documentation display
    - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

- [x] 8. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 9. Implement Property-Based Tests

  - Implement comprehensive property-based tests for all engines
  - Verify correctness properties across all inputs
  - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

  - [x] 9.1 Write property test for input validation consistency

    - **Property 1: Input Validation Consistency**
    - **Validates: Requirements F6-2-2.1, F6-2-2.4**
    - Generate random inputs and validation rules
    - Verify validation produces consistent results
    - Test with 100+ iterations

  - [x] 9.2 Write property test for validation error clarity

    - **Property 2: Validation Error Clarity**
    - **Validates: Requirements F6-2-2.2**
    - Generate invalid inputs
    - Verify error messages are non-empty and actionable
    - Test with 100+ iterations

  - [x] 9.3 Write property test for re-prompting behavior

    - **Property 3: Re-prompt on Validation Failure**
    - **Validates: Requirements F6-2-2.3**
    - Simulate invalid input followed by valid input
    - Verify system re-prompts rather than aborting
    - Test with 100+ iterations

  - [x] 9.4 Write property test for progress monotonicity

    - **Property 4: Progress Monotonicity**
    - **Validates: Requirements F6-2-3.1, F6-2-3.2**
    - Generate random workflow steps
    - Verify completed steps never decrease
    - Test with 100+ iterations

  - [x] 9.5 Write property test for step status accuracy

    - **Property 5: Step Status Accuracy**
    - **Validates: Requirements F6-2-3.3**
    - Execute random workflow steps
    - Verify displayed status matches actual result
    - Test with 100+ iterations

  - [x] 9.6 Write property test for summary completeness

    - **Property 6: Summary Completeness**
    - **Validates: Requirements F6-2-4.1, F6-2-4.2**
    - Generate random workflow executions
    - Verify summary includes all steps
    - Test with 100+ iterations

  - [x] 9.7 Write property test for failure summary accuracy

    - **Property 7: Failure Summary Accuracy**
    - **Validates: Requirements F6-2-4.3**
    - Generate workflows with failures
    - Verify summary correctly identifies failed step
    - Test with 100+ iterations

  - [x] 9.8 Write property test for prompt format display

    - **Property 8: Prompt Format Display**
    - **Validates: Requirements F6-2-1.1, F6-2-1.2**
    - Generate random input prompts
    - Verify field name and format are displayed
    - Test with 100+ iterations

- [x] 10. Final Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 11. Documentation and Examples

  - Create user documentation for interactive workflows
  - Provide examples of interactive command usage
  - Document workflow definition format
  - Create troubleshooting guide
  - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

  - [x] 11.1 Create user documentation

    - Document how to use interactive commands
    - Explain input prompts and validation
    - Explain progress feedback
    - Explain workflow summary
    - _Requirements: F6-2-1, F6-2-2, F6-2-3, F6-2-4_

  - [x] 11.2 Create workflow definition guide

    - Document workflow definition format
    - Provide examples of workflow definitions
    - Explain input prompt configuration
    - Explain validation rules configuration
    - _Requirements: F6-2-1, F6-2-2_

  - [x] 11.3 Create troubleshooting guide

    - Document common issues and solutions
    - Provide error message reference
    - Explain validation error messages
    - Provide recovery procedures
    - _Requirements: F6-2-2, F6-2-4_

---

**Last Updated**: November 20, 2025
