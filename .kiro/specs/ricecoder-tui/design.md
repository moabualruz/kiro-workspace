# Ricecoder TUI - Design

**Status**: DESIGN PHASE

**Date**: December 1, 2025

**Phase**: Alpha (Core), Beta (Enhanced), MVP (Polish)

---

## Overview

The TUI is the primary user interface for RiceCoder - a beautiful, responsive terminal UI with chat interface, code diffing, and theming support.

## Architecture

```text
┌─────────────────────────────────────────────────────────┐
│                      TUI Application                     │
├─────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐ │
│  │    App      │  │   Event     │  │    Renderer     │ │
│  │   State     │  │   Loop      │  │                 │ │
│  └─────────────┘  └─────────────┘  └─────────────────┘ │
├─────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐ │
│  │    Chat     │  │    Diff     │  │    Prompt       │ │
│  │   Widget    │  │   Widget    │  │    Widget       │ │
│  └─────────────┘  └─────────────┘  └─────────────────┘ │
├─────────────────────────────────────────────────────────┤
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐ │
│  │   Theme     │  │   Input     │  │   Keybindings   │ │
│  │   Manager   │  │   Handler   │  │                 │ │
│  └─────────────┘  └─────────────┘  └─────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

## Components

### App (Main Application)
- Manages application state
- Coordinates widgets
- Handles mode switching (chat/command)

### EventLoop
- Processes keyboard/mouse events
- Handles async AI responses
- Manages streaming display

### ChatWidget
- Conversation display with markdown
- Code block syntax highlighting
- Message streaming
- Copy/edit actions

### DiffWidget
- Side-by-side and unified diff views
- Syntax highlighting
- Hunk-level accept/reject
- Line numbers

### PromptWidget
- Beautiful styled prompt
- Context indicators (git branch, mode, provider)
- Multi-line input

### ThemeManager
- Built-in themes (dark, light, monokai, dracula, nord)
- Custom theme loading from YAML
- Terminal capability detection

## Data Models

```rust
pub struct App {
    pub mode: AppMode,
    pub chat: ChatState,
    pub theme: Theme,
    pub config: TuiConfig,
}

pub enum AppMode {
    Chat,
    Command,
    Diff,
    Help,
}

pub struct ChatState {
    pub messages: Vec<Message>,
    pub input: String,
    pub streaming: bool,
}
```

## Key Decisions

1. **ratatui** for TUI rendering - mature, well-maintained
2. **crossterm** for terminal backend - cross-platform
3. **syntect** for syntax highlighting
4. **similar** for diff generation

## Incremental Delivery

| Phase | Features |
|-------|----------|
| Alpha | Basic TUI, chat, simple diff, built-in themes, free chat |
| Beta | Command blocks, session tabs, custom themes |
| MVP | Performance, accessibility |
