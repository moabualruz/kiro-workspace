# Ricecoder Multi-Agent Framework - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Beta

**Implementation Location**: `projects/ricecoder/` (NOT `automation/`)

---

## Overview

The Multi-Agent Framework provides specialized agents for different tasks (code review, testing, documentation) with isolation, parallel execution, and coordination.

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
- Central coordinator for agents
- Manages agent lifecycle
- Handles inter-agent communication

### AgentRegistry
- Registers available agents
- Discovers agents at runtime
- Manages agent metadata

### AgentScheduler
- Schedules agent execution
- Handles parallel execution
- Manages resource allocation

### AgentCoordinator
- Coordinates multi-agent tasks
- Aggregates results
- Resolves conflicts

### Specialized Agents
- CodeReviewAgent: Reviews code quality
- TestAgent: Generates and runs tests
- DocAgent: Generates documentation
- RefactorAgent: Suggests refactoring
- SecurityAgent: Security analysis

## Agent Trait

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
    
    /// Execute agent task
    async fn execute(&self, input: AgentInput) -> Result<AgentOutput, AgentError>;
    
    /// Get agent configuration schema
    fn config_schema(&self) -> ConfigSchema;
}
```

## Data Models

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

pub struct AgentMetadata {
    pub agent_id: String,
    pub execution_time: Duration,
    pub tokens_used: usize,
}

pub struct AgentConfig {
    pub enabled: bool,
    pub settings: HashMap<String, Value>,
}
```

## Agent Execution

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
        
        // 2. Schedule execution
        let schedule = self.scheduler.schedule(&agent_tasks)?;
        
        // 3. Execute in parallel where possible
        let results = self.execute_schedule(schedule).await?;
        
        // 4. Coordinate results
        let coordinated = self.coordinator.aggregate(results)?;
        
        Ok(coordinated)
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Agent Isolation
*For any* agent execution, one agent's failure SHALL NOT affect other agents' execution.
**Validates: Requirements 1.1, 1.2**

### Property 2: Finding Consistency
*For any* code input, the same agent SHALL produce consistent findings for unchanged code.
**Validates: Requirements 2.1, 2.2**

### Property 3: Parallel Execution Safety
*For any* parallel agent execution, results SHALL be deterministic regardless of execution order.
**Validates: Requirements 3.1, 3.2**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("Agent not found: {0}")]
    NotFound(String),
    
    #[error("Agent execution failed: {0}")]
    ExecutionFailed(String),
    
    #[error("Agent timeout")]
    Timeout,
    
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    #[error("Provider error: {0}")]
    ProviderError(#[from] ProviderError),
}
```

## Testing Strategy

### Unit Tests
- Agent trait implementation tests
- Registry tests
- Scheduler tests

### Property-Based Tests
- Agent isolation
- Finding consistency
- Parallel execution safety

### Integration Tests
- Multi-agent execution
- Real agent tests

---

## Dependencies

- `ricecoder-providers` - AI providers
- `ricecoder-files` - File operations
- `tokio` - Async runtime

---

## Wiki Documentation Design

### Feature Guide Page

**Location**: `projects/ricecoder.wiki/Multi-Agent-Framework.md`

**Structure**:
- Overview of multi-agent framework
- Key capabilities (specialized agents, orchestration, parallel execution)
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
