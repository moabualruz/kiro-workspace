# Ricecoder Multi-Agent Framework - Tasks

**Status**: TASKS PHASE

**Date**: December 3, 2025

**Phase**: Beta (Phase 2)

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Implementation Plan

- [x] 1. Set up ricecoder-agents crate structure

  - Create new crate `crates/ricecoder-agents/`
  - Add to workspace `Cargo.toml`
  - Set up module structure (agents, registry, scheduler, coordinator)
  - Add dependencies (async-trait, thiserror, tracing, tokio)
  - _Requirements: 1.1, 1.2, 1.3_

- [x] 2. Implement core Agent trait and types

  - [x] 2.1 Define Agent trait with async execute method

    - Async trait with `id()`, `name()`, `description()`, `supports()`, `execute()`, `config_schema()`, `metrics()`
    - Support for TaskType enum (CodeReview, TestGeneration, Documentation, Refactoring, SecurityAnalysis, Custom)
    - _Requirements: 1.1, 1.7, 1.8_

  - [x] 2.2 Create agent data models

    - AgentInput, AgentOutput, AgentTask, TaskTarget, TaskScope
    - Finding, Suggestion, Severity enum (Critical, Warning, Info)
    - AgentConfig, AgentMetadata, AgentMetrics
    - _Requirements: 1.2, 2.1, 2.5, 2.6_

  - [x] 2.3 Create error types with thiserror

    - AgentError enum with explicit error variants
    - NotFound, ExecutionFailed, Timeout, ConfigError, PathError, ProviderError
    - _Requirements: 1.9_

  - [x] 2.4 Write unit tests for Agent trait and types

    - Test trait implementation
    - Test data model serialization/deserialization
    - Test error handling

- [x] 3. Implement AgentRegistry

  - [x] 3.1 Create AgentRegistry struct

    - Register agents by ID and TaskType
    - Find agents by task type
    - List available agents
    - Support agent metadata and discovery
    - _Requirements: 2.1_

  - [x] 3.2 Implement agent discovery mechanism

    - Discover built-in agents at startup
    - Support plugin agents (Phase 2 enhancement)
    - Load agent configuration from project settings
    - _Requirements: 2.2, 2.3_

  - [x] 3.3 Write unit tests for AgentRegistry

    - Test agent registration and discovery
    - Test finding agents by task type
    - Test listing available agents
-

- [x] 4. Implement AgentScheduler

  - [x] 4.1 Create AgentScheduler struct

    - Create execution schedules from task dependencies
    - Handle task ordering and parallelism
    - Optimize execution order for performance
    - _Requirements: 3.1_

  - [x] 4.2 Implement parallel execution engine

    - Execute agents concurrently using tokio
    - Manage concurrency and resource allocation
    - Handle timeouts with configurable limits
    - _Requirements: 3.2, 3.3_

  - [x] 4.3 Implement dependency resolution

    - Resolve task dependencies
    - Detect circular dependencies
    - Create execution DAG (directed acyclic graph)
    - _Requirements: 3.1_

  - [x] 4.4 Write unit tests for AgentScheduler

    - Test schedule creation
    - Test dependency resolution
    - Test parallel execution

  - [x] 4.5 Write property test for agent isolation

    - **Property 1: Agent Isolation**
    - **Validates: Requirements 1.1, 1.2, 1.11, 1.12**
    - Test that one agent's failure doesn't affect others

  - [x] 4.6 Write property test for parallel execution safety

    - **Property 3: Parallel Execution Safety**
    - **Validates: Requirements 3.1, 3.2, 3.3, 3.4**
    - Test that results are deterministic regardless of execution order

- [x] 5. Implement AgentCoordinator

  - [x] 5.1 Create AgentCoordinator struct

    - Aggregate results from multiple agents
    - Resolve conflicts between findings
    - Prioritize findings by severity (Critical → Warning → Info)
    - _Requirements: 3.3, 3.4, 4.1_

  - [x] 5.2 Implement result aggregation logic

    - Merge findings from multiple agents
    - Deduplicate suggestions (same suggestion from multiple agents)
    - Maintain traceability to source agents
    - _Requirements: 4.2, 4.3_

  - [x] 5.3 Implement conflict resolution

    - Handle conflicting findings from different agents
    - Apply severity-based prioritization
    - Document resolution decisions
    - _Requirements: 4.1_

  - [x] 5.4 Write unit tests for AgentCoordinator

    - Test result aggregation
    - Test deduplication
    - Test conflict resolution

  - [x] 5.5 Write property test for finding consistency

    - **Property 2: Finding Consistency**
    - **Validates: Requirements 2.1, 2.2, 2.3, 2.4**
    - Test that same code produces consistent findings across executions
-

- [x] 6. Implement AgentOrchestrator

  - [x] 6.1 Create AgentOrchestrator struct
    - Central coordinator for agent lifecycle
    - Manage agent initialization and cleanup
    - Support inter-agent communication and handoff

    - _Requirements: 1.3_

  - [x] 6.2 Implement orchestration workflows
    - Sequential execution (Agent A → Agent B → Agent C)

    - Parallel execution (Agent A, Agent B, Agent C concurrent)
    - Conditional execution (If Agent A succeeds, run Agent B)
    - _Requirements: 3.1, 3.2, 3.3, 3.4_

  - [x] 6.3 Implement error handling and recovery

    - Handle agent failures gracefully
    - Support retry logic with exponential backoff
    - Provide detailed error reporting
    - _Requirements: 1.9_

  - [x] 6.4 Write unit tests for AgentOrchestrator

    - Test sequential execution
    - Test parallel execution
    - Test error handling

  - [x] 6.5 Write property test for result aggregation correctness

    - **Property 4: Result Aggregation Correctness**
    - **Validates: Requirements 3.6, 4.1, 4.2**
    - Test that all findings are included without loss or duplication

- [x] 7. Implement CodeReviewAgent (MVP)

  - [x] 7.1 Create CodeReviewAgent struct

    - Implement Agent trait
    - Support code quality analysis (naming, structure, complexity)
    - Support security vulnerability scanning
    - Support performance optimization detection
    - Support best practice violation checking
    - _Requirements: 2.1, 2.2, 2.3, 2.4_

  - [x] 7.2 Implement code analysis logic

    - Analyze code quality issues using AST parsing or pattern matching
    - Detect naming convention violations
    - Detect structural issues (deep nesting, long functions)
    - Detect complexity issues (cyclomatic complexity)
    - _Requirements: 2.1_

  - [x] 7.3 Implement security scanning

    - Scan for common security vulnerabilities
    - Check for hardcoded secrets/credentials
    - Check for unsafe operations
    - Check for input validation issues
    - _Requirements: 2.2_

  - [x] 7.4 Implement performance analysis

    - Identify performance optimization opportunities
    - Detect inefficient algorithms
    - Detect unnecessary allocations
    - Detect N+1 query patterns
    - _Requirements: 2.3_

  - [x] 7.5 Implement best practice checking

    - Check for best practice violations
    - Verify error handling patterns
    - Check for documentation completeness
    - Verify test coverage
    - _Requirements: 2.4_

  - [x] 7.6 Implement review reporting

    - Generate findings with severity levels (Critical, Warning, Info)
    - Create actionable suggestions with examples
    - Link to relevant standards and documentation
    - Support automatic fixes where applicable
    - _Requirements: 2.5, 2.6, 2.7, 2.8_

  - [x] 7.7 Implement review configuration

    - Support enable/disable specific checks
    - Support custom rules per project
    - Load configuration from project settings (.ricecoder/config.yaml)
    - Support rule overrides
    - _Requirements: 2.9, 2.10_

  - [x] 7.8 Write unit tests for CodeReviewAgent

    - Test code quality analysis
    - Test security scanning
    - Test performance detection
    - Test best practice checking
    - Test configuration handling

- [x] 8. Checkpoint - Ensure all tests pass

  - Run all unit tests: `cargo test --all`
  - Run all property tests: `cargo test --all -- --test-threads=1`
  - Check code coverage
  - Verify no clippy warnings: `cargo clippy --all -- -D warnings`
  - Ensure all tests pass, ask the user if questions arise.
-

- [x] 9. Integration testing

  - [x] 9.1 Write integration tests for multi-agent workflows

    - Test sequential agent execution
    - Test parallel agent execution
    - Test conditional workflows
    - Test error handling and recovery

  - [x] 9.2 Write integration tests for CodeReviewAgent

    - Test code review on real Rust code samples
    - Test configuration loading and override
    - Test finding aggregation from multiple checks
-

- [x] 10. Documentation and observability

  - [x] 10.1 Add structured logging with tracing

    - Log agent lifecycle events (start, complete, error)
    - Log execution metrics (duration, findings count)
    - Log configuration loading and validation
    - _Requirements: 1.10_

  - [x] 10.2 Add performance metrics

    - Track agent execution time
    - Track findings count and severity distribution
    - Track configuration load time
    - _Requirements: 1.10_

  - [x] 10.3 Add doc comments to public APIs

    - Document Agent trait and all methods
    - Document all public types and functions
    - Include usage examples in doc comments
    - _Requirements: 1.7, 1.8_

- [x] 11. Final checkpoint - Ensure all tests pass

  - Run all tests again: `cargo test --all`
  - Verify code quality: `cargo clippy --all -- -D warnings`
  - Check documentation: `cargo doc --no-deps --open`
  - Ensure all tests pass, ask the user if questions arise.

---

## Wiki Documentation Tasks

When this feature is complete, create and update wiki documentation:

- [x] 12. Create Feature Guide Page





  - Location: `projects/ricecoder/wiki/Multi-Agent-Framework.md`
  - Content: Overview, usage, configuration, examples, troubleshooting
  - Include: Architecture overview, agent types, orchestration patterns, configuration guide
  - Link from [Home](../../projects/ricecoder/wiki/Home.md)
  - _Requirements: Requirement 5_

- [x] 13. Update Development Roadmap

  - File: `projects/ricecoder/wiki/Development-Roadmap.md`
  - Mark Multi-Agent Framework as complete (✅)
  - Update status from 📋 Planned to ✅ Complete in Phase 2 section
  - Add link to feature guide in Multi-Agent Framework section
  - Update Phase 2 success criteria: mark "Multi-agent framework operational" as complete
  - _Requirements: Requirement 5_

- [x] 14. Update Project Status

  - File: `projects/ricecoder/wiki/Project-Status.md`
  - Update feature status table to mark Multi-Agent Framework as ✅ Complete
  - Update metrics and statistics (add agent framework metrics)
  - Update success criteria for Phase 2
  - _Requirements: Requirement 5_

- [x] 15. Update Home Page

  - File: `projects/ricecoder/wiki/Home.md`
  - Add link to Multi-Agent Framework guide in Phase 2 section
  - Update latest news/announcements if applicable
  - _Requirements: Requirement 5_

- [x] 16. Update Main README

  - File: `projects/ricecoder/README.md`
  - Update development status to reflect Phase 2 progress
  - Update feature checklist to mark Multi-Agent Framework as complete
  - Update phase completion info (Phase 1 complete, Phase 2 in progress)
  - _Requirements: Requirement 5_
