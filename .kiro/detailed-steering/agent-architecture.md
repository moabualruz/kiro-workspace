---
inclusion: always
---

# Agent Architecture

**Purpose**: Designing and implementing specialized agents in ricecoder. Agents are focused, composable components performing specific tasks.

## Core Principles

Single responsibility per agent. Composability into workflows. Async-first for streaming responses. Minimal state with immutable data structures. Explicit error propagation.

## Agent Types

| Type | Purpose | Examples | Key Patterns |
|------|---------|----------|--------------|
| **UI Agents** | Terminal interfaces | TUI, prompt, diff | `crossterm` backend, `Widget` trait, `ThemeManager`, `Event` enum |
| **Analysis Agents** | Code analysis/insights | Code review, diff analysis | `&str`/`Path` inputs, `Result<Output, Error>`, `CancellationToken`, progress reporting |
| **Transformation Agents** | Format conversion/changes | Code formatter, diff applier | Source/target specs, detailed change info, dry-run mode, rollback capability |

## Implementation Standards

**Module Organization**:

```
src/agents/
├── mod.rs                 # Re-exports
├── ui/mod.rs, tui.rs, widgets/
├── analysis/mod.rs, code_review.rs
└── transform/mod.rs, diff_applier.rs
```

**Common Trait**:

```rust
pub trait Agent: Send + Sync {
    type Input; type Output; type Error: std::error::Error;
    async fn execute(&self, input: Self::Input) -> Result<Self::Output, Self::Error>;
}
```

**Configuration Priority**: Runtime overrides → Project config → User config → Built-in defaults

**Error Handling**: Explicit error types with `thiserror`, never generic `String` errors

**Testing**: Unit tests (core logic), integration tests (composition), property tests (deterministic operations)

## Ricecoder Patterns

**TUI Agent**: Theme switching without restart, graceful terminal resize, real-time AI streaming, copy/paste support, optional vim keybindings

**Diff Agent**: Multiple formats (unified/side-by-side), preserve line numbers, hunk-level accept/reject, syntax highlighting

**Chat Agent**: Streaming responses, conversation history, markdown rendering, message editing/deletion

## Workflows

**Composition Patterns**: Sequential (A → B → C), Parallel (A, B, C concurrent), Conditional (if A succeeds, run B), Retry (failed agents with backoff)

## AI Assistant Guidelines

**Automatic Loading**: Load this file when detecting: "agent", "ricecoder", "TUI", "async", "workflow", "composition", "specialized component"

**Agent Architecture Enforcement**:

- Ensure single responsibility per agent
- Validate async-first patterns
- Recommend proper error propagation
- Enforce composability principles

## Conditional Loading

**Always Load When**: Working on ricecoder project, designing agent systems, implementing specialized components, building composable workflows

**Load When Needed** (trigger keywords in parentheses):

- **Architecture Design** (architecture, patterns): [architecture-standards.md](./architecture-standards.md)
- **Rust Implementation** (rust, async, traits): [rust-code-quality.md](./rust-code-quality.md)
- **Quality Implementation** (testing, quality): [quality-standards.md](./quality-standards.md)
- **TUI Development** (TUI, interface, widgets): ricecoder TUI specs

## See Also

**Project Resources**: [RiceCoder TUI Spec](../../.kiro/specs/ricecoder-tui-improvement/) | [RiceCoder Architecture](../../projects/ricecoder/docs/architecture.md) | [Agent Examples](../../projects/ricecoder/src/agents/)

**Best Practices**: [Rust Async Patterns](../../learning/best-practices/rust/async-patterns.md) | [Error Handling Patterns](../../learning/best-practices/rust/error-handling.md) | [TUI Development Guide](../../learning/best-practices/rust/tui-development.md)

**Templates**: [Agent Templates](../../learning/templates/rust/agent-templates/) | [TUI Widget Templates](../../learning/templates/ui-compositions/tui-widgets/)

**Related Standards**: [Architecture Standards](./architecture-standards.md) | [Rust Code Quality](./rust-code-quality.md) | [Quality Standards](./quality-standards.md)
