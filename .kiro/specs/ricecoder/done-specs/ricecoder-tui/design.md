# Ricecoder TUI - Design

**Status**: DESIGN PHASE - COMPLETE

**Date**: December 1, 2025

**Last Updated**: December 2, 2025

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

## Correctness Properties

A property is a characteristic or behavior that should hold true across all valid executions of a system—essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.

### Property 1: Responsive Layout Adaptation

*For any* terminal size change event, the TUI system SHALL recalculate and re-render the layout without losing application state or user data.

Validates: Requirements 1.1, 1.2

### Property 2: Theme Consistency

*For any* theme selection, all UI components SHALL apply the selected theme colors and styling consistently across the entire interface.

Validates: Requirements 2.1, 2.2, 2.4

### Property 3: Diff Display Accuracy

*For any* code diff, the TUI system SHALL display all added, removed, and unchanged lines with correct line numbers and visual indicators.

Validates: Requirements 3.1, 3.2, 3.5

### Property 4: Hunk-Level Approval Isolation

*For any* hunk approval decision, accepting or rejecting a hunk SHALL only affect that specific hunk and not modify other hunks in the diff.

Validates: Requirements 3.4, 3.6

### Property 5: Chat Message Streaming Completeness

*For any* streaming AI response, all tokens received SHALL be displayed in order without loss or duplication.

Validates: Requirements 7.3, 7.4

### Property 6: Keyboard Navigation Completeness

*For any* interactive component, all focusable elements SHALL be reachable via keyboard navigation without requiring mouse input.

Validates: Requirements 4.1, 4.2, 4.3, 4.4, 4.5, 10.2

### Property 7: Mode Switching Consistency

*For any* mode switch (chat ↔ command), the TUI system SHALL preserve application state and allow switching back without data loss.

Validates: Requirements 8.5

### Property 8: Prompt Context Accuracy

*For any* prompt display, the context indicators (git branch, mode, provider) SHALL reflect the current application state accurately.

Validates: Requirements 9.1, 9.2, 9.3, 9.4

### Property 9: Theme Switching Without Restart

*For any* theme change, the new theme SHALL apply immediately to all UI elements without requiring application restart.

Validates: Requirements 2.4

### Property 10: Accessibility High Contrast

*For any* high contrast mode enabled, all text SHALL maintain sufficient color contrast ratio (WCAG AA minimum 4.5:1) for readability.

Validates: Requirements 10.3

## Design Decisions and Rationales

### Key Design Decisions

### Technology Choices

1. **ratatui for TUI Rendering**
   - Rationale: Mature, actively maintained, excellent documentation, used by industry tools (Helix, Zellij)
   - Alternative considered: Cursive (less active), Druid (not TUI-focused)
   - Trade-off: Slightly higher learning curve, but better long-term support

2. **crossterm for Terminal Backend**
   - Rationale: Cross-platform (Windows, macOS, Linux), pure Rust, no external dependencies
   - Alternative considered: termion (Unix-only), winit (GUI-focused)
   - Trade-off: Slightly larger binary, but enables true cross-platform support

3. **syntect for Syntax Highlighting**
   - Rationale: Supports 500+ languages, uses TextMate grammars, performant
   - Alternative considered: tree-sitter (more complex), highlight.rs (fewer languages)
   - Trade-off: Larger dependency, but comprehensive language support

4. **similar for Diff Generation**
   - Rationale: Pure Rust, efficient Myers diff algorithm, supports multiple output formats
   - Alternative considered: git2-rs (requires libgit2), difflib (Python-like)
   - Trade-off: Smaller ecosystem, but sufficient for our needs

### Architectural Decisions

1. **Layered Widget Architecture**
   - Rationale: Separates concerns (rendering, state, events), enables testing, supports composition
   - Implementation: Each widget (Chat, Diff, Prompt) is independent and composable
   - Benefit: Easy to add new widgets without modifying existing ones

2. **Theme Manager as Central Authority**
   - Rationale: Single source of truth for theming, enables runtime switching, supports custom themes
   - Implementation: ThemeManager loads themes from built-in definitions or YAML files
   - Benefit: Consistent theming across all widgets, easy to add new themes

3. **Event Loop with Async Support**
   - Rationale: Enables streaming responses, non-blocking I/O, responsive UI
   - Implementation: tokio-based event loop with crossterm event handling
   - Benefit: Can handle long-running operations without freezing UI

4. **Mode-Based UI Switching**
   - Rationale: Simplifies state management, clear user mental model, enables mode-specific keybindings
   - Implementation: AppMode enum with Chat, Command, Diff, Help variants
   - Benefit: Reduces complexity, enables focused UI for each mode

### State Management

1. **Minimal App State**
   - Rationale: Reduces complexity, easier to reason about, enables deterministic testing
   - Implementation: App struct holds only essential state (mode, theme, config)
   - Benefit: Easier to debug, less state to synchronize

2. **Immutable Widget State**
   - Rationale: Prevents accidental mutations, enables efficient re-rendering, supports undo/redo
   - Implementation: Widgets use immutable data structures where possible
   - Benefit: Predictable behavior, easier to test

### Error Handling

1. **Explicit Error Types**
   - Rationale: Clear error semantics, enables specific error handling, better error messages
   - Implementation: TuiError enum with variants for each error category
   - Benefit: Consumers know exactly what can fail and why

2. **Graceful Degradation**
   - Rationale: TUI should remain usable even if some features fail
   - Implementation: Errors are logged and displayed, but don't crash the application
   - Benefit: Better user experience, easier debugging

## Error Handling Strategy

The TUI system handles errors gracefully with explicit error types:

- **Terminal Errors**: Terminal initialization failures, unsupported terminal types
- **Rendering Errors**: Layout calculation failures, widget rendering issues
- **Input Errors**: Invalid user input, malformed commands
- **Theme Errors**: Invalid theme files, missing theme definitions
- **Streaming Errors**: Network interruptions, incomplete responses

All errors are logged with context and displayed to the user with actionable messages.

## Testing Strategy

### Unit Testing Approach

Unit tests verify specific examples and edge cases work correctly. They focus on individual components in isolation.

**Coverage Areas**:
- Individual widgets (ChatWidget, DiffWidget, PromptWidget) with mock data
- Layout calculations with various terminal sizes (minimum 80x24, maximum 200x50, edge cases)
- Theme loading and application from built-in and custom sources
- Input validation and command parsing
- Keyboard event handling and navigation
- Markdown rendering and code block detection
- Diff generation and hunk navigation

**Test Organization**:
- Unit tests live in `src/` alongside implementation code
- Use `#[cfg(test)]` modules for test-only code
- Organize tests by component (one test module per widget)
- Aim for 80%+ coverage of public APIs

### Property-Based Testing Approach

Property-based tests verify universal properties that should hold across all inputs. They use generators to create random test cases and validate invariants.

**Testing Framework**: `proptest` (chosen for Rust ecosystem maturity and excellent documentation)

**Configuration**: Each property-based test SHALL run minimum 100 iterations to ensure statistical confidence.

**Property Implementation Requirements**:

Each correctness property MUST be implemented as a single property-based test with explicit tagging:

- **Property 1: Responsive Layout Adaptation**
  - Generate: Random terminal sizes (80x24 to 200x50)
  - Verify: Layout recalculation preserves all widget state and user data
  - Test tag: `**Feature: ricecoder-tui, Property 1: Responsive Layout Adaptation**`

- **Property 2: Theme Consistency**
  - Generate: Random theme selections from built-in and custom themes
  - Verify: All components apply theme colors and styling consistently
  - Test tag: `**Feature: ricecoder-tui, Property 2: Theme Consistency**`

- **Property 3: Diff Display Accuracy**
  - Generate: Random diffs with various change patterns
  - Verify: All lines display with correct line numbers and visual indicators
  - Test tag: `**Feature: ricecoder-tui, Property 3: Diff Display Accuracy**`

- **Property 4: Hunk-Level Approval Isolation**
  - Generate: Random hunk selections and approval decisions
  - Verify: Approving/rejecting a hunk only affects that hunk
  - Test tag: `**Feature: ricecoder-tui, Property 4: Hunk-Level Approval Isolation**`

- **Property 5: Chat Message Streaming Completeness**
  - Generate: Random token streams with various lengths and patterns
  - Verify: All tokens display in order without loss or duplication
  - Test tag: `**Feature: ricecoder-tui, Property 5: Chat Message Streaming Completeness**`

- **Property 6: Keyboard Navigation Completeness**
  - Generate: Random component sequences and navigation patterns
  - Verify: All focusable elements are keyboard accessible
  - Test tag: `**Feature: ricecoder-tui, Property 6: Keyboard Navigation Completeness**`

- **Property 7: Mode Switching Consistency**
  - Generate: Random mode switch sequences (chat ↔ command ↔ diff)
  - Verify: Application state is preserved across switches
  - Test tag: `**Feature: ricecoder-tui, Property 7: Mode Switching Consistency**`

- **Property 8: Prompt Context Accuracy**
  - Generate: Random context changes (git branch, mode, provider)
  - Verify: Prompt displays current context accurately
  - Test tag: `**Feature: ricecoder-tui, Property 8: Prompt Context Accuracy**`

- **Property 9: Theme Switching Without Restart**
  - Generate: Random theme changes during runtime
  - Verify: New theme applies immediately to all UI elements
  - Test tag: `**Feature: ricecoder-tui, Property 9: Theme Switching Without Restart**`

- **Property 10: Accessibility High Contrast**
  - Generate: Random text with high contrast theme enabled
  - Verify: All text maintains WCAG AA minimum 4.5:1 contrast ratio
  - Test tag: `**Feature: ricecoder-tui, Property 10: Accessibility High Contrast**`

**Test Organization**:
- Property tests live in `tests/` directory
- One test file per property or logical grouping
- Use descriptive test names: `prop_test_<property_name>`
- Include explicit comments referencing correctness properties

### Integration Testing Approach

Integration tests verify that components work together correctly. They test workflows and interactions between widgets.

**Coverage Areas**:
- Widget composition and interaction (chat + prompt + diff together)
- Event loop with simulated user input sequences
- Theme switching during runtime with active widgets
- Streaming message display with concurrent operations
- Diff application workflow (generate → display → approve → apply)
- Mode switching with state preservation
- Configuration loading and application

**Test Organization**:
- Integration tests live in `tests/` directory
- Test complete workflows, not individual components
- Use realistic test data and scenarios
- Verify end-to-end behavior

### Test Data and Fixtures

**Fixture Organization**:
- Store test data in `tests/fixtures/` directory
- Use realistic examples (actual code diffs, chat messages, etc.)
- Keep fixtures small and focused
- Document fixture purpose and usage

**Generator Strategies** (for property tests):
- Terminal sizes: 80x24 (minimum) to 200x50 (maximum)
- Theme names: Built-in themes + randomly generated custom theme names
- Diffs: Various change patterns (additions, deletions, modifications, hunks)
- Token streams: Various lengths, patterns, and special characters
- Context values: Valid git branches, mode names, provider names

### Quality Gates

All tests must pass before code is considered complete:
- Unit tests: 80%+ coverage of public APIs
- Property tests: 100 iterations minimum per property
- Integration tests: All critical workflows covered
- No compiler warnings or linter errors
- All acceptance criteria from requirements satisfied

## Incremental Delivery

| Phase | Features |
|-------|----------|
| Alpha | Basic TUI, chat, simple diff, built-in themes, free chat |
| Beta | Command blocks, session tabs, custom themes |
| MVP | Performance, accessibility |
