# Ricecoder Execution Plans - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Beta

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Overview

The Execution module provides step-by-step execution plans with risk scoring, approval gates, and test running integration. Ensures safe, controlled code changes.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                   Execution Manager                          │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    Plan     │  │    Risk     │  │    Step             │ │
│  │   Builder   │  │   Scorer    │  │    Runner           │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    Test     │  │  Approval   │  │    Rollback         │ │
│  │   Runner    │  │   Manager   │  │    Handler          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### ExecutionManager
- Central coordinator for execution
- Manages execution lifecycle
- Handles interruptions

### PlanBuilder
- Builds execution plans
- Determines step order
- Calculates dependencies

### RiskScorer
- Scores risk of changes
- Considers file importance
- Considers change scope

### StepRunner
- Executes plan steps
- Handles step failures
- Reports progress

### TestRunner
- Runs tests after changes
- Validates changes
- Reports test results

### ApprovalManager
- Manages approval requests
- Handles approval flow
- Tracks approvals

### RollbackHandler
- Handles rollback on failure
- Restores previous state
- Cleans up partial changes

## Data Models

```rust
pub struct ExecutionPlan {
    pub id: String,
    pub name: String,
    pub steps: Vec<ExecutionStep>,
    pub risk_score: RiskScore,
    pub estimated_duration: Duration,
    pub requires_approval: bool,
}

pub struct ExecutionStep {
    pub id: String,
    pub description: String,
    pub action: StepAction,
    pub risk_score: RiskScore,
    pub dependencies: Vec<String>,
    pub rollback_action: Option<RollbackAction>,
}

pub enum StepAction {
    CreateFile { path: PathBuf, content: String },
    ModifyFile { path: PathBuf, diff: FileDiff },
    DeleteFile { path: PathBuf },
    RunCommand { command: String, args: Vec<String> },
    RunTests { pattern: Option<String> },
}

pub struct RiskScore {
    pub level: RiskLevel,
    pub score: f32,
    pub factors: Vec<RiskFactor>,
}

pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

pub struct RiskFactor {
    pub name: String,
    pub weight: f32,
    pub description: String,
}

pub struct ExecutionResult {
    pub plan_id: String,
    pub status: ExecutionStatus,
    pub step_results: Vec<StepResult>,
    pub test_results: Option<TestResults>,
    pub duration: Duration,
}

pub enum ExecutionStatus {
    Pending,
    Running,
    WaitingApproval,
    Completed,
    Failed,
    RolledBack,
}

pub struct TestResults {
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
    pub failures: Vec<TestFailure>,
}

pub struct TestFailure {
    pub name: String,
    pub message: String,
    pub location: Option<CodeLocation>,
}

pub struct RollbackAction {
    pub action_type: RollbackType,
    pub data: Value,
}

pub enum RollbackType {
    RestoreFile,
    DeleteFile,
    RunCommand,
}
```

## Risk Scoring

```rust
impl RiskScorer {
    pub fn score(&self, plan: &ExecutionPlan) -> RiskScore {
        let mut factors = Vec::new();
        let mut total_score = 0.0;
        
        // Factor 1: Number of files changed
        let file_count = plan.steps.iter()
            .filter(|s| matches!(s.action, StepAction::ModifyFile { .. }))
            .count();
        factors.push(RiskFactor {
            name: "file_count".to_string(),
            weight: file_count as f32 * 0.1,
            description: format!("{} files modified", file_count),
        });
        total_score += file_count as f32 * 0.1;
        
        // Factor 2: Critical files
        let critical_files = plan.steps.iter()
            .filter(|s| self.is_critical_file(&s.action))
            .count();
        factors.push(RiskFactor {
            name: "critical_files".to_string(),
            weight: critical_files as f32 * 0.5,
            description: format!("{} critical files", critical_files),
        });
        total_score += critical_files as f32 * 0.5;
        
        // Factor 3: Deletions
        let deletions = plan.steps.iter()
            .filter(|s| matches!(s.action, StepAction::DeleteFile { .. }))
            .count();
        factors.push(RiskFactor {
            name: "deletions".to_string(),
            weight: deletions as f32 * 0.3,
            description: format!("{} files deleted", deletions),
        });
        total_score += deletions as f32 * 0.3;
        
        RiskScore {
            level: self.level_from_score(total_score),
            score: total_score,
            factors,
        }
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Risk Score Consistency
*For any* execution plan, risk scoring SHALL produce consistent results for the same plan.
**Validates: Requirements 1.1, 1.2**

### Property 2: Rollback Completeness
*For any* failed execution, rollback SHALL restore all files to their pre-execution state.
**Validates: Requirements 2.1, 2.2**

### Property 3: Test Validation
*For any* execution with tests, test failures SHALL prevent completion without explicit override.
**Validates: Requirements 3.1, 3.2**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum ExecutionError {
    #[error("Plan building failed: {0}")]
    PlanError(String),
    
    #[error("Step failed: {0}")]
    StepFailed(String),
    
    #[error("Tests failed: {0} failures")]
    TestsFailed(usize),
    
    #[error("Rollback failed: {0}")]
    RollbackFailed(String),
    
    #[error("Approval denied")]
    ApprovalDenied,
}
```

## Testing Strategy

### Unit Tests
- Plan building tests
- Risk scoring tests
- Step execution tests

### Property-Based Tests
- Risk score consistency
- Rollback completeness
- Test validation

### Integration Tests
- Full execution flow
- Test runner integration

---

## Dependencies

- `ricecoder-files` - File operations
- `ricecoder-agents` - Agent execution
- `tokio` - Async runtime

---

## Wiki Documentation Design

### Feature Guide Page

**Location**: `projects/ricecoder.wiki/Execution-Plans.md`

**Structure**:
- Overview of execution plans feature
- Key capabilities (risk scoring, approval gates, test integration)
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
