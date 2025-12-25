# Ricecoder Multi-Agent Framework - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Beta (1b)

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Overview

The Multi-Agent Framework provides specialized agents for different tasks (code review, testing, documentation, refactoring) with isolation, parallel execution, and coordination. The framework supports Cursor-style parallel execution and Windsurf-style cascade workflows.

**Key Design Decisions**:
- **Async-first architecture**: All agents are async to support concurrent execution and streaming responses
- **Explicit error handling**: Typed errors with context; no generic error strings
- **Path abstraction**: All file operations use `ricecoder_storage::PathResolver` for portability (CRITICAL: no hardcoded paths)
- **Code reuse first**: Adapt patterns from `automation/src/application/` before writing new code
- **Deterministic execution**: Same input always produces identical output for reproducibility

## Critical Implementation Requirements

**Path Resolution**: All file operations MUST use `ricecoder_storage::PathResolver`. No hardcoded paths or environment-dependent values are permitted. Every file operation must resolve paths through the storage abstraction layer.

**Code Reuse Strategy**: Before writing new code in `projects/ricecoder/`, copy and adapt patterns from `automation/src/application/`:
- **Command Bus** (`automation/src/application/command_bus.rs`): Use for orchestrating agent execution
- **Event Bus** (`automation/src/application/event_bus.rs`): Use for inter-agent communication
- **Pub/Sub Patterns** (`automation/src/application/pub_sub.rs`): Use for agent result aggregation
- **Validation Patterns** (`automation/src/application/validation.rs`): Use for validating agent input and configuration

**Implementation Location**: All code for this spec must be in `projects/ricecoder/`, NOT in `automation/`.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                    Agent Orchestrator                        │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Agent     │  │   Agent     │  │    Agent            │ │
│  │  Registry   │  │  Scheduler  │  │    Coordinator      │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│                    Specialized Agents                        │
│  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌──────────┐ │
│  │ Code   │ │ Test   │ │  Doc   │ │Refactor│ │ Security │ │
│  │ Review │ │ Agent  │ │ Agent  │ │ Agent  │ │  Agent   │ │
│  └────────┘ └────────┘ └────────┘ └────────┘ └──────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### AgentOrchestrator

Central coordinator for agents with lifecycle management and inter-agent communication.

**Responsibilities**:
- Manages agent lifecycle (initialization, execution, cleanup)
- Handles inter-agent communication and handoff
- Supports sequential, parallel, and conditional workflows
- Provides error handling and retry logic

### AgentRegistry

Registers and discovers agents at runtime.

**Responsibilities**:
- Registers available agents with metadata
- Discovers agents by task type
- Manages agent configuration
- Supports plugin agents (Phase 2)

### AgentScheduler

Schedules agent execution with dependency management.

**Responsibilities**:
- Creates execution schedules from task dependencies
- Handles ordering and parallelism
- Manages resource allocation
- Optimizes execution order

### AgentCoordinator

Coordinates multi-agent results and conflict resolution.

**Responsibilities**:
- Aggregates results from multiple agents
- Deduplicates findings and suggestions
- Prioritizes by severity
- Resolves conflicts between agents

### Specialized Agents (MVP Phase)

**CodeReviewAgent** (MVP):
- Analyzes code quality issues (naming, structure, complexity)
- Scans for security vulnerabilities
- Identifies performance optimization opportunities
- Checks for best practice violations
- Provides severity levels and actionable suggestions
- Supports enable/disable specific checks
- Supports custom rules per project

**Future Agents** (Phase 2+):
- TestAgent: Generates and runs tests
- DocAgent: Generates documentation
- RefactorAgent: Suggests refactoring
- ComplianceAgent: Compliance checking (Phase 3)

## Agent Trait

All agents implement a unified async interface with explicit error handling and configuration support.

```rust
#[async_trait]
pub trait Agent: Send + Sync {
    /// Agent identifier
    fn id(&self) -> &str;
    
    /// Human-readable name
    fn name(&self) -> &str;
    
    /// Agent description
    fn description(&self) -> &str;
    
    /// Supported task types
    fn supports(&self, task_type: TaskType) -> bool;
    
    /// Execute agent task with async support
    async fn execute(&self, input: AgentInput) -> Result<AgentOutput, AgentError>;
    
    /// Get agent configuration schema
    fn config_schema(&self) -> ConfigSchema;
    
    /// Get performance metrics
    fn metrics(&self) -> AgentMetrics;
}
```

**Design Rationale**:
- Async trait enables concurrent execution and streaming responses
- Explicit error types prevent silent failures
- Metrics support observability and performance monitoring
- Configuration schema enables runtime customization

## Data Models

### Agent Input/Output

```rust
pub struct AgentInput {
    pub task: AgentTask,
    pub context: ProjectContext,
    pub config: AgentConfig,
}

pub struct AgentTask {
    pub id: String,
    pub task_type: TaskType,
    pub target: TaskTarget,
    pub options: TaskOptions,
}

pub enum TaskType {
    CodeReview,
    TestGeneration,
    Documentation,
    Refactoring,
    SecurityAnalysis,
    Custom(String),
}

pub struct TaskTarget {
    pub files: Vec<PathBuf>,
    pub scope: TaskScope,
}

pub enum TaskScope {
    File,
    Module,
    Project,
}

pub struct AgentOutput {
    pub findings: Vec<Finding>,
    pub suggestions: Vec<Suggestion>,
    pub generated: Vec<GeneratedContent>,
    pub metadata: AgentMetadata,
}
```

### Findings and Suggestions

```rust
pub struct Finding {
    pub id: String,
    pub severity: Severity,
    pub category: String,
    pub message: String,
    pub location: Option<CodeLocation>,
    pub suggestion: Option<String>,
}

pub enum Severity {
    Critical,
    Warning,
    Info,
}

pub struct Suggestion {
    pub id: String,
    pub description: String,
    pub diff: Option<FileDiff>,
    pub auto_fixable: bool,
}
```

### Configuration and Metadata

```rust
pub struct AgentConfig {
    pub enabled: bool,
    pub settings: HashMap<String, Value>,
}

pub struct AgentMetadata {
    pub agent_id: String,
    pub execution_time: Duration,
    pub tokens_used: usize,
}

pub struct AgentMetrics {
    pub execution_count: u64,
    pub success_count: u64,
    pub error_count: u64,
    pub avg_duration_ms: f64,
}
```

**Design Rationale**:
- Severity levels enable prioritization of findings
- Auto-fixable suggestions support automation
- Metrics enable performance monitoring and observability
- Explicit error types prevent silent failures

## Agent Execution Flow

The orchestrator manages agent execution with support for sequential, parallel, and conditional workflows.

```rust
impl AgentOrchestrator {
    pub async fn execute(&self, tasks: Vec<AgentTask>) -> Result<Vec<AgentOutput>, AgentError> {
        // 1. Find agents for tasks
        let agent_tasks: Vec<(&dyn Agent, AgentTask)> = tasks
            .into_iter()
            .filter_map(|task| {
                self.registry.find_agent(&task.task_type)
                    .map(|agent| (agent, task))
            })
            .collect();
        
        // 2. Schedule execution (handles dependencies and parallelism)
        let schedule = self.scheduler.schedule(&agent_tasks)?;
        
        // 3. Execute in parallel where possible
        let results = self.execute_schedule(schedule).await?;
        
        // 4. Coordinate results (aggregate, deduplicate, prioritize)
        let coordinated = self.coordinator.aggregate(results)?;
        
        Ok(coordinated)
    }
}
```

### Workflow Patterns

**Sequential Workflow**: Agent A → Agent B → Agent C
- Each agent waits for previous to complete
- Later agents can use findings from earlier agents
- Example: Generation → Review → Refinement → Validation

**Parallel Workflow**: Agent A, Agent B, Agent C (concurrent)
- All agents execute simultaneously
- Results aggregated after all complete
- Example: Code review, security scan, performance analysis (all on same code)

**Conditional Workflow**: If Agent A succeeds, run Agent B
- Execution depends on previous agent results
- Example: Analysis → Suggestion → Approval → Application

**Design Rationale**:
- Async execution enables streaming responses and non-blocking I/O
- Scheduler optimizes parallelism while respecting dependencies
- Coordinator deduplicates and prioritizes findings from multiple agents

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Agent Isolation
*For any* agent execution, one agent's failure SHALL NOT affect other agents' execution or prevent them from running.
**Validates: Requirements 1.1, 1.2, 1.11, 1.12**

### Property 2: Finding Consistency
*For any* code input, the same agent SHALL produce consistent findings for unchanged code across multiple executions.
**Validates: Requirements 2.1, 2.2, 2.3, 2.4**

### Property 3: Parallel Execution Safety
*For any* parallel agent execution, results SHALL be deterministic and identical regardless of execution order.
**Validates: Requirements 3.1, 3.2, 3.3, 3.4**

### Property 4: Result Aggregation Correctness
*For any* multi-agent execution, aggregated results SHALL include all findings from all agents without loss or duplication.
**Validates: Requirements 3.6, 4.1, 4.2**

---

## Error Handling

All errors are explicit and typed with context. No generic error strings or silent failures.

```rust
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("Agent not found: {0}")]
    NotFound(String),
    
    #[error("Agent execution failed: {0}")]
    ExecutionFailed(String),
    
    #[error("Agent timeout after {0}ms")]
    Timeout(u64),
    
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    #[error("Path resolution error: {0}")]
    PathError(#[from] ricecoder_storage::PathError),
    
    #[error("Provider error: {0}")]
    ProviderError(#[from] ProviderError),
}
```

**Error Handling Strategy**:
- Each agent has explicit error handling with typed errors
- Errors include context (agent ID, task ID, error details)
- Errors are propagated, never silently swallowed
- Fallback logic is explicit and documented
- Errors are logged with trace IDs for debugging

## Testing Strategy

### Unit Tests

- Agent trait implementation tests
- Registry discovery and registration tests
- Scheduler dependency resolution tests
- Coordinator aggregation and deduplication tests
- CodeReviewAgent analysis tests (quality, security, performance)
- Configuration loading and validation tests

### Property-Based Tests

- **Property 1: Agent Isolation** - One agent's failure doesn't affect others
- **Property 2: Finding Consistency** - Same input produces same findings
- **Property 3: Parallel Execution Safety** - Results are deterministic regardless of order
- **Property 4: Result Aggregation Correctness** - All findings included without loss/duplication

### Integration Tests

- Multi-agent sequential execution
- Multi-agent parallel execution
- Workflow with dependencies
- Error handling and recovery
- Configuration override behavior

**Testing Framework**: Use `proptest` for property-based tests with minimum 100 iterations per property.

---

## Dependencies

- `ricecoder-providers` - AI providers for agent execution
- `ricecoder_storage` - Path resolution and file operations
- `tokio` - Async runtime
- `async-trait` - Async trait support
- `thiserror` - Error handling
- `serde` - Configuration serialization
- `tracing` - Observability and logging

---

## Implementation Considerations

### Path Resolution

All file operations must use `ricecoder_storage::PathResolver` for portability and consistency. No hardcoded paths or environment-dependent values.

```rust
// ✓ Good: Use PathResolver
let path = path_resolver.resolve("src/main.rs")?;

// ✗ Bad: Hardcoded path
let path = PathBuf::from("./src/main.rs");
```

### Code Reuse from automation/

Adapt patterns from `automation/src/application/` (copy and modify as needed):

**Command Bus** (`automation/src/application/command_bus.rs`):
- Use for orchestrating agent execution
- Adapt to support async agent commands
- Example: `ExecuteAgentCommand { agent_id, task }`

**Event Bus** (`automation/src/application/event_bus.rs`):
- Use for inter-agent communication
- Publish events when agents complete
- Example: `AgentCompletedEvent { agent_id, findings }`

**Pub/Sub Patterns** (`automation/src/application/pub_sub.rs`):
- Use for agent result aggregation
- Subscribe to agent completion events
- Example: Subscribe to all agent completions, aggregate results

**Validation Patterns** (`automation/src/application/validation.rs`):
- Use for validating agent input and configuration
- Validate task specifications before execution
- Example: Validate agent configuration against schema

**Implementation Approach**:
1. Copy relevant code from `automation/src/application/`
2. Adapt types and method signatures for agent framework
3. Maintain same error handling patterns
4. Keep same logging and observability approach

### Observability

All agents must support observability:
- Structured logging with trace IDs
- Performance metrics (execution time, tokens used)
- Error tracking and reporting
- Agent activity reporting

---

## Agent Communication and Conflict Resolution

Agents communicate through the orchestrator using a message-passing pattern. Later agents can access findings from earlier agents through the execution context.

### Communication Pattern

```rust
pub struct ExecutionContext {
    pub task_id: String,
    pub previous_findings: Vec<Finding>,
    pub previous_suggestions: Vec<Suggestion>,
    pub shared_state: HashMap<String, Value>,
}

impl AgentOrchestrator {
    async fn execute_with_context(
        &self,
        tasks: Vec<AgentTask>,
    ) -> Result<Vec<AgentOutput>, AgentError> {
        let mut context = ExecutionContext::new();
        let mut all_outputs = Vec::new();
        
        for task in tasks {
            let agent = self.registry.find_agent(&task.task_type)?;
            let output = agent.execute_with_context(&task, &context).await?;
            
            // Update context for next agent
            context.previous_findings.extend(output.findings.clone());
            context.previous_suggestions.extend(output.suggestions.clone());
            all_outputs.push(output);
        }
        
        Ok(all_outputs)
    }
}
```

### Conflict Resolution

When multiple agents produce conflicting findings:

1. **Severity-based prioritization**: Critical findings override warnings; warnings override info
2. **Source tracking**: Each finding includes agent ID for traceability
3. **Deduplication**: Identical findings from multiple agents are merged with source attribution
4. **User override**: Users can accept/reject findings based on agent confidence

```rust
pub struct Finding {
    pub id: String,
    pub severity: Severity,
    pub category: String,
    pub message: String,
    pub location: Option<CodeLocation>,
    pub suggestion: Option<String>,
    pub source_agent: String,  // Track which agent produced this
    pub confidence: f32,        // 0.0 to 1.0
}
```

**Design Rationale**:
- Message passing enables loose coupling between agents
- Severity-based prioritization ensures critical issues are addressed first
- Source tracking enables users to understand agent reasoning
- Confidence scores help users prioritize findings

---

## Wiki Documentation Design

### Feature Guide Page

**Location**: `projects/ricecoder/wiki/Multi-Agent-Framework.md`

**Content Structure**:

```markdown
# Multi-Agent Framework

**Status**: ✅ Complete

**Phase**: Phase 2

**Last Updated**: {Date}

---

## Overview

Brief description of the multi-agent framework and its capabilities.

## Key Features

- Specialized agents for different tasks
- Parallel and sequential execution
- Agent isolation and error handling
- Comprehensive result aggregation

## How to Use

### Basic Usage

Example of running a single agent.

### Advanced Usage

Example of running multiple agents in parallel.

### Workflows

Examples of sequential, parallel, and conditional workflows.

## Configuration

Configuration options for agents and orchestrator.

## Examples

Practical examples of using the framework.

## Troubleshooting

Common issues and solutions.

## See Also

- [Architecture Overview](./Architecture-Overview.md)
- [Contributing](./Contributing.md)
```

### Documentation Updates (Requirement 5)

**Development Roadmap** (`projects/ricecoder/wiki/Development-Roadmap.md`):
- Mark feature as complete (✅)
- Update status from 📋 Planned to ✅ Complete
- Update timeline if needed
- Add link to feature guide

**Project Status** (`projects/ricecoder/wiki/Project-Status.md`):
- Update feature status table
- Update metrics and statistics
- Update success criteria

**Home Page** (`projects/ricecoder/wiki/Home.md`):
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
