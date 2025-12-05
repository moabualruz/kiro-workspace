# Hooks System - Design

**Status**: Phase 3 - MVP Features

**Date**: December 4, 2025

---

## ⚠️ CRITICAL CONSTRAINT: Folder Structure

**ALL implementation MUST be placed in `projects/ricecoder/` directory structure ONLY.**

- ✅ Code: `projects/ricecoder/src/`
- ✅ Tests: `projects/ricecoder/tests/`
- ✅ Configuration: `projects/ricecoder/config/`
- ✅ Documentation: `projects/ricecoder.wiki/`
- ❌ NEVER modify `automation/` folder
- ❌ NEVER modify other workspace folders
- ❌ NEVER create files outside `projects/ricecoder/` or `projects/ricecoder.wiki/`

This constraint applies to ALL tasks, code generation, and file modifications.

---

## Overview

The Hooks System enables event-driven automation through a registry of hooks that trigger on specific events. Hooks can execute shell commands, call functions, or trigger other hooks. The system is built on configuration-driven architecture, integrates with ricecoder-storage for centralized configuration management, and reuses common patterns from other ricecoder crates to minimize duplication.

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

// When an event is dispatched:
// 1. EventDispatcher queries HookRegistry for hooks matching event type
// 2. For each matching hook:
//    a. Evaluate hook condition against event context
//    b. If condition passes, invoke HookExecutor
//    c. HookExecutor executes the hook action
//    d. Collect results and continue with next hook
```

### Hook Executor Component

**Responsibility**: Execute hook actions

**Interface**:
```rust
pub trait HookExecutor {
    async fn execute_hook(&self, hook: &Hook, context: &EventContext) -> Result<HookResult>;
    async fn execute_action(&self, action: &Action, context: &EventContext) -> Result<ActionResult>;
}

// Execution flow:
// 1. Receive hook and event context
// 2. Perform variable substitution in action parameters
// 3. Route to appropriate executor based on action type:
//    - CommandAction: Execute shell command
//    - ToolCallAction: Resolve tool, bind parameters, invoke tool
//    - AiPromptAction: Substitute variables, send to AI assistant
//    - ChainAction: Execute hooks in sequence, passing output
// 4. Capture output and return HookResult
```

### Tool Registry Component

**Responsibility**: Discover and resolve tools for tool call actions

**Interface**:
```rust
pub trait ToolRegistry {
    fn register_tool(&mut self, tool: ToolDefinition) -> Result<()>;
    fn resolve_tool(&self, tool_name: &str) -> Result<ToolDefinition>;
    fn list_tools(&self) -> Result<Vec<ToolDefinition>>;
}

pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub path: String,  // Path to tool executable or handler
    pub parameters: Vec<ToolParameter>,
    pub return_type: String,
}

pub struct ToolParameter {
    pub name: String,
    pub description: String,
    pub param_type: String,
    pub required: bool,
    pub default_value: Option<serde_json::Value>,
}

// Tool path resolution:
// 1. Tool name is looked up in ToolRegistry
// 2. Tool path is resolved (can be):
//    - Absolute path to executable
//    - Relative path within ricecoder
//    - Reference to internal tool handler
// 3. Tool is invoked with bound parameters
// 4. Output is captured and returned
```

### Variable Substitution Component

**Responsibility**: Substitute variables in parameters and prompts

**Interface**:
```rust
pub trait VariableSubstitutor {
    fn substitute(&self, template: &str, context: &EventContext) -> Result<String>;
    fn substitute_json(&self, value: &ParameterValue, context: &EventContext) -> Result<serde_json::Value>;
}

// Variable substitution process:
// 1. Parse template for placeholders: {{variable_name}}
// 2. Look up variable in event context
// 3. Replace placeholder with actual value
// 4. Handle missing variables with error or default
// 5. Support nested paths: {{file.path}}, {{metadata.size}}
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
    pub condition: Option<Condition>,
}

pub enum Action {
    Command(CommandAction),
    ToolCall(ToolCallAction),
    AiPrompt(AiPromptAction),
    Chain(ChainAction),
}

pub struct CommandAction {
    pub command: String,
    pub args: Vec<String>,
    pub timeout_ms: Option<u64>,
    pub capture_output: bool,
}

pub struct ToolCallAction {
    pub tool_name: String,
    pub tool_path: String,  // Path to tool executable or handler (visible in config)
    pub parameters: ParameterBindings,
    pub timeout_ms: Option<u64>,
}

pub struct ParameterBindings {
    pub bindings: HashMap<String, ParameterValue>,
}

pub enum ParameterValue {
    Literal(serde_json::Value),
    Variable(String),  // e.g., "file_path", "old_content_hash"
    Expression(String), // e.g., "{{file_path}}/subdir"
}

pub struct AiPromptAction {
    pub prompt_template: String,
    pub variables: HashMap<String, String>,
    pub model: Option<String>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
    pub stream: bool,
}

pub struct ChainAction {
    pub hook_ids: Vec<String>,
    pub pass_output: bool,  // Pass previous hook output as context
}

pub struct Condition {
    pub expression: String,
    pub context_keys: Vec<String>,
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

pub struct HookTemplate {
    pub name: String,
    pub description: String,
    pub event: String,
    pub action: Action,
    pub parameters: Vec<TemplateParameter>,
}

pub struct TemplateParameter {
    pub name: String,
    pub description: String,
    pub required: bool,
    pub default_value: Option<String>,
}

// File operation events
pub enum FileOperationEvent {
    Created { path: PathBuf, size: u64, timestamp: SystemTime },
    Modified { path: PathBuf, old_hash: String, new_hash: String, timestamp: SystemTime },
    Deleted { path: PathBuf, timestamp: SystemTime },
    Renamed { old_path: PathBuf, new_path: PathBuf, timestamp: SystemTime },
    Moved { old_path: PathBuf, new_path: PathBuf, timestamp: SystemTime },
    Read { path: PathBuf, timestamp: SystemTime },
}

pub enum DirectoryOperationEvent {
    Created { path: PathBuf, timestamp: SystemTime },
    Deleted { path: PathBuf, timestamp: SystemTime },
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

### Property 7: Variable Substitution Accuracy

*For any* hook with variable placeholders (e.g., `{{file_path}}`), all variables SHALL be correctly substituted with values from the event context.

**Validates: Requirements Hooks-4.6.3, Hooks-4.7.2**

**Rationale**: Incorrect variable substitution leads to wrong tool parameters or prompts.

### Property 8: Tool Call Parameter Binding

*For any* tool call action, all required parameters SHALL be bound from event context or provided as literals, and the tool SHALL be called with the correct parameters.

**Validates: Requirements Hooks-4.6.1, Hooks-4.6.2, Hooks-4.6.4**

**Rationale**: Tool calls must receive correct parameters to function properly.

### Property 9: File Operation Event Accuracy

*For any* file operation, the system SHALL emit the correct event type with accurate file paths and metadata.

**Validates: Requirements Hooks-4.5.1 through Hooks-4.5.8**

**Rationale**: Hooks depend on accurate file operation events to trigger correctly.

### Property 10: AI Prompt Variable Substitution

*For any* AI prompt action, all variables in the prompt template SHALL be substituted with event context values before sending to the AI assistant.

**Validates: Requirements Hooks-4.7.1, Hooks-4.7.2**

**Rationale**: AI prompts must contain accurate context to generate relevant responses.

## Hook Invocation Flow

### Event Emission and Hook Triggering

When a system event occurs (e.g., file is modified), the following flow happens:

```
1. Event Occurs (e.g., file_modified)
   ↓
2. Event Emitter creates Event with context
   - event_type: "file_modified"
   - context: {file_path: "/path/to/file", old_hash: "abc123", new_hash: "def456"}
   ↓
3. EventDispatcher.dispatch_event(event) is called
   ↓
4. EventDispatcher queries HookRegistry for hooks matching "file_modified"
   ↓
5. For each matching hook:
   a. Evaluate condition against event context
   b. If condition passes:
      - HookExecutor.execute_hook(hook, context)
      - Variable substitution in action parameters
      - Route to appropriate action executor
      - Capture output
   c. If condition fails:
      - Skip hook, mark as skipped
   ↓
6. Collect all results and return
```

### Tool Invocation

When a hook has a ToolCallAction:

```
1. HookExecutor receives ToolCallAction with tool_path
   ↓
2. Tool path is used directly (no registry lookup needed)
   - Can be absolute path: /usr/local/bin/formatter
   - Can be relative path: ./tools/formatter
   - Can be internal handler: ricecoder::tools::formatter
   ↓
3. For each parameter in hook action:
   a. Perform variable substitution from event context
   b. Validate parameter type
   c. If required and missing: return error
   ↓
4. Invoke tool at tool_path with bound parameters
   - Tool path: from hook configuration
   - Parameters: substituted and validated
   ↓
5. Capture tool output and return as HookResult
```

### Variable Substitution in Actions

Variables are substituted in the following order:

1. **Event Context Variables**: `{{file_path}}`, `{{old_hash}}`, `{{new_hash}}`
2. **Nested Paths**: `{{metadata.size}}`, `{{context.user_id}}`
3. **Expressions**: `{{file_path}}/subdir` (literal text with variable substitution)
4. **Defaults**: If variable not found, use default or error

Example with tool path visible:
```yaml
hooks:
  - name: "Format on save"
    event: "file_modified"
    action:
      type: "tool_call"
      tool_name: "code_formatter"
      tool_path: "/usr/local/bin/prettier"    # Visible tool path
      parameters:
        file_path: "{{file_path}}"            # Substituted from event context
        output_dir: "/tmp/formatted"          # Literal value
        format: "{{file_extension}}"          # Substituted from event context
```

### File Operation Events

The system emits granular events for every file operation:

1. **file_created** - When a file is created
   - Context: `{file_path, size, timestamp}`
2. **file_modified** - When a file is modified
   - Context: `{file_path, old_hash, new_hash, timestamp}`
3. **file_deleted** - When a file is deleted
   - Context: `{file_path, timestamp}`
4. **file_renamed** - When a file is renamed
   - Context: `{old_path, new_path, timestamp}`
5. **file_moved** - When a file is moved
   - Context: `{old_path, new_path, timestamp}`
6. **file_read** - When a file is read
   - Context: `{file_path, timestamp}`
7. **directory_created** - When a directory is created
   - Context: `{directory_path, timestamp}`
8. **directory_deleted** - When a directory is deleted
   - Context: `{directory_path, timestamp}`

## Configuration Management

### Configuration Hierarchy

The hooks system follows a configuration hierarchy with the following priority (highest to lowest):

1. **Runtime**: Configuration passed programmatically at runtime
2. **Project**: Configuration in `.ricecoder/hooks.yaml` (project-specific)
3. **User**: Configuration in `~/.ricecoder/hooks.yaml` (user-level)
4. **Built-in**: Built-in hook templates and defaults
5. **Fallback**: System defaults

### Configuration Sources

- **YAML Format**: Human-readable configuration files
- **Storage Integration**: Uses `ricecoder-storage` crate for path resolution
- **PathResolver**: Cross-platform path handling via `ricecoder-storage`
- **Hot-Reload**: Configuration changes detected and reloaded without restart

### Hook Templates

Built-in templates for common patterns:
- File save hooks (run tests, format code)
- Git hooks (pre-commit, post-commit)
- Build hooks (pre-build, post-build)
- Custom templates (user-defined patterns)

## Error Handling

- **Invalid Hook Configuration**: Return validation error with details
- **Hook Execution Failure**: Log error and continue with other hooks
- **Hook Timeout**: Terminate hook and mark as timeout
- **Missing Event Context**: Provide default context
- **Configuration Load Failure**: Use previously loaded configuration
- **Invalid Condition**: Skip hook with warning
- **Template Not Found**: Return clear error message

## Module Organization

The hooks system follows Rust module organization standards:

```
src/
├── lib.rs                    # Re-exports public types
├── registry/
│   ├── mod.rs               # Re-exports
│   └── storage.rs           # Hook storage implementation
├── executor/
│   ├── mod.rs               # Re-exports
│   ├── runner.rs            # Hook execution logic
│   └── condition.rs         # Conditional execution
├── dispatcher/
│   ├── mod.rs               # Re-exports
│   └── event.rs             # Event dispatching
├── config/
│   ├── mod.rs               # Re-exports
│   ├── loader.rs            # Configuration loading
│   ├── validator.rs         # Configuration validation
│   └── templates.rs         # Hook templates
└── error.rs                 # Error types
```

### Public API

All public types are re-exported in `lib.rs` for clean API:
- `HookRegistry` trait
- `EventDispatcher` trait
- `HookExecutor` trait
- `Hook`, `Action`, `Event` data models
- Error types

### Code Reusability

The hooks system reuses common patterns from other ricecoder crates:
- **ricecoder-storage**: Configuration loading and path resolution
- **ricecoder-files**: File operations (if needed)
- **Common error types**: Shared error handling patterns
- **Configuration validation**: Shared validation utilities

## Testing Strategy

### Unit Tests

- Hook registration and storage
- Hook enable/disable
- Event dispatching
- Hook execution
- Hook chaining
- Configuration loading
- Condition evaluation
- Template instantiation

### Integration Tests

- End-to-end hook workflow
- Multiple hooks for same event
- Hook chaining
- Configuration persistence
- Configuration hierarchy
- Error handling
- Hot-reload functionality

### Property-Based Tests

- **Property 1**: Hook execution order (100+ iterations)
- **Property 2**: Hook context passing (100+ iterations)
- **Property 3**: Hook isolation (100+ iterations)
- **Property 4**: Hook chaining (100+ iterations)
- **Property 5**: Hook configuration persistence (100+ iterations)
- **Property 6**: Hook enable/disable (100+ iterations)

### Performance Tests

- Measure hook execution time (target: <100ms for simple, <1s for complex)
- Measure event dispatch time
- Measure configuration loading time (target: <500ms)
- Profile memory usage
- Test with many hooks (100+)

## Design Decisions and Rationales

### Configuration-Driven Architecture

**Decision**: Use configuration files (YAML) as source of truth for hook definitions.

**Rationale**: Enables users to manage hooks without code changes, supports runtime customization, and aligns with ricecoder's configuration-driven approach.

### Storage Integration

**Decision**: Use `ricecoder-storage` crate for configuration loading and path resolution.

**Rationale**: Ensures consistency with other ricecoder features, provides cross-platform path handling, and centralizes configuration management.

### Trait-Based Interfaces

**Decision**: Define `HookRegistry`, `EventDispatcher`, and `HookExecutor` as traits.

**Rationale**: Enables multiple implementations, supports testing with mocks, and allows future extensibility.

### Hook Isolation

**Decision**: Hook failures do not affect other hooks for the same event.

**Rationale**: Improves reliability and prevents cascading failures. Errors are logged but don't block other hooks.

### Conditional Execution

**Decision**: Support optional conditions on hooks for context-based filtering.

**Rationale**: Enables more sophisticated automation patterns without requiring hook chaining.

### Hook Templates

**Decision**: Provide built-in templates for common patterns.

**Rationale**: Reduces configuration boilerplate and helps users get started quickly.

---

## Related Documents

- **Requirements**: `.kiro/specs/ricecoder-hooks/requirements.md`
- **Tasks**: `.kiro/specs/ricecoder-hooks/tasks.md`
- **Main Design**: `.kiro/specs/ricecoder/design.md`
- **Storage Integration**: `.kiro/specs/ricecoder-storage/design.md`
