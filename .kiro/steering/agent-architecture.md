---
inclusion: always
---

# Agent Architecture Steering

**Purpose**: Guidance for designing and implementing specialized agents in ricecoder. Agents are focused, composable components that perform specific tasks within the ricecoder ecosystem.

---

## Core Principles

1. **Single Responsibility**: Each agent has one clear purpose (e.g., TUI rendering, code analysis, diff generation).
2. **Composability**: Agents integrate into workflows; they don't operate in isolation.
3. **Async-First**: Agents must support async operations for streaming responses and non-blocking I/O.
4. **State Management**: Agents maintain minimal state; prefer immutable data structures.
5. **Error Transparency**: All errors must be explicit and propagated; never silently fail.

---

## Agent Types in Ricecoder

### UI Agents
Render and manage terminal interfaces. Examples: TUI agent, prompt agent, diff agent.

**Characteristics**:
- Manage widget state and lifecycle
- Handle keyboard/mouse events
- Render to terminal using ratatui
- Support theme customization
- Must be responsive to terminal resize events

**Key Patterns**:
- Use `crossterm` for terminal backend
- Implement `Widget` trait from ratatui
- Store theme state in `ThemeManager`
- Use `Event` enum for input handling

### Analysis Agents
Analyze code, generate insights, or validate structure. Examples: code review agent, diff analysis agent.

**Characteristics**:
- Process input data (code, diffs, configs)
- Generate structured output
- Support streaming results
- May be computationally intensive

**Key Patterns**:
- Accept `&str` or `Path` inputs
- Return `Result<Output, Error>` with explicit error types
- Support cancellation via `CancellationToken`
- Implement progress reporting for long operations

### Transformation Agents
Convert between formats or apply changes. Examples: code formatter, diff applier.

**Characteristics**:
- Deterministic transformations
- Preserve source information (line numbers, positions)
- Support partial application (e.g., hunk-level diffs)
- Reversible when possible

**Key Patterns**:
- Accept source and target specifications
- Return detailed change information
- Support dry-run mode
- Provide rollback capability

---

## Implementation Standards

### Module Organization

```
src/agents/
├── mod.rs                 # Re-exports public agent types
├── ui/
│   ├── mod.rs
│   ├── tui.rs            # Main TUI agent
│   ├── widgets/
│   │   ├── chat.rs
│   │   ├── diff.rs
│   │   └── prompt.rs
│   └── theme.rs
├── analysis/
│   ├── mod.rs
│   └── code_review.rs
└── transform/
    ├── mod.rs
    └── diff_applier.rs
```

### Trait Definition

All agents should implement a common interface:

```rust
pub trait Agent: Send + Sync {
    type Input;
    type Output;
    type Error: std::error::Error;

    async fn execute(&self, input: Self::Input) -> Result<Self::Output, Self::Error>;
}
```

### Configuration

Each agent should support configuration:

```rust
pub struct AgentConfig {
    pub enabled: bool,
    pub timeout_ms: u64,
    pub custom_settings: serde_json::Value,
}
```

Configuration sources (in priority order):
1. Runtime overrides (CLI flags, API calls)
2. Project-level config (`.ricecoder/agents.yaml`)
3. User-level config (`~/.ricecoder/agents.yaml`)
4. Built-in defaults

### Error Handling

Use explicit error types with context:

```rust
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("TUI rendering failed: {0}")]
    RenderError(String),
    
    #[error("Configuration error: {0}")]
    ConfigError(#[from] ConfigError),
    
    #[error("Timeout after {0}ms")]
    Timeout(u64),
}
```

Never use generic `String` errors or `anyhow::Error` in public APIs.

### Testing

Each agent must have:
- Unit tests for core logic
- Integration tests for agent composition
- Property tests for deterministic operations (transformations)

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_agent_success() {
        // Test successful execution
    }

    #[tokio::test]
    async fn test_agent_error_handling() {
        // Test error cases
    }
}
```

---

## Ricecoder-Specific Patterns

### TUI Agent Pattern

The TUI agent manages the terminal interface lifecycle:

```rust
pub struct TuiAgent {
    theme: ThemeManager,
    widgets: WidgetRegistry,
    event_loop: EventLoop,
}

impl TuiAgent {
    pub async fn run(&mut self) -> Result<(), TuiError> {
        // Initialize terminal
        // Run event loop
        // Handle resize events
        // Render widgets
    }
}
```

**Key Requirements**:
- Support theme switching without restart
- Handle terminal resize gracefully
- Stream AI responses in real-time
- Support copy/paste operations
- Implement vim-style keybindings (optional)

### Diff Agent Pattern

The diff agent handles code change visualization and application:

```rust
pub struct DiffAgent {
    syntax_highlighter: SyntaxHighlighter,
}

impl DiffAgent {
    pub async fn generate_diff(&self, old: &str, new: &str) -> Result<Diff, DiffError> {
        // Generate unified or side-by-side diff
    }

    pub async fn apply_hunk(&self, source: &str, hunk: &Hunk) -> Result<String, DiffError> {
        // Apply individual hunk
    }
}
```

**Key Requirements**:
- Support multiple diff formats (unified, side-by-side)
- Preserve line numbers and positions
- Support hunk-level accept/reject
- Syntax highlight code blocks

### Chat Agent Pattern

The chat agent manages conversation state and streaming:

```rust
pub struct ChatAgent {
    message_store: MessageStore,
    streaming_handler: StreamingHandler,
}

impl ChatAgent {
    pub async fn send_message(&mut self, msg: &str) -> Result<Stream<String>, ChatError> {
        // Send message and return streaming response
    }
}
```

**Key Requirements**:
- Support streaming responses
- Maintain conversation history
- Render markdown with code blocks
- Support message editing/deletion

---

## Composition and Workflows

Agents compose into workflows:

```rust
pub struct Workflow {
    agents: Vec<Box<dyn Agent>>,
}

impl Workflow {
    pub async fn execute(&self) -> Result<WorkflowOutput, WorkflowError> {
        // Execute agents sequentially or in parallel
        // Handle errors and retries
        // Aggregate results
    }
}
```

**Patterns**:
- Sequential: Agent A → Agent B → Agent C
- Parallel: Agent A, Agent B, Agent C (concurrent)
- Conditional: If Agent A succeeds, run Agent B
- Retry: Retry failed agents with backoff

---

## See Also

- **Architecture Standards**: [.kiro/steering/architecture-standards.md](./architecture-standards.md) - Project structure and module organization
- **Rust Code Quality**: [.kiro/steering/rust-code-quality.md](./rust-code-quality.md) - Rust-specific standards and patterns
- **Quality Standards**: [.kiro/steering/quality-standards.md](./quality-standards.md) - Testing and error handling
- **Ricecoder TUI Spec**: [.kiro/specs/ricecoder-tui/](../../.kiro/specs/ricecoder-tui/) - TUI agent requirements and design
