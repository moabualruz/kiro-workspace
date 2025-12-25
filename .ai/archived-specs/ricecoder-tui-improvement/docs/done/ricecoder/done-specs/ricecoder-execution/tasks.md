# Ricecoder Execution Plans - Tasks

**Status**: TASKS PHASE

**Date**: December 4, 2025

**Phase**: Beta

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

**Note**: Much of the execution infrastructure already exists in `ricecoder-workflows` crate. This spec focuses on creating a dedicated `ricecoder-execution` crate that provides a high-level API for execution plans, integrating with existing workflows infrastructure.

---

## Implementation Plan

- [x] 1. Create ricecoder-execution crate structure

  - Create new crate at `crates/ricecoder-execution/`
  - Set up Cargo.toml with dependencies on ricecoder-workflows, ricecoder-files, ricecoder-storage
  - Create module structure: models, plan_builder, executor, test_runner, approval, error
  - Add to workspace Cargo.toml
  - _Requirements: 1.1, 1.2, 1.3_

  - [x] 1.1 Create execution data models

    - ExecutionPlan, ExecutionStep, StepAction, StepStatus
    - ExecutionResult, TestResults, TestFramework
    - RiskScore, RiskLevel, ComplexityLevel (re-export from workflows)
    - ExecutionMode (Automatic, StepByStep, DryRun)
    - _Requirements: 1.1_

  - [x] 1.2 Create ExecutionManager

    - Central coordinator wrapping WorkflowEngine
    - Lifecycle management (start, pause, resume, cancel)
    - Execution mode support (automatic, step-by-step, dry-run)
    - State persistence for pause/resume
    - _Requirements: 1.2_

- [x] 2. Plan Building and Conversion

  - Convert generation results to execution plans
  - _Requirements: 2.1-2.4_

  - [x] 2.1 Implement PlanBuilder

    - Build ExecutionPlan from generation result
    - Determine step order and dependencies
    - Calculate estimated duration and complexity
    - Support plan editing before execution
    - Use PathResolver for all file paths
    - _Requirements: 2.1_

  - [x] 2.2 Implement step creation

    - Create file steps (use ricecoder-files for validation)
    - Modify file steps (use diff from generation)
    - Delete file steps (use PathResolver)
    - Command steps (shell commands)
    - _Requirements: 2.2, 2.3_

- [x] 3. Risk Scoring Integration

  - Integrate with existing RiskScorer from workflows
  - _Requirements: 3.1-3.4_

  - [x] 3.1 Wrap RiskScorer from workflows

    - Calculate risk factors (file count, critical files, deletions, scope)
    - Determine risk level (Low, Medium, High, Critical)
    - Determine approval requirements based on risk
    - _Requirements: 3.1_

  - [x] 3.2 Implement critical file detection

    - Identify critical files (Cargo.toml, package.json, etc.)
    - Weight critical files higher in risk calculation
    - Support configurable critical file list
    - _Requirements: 3.2, 3.3_

  - [x] 3.3 Write property test for risk scoring

    - **Feature: ricecoder-execution, Property 1: Risk Score Consistency**
    - **Validates: Requirements 1.1, 1.2**

- [x] 4. Step Execution Integration

  - Integrate with existing StepExecutor from workflows
  - _Requirements: 4.1-4.4_

  - [x] 4.1 Wrap StepExecutor from workflows

    - Execute steps in order
    - Handle failures with detailed error context
    - Report progress and step status
    - Support step skipping and resumption
    - _Requirements: 4.1_

  - [x] 4.2 Implement step action handlers

    - Create file action (use ricecoder-files)
    - Modify file action (apply diffs)
    - Delete file action (use PathResolver)
    - Run command action (use CommandExecutor from workflows)
    - _Requirements: 4.2, 4.3_

- [x] 5. Test Running Integration

  - Integrate test framework detection and execution
  - _Requirements: 5.1-5.4_

  - [x] 5.1 Implement TestRunner

    - Auto-detect test framework (Rust: cargo test, TypeScript: npm test, Python: pytest)
    - Run test command and capture output
    - Parse test results and report failures
    - Support test pattern filtering
    - _Requirements: 5.1_

  - [x] 5.2 Implement test framework detection

    - Detect Rust projects (Cargo.toml)
    - Detect TypeScript projects (package.json with test script)
    - Detect Python projects (pytest.ini or setup.py)
    - Support custom test commands via configuration
    - _Requirements: 5.2, 5.3_

  - [x] 5.3 Write property test for test validation

    - **Feature: ricecoder-execution, Property 3: Test Validation**
    - **Validates: Requirements 3.1, 3.2**

- [x] 6. Approval Management Integration

  - Integrate with existing ApprovalGate from workflows
  - _Requirements: 6.1-6.3_

  - [x] 6.1 Wrap ApprovalManager from workflows

    - Request approval with plan summary
    - Track approval decisions
    - Handle approval denials
    - Enforce approval gates based on risk level
    - _Requirements: 6.1_

  - [x] 6.2 Implement approval UI integration

    - Display plan summary (steps, risk score, estimated time)
    - Show risk factors and approval requirements
    - Accept/reject UI (integrate with TUI)
    - _Requirements: 6.2, 6.3_

- [x] 7. Rollback Handling Integration

  - Integrate with existing RollbackManager from workflows
  - _Requirements: 7.1-7.4_

  - [x] 7.1 Wrap RollbackHandler from workflows

    - Track rollback actions for each step
    - Execute rollback on failure
    - Verify rollback completeness
    - Support partial rollback
    - _Requirements: 7.1_

  - [x] 7.2 Implement rollback action handlers

    - Restore file (use ricecoder-files backup)
    - Delete created file (use PathResolver)
    - Run undo command (reverse of original command)
    - _Requirements: 7.2, 7.3_

  - [x] 7.3 Write property test for rollback

    - **Feature: ricecoder-execution, Property 2: Rollback Completeness**
    - **Validates: Requirements 2.1, 2.2**

- [x] 8. Progress Reporting Integration

  - Integrate with existing ProgressTracker from workflows
  - _Requirements: 8.1-8.3_

  - [x] 8.1 Implement progress reporting

    - Report step progress (current step, total steps)
    - Report overall progress (percentage complete)
    - Estimate time remaining
    - Support progress callbacks for UI updates
    - _Requirements: 8.1, 8.2, 8.3_

- [x] 9. Execution Modes Implementation

  - Support multiple execution modes
  - _Requirements: 4.1-4.5_

  - [x] 9.1 Implement automatic mode

    - Execute all steps without user intervention
    - Skip approval gates (except Critical risk)
    - Fastest execution path
    - _Requirements: 4.1_

  - [x] 9.2 Implement step-by-step mode

    - Require approval for each step
    - Allow skipping individual steps
    - Support pause/resume between steps
    - _Requirements: 4.2, 4.3_

  - [x] 9.3 Implement dry-run mode

    - Preview all changes without applying them
    - Show what would be created, modified, deleted
    - No rollback needed (no changes made)
    - _Requirements: 4.4_

  - [x] 9.4 Implement mode persistence

    - Remember user's preferred mode in configuration
    - Support per-task mode override
    - Load from `.ricecoder/config.yaml`
    - _Requirements: 4.5_

- [x] 10. Path Resolution and File Operations

  - Ensure all file operations use PathResolver
  - _Requirements: 1.1 (critical path requirement)_

  - [x] 10.1 Integrate PathResolver

    - Use ricecoder_storage::PathResolver for all paths
    - Validate paths before operations
    - Prevent hardcoded paths
    - _Requirements: 1.1_

  - [x] 10.2 Implement file operation wrappers

    - Create file with PathResolver validation
    - Modify file with PathResolver validation
    - Delete file with PathResolver validation
    - Backup files before modification
    - _Requirements: 1.1_

  - [x] 10.3 Write property test for path resolution

    - **Feature: ricecoder-execution, Property 5: Path Resolution Consistency**
    - **Validates: Requirements 1.1**

- [x] 11. Error Handling and Validation

  - Implement comprehensive error handling
  - _Requirements: 1.1, 1.2, 1.3_

  - [x] 11.1 Define execution error types

    - PlanError (plan building failures)
    - StepError (step execution failures)
    - TestError (test failures)
    - RollbackError (rollback failures)
    - ApprovalError (approval denied)
    - Use thiserror for error definitions
    - _Requirements: 1.1_

  - [x] 11.2 Implement input validation

    - Validate execution plans
    - Validate step configurations
    - Validate file paths
    - Validate test commands
    - _Requirements: 1.2_

- [x] 12. Checkpoint - Ensure all tests pass

  - Ensure all tests pass, ask the user if questions arise.

- [x] 13. Testing

  - Unit and integration tests

  - [x] 13.1 Unit tests for plan building

    - Test PlanBuilder with various generation results
    - Test step creation for all action types
    - Test complexity calculation
    - _Requirements: 2.1, 2.2_

  - [x] 13.2 Unit tests for risk scoring

    - Test risk factor calculation
    - Test risk level determination
    - Test critical file detection
    - _Requirements: 3.1, 3.2_

  - [x] 13.3 Unit tests for step execution

    - Test step execution order
    - Test error handling
    - Test progress reporting
    - _Requirements: 4.1, 4.2_

  - [x] 13.4 Unit tests for test running

    - Test framework detection
    - Test result parsing
    - Test failure reporting
    - _Requirements: 5.1, 5.2_

  - [x] 13.5 Integration tests for full execution

    - Test complete execution flow
    - Test approval flow
    - Test rollback on failure
    - Test pause/resume
    - _Requirements: 1.2, 4.1, 7.1_

---

## Wiki Documentation Tasks

When this feature is complete, create and update wiki documentation:

- [x] 14. Create Feature Guide Page

  - Location: `projects/ricecoder/wiki/Execution-Plans.md`
  - Content: Overview, key features, execution modes, how to use, configuration, examples, troubleshooting
  - Link from [Home](../../projects/ricecoder/wiki/Home.md)
  - Include status badge: ✅ Complete
  - _Requirements: Requirement 5_

- [x] 15. Update Development Roadmap

  - File: `projects/ricecoder/wiki/Development-Roadmap.md`
  - Mark feature as complete (✅)
  - Update status from 📋 Planned to ✅ Complete
  - Update timeline if needed
  - Add link to feature guide
  - _Requirements: Requirement 5_

- [x] 16. Update Project Status

  - File: `projects/ricecoder/wiki/Project-Status.md`
  - Update feature status table
  - Update metrics and statistics
  - Update success criteria
  - _Requirements: Requirement 5_

- [x] 17. Update Home Page

  - File: `projects/ricecoder/wiki/Home.md`
  - Add link to feature guide in Phase 2 section
  - Update latest news if applicable
  - _Requirements: Requirement 5_

- [x] 18. Update Main README

  - File: `projects/ricecoder/README.md`
  - Update development status
  - Update feature checklist
  - Update phase completion info
  - Add link to wiki documentation
  - _Requirements: Requirement 5_

- [x] 19. Commit Wiki Updates

  - Commit message: "Document Execution Plans in wiki"
  - Include link to feature guide
  - _Requirements: Requirement 5_
