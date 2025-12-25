# Ricecoder Modes - Tasks

**Status**: TASKS PHASE

**Date**: December 4, 2025

**Phase**: Beta (1b)

---

## Implementation Plan

- [x] 1. Set up ricecoder-modes crate and core infrastructure

  - Create new crate structure with proper module organization
  - Define mode traits, types, and data models
  - _Requirements: 1.1, 2.1, 3.1, 4.1_

  - [x] 1.1 Create ricecoder-modes crate and module structure

    - Create `crates/ricecoder-modes/` directory with Cargo.toml
    - Add to workspace members in root Cargo.toml
    - Create module structure: `src/lib.rs`, `src/mode.rs`, `src/models.rs`, `src/manager.rs`, `src/error.rs`
    - Set up dependencies: serde, thiserror, async-trait, tokio
    - _Requirements: 1.1, 2.1, 3.1, 4.1_

  - [x] 1.2 Define Mode trait and core types

    - Define `Mode` trait with id, name, description, system_prompt, process, capabilities, can_execute, constraints methods
    - Create `Operation` enum for operation validation (GenerateCode, ModifyFile, ExecuteCommand, RunTests, ValidateQuality, AnswerQuestion)
    - Create `ModeConstraints` struct with allow_file_operations, allow_command_execution, allow_code_generation, require_specs, auto_think_more_threshold
    - Create `Capability` enum with all mode capabilities
    - _Requirements: 1.1, 2.1_

  - [x] 1.3 Create comprehensive data models

    - `ModeContext` with session, project, think_more config, conversation history
    - `ModeResponse` with content, actions, suggestions, metadata, summary
    - `ModeAction` enum with all operation types
    - `ModeConfig` with temperature, max_tokens, system_prompt, capabilities, constraints
    - `ThinkMoreConfig` with enabled, depth, timeout, auto_enable
    - `ResponseMetadata` with mode, think_more_used, thinking_content, tokens_used, duration, changes_summary
    - _Requirements: 1.2, 2.2, 3.2_

  - [x] 1.4 Create ModeManager

    - Central coordinator for mode lifecycle
    - Manage current mode state and transitions
    - Coordinate with session context
    - Support mode registration and lookup
    - _Requirements: 1.3_

  - [x] 1.5 Write unit tests for core types

    - Test Mode trait implementation
    - Test data model serialization/deserialization
    - Test ModeManager initialization and state management
    - Test error handling
    - _Requirements: 1.1, 1.2, 1.3_

- [x] 2. Implement Code Mode

  - Implement code generation and execution mode with full capabilities
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5_

  - [x] 2.1 Implement CodeMode struct and Mode trait

    - Create `CodeMode` struct with test_runner and quality_validator references
    - Implement `Mode` trait with code-specific capabilities
    - Implement `can_execute` to allow code operations
    - Implement `constraints` to enable file operations and command execution
    - _Requirements: 1.1_

  - [x] 2.2 Implement code generation and file operations

    - Generate code from specifications
    - Create and modify files
    - Track file changes
    - _Requirements: 1.2_

  - [x] 2.3 Implement test execution

    - Run tests after code generation
    - Capture test results
    - Report test failures
    - _Requirements: 1.3_

  - [x] 2.4 Implement quality validation

    - Validate code quality against workspace standards
    - Report quality issues
    - Suggest improvements
    - _Requirements: 1.4_

  - [x] 2.5 Implement change summary

    - Generate summary of all changes
    - Include file counts, test results, quality issues
    - Provide actionable feedback
    - _Requirements: 1.5_

  - [x] 2.6 Write property test for capability activation

    - **Feature: ricecoder-modes, Property 1: Mode Capability Activation**
    - **Validates: Requirements 1.1**
    - Verify Code Mode activates all declared capabilities

  - [x] 2.7 Write property test for code mode execution pipeline

    - **Feature: ricecoder-modes, Property 4: Code Mode Execution Pipeline**
    - **Validates: Requirements 1.2, 1.3, 1.4, 1.5**
    - Generate random specs, verify complete pipeline execution

  - [x] 2.8 Write unit tests for Code Mode

    - Test code generation
    - Test file operations
    - Test test execution
    - Test quality validation
    - Test change summary generation
    - _Requirements: 1.1-1.5_

- [x] 3. Implement Ask Mode

  - Implement question answering mode with file operation blocking
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5_

  - [x] 3.1 Implement AskMode struct and Mode trait

    - Create `AskMode` struct with question answering capabilities
    - Implement `Mode` trait with Q&A-specific capabilities
    - Implement `can_execute` to allow only question answering
    - Implement `constraints` to block file operations and command execution
    - _Requirements: 2.1_

  - [x] 3.2 Implement question answering

    - Answer questions clearly
    - Provide explanations
    - Include code examples in responses
    - _Requirements: 2.3, 2.4_

  - [x] 3.3 Implement file operation blocking

    - Reject file modification operations
    - Reject command execution
    - Provide clear error messages
    - _Requirements: 2.2_

  - [x] 3.4 Write property test for ask mode file protection

    - **Feature: ricecoder-modes, Property 2: Ask Mode File Protection**
    - **Validates: Requirements 2.2**
    - Attempt file operations in Ask Mode, verify rejection

  - [x] 3.5 Write unit tests for Ask Mode

    - Test question answering
    - Test file operation blocking
    - Test command execution blocking
    - Test code example inclusion
    - _Requirements: 2.1-2.4_

- [x] 4. Implement Vibe Mode

  - Implement free-form exploration mode with spec bypass
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

  - [x] 4.1 Implement VibeMode struct and Mode trait

    - Create `VibeMode` struct with rapid iteration capabilities
    - Implement `Mode` trait with vibe-specific capabilities
    - Implement `can_execute` to allow code operations without specs
    - Implement `constraints` to bypass spec requirements
    - _Requirements: 3.1_

  - [x] 4.2 Implement natural language code generation

    - Accept natural language input without formal specs
    - Generate code directly from descriptions
    - Support rapid iteration
    - _Requirements: 3.2, 3.3_

  - [x] 4.3 Implement spec conversion

    - Convert Vibe Mode projects to spec-driven format
    - Preserve all code and context
    - Generate initial specs from code
    - _Requirements: 3.4_

  - [x] 4.4 Implement vibe mode warnings

    - Display warnings about limitations
    - Show best practices
    - Include in all responses
    - _Requirements: 3.5_

  - [x] 4.5 Write property test for vibe mode spec bypass

    - **Feature: ricecoder-modes, Property 5: Vibe Mode Spec Bypass**
    - **Validates: Requirements 3.1, 3.2**
    - Generate random natural language input, verify code generation without specs

  - [x] 4.6 Write property test for vibe mode warnings

    - **Feature: ricecoder-modes, Property 6: Vibe Mode Warnings**
    - **Validates: Requirements 3.5**
    - Verify warnings are included in all Vibe Mode responses

  - [x] 4.7 Write unit tests for Vibe Mode

    - Test natural language code generation
    - Test rapid iteration
    - Test spec conversion
    - Test warning display
    - _Requirements: 3.1-3.5_

- [-] 5. Implement Mode Switching and Context Preservation

  - Implement mode transitions with context preservation
  - _Requirements: 2.5_

  - [x] 5.1 Implement ModeSwitcher

    - Switch between modes with validation
    - Preserve session context across switches
    - Validate mode transition rules
    - Handle context restoration
    - _Requirements: 2.5_

  - [x] 5.2 Implement context preservation

    - Save mode context before switch
    - Restore context after switch
    - Handle mode-specific data
    - Preserve conversation history
    - _Requirements: 2.5_

  - [ ] 5.3 Write property test for mode switching preservation
    - **Feature: ricecoder-modes, Property 3: Mode Context Preservation**
    - **Validates: Requirements 2.5**
    - Generate random sessions with state, switch modes, verify state is unchanged

  - [ ] 5.4 Write unit tests for mode switching
    - Test successful mode switches
    - Test invalid mode transitions
    - Test context preservation
    - _Requirements: 2.5_

- [x] 6. Implement Think More Controller

  - Implement extended thinking with auto-enable and configuration
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

  - [x] 6.1 Implement ThinkMoreController

    - Enable/disable extended thinking
    - Manage thinking depth (Light, Medium, Deep)
    - Handle thinking timeout and cancellation
    - Track thinking state and metadata
    - _Requirements: 4.1_

  - [x] 6.2 Implement thinking display

    - Display thinking process to user
    - Include thinking content in responses
    - Format thinking for readability
    - _Requirements: 4.2_

  - [x] 6.3 Implement per-task configuration

    - Support per-task Think More toggle
    - Override global settings per task
    - Store configuration in context
    - _Requirements: 4.3_

  - [x] 6.4 Implement auto-enable logic

    - Detect task complexity
    - Auto-enable Think More for complex tasks
    - Use configurable complexity threshold
    - _Requirements: 4.5_

  - [x] 6.5 Write property test for think more activation

    - **Feature: ricecoder-modes, Property 7: Think More Activation**
    - **Validates: Requirements 4.1, 4.2**
    - Enable Think More, verify thinking is activated and visible

  - [x] 6.6 Write property test for think more configuration

    - **Feature: ricecoder-modes, Property 8: Think More Configuration**
    - **Validates: Requirements 4.3**
    - Configure Think More per-task, verify settings are applied

  - [x] 6.7 Write property test for think more auto-enable

    - **Feature: ricecoder-modes, Property 9: Think More Auto-Enable**
    - **Validates: Requirements 4.5**
    - Generate complex tasks, verify Think More is auto-enabled

  - [x] 6.8 Write property test for think more performance trade-off

    - **Feature: ricecoder-modes, Property 10: Think More Performance Trade-off**
    - **Validates: Requirements 4.4**
    - Compare duration and quality with/without Think More

  - [x] 6.9 Write unit tests for Think More

    - Test enable/disable
    - Test thinking depth levels
    - Test timeout handling
    - Test configuration
    - Test auto-enable logic
    - _Requirements: 4.1-4.5_

- [x] 7. Integrate modes with TUI interface

  - Integrate modes with TUI interface
  - _Requirements: 1.1, 2.1, 3.1_

  - [x] 7.1 Implement mode indicator

    - Display current mode in TUI
    - Show mode capabilities
    - Update on mode switch
    - _Requirements: 1.1_

  - [x] 7.2 Implement mode switching UI

    - Mode selection menu
    - Quick switch shortcuts
    - Confirmation on switch
    - _Requirements: 2.1, 3.1_

  - [x] 7.3 Write unit tests for UI integration

    - Test mode indicator display
    - Test mode switching UI
    - Test keyboard shortcuts
    - _Requirements: 1.1, 2.1, 3.1_

- [x] 8. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 9. Integration Tests

  - Full mode lifecycle and interaction tests

  - [x] 9.1 Write integration test for full mode lifecycle

    - Initialize system, select mode, execute operation, switch mode, verify context
    - _Requirements: 1.1-4.5_

  - [x] 9.2 Write integration test for mode interaction with session

    - Test mode interaction with session management
    - Test context preservation across sessions
    - _Requirements: 2.5_

  - [x] 9.3 Write integration test for think more with provider

    - Test Think More integration with AI provider
    - Test thinking display and timeout
    - _Requirements: 4.1, 4.2_

  - [x] 9.4 Write integration test for error recovery

    - Test error handling and recovery
    - Test fallback behavior
    - _Requirements: 1.1-4.5_

---

## Wiki Documentation Tasks

When this feature is complete, create and update wiki documentation:

- [x] Create Feature Guide Page

  - Location: `projects/ricecoder/wiki/Modes.md`
  - Content: Overview, usage, configuration, examples, troubleshooting
  - Link from [Home](../../projects/ricecoder/wiki/Home.md)
  - Use template from [WIKI_DOCUMENTATION_TEMPLATE.md](../ricecoder/WIKI_DOCUMENTATION_TEMPLATE.md)
  - _Requirements: Requirement 9_

- [x] Update Development Roadmap

  - File: `projects/ricecoder/wiki/Development-Roadmap.md`
  - Mark feature as complete (✅)
  - Update status from 📋 Planned to ✅ Complete
  - Update timeline if needed
  - Add link to feature guide
  - _Requirements: Requirement 9_

- [x] Update Project Status

  - File: `projects/ricecoder/wiki/Project-Status.md`
  - Update feature status table
  - Update metrics and statistics
  - Update success criteria
  - _Requirements: Requirement 9_

- [x] Update Home Page

  - File: `projects/ricecoder/wiki/Home.md`
  - Add link to feature guide in Phase 2 section
  - Update latest news if applicable
  - _Requirements: Requirement 9_

- [x] Update Main README

  - File: `projects/ricecoder/README.md`
  - Update development status
  - Update feature checklist
  - Update phase completion info
  - _Requirements: Requirement 9_

- [x] Commit Wiki Updates

  - Commit message: "Document Modes in wiki"
  - Include link to feature guide
  - _Requirements: Requirement 9_
