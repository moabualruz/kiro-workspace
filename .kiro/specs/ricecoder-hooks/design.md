# Ricecoder Hooks - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: MVP

---

## Overview

The Hooks module provides event-driven automation with triggers for file saves, commands, and custom events. Enables automated workflows and integrations.

## Architecture

```text
┌─────────────────────────────────────────────────────────────┐
│                    Hook Manager                              │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │    Hook     │  │   Event     │  │    Action           │ │
│  │  Registry   │  │   Emitter   │  │    Executor         │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐ │
│  │   Trigger   │  │  Condition  │  │    History          │ │
│  │   Matcher   │  │   Evaluator │  │    Tracker          │ │
│  └─────────────┘  └─────────────┘  └─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Components

### HookManager
- Central coordinator for hooks
- Manages hook lifecycle
- Handles hook execution

### HookRegistry
- Registers hooks
- Stores hook configurations
- Provides hook discovery

### EventEmitter
- Emits events
- Notifies listeners
- Handles event queue

### ActionExecutor
- Executes hook actions
- Handles action types
- Reports results

### TriggerMatcher
- Matches events to triggers
- Supports patterns
- Handles conditions

### ConditionEvaluator
- Evaluates hook conditions
- Supports expressions
- Handles variables

### HistoryTracker
- Tracks hook executions
- Stores results
- Provides history queries

## Data Models

```rust
pub struct Hook {
    pub id: String,
    pub name: String,
    pub description: String,
    pub trigger: Trigger,
    pub conditions: Vec<Condition>,
    pub actions: Vec<Action>,
    pub enabled: bool,
    pub config: HookConfig,
}

pub enum Trigger {
    FileSave { pattern: String },
    FileCreate { pattern: String },
    FileDelete { pattern: String },
    Command { command: String },
    Schedule { cron: String },
    Manual { button: String },
    Custom { event: String },
}

pub struct Condition {
    pub expression: String,
    pub variables: HashMap<String, String>,
}

pub enum Action {
    RunAgent { agent: String, task: AgentTask },
    RunCommand { command: String, args: Vec<String> },
    SendMessage { message: String },
    ModifyFile { path: PathBuf, operation: FileOperation },
    TriggerWorkflow { workflow: String },
    Notify { message: String, level: NotifyLevel },
}

pub enum FileOperation {
    Append { content: String },
    Prepend { content: String },
    Replace { pattern: String, replacement: String },
}

pub enum NotifyLevel {
    Info,
    Warning,
    Error,
}

pub struct HookConfig {
    pub timeout: Duration,
    pub retry: RetryConfig,
    pub async_execution: bool,
}

pub struct RetryConfig {
    pub max_attempts: usize,
    pub delay: Duration,
    pub backoff: BackoffStrategy,
}

pub enum BackoffStrategy {
    Fixed,
    Linear,
    Exponential,
}

pub struct HookExecution {
    pub id: String,
    pub hook_id: String,
    pub trigger_event: Event,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub status: ExecutionStatus,
    pub results: Vec<ActionResult>,
}

pub struct Event {
    pub event_type: String,
    pub data: HashMap<String, Value>,
    pub timestamp: DateTime<Utc>,
}

pub struct ActionResult {
    pub action_index: usize,
    pub status: ActionStatus,
    pub output: Option<String>,
    pub error: Option<String>,
    pub duration: Duration,
}

pub enum ActionStatus {
    Success,
    Failed,
    Skipped,
    Timeout,
}
```

## Hook Definition (YAML)

```yaml
id: format-on-save
name: Format on Save
description: Format code when files are saved

trigger:
  type: file_save
  pattern: "*.rs"

conditions:
  - expression: "file.size < 1000000"

actions:
  - type: run_command
    command: rustfmt
    args: ["{{file.path}}"]
    
  - type: notify
    message: "Formatted {{file.name}}"
    level: info

config:
  timeout: 30s
  async: true
```

## Hook Execution

```rust
impl HookManager {
    pub async fn on_event(&self, event: Event) -> Result<Vec<HookExecution>, HookError> {
        // 1. Find matching hooks
        let hooks = self.registry.find_matching(&event);
        
        // 2. Evaluate conditions
        let applicable: Vec<_> = hooks
            .into_iter()
            .filter(|h| self.condition_evaluator.evaluate(&h.conditions, &event))
            .collect();
        
        // 3. Execute hooks
        let mut executions = Vec::new();
        for hook in applicable {
            let execution = self.execute_hook(&hook, &event).await?;
            executions.push(execution);
        }
        
        // 4. Track history
        for execution in &executions {
            self.history.track(execution);
        }
        
        Ok(executions)
    }
}
```

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Trigger Matching Accuracy
*For any* event, only hooks with matching triggers SHALL be executed.
**Validates: Requirements 1.1, 1.2**

### Property 2: Condition Evaluation Consistency
*For any* condition and event, evaluation SHALL produce consistent results.
**Validates: Requirements 2.1, 2.2**

### Property 3: Action Execution Order
*For any* hook, actions SHALL execute in the defined order.
**Validates: Requirements 3.1, 3.2**

---

## Error Handling

```rust
#[derive(Debug, thiserror::Error)]
pub enum HookError {
    #[error("Hook not found: {0}")]
    NotFound(String),
    
    #[error("Invalid hook: {0}")]
    Invalid(String),
    
    #[error("Action failed: {0}")]
    ActionFailed(String),
    
    #[error("Condition error: {0}")]
    ConditionError(String),
    
    #[error("Timeout")]
    Timeout,
}
```

## Testing Strategy

### Unit Tests
- Trigger matching tests
- Condition evaluation tests
- Action execution tests

### Property-Based Tests
- Trigger matching accuracy
- Condition evaluation consistency
- Action execution order

### Integration Tests
- Full hook execution
- File system triggers

---

## Dependencies

- `ricecoder-agents` - Agent execution
- `ricecoder-files` - File watching
- `notify` - File system events
- `cron` - Schedule parsing
