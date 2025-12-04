# Hooks System - Design

**Status**: Phase 3 - MVP Features

**Date**: December 4, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Detailed documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

The Hooks System enables event-driven automation through a registry of hooks that trigger on specific events. Hooks can execute shell commands, call functions, or trigger other hooks.

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    System Events                             │
│  (file_saved, test_passed, generation_complete, etc.)       │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│                  Event Dispatcher                            │
│  - Trigger matching hooks                                   │
│  - Pass event context                                       │
│  - Handle hook execution                                    │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│                  Hook Registry                               │
│  ┌──────────────────────────────────────────────────────┐  │
│  │         Hook Storage & Management                    │  │
│  │  - Store hooks in memory                             │  │
│  │  - Persist to configuration                          │  │
│  │  - Enable/disable hooks                              │  │
│  └──────────────────────────────────────────────────────┘  │
└────────────────────────┬────────────────────────────────────┘
                         │
┌────────────────────────▼────────────────────────────────────┐
│                  Hook Executor                               │
│  ┌──────────────────────────────────────────────────────┐  │
│  │         Action Execution                             │  │
│  │  - Execute shell commands                            │  │
│  │  - Call functions                                    │  │
│  │  - Chain hooks                                       │  │
│  │  - Handle timeouts                                   │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

## Components and Interfaces

### Hook Registry Component

**Responsibility**: Store and manage hooks

**Interface**:
```rust
pub trait HookRegistry {
    fn register_hook(&mut self, hook: Hook) -> Result<String>;
    fn unregister_hook(&self, hook_id: &str) -> Result<()>;
    fn get_hook(&self, hook_id: &str) -> Result<Hook>;
    fn list_hooks(&self) -> Result<Vec<Hook>>;
    fn list_hooks_for_event(&self, event: &str) -> Result<Vec<Hook>>;
    fn enable_hook(&mut self, hook_id: &str) -> Result<()>;
    fn disable_hook(&mut self, hook_id: &str) -> Result<()>;
}
```

### Event Dispatcher Component

**Responsibility**: Dispatch events and trigger hooks

**Interface**:
```rust
pub trait EventDispatcher {
    async fn dispatch_event(&self, event: Event) -> Result<()>;
    fn register_event_listener(&mut self, listener: Box<dyn EventListener>) -> Result<()>;
    fn unregister_event_listener(&mut self, listener_id: &str) -> Result<()>;
}
```

### Hook Executor Component

**Responsibility**: Execute hook actions

**Interface**:
```rust
pub trait HookExecutor {
    async fn execute_hook(&self, hook: &Hook, context: &EventContext) -> Result<HookResult>;
    async fn execute_action(&self, action: &Action, context: &EventContext) -> Result<ActionResult>;
}
```

## Data Models

### Core Types

```rust
pub struct Hook {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub event: String,
    pub action: Action,
    pub enabled: bool,
    pub tags: Vec<String>,
    pub metadata: serde_json::Value,
}

pub enum Action {
    Command(CommandAction),
    Function(FunctionAction),
    Chain(ChainAction),
}

pub struct CommandAction {
    pub command: String,
    pub args: Vec<String>,
    pub timeout_ms: Option<u64>,
    pub capture_output: bool,
}

pub struct FunctionAction {
    pub function_name: String,
    pub parameters: serde_json::Value,
}

pub struct ChainAction {
    pub hook_ids: Vec<String>,
}

pub struct Event {
    pub event_type: String,
    pub context: EventContext,
    pub timestamp: SystemTime,
}

pub struct EventContext {
    pub data: serde_json::Value,
    pub metadata: serde_json::Value,
}

pub struct HookResult {
    pub hook_id: String,
    pub status: HookStatus,
    pub output: Option<String>,
    pub error: Option<String>,
    pub duration_ms: u64,
}

pub enum HookStatus {
    Success,
    Failed,
    Timeout,
    Skipped,
}
```

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Hook Execution Order

*For any* event with multiple registered hooks, hooks SHALL execute in the order they were registered.

**Validates: Requirements Hooks-2.1, Hooks-2.2**

**Rationale**: Predictable execution order is essential for reliable automation.

### Property 2: Hook Context Passing

*For any* hook execution, the hook SHALL receive accurate event context with all relevant information.

**Validates: Requirements Hooks-2.1, Hooks-2.2**

**Rationale**: Hooks must have accurate context to make correct decisions.

### Property 3: Hook Isolation

*For any* hook failure, other hooks for the same event SHALL continue executing.

**Validates: Requirements Hooks-2.1, Hooks-2.2**

**Rationale**: One hook's failure should not prevent other hooks from running.

### Property 4: Hook Chaining

*For any* chain of hooks, each hook SHALL receive the output of the previous hook as context.

**Validates: Requirements Hooks-4.1, Hooks-4.2**

**Rationale**: Hook chains must maintain context across the chain.

### Property 5: Hook Configuration Persistence

*For any* hook registered and saved to configuration, reloading configuration SHALL restore the hook with identical properties.

**Validates: Requirements Hooks-3.1, Hooks-3.2**

**Rationale**: Hook configuration must persist across restarts.

### Property 6: Hook Enable/Disable

*For any* disabled hook, the hook SHALL NOT execute when its event is triggered.

**Validates: Requirements Hooks-1.1, Hooks-1.2**

**Rationale**: Disabled hooks must not execute.

## Error Handling

- **Invalid Hook Configuration**: Return validation error with details
- **Hook Execution Failure**: Log error and continue with other hooks
- **Hook Timeout**: Terminate hook and mark as timeout
- **Missing Event Context**: Provide default context
- **Configuration Load Failure**: Use previously loaded configuration

## Testing Strategy

### Unit Tests

- Hook registration and storage
- Hook enable/disable
- Event dispatching
- Hook execution
- Hook chaining
- Configuration loading

### Integration Tests

- End-to-end hook workflow
- Multiple hooks for same event
- Hook chaining
- Configuration persistence
- Error handling

### Property-Based Tests

- **Property 1**: Hook execution order (100+ iterations)
- **Property 2**: Hook context passing (100+ iterations)
- **Property 3**: Hook isolation (100+ iterations)
- **Property 4**: Hook chaining (100+ iterations)
- **Property 5**: Hook configuration persistence (100+ iterations)
- **Property 6**: Hook enable/disable (100+ iterations)

### Performance Tests

- Measure hook execution time
- Measure event dispatch time
- Profile memory usage
- Test with many hooks

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-hooks/requirements.md`
- **Tasks**: `.kiro/specs/ricecoder-hooks/tasks.md`
- **Main Design**: `.kiro/specs/ricecoder/design.md`
