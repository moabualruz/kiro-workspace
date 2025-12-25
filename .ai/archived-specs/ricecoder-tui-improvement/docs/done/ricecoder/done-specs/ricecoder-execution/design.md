# Ricecoder Execution Plans - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Beta

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Overview

The Execution module provides step-by-step execution plans with risk scoring, approval gates, and test running integration. Ensures safe, controlled code changes.

**Critical Design Decision**: All path resolution MUST use `ricecoder_storage::PathResolver`. This ensures consistent, validated path handling across all file operations and prevents hardcoded paths from leaking into the codebase.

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
- Handles interruptions and pause/resume
- Supports multiple execution modes (automatic, step-by-step, dry-run)

### PlanBuilder

- Builds execution plans from generation results
- Determines step order and dependencies
- Calculates estimated duration and complexity
- Supports plan editing before execution

### RiskScorer

- Scores risk of changes
- Considers file importance and criticality
- Considers change scope and deletions
- Determines approval requirements based on risk level

### StepRunner

- Executes plan steps sequentially
- Handles step failures with detailed error context
- Reports progress and step status
- Supports step skipping and resumption

### TestRunner

- Runs tests after changes (auto-detection of test framework)
- Validates changes against test results
- Reports test failures with context
- Supports retry on test failure

### ApprovalManager

- Manages approval requests and flow
- Handles user approval/rejection decisions
- Tracks approval history
- Enforces approval gates based on risk level

### RollbackHandler

- Handles rollback on failure
- Restores previous state for all modified files
- Cleans up partial changes
- Verifies rollback completeness

## Data Models

```rust
pub struct ExecutionPlan {
    pub id: String,
    pub name: String,
    pub steps: Vec<ExecutionStep>,
    pub risk_score: RiskScore,
    pub estimated_duration: Duration,
    pub estimated_complexity: ComplexityLevel,
    pub requires_approval: bool,
    pub editable: bool,  // Allow editing before execution
}

pub struct ExecutionStep {
    pub id: String,
    pub description: String,
    pub action: StepAction,
    pub risk_score: RiskScore,
    pub dependencies: Vec<String>,
    pub rollback_action: Option<RollbackAction>,
    pub status: StepStatus,
}

pub enum StepStatus {
    Pending,
    Running,
    Completed,
    Skipped,
    Failed,
    RolledBack,
}

pub enum StepAction {
    CreateFile { path: String, content: String },  // Use PathResolver
    ModifyFile { path: String, diff: FileDiff },   // Use PathResolver
    DeleteFile { path: String },                    // Use PathResolver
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

pub enum ComplexityLevel {
    Simple,
    Moderate,
    Complex,
    VeryComplex,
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
    pub rollback_performed: bool,
}

pub enum ExecutionStatus {
    Pending,
    Running,
    WaitingApproval,
    Completed,
    Failed,
    RolledBack,
    Paused,
}

pub enum ExecutionMode {
    Automatic,      // Run all steps without approval
    StepByStep,     // Require approval for each step
    DryRun,         // Preview without making changes
}

pub struct TestResults {
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
    pub failures: Vec<TestFailure>,
    pub framework: TestFramework,
}

pub enum TestFramework {
    Rust,       // cargo test
    TypeScript, // npm test / yarn test
    Python,     // pytest
    Other(String),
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

Risk scoring determines whether approval is required and informs the user of potential issues.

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
        
        // Factor 2: Critical files (Cargo.toml, package.json, etc.)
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
        
        // Factor 4: Scope (number of steps)
        let scope_weight = (plan.steps.len() as f32 / 10.0).min(0.2);
        factors.push(RiskFactor {
            name: "scope".to_string(),
            weight: scope_weight,
            description: format!("{} steps", plan.steps.len()),
        });
        total_score += scope_weight;
        
        RiskScore {
            level: self.level_from_score(total_score),
            score: total_score,
            factors,
        }
    }
    
    fn level_from_score(&self, score: f32) -> RiskLevel {
        match score {
            s if s < 0.5 => RiskLevel::Low,
            s if s < 1.5 => RiskLevel::Medium,
            s if s < 2.5 => RiskLevel::High,
            _ => RiskLevel::Critical,
        }
    }
}
```

**Risk Approval Logic**:
- Low/Medium: No approval required (unless user preference)
- High: Approval required
- Critical: Approval required + risk summary displayed

## Execution Modes

The system supports three execution modes to accommodate different user preferences:

### Automatic Mode
- All steps execute without user intervention
- Approval gates are bypassed (except for Critical risk)
- Suitable for trusted, low-risk changes
- Fastest execution path

### Step-by-Step Mode
- User approves each step before execution
- Allows skipping individual steps
- Provides detailed feedback after each step
- Supports pause/resume between steps

### Dry-Run Mode
- Preview all changes without applying them
- Shows what would be created, modified, or deleted
- Useful for validation before actual execution
- No rollback needed (no changes made)

**Mode Persistence**: User's preferred mode is remembered in configuration and can be overridden per-task.

## Test Framework Detection

The TestRunner auto-detects the test framework based on project structure:

```rust
pub fn detect_test_framework(project_root: &Path) -> TestFramework {
    if project_root.join("Cargo.toml").exists() {
        return TestFramework::Rust;
    }
    if project_root.join("package.json").exists() {
        return TestFramework::TypeScript;
    }
    if project_root.join("pytest.ini").exists() || 
       project_root.join("setup.py").exists() {
        return TestFramework::Python;
    }
    TestFramework::Other("unknown".to_string())
}
```

## Pause and Resume

Execution can be paused between steps and resumed later:

- **Pause**: Saves execution state (completed steps, current step index)
- **Resume**: Restores state and continues from where it left off
- **State Storage**: Execution state persisted to `.ricecoder/execution-state.json`
- **Timeout**: Paused executions expire after 24 hours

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

### Property 4: Execution Mode Isolation
*For any* execution mode (automatic, step-by-step, dry-run), the mode SHALL not affect the generated plan or risk score.
**Validates: Requirements 4.1, 4.2, 4.3**

### Property 5: Path Resolution Consistency
*For any* file operation, path resolution using `ricecoder_storage::PathResolver` SHALL produce consistent, validated paths.
**Validates: Requirements 1.1 (critical path requirement)**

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
- Plan building tests (step ordering, dependency resolution)
- Risk scoring tests (factor calculation, level determination)
- Step execution tests (file operations, command execution)
- Approval manager tests (approval flow, state transitions)
- Rollback handler tests (file restoration, cleanup)

### Property-Based Tests
- Risk score consistency: Same plan always produces same risk score
- Rollback completeness: All modified files restored after rollback
- Test validation: Test failures prevent completion
- Execution mode isolation: Mode doesn't affect plan or risk score
- Path resolution consistency: PathResolver produces consistent paths

### Integration Tests
- Full execution flow (plan → approval → execution → completion)
- Test runner integration (framework detection, result parsing)
- Pause/resume functionality (state persistence, recovery)
- Dry-run mode (no changes applied)

---

## Dependencies

- `ricecoder-files` - File operations and path resolution
- `ricecoder-agents` - Agent execution framework
- `ricecoder_storage::PathResolver` - Path resolution (CRITICAL)
- `tokio` - Async runtime
- `thiserror` - Error handling

---

## Wiki Documentation Design

### Feature Guide Page

**Location**: `projects/ricecoder/wiki/Execution-Plans.md`

**Content Structure**:
- Overview of execution plans feature
- Key capabilities (risk scoring, approval gates, test integration, pause/resume)
- Execution modes (automatic, step-by-step, dry-run)
- How to use (basic and advanced examples)
- Configuration options (mode preference, approval thresholds)
- Practical examples (different scenarios)
- Troubleshooting section (common issues and solutions)
- Related links (agents, file operations, generation)

### Documentation Updates

**Development Roadmap** (`projects/ricecoder/wiki/Development-Roadmap.md`):
- Mark feature as complete (✅)
- Update status from 📋 Planned to ✅ Complete
- Update timeline if needed
- Add link to feature guide

**Project Status** (`projects/ricecoder/wiki/Project-Status.md`):
- Update feature status table
- Update metrics and statistics
- Update success criteria
- Update phase completion percentage

**Home Page** (`projects/ricecoder/wiki/Home.md`):
- Add link to feature guide in Phase 2 section
- Update latest news if applicable
- Update feature list

**Main README** (`projects/ricecoder/README.md`):
- Update development status
- Update feature checklist
- Update phase completion info
- Add link to wiki documentation

### Documentation Standards

- All pages must follow consistent formatting (headings, lists, code blocks)
- All pages must have navigation links (See Also section)
- All pages must have last updated date
- All code examples must be correct and runnable
- All links must be valid and use relative paths
- All pages must include troubleshooting section
- All pages must include status badge (✅ Complete, 🚀 In Progress, 📋 Planned)
