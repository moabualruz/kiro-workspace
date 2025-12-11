# Design Document

## Overview

This design document describes the technical architecture and implementation approach for the RiceCoder TUI Improvement feature. The design builds upon the existing ricecoder crate structure, enhancing and extending existing crates rather than replacing them.

### Design Principles

1. **Enhance, Don't Replace**: Add features to existing crates; introduce new crates only when necessary
2. **TUI-Driven Architecture**: All components designed around TUI user flows
3. **Async-First**: All I/O operations use async/await with tokio runtime
4. **Type Safety**: Leverage Rust's type system for compile-time correctness
5. **Configuration-Driven**: Behavior customizable via YAML/JSONC configuration
6. **Graceful Degradation**: System works with reduced functionality when components unavailable

### Existing Crates to Enhance

The following existing crates will be enhanced with new features:

| Crate | Current Purpose | Enhancements |
|-------|-----------------|--------------|
| `ricecoder-tui` | Terminal UI with themes, widgets, chat, diff | Banner SVG rendering, responsive layout improvements, command palette widget, scroll management |
| `ricecoder-sessions` | Multi-session support with persistence | Compaction algorithm, export to markdown, auto-summarization, title generation |
| `ricecoder-storage` | Data persistence and configuration | Configuration priority merging, schema validation, hot-reload |
| `ricecoder-providers` | AI provider integration | Connection status monitoring, model metadata display, provider switching UI |
| `ricecoder-tools` | Webfetch, patch, todo, search tools | File editing with 9 strategies, batch execution, Levenshtein matching |
| `ricecoder-files` | File operations | File watching with debounce, ripgrep integration, glob patterns |
| `ricecoder-commands` | Command system | Slash command palette, fuzzy search, command history |
| `ricecoder-keybinds` | Keyboard shortcuts | Vim mode enhancements, leader key, context-aware bindings |
| `ricecoder-lsp` | Internal LSP rules and semantic analysis | Diagnostics display in TUI, hover info rendering |
| `ricecoder-external-lsp` | External LSP server integration | TUI integration for diagnostics, status display |
| `ricecoder-github` | GitHub integration | PR handling UI, workflow generation |
| `ricecoder-mcp` | MCP server integration | Server status display, tool fetching UI |
| `ricecoder-undo-redo` | Undo/redo system | File change tracking, state snapshots, session-scoped history |
| `ricecoder-agents` | Agent system | Permission management UI, agent mode selection |
| `ricecoder-execution` | Execution engine | Bash execution with progress, timeout handling |
| `ricecoder-images` | Image handling and display | Banner SVG rendering, sixel/unicode fallback |
| `ricecoder-orchestration` | Workflow orchestration | TUI integration for workflow status |
| `ricecoder-permissions` | Permission management | Permission prompts in TUI |

### New Crates (Minimal - Only When Necessary)

Only introduce new crates when functionality doesn't fit existing crates:

| Crate | Purpose | Justification |
|-------|---------|---------------|
| `ricecoder-help` | Help system and documentation | Dedicated help dialog, searchable documentation, keyboard shortcut reference |
| `ricecoder-vcs` | VCS integration | Git branch tracking, status display in status bar (git2 already in deps) |

**Note**: Theme management already exists in `ricecoder-tui` (theme.rs, theme_loader.rs, theme_registry.rs). Observability can be added to existing logging in `ricecoder-storage` or `ricecoder-cli`.

---

## Architecture

### High-Level Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│                        User Interface Layer                          │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐   │
│  │   Banner    │ │   Layout    │ │   Widgets   │ │   Themes    │   │
│  │  Component  │ │   Manager   │ │   Library   │ │   Manager   │   │
│  └─────────────┘ └─────────────┘ └─────────────┘ └─────────────┘   │
├─────────────────────────────────────────────────────────────────────┤
│                      Application Logic Layer                         │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐   │
│  │  Commands   │ │  Sessions   │ │    Tools    │ │  Providers  │   │
│  │   System    │ │   Manager   │ │   Registry  │ │   Manager   │   │
│  └─────────────┘ └─────────────┘ └─────────────┘ └─────────────┘   │
├─────────────────────────────────────────────────────────────────────┤
│                      Integration Layer                               │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐   │
│  │     LSP     │ │     MCP     │ │   GitHub    │ │     VCS     │   │
│  │   Client    │ │   Client    │ │   Client    │ │   Client    │   │
│  └─────────────┘ └─────────────┘ └─────────────┘ └─────────────┘   │
├─────────────────────────────────────────────────────────────────────┤
│                      Infrastructure Layer                            │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐   │
│  │   Storage   │ │   Logging   │ │   Config    │ │   Events    │   │
│  │   Manager   │ │   System    │ │   Loader    │ │     Bus     │   │
│  └─────────────┘ └─────────────┘ └─────────────┘ └─────────────┘   │
└─────────────────────────────────────────────────────────────────────┘
```

### Component Interaction Flow

```
User Input → Event Loop → Command Router → Handler → State Update → Render
     ↑                                                      │
     └──────────────────────────────────────────────────────┘
```

### Crate Dependency Graph (Existing + Enhanced)

```
ricecoder-cli
├── ricecoder-tui (enhanced)
│   ├── ricecoder-keybinds (enhanced)
│   ├── ricecoder-images (enhanced - banner rendering)
│   └── ricecoder-help (new)
├── ricecoder-sessions (enhanced)
│   ├── ricecoder-undo-redo (enhanced)
│   └── ricecoder-storage (enhanced)
├── ricecoder-commands (enhanced)
├── ricecoder-tools (enhanced)
│   ├── ricecoder-files (enhanced)
│   └── ricecoder-execution (enhanced)
├── ricecoder-providers (enhanced)
├── ricecoder-lsp (enhanced - internal rules)
├── ricecoder-external-lsp (enhanced - external servers)
├── ricecoder-mcp (enhanced)
├── ricecoder-github (enhanced)
├── ricecoder-vcs (new - git integration)
├── ricecoder-agents (enhanced)
├── ricecoder-permissions (enhanced)
└── ricecoder-orchestration (enhanced)
```

---

