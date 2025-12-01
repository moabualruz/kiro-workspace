# Agent Architecture Steering

**Purpose**: Guide the design and implementation of specialized agents in ricecoder.

**Scope**: All agents (code review, testing, documentation, refactoring, compliance)

---

## Core Principles

1. **Single Responsibility**: Each agent focuses on one specific task
2. **Composability**: Agents can be combined in workflows
3. **Extensibility**: New agents can be added without modifying core
4. **Consistency**: All agents follow the same interface and patterns
5. **Transparency**: Agent decisions are explainable and auditable
6. **Safety**: Agents never execute code; they only analyze and suggest

---

## Agent Interface Contract

Every agent MUST implement:

```rust
pub trait Agent: Send + Sync {
    /// Agent name (e.g., "code-review", "test-generator")
    fn name(&self) -> &str;
    
    /// Human-readable description
    fn description(&self) -> &str;
    
    /// Analyze input and return findings
    async fn analyze(&self, input: &AgentInput) -> Result<AgentOutput>;
    
    /// Check if agent supports this task type
    fn supports(&self, task_type: TaskType) -> bool;
    
    /// Get agent configuration schema
    fn config_schema(&self) -> ConfigSchema;
}
```

### Input Contract

```rust
pub struct AgentInput {
    pub code: String,                    // Code to analyze
    pub context: ProjectContext,         // Project context
    pub config: AgentConfig,             // Agent-specific config
    pub metadata: AnalysisMetadata,      // Analysis context
}
```

### Output Contract

```rust
pub struct AgentOutput {
    pub findings: Vec<Finding>,          // Issues found
    pub suggestions: Vec<Suggestion>,    // Recommendations
    pub severity: Severity,              // Overall severity
    pub metadata: AgentMetadata,         // Execution metadata
}

pub struct Finding {
    pub id: String,                      // Unique finding ID
    pub severity: Severity,              // Critical, Warning, Info
    pub category: String,                // Category (quality, security, performance)
    pub message: String,                 // Human-readable message
    pub location: CodeLocation,          // Where in code
    pub suggestion: Option<String>,      // How to fix
}
```

---

## Agent Lifecycle

### 1. Registration

Agents register with the agent registry:

```rust
let registry = AgentRegistry::new();
registry.register(Box::new(CodeReviewAgent::new(config)));
registry.register(Box::new(TestAgent::new(config)));
```

### 2. Discovery

Agents are discovered by task type:

```rust
let agents = registry.find_agents_for(TaskType::CodeReview);
```

### 3. Execution

Agents are executed in orchestrated workflows:

```rust
let orchestrator = AgentOrchestrator::new(agents);
let results = orchestrator.execute(&input).await?;
```

### 4. Result Aggregation

Results from multiple agents are aggregated:

```rust
pub struct AggregatedResults {
    pub all_findings: Vec<Finding>,
    pub prioritized: Vec<Finding>,      // Sorted by severity
    pub by_agent: HashMap<String, Vec<Finding>>,
    pub conflicts: Vec<Conflict>,
}
```

---

## Agent Configuration

Each agent has a configuration schema:

```yaml
# Example: code-review agent config
agents:
  code-review:
    enabled: true
    checks:
      quality:
        enabled: true
        severity: warning
      security:
        enabled: true
        severity: critical
      performance:
        enabled: true
        severity: info
    custom_rules:
      - pattern: "TODO"
        severity: warning
        message: "TODO comments should be resolved"
```

### Configuration Hierarchy

1. **Global defaults**: `~/.ricecoder/agents/config.yaml`
2. **Project overrides**: `./.ricecoder/agents/config.yaml`
3. **Command-line flags**: `--agent-config`
4. **Runtime configuration**: Programmatic API

---

## Agent Workflow Patterns

### Sequential Workflow

Agents execute in sequence, each using output from previous:

```
Input → Agent1 → Agent2 → Agent3 → Output
```

**Use case**: Generation → Review → Refinement → Validation

### Parallel Workflow

Agents execute in parallel, results are aggregated:

```
Input → Agent1 ┐
        Agent2 ├→ Aggregator → Output
        Agent3 ┘
```

**Use case**: Multiple analysis agents (quality, security, performance)

### Conditional Workflow

Agents execute based on conditions:

```
Input → Decision → Agent1 (if condition1)
                → Agent2 (if condition2)
                → Agent3 (if condition3)
                → Output
```

**Use case**: Different agents for different code types

---

## Agent Error Handling

### Error Categories

1. **Configuration Errors**: Invalid agent config
2. **Input Errors**: Invalid input to agent
3. **Execution Errors**: Agent fails during execution
4. **Provider Errors**: AI provider unavailable
5. **Timeout Errors**: Agent takes too long

### Error Handling Strategy

- **Configuration Errors**: Fail fast with clear message
- **Input Errors**: Validate input before passing to agent
- **Execution Errors**: Log error, continue with other agents
- **Provider Errors**: Fallback to local analysis or skip agent
- **Timeout Errors**: Interrupt agent, use partial results

### Error Reporting

```rust
pub struct AgentError {
    pub agent: String,
    pub error_type: ErrorType,
    pub message: String,
    pub recovery_suggestion: Option<String>,
}
```

---

## Agent Testing

### Unit Testing

- Test agent in isolation with mock input
- Test all check types
- Test configuration options
- Test error conditions

### Integration Testing

- Test agent in orchestrator
- Test with real project context
- Test with multiple agents
- Test result aggregation

### Property-Based Testing

- For any valid code input, agent should produce valid findings
- For any configuration, agent should respect settings
- For any error condition, agent should handle gracefully

---

## Agent Performance

### Performance Targets

| Operation | Target |
|-----------|--------|
| Agent initialization | < 100ms |
| Single agent analysis | < 5 seconds |
| Multiple agents (parallel) | < 10 seconds |
| Result aggregation | < 1 second |

### Performance Optimization

- Cache agent instances
- Parallelize independent agents
- Implement timeouts for long-running agents
- Use incremental analysis where possible
- Cache analysis results

---

## Agent Extensibility

### Adding a New Agent

1. **Define agent struct** implementing `Agent` trait
2. **Implement required methods**: `name()`, `description()`, `analyze()`, `supports()`
3. **Register with registry**: `registry.register(Box::new(MyAgent::new()))`
4. **Add configuration schema**: Define config options
5. **Add tests**: Unit and integration tests
6. **Document**: Add documentation for users

### Example: Adding a Test Agent

```rust
pub struct TestAgent {
    config: TestAgentConfig,
    provider: Arc<dyn Provider>,
}

impl Agent for TestAgent {
    fn name(&self) -> &str { "test-generator" }
    fn description(&self) -> &str { "Generate tests for code" }
    
    async fn analyze(&self, input: &AgentInput) -> Result<AgentOutput> {
        // Analyze code
        // Generate test suggestions
        // Return findings
    }
    
    fn supports(&self, task_type: TaskType) -> bool {
        matches!(task_type, TaskType::TestGeneration)
    }
}
```

---

## Agent Versioning

- Agents follow semantic versioning
- Breaking changes require major version bump
- New checks are minor version bump
- Bug fixes are patch version bump
- Agents can be pinned to specific versions

---

## Agent Monitoring and Observability

### Metrics

- Agent execution time
- Number of findings per agent
- Agent error rate
- Agent usage frequency

### Logging

- Log agent initialization
- Log agent execution start/end
- Log findings and suggestions
- Log errors with context

### Tracing

- Trace agent execution through workflow
- Trace finding propagation
- Trace result aggregation

---

## See Also

- **Code Review Standards**: [code-review-standards.md](./code-review-standards.md)
- **Architecture Standards**: [architecture-standards.md](./architecture-standards.md)
- **Quality Standards**: [quality-standards.md](./quality-standards.md)
- **Specification Process**: [specification-process.md](./specification-process.md)

