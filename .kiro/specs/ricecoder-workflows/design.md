# Ricecoder Agentic Workflows - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Beta

---

## Overview

The Workflows module provides declarative workflow definitions for multi-step agentic operations with state management, error handling, and human approval gates.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                   Workflow Engine                            │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │  Workflow   │  │   State     │  │    Step             │ │
│  │   Parser    │  │   Manager   │  │    Executor         │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │  Approval   │  │   Error     │  │    Progress         │ │
│  │   Gate      │  │   Handler   │  │    Tracker          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### WorkflowEngine
- Central coordinator for workflows
- Manages workflow execution
- Handles workflow lifecycle

### WorkflowParser
- Parses workflow definitions
- Validates workflow structure
- Resolves references

### StateManager
- Manages workflow state
- Persists state across restarts
- Handles state transitions

### StepExecutor
- Executes workflow steps
- Handles step dependencies
- Manages step context

### ApprovalGate
- Implements human approval
- Handles approval requests
- Manages approval timeouts

### ErrorHandler
- Handles step failures
- Implements retry logic
- Manages rollback

### ProgressTracker
- Tracks workflow progress
- Reports status
- Estimates completion

## Data Models

```rust
pub struct Workflow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub steps: Vec<WorkflowStep>,
    pub triggers: Vec<Trigger>,
    pub config: WorkflowConfig,
}

pub struct WorkflowStep {
    pub id: String,
    pub name: String,
    pub step_type: StepType,
    pub config: StepConfig,
    pub dependencies: Vec<String>,
    pub approval_required: bool,
    pub on_error: ErrorAction,
}

pub enum StepType {
    Agent(AgentStep),
    Command(CommandStep),
    Condition(ConditionStep),
    Parallel(ParallelStep),
    Approval(ApprovalStep),
}

pub struct AgentStep {
    pub agent_id: String,
    pub task: AgentTask,
}

pub struct CommandStep {
    pub command: String,
    pub args: Vec<String>,
    pub timeout: Duration,
}

pub struct ConditionStep {
    pub condition: String,
    pub then_steps: Vec<String>,
    pub else_steps: Vec<String>,
}

pub struct ParallelStep {
    pub steps: Vec<String>,
    pub max_concurrency: usize,
}

pub struct ApprovalStep {
    pub message: String,
    pub timeout: Duration,
    pub default: ApprovalDefault,
}

pub enum ErrorAction {
    Fail,
    Retry { max_attempts: usize, delay: Duration },
    Skip,
    Rollback,
}

pub struct WorkflowState {
    pub workflow_id: String,
    pub status: WorkflowStatus,
    pub current_step: Option<String>,
    pub completed_steps: Vec<String>,
    pub step_results: HashMap<String, StepResult>,
    pub started_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub enum WorkflowStatus {
    Pending,
    Running,
    WaitingApproval,
    Completed,
    Failed,
    Cancelled,
}

pub struct StepResult {
    pub status: StepStatus,
    pub output: Option<Value>,
    pub error: Option<String>,
    pub duration: Duration,
}
```

## Workflow Definition (YAML)

```yaml
id: code-review-workflow
name: Code Review Workflow
description: Automated code review with human approval

steps:
  - id: analyze
    name: Analyze Code
    type: agent
    agent: code-review
    config:
      scope: changed_files
      
  - id: security-check
    name: Security Check
    type: agent
    agent: security
    dependencies: [analyze]
    
  - id: review-approval
    name: Review Approval
    type: approval
    dependencies: [analyze, security-check]
    message: "Review findings and approve changes"
    timeout: 1h
    
  - id: apply-fixes
    name: Apply Fixes
    type: agent
    agent: refactor
    dependencies: [review-approval]
    approval_required: true
    on_error: rollback

triggers:
  - type: file_save
    pattern: "*.rs"
  - type: command
    command: review
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: State Persistence
*For any* workflow execution, state SHALL be persisted and recoverable after restart.
**Validates: Requirements 1.1, 1.2**

### Property 2: Dependency Ordering
*For any* workflow, steps SHALL execute only after all dependencies are complete.
**Validates: Requirements 2.1, 2.2**

### Property 3: Approval Gate Enforcement
*For any* step requiring approval, execution SHALL NOT proceed without explicit approval.
**Validates: Requirements 3.1, 3.2**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum WorkflowError {
    #[error("Workflow not found: {0}")]
    NotFound(String),
    
    #[error("Invalid workflow: {0}")]
    Invalid(String),
    
    #[error("Step failed: {0}")]
    StepFailed(String),
    
    #[error("Approval timeout")]
    ApprovalTimeout,
    
    #[error("State error: {0}")]
    StateError(String),
}
```

## Testing Strategy

### Unit Tests
- Workflow parsing tests
- State management tests
- Step execution tests

### Property-Based Tests
- State persistence
- Dependency ordering
- Approval gate enforcement

### Integration Tests
- Full workflow execution
- Multi-step workflows

---

## Dependencies

- `ricecoder-agents` - Agent execution
- `ricecoder-storage` - State persistence
- `serde_yaml` - YAML parsing

---

## Wiki Documentation Design

### Feature Guide Page

**Location**: `projects/ricecoder.wiki/Workflows-Execution.md`

**Structure**:
- Overview of workflows feature
- Key capabilities (declarative definition, state management, approval gates)
- How to use (basic and advanced examples)
- Configuration options
- Practical examples
- Troubleshooting section
- Related links

### Documentation Updates

**Development Roadmap** (`projects/ricecoder.wiki/Development-Roadmap.md`):
- Mark feature as complete (✅)
- Update status from 📋 Planned to ✅ Complete
- Update timeline if needed
- Add link to feature guide

**Project Status** (`projects/ricecoder.wiki/Project-Status.md`):
- Update feature status table
- Update metrics and statistics
- Update success criteria

**Home Page** (`projects/ricecoder.wiki/Home.md`):
- Add link to feature guide in Phase 2 section
- Update latest news if applicable

**Main README** (`projects/ricecoder/README.md`):
- Update development status
- Update feature checklist
- Update phase completion info

### Documentation Standards

- All pages must follow consistent formatting
- All pages must have navigation links
- All pages must have last updated date
- All code examples must be correct and runnable
- All links must be valid and use relative paths
- All pages must include troubleshooting section
