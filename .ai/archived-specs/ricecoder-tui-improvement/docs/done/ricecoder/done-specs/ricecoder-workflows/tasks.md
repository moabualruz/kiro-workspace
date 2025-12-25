# Ricecoder Agentic Workflows - Tasks

**Status**: ✅ COMPLETE

**Date**: December 4, 2025

**Phase**: Beta

**Completion Date**: December 4, 2025

---

## Implementation Plan

- [x] 1. Set up ricecoder-workflows crate

  - Create new crate in `crates/ricecoder-workflows/`
  - Add to workspace `Cargo.toml`
  - Set up dependencies (serde_yaml, thiserror, async-trait, tokio)
  - Create module structure (models, parser, engine, state, error)
  - _Requirements: 1.1, 1.2_

- [x] 2. Implement core data models

  - [x] 2.1 Create Workflow, WorkflowStep, and StepType models

    - Define `Workflow` struct with id, name, description, steps, config
    - Define `WorkflowStep` struct with id, name, step_type, config, dependencies, approval_required, on_error
    - Define `StepType` enum: Agent, Command, Condition, Parallel, Approval
    - _Requirements: 1.1, 1.2_

  - [x] 2.2 Create state and result models

    - Define `WorkflowState` struct with workflow_id, status, current_step, completed_steps, step_results
    - Define `WorkflowStatus` enum: Pending, Running, WaitingApproval, Completed, Failed, Cancelled
    - Define `StepResult` struct with status, output, error, duration
    - Define `StepStatus` enum: Pending, Running, Completed, Failed, Skipped
    - _Requirements: 2.1, 2.2_

  - [x] 2.3 Create error handling models

    - Define `ErrorAction` enum: Fail, Retry, Skip, Rollback
    - Define `WorkflowError` with explicit error types (NotFound, Invalid, StepFailed, ApprovalTimeout, StateError)
    - _Requirements: 1.3, 2.3_

  - [x] 2.4 Create parameter and configuration models

    - Define `WorkflowConfig` struct for workflow-level configuration
    - Define `StepConfig` struct for step-level configuration
    - Define `Parameter` struct for workflow parameters
    - _Requirements: 1.5_

- [x] 3. Implement WorkflowParser

  - [x] 3.1 Create YAML parser for workflow definitions

    - Parse YAML into Workflow struct
    - Handle nested step configurations
    - Resolve step references and dependencies
    - _Requirements: 1.1_

  - [x] 3.2 Implement workflow validation

    - Validate required fields (id, name, steps)
    - Validate step dependencies (no missing references)
    - Detect circular dependencies in step execution order
    - Validate parameter references
    - _Requirements: 1.6_

  - [x] 3.3 Write property test for parsing round trip

    - **Feature: ricecoder-workflows, Property 1: Workflow Parsing Round Trip**
    - **Validates: Requirements 1.1**

  - [x] 3.4 Write property test for validation

    - **Feature: ricecoder-workflows, Property 6: Workflow Validation**
    - **Validates: Requirements 1.6**

- [x] 4. Implement WorkflowEngine

  - [x] 4.1 Create WorkflowEngine struct

    - Central coordinator for workflow execution
    - Manage workflow lifecycle (create, start, pause, resume, cancel)
    - Track active workflows
    - _Requirements: 1.2_

  - [x] 4.2 Implement step execution orchestration

    - Execute steps in dependency order
    - Handle step dependencies and waiting
    - Manage step context and results
    - _Requirements: 1.2_

  - [x] 4.3 Implement dependency resolution

    - Build execution order from dependency graph
    - Detect and report circular dependencies
    - Wait for dependencies before executing step
    - _Requirements: 1.2_

- [x] 5. Implement conditional execution

  - [x] 5.1 Implement ConditionStep evaluation

    - Evaluate conditions based on previous step results
    - Branch to then-steps or else-steps
    - Support nested conditions
    - _Requirements: 1.2_

  - [x] 5.2 Write property test for conditional branching

    - **Feature: ricecoder-workflows, Property 2: Conditional Branching Correctness**
    - **Validates: Requirements 1.2**

- [x] 6. Implement error handling and recovery

  - [x] 6.1 Implement ErrorHandler

    - Catch step execution errors
    - Apply error actions (retry, skip, fail, rollback)
    - Track error history
    - _Requirements: 1.3_

  - [x] 6.2 Implement retry logic with exponential backoff

    - Retry failed steps up to max_attempts
    - Apply exponential backoff between retries
    - Track retry history
    - _Requirements: 1.3_

  - [x] 6.3 Implement rollback capability

    - Track rollback steps for each executed step
    - Execute rollback steps in reverse order on failure
    - Restore workflow state after rollback
    - _Requirements: 1.3, 2.4_

  - [x] 6.4 Implement error capture and reporting

    - Capture error type, message, and stack trace
    - Store error details in StepResult
    - Include error context in logs
    - _Requirements: 2.3_

  - [x] 6.5 Write property test for error action execution

    - **Feature: ricecoder-workflows, Property 3: Error Action Execution**
    - **Validates: Requirements 1.3**

  - [x] 6.6 Write property test for error capture

    - **Feature: ricecoder-workflows, Property 9: Error Capture**
    - **Validates: Requirements 2.3**

  - [x] 6.7 Write property test for workflow recovery

    - **Feature: ricecoder-workflows, Property 10: Workflow Recovery**
    - **Validates: Requirements 2.4**

- [x] 7. Implement approval gates

  - [x] 7.1 Implement ApprovalGate

    - Request approval with message and timeout
    - Wait for approval response (approve/reject)
    - Handle approval timeout
    - _Requirements: 1.4_

  - [x] 7.2 Implement approval enforcement

    - Block step execution until approval received
    - Store approval decision in step result
    - Support approval with comments
    - _Requirements: 1.4_

  - [x] 7.3 Write property test for approval enforcement

    - **Feature: ricecoder-workflows, Property 4: Approval Gate Enforcement**
    - **Validates: Requirements 1.4**

- [x] 8. Implement parameter substitution

  - [x] 8.1 Implement parameter parsing and validation

    - Extract parameters from workflow definition
    - Validate parameter types and values
    - Support default parameter values
    - _Requirements: 1.5_

  - [x] 8.2 Implement parameter substitution in step configs

    - Replace parameter references (${param_name}) in step configurations
    - Handle nested parameter references
    - Validate all parameters are provided at execution time
    - _Requirements: 1.5_

  - [x] 8.3 Write property test for parameter substitution

    - **Feature: ricecoder-workflows, Property 5: Parameter Substitution**
    - **Validates: Requirements 1.5**

- [x] 9. Implement state management and persistence

  - [x] 9.1 Implement StateManager

    - Create workflow state
    - Update state as steps execute
    - Persist state to storage
    - Load state from storage
    - _Requirements: 2.1_

  - [x] 9.2 Implement state persistence to disk

    - Save workflow state to JSON/YAML files
    - Load workflow state on restart
    - Handle corrupted state files gracefully
    - Validate state integrity
    - _Requirements: 2.1_

  - [x] 9.3 Implement pause/resume functionality

    - Pause workflow execution at current step
    - Resume workflow from paused step
    - Prevent re-execution of completed steps
    - _Requirements: 2.2_

  - [x] 9.4 Write property test for state persistence

    - **Feature: ricecoder-workflows, Property 7: State Persistence**
    - **Validates: Requirements 2.1**

  - [x] 9.5 Write property test for pause and resume

    - **Feature: ricecoder-workflows, Property 8: Pause and Resume**
    - **Validates: Requirements 2.2**

- [x] 10. Implement progress tracking and status reporting

  - [x] 10.1 Implement ProgressTracker

    - Track step progress (started, completed, failed)
    - Calculate overall progress percentage (0-100)
    - Estimate completion time based on step durations
    - _Requirements: 2.5_

  - [x] 10.2 Implement status reporting

    - Report current executing step
    - Report progress percentage
    - Report estimated completion time
    - Provide real-time status updates
    - _Requirements: 2.5_

  - [x] 10.3 Implement activity logging

    - Log step starts and completions with timestamps
    - Log errors and state transitions
    - Include context in all log entries
    - _Requirements: 2.6_

  - [x] 10.4 Write property test for status reporting

    - **Feature: ricecoder-workflows, Property 11: Status Reporting**
    - **Validates: Requirements 2.5**

  - [x] 10.5 Write property test for activity logging

    - **Feature: ricecoder-workflows, Property 12: Activity Logging**
    - **Validates: Requirements 2.6**

- [x] 11. Implement risk scoring and assessment

  - [x] 11.1 Implement risk score calculation

    - Calculate risk score (0-100) for each step
    - Consider impact (data loss potential), reversibility (ability to undo), complexity (dependencies)
    - Store risk score in step metadata
    - _Requirements: 3.1, 3.2_

  - [x] 11.2 Implement high-risk approval requirement
    - Block execution of high-risk steps (score > threshold)
    - Require explicit approval before execution
    - Store approval decision with risk assessment
    - _Requirements: 3.3_

  - [x] 11.3 Implement safety constraints
    - Apply execution timeouts to high-risk operations
    - Apply resource limits (memory, CPU, file handles)
    - Maintain rollback capability for all high-risk steps
    - _Requirements: 3.4_

  - [x] 11.4 Implement risk assessment reporting
    - Generate risk assessment report for completed workflows
    - Include risk scores for all steps
    - Include all approval decisions
    - Include safety constraint violations (if any)
    - _Requirements: 3.5_

  - [x] 11.5 Write property test for risk score calculation

    - **Feature: ricecoder-workflows, Property 13: Risk Score Calculation**
    - **Validates: Requirements 3.1**

  - [x] 11.6 Write property test for risk factor consideration
    - **Feature: ricecoder-workflows, Property 14: Risk Factor Consideration**
    - **Validates: Requirements 3.2**

  - [x] 11.7 Write property test for high-risk approval requirement
    - **Feature: ricecoder-workflows, Property 15: High-Risk Approval Requirement**
    - **Validates: Requirements 3.3**

  - [x] 11.8 Write property test for safety constraints
    - **Feature: ricecoder-workflows, Property 16: Safety Constraints Application**

    - **Validates: Requirements 3.4**

  - [x] 11.9 Write property test for risk assessment report

    - **Feature: ricecoder-workflows, Property 17: Risk Assessment Report Generation**
    - **Validates: Requirements 3.5**

- [x] 12. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 13. Implement step type execution handlers

  - [x] 13.1 Implement AgentStep execution handler

    - Create `agent_executor.rs` module for agent step execution
    - Implement execution logic that delegates to ricecoder-agents API
    - Pass step configuration to agent
    - Capture agent output and errors
    - Handle agent timeouts and cancellation
    - _Requirements: 1.2_

  - [x] 13.2 Implement CommandStep execution handler

    - Create `command_executor.rs` module for command step execution
    - Execute shell commands with proper error handling
    - Capture command output and exit code
    - Handle command timeouts
    - Support environment variable substitution
    - _Requirements: 1.2_

  - [x] 13.3 Implement ParallelStep execution handler

    - Create `parallel_executor.rs` module for parallel step execution
    - Execute multiple steps concurrently using tokio tasks
    - Respect max_concurrency limit from workflow config
    - Wait for all parallel steps to complete
    - Aggregate results from parallel steps
    - _Requirements: 1.2_

  - [x] 13.4 Integrate step type handlers into StepExecutor

    - Update `StepExecutor::execute_step` to dispatch to appropriate handler based on step type
    - Handle Agent, Command, Condition, Parallel, and Approval step types
    - Ensure error handling and state management work correctly
    - _Requirements: 1.2_

  - [x] 13.5 Write integration tests for step type execution

    - Test agent step execution with mock agents
    - Test command step execution with shell commands
    - Test parallel step execution with concurrent steps
    - Test error handling for each step type
    - _Requirements: 1.2_

- [x] 14. Integration with ricecoder-storage

  - [x] 14.1 Integrate StateManager with StorageManager

    - Use ricecoder-storage for persisting workflow state
    - Load workflow state from storage on restart
    - Handle storage errors gracefully
    - _Requirements: 2.1_

- [x] 15. Final integration tests

  - [x] 15.1 Write integration tests for full workflow execution

    - Test multi-step workflows with dependencies
    - Test error handling and recovery
    - Test approval gates
    - _Requirements: 1.1, 1.2, 1.3, 1.4_

  - [x] 15.2 Write integration tests for pause/resume workflows
    - Test pausing and resuming workflows
    - Test state persistence across restarts
    - _Requirements: 2.1, 2.2_

  - [x] 15.3 Write integration tests for risk-scored execution

    - Test risk scoring and approval requirements
    - Test safety constraints
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5_

- [x] 16. Final checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

---

## Wiki Documentation Tasks

When this feature is complete, create and update wiki documentation:

- [x] Create Feature Guide Page

  - Location: `projects/ricecoder/wiki/Workflows-Execution.md`
  - Content: Overview, usage, configuration, examples, troubleshooting
  - Link from [Home](../../projects/ricecoder/wiki/Home.md)
  - _Requirements: Requirement 4_

- [x] Update Development Roadmap

  - File: `projects/ricecoder/wiki/Development-Roadmap.md`
  - Mark feature as complete (✅)
  - Update status from 📋 Planned to ✅ Complete
  - Update timeline if needed
  - Add link to feature guide
  - _Requirements: Requirement 4_

- [x] Update Project Status

  - File: `projects/ricecoder/wiki/Project-Status.md`
  - Update feature status table to mark Workflows as complete
  - Update metrics and statistics
  - Update success criteria
  - _Requirements: Requirement 4_

- [x] Update Home Page

  - File: `projects/ricecoder/wiki/Home.md`
  - Add link to feature guide in Phase 2 section
  - Update latest news if applicable
  - _Requirements: Requirement 4_

- [x] Update Main README

  - File: `projects/ricecoder/README.md`
  - Update development status
  - Update feature checklist to mark Workflows as complete
  - Update phase completion info
  - _Requirements: Requirement 4_

- [x] Commit Wiki Updates

  - Commit message: "Document Workflows & Execution in wiki"
  - Include link to feature guide
  - _Requirements: Requirement 4_
