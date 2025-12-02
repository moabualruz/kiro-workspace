# Ricecoder TUI - Tasks

**Status**: IN PROGRESS

**Date**: December 2, 2025

**Phase**: Alpha (Core), Beta (Enhanced), MVP (Polish)

**Last Updated**: December 2, 2025

**Task Coverage**: All tasks required (comprehensive from start)

---

## Implementation Plan

This plan breaks down the ricecoder-tui feature into actionable implementation tasks. Tasks are organized hierarchically with parent tasks (0, 1, 2, etc.) containing subtasks (0.1, 0.2, 1.1, 1.2, etc.). All tasks are required for comprehensive implementation.

**Task Organization:**

- **Task 0**: Project setup (create crate and module structure) - COMPLETE
- **Tasks 1-8**: Alpha phase (core TUI framework, chat, diffing, theming, components, integration)
- **Tasks 9-10**: Beta phase (command blocks, session display)
- **Task 11**: MVP phase (accessibility features)

---

- [x] 0. Project Setup

  - Create ricecoder-tui crate and integrate into workspace
  - _Requirements: 1.6_

  - [x] 0.1 Create ricecoder-tui crate

    - Add ricecoder-tui to Cargo.toml workspace members
    - Create crate directory structure: src/lib.rs, src/main.rs
    - Add dependencies: ratatui, crossterm, tokio, serde, tracing
    - Verify crate compiles with `cargo build`
    - _Requirements: 1.6_

  - [x] 0.2 Set up module organization

    - Create module structure: app, event, render, style, widgets, config
    - Create lib.rs with module declarations and public re-exports
    - Create main.rs with basic entry point
    - Verify module organization with `cargo check`
    - _Requirements: 1.6_

- [x] 1. Core TUI Framework (Alpha)

  - Set up ratatui-based TUI application with responsive layout and event handling
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6_

  - [x] 1.1 Create TUI crate structure

    - Create ricecoder-tui crate with proper module organization
    - Add dependencies: ratatui, crossterm, tokio for async
    - Define core App struct with state management
    - Create main.rs entry point with initialization
    - _Requirements: 1.6_

  - [x] 1.2 Implement event loop

    - Create EventLoop struct to handle keyboard/mouse events
    - Implement async event processing with tokio channels
    - Add graceful shutdown handling (Ctrl+C)
    - Integrate with App state for event dispatch
    - _Requirements: 1.5_

  - [x] 1.3 Implement responsive layout

    - Create Layout module for terminal size detection
    - Implement dynamic layout adjustment on resize events
    - Add minimum size validation (80x24)
    - Create layout constraints for widget positioning
    - _Requirements: 1.1, 1.2_

  - [x] 1.4 Implement styled text rendering

    - Create Style module with color support (256-color and true color)
    - Implement text formatting (bold, italic, underline)
    - Add progress indicator rendering
    - Create utility functions for common styling patterns
    - _Requirements: 1.3, 1.4_

  - [x] 1.5 Write unit tests for core framework

    - Test event loop event handling
    - Test layout calculations
    - Test style application
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6_

- [ ] 2. Chat Interface (Alpha)

  - Implement conversational UI with markdown rendering and streaming support
  - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5, 7.6_

  - [x] 2.1 Create ChatWidget

    - Create ChatWidget struct with message list state
    - Implement message list rendering with user/AI styling
    - Add scroll support (up/down navigation)
    - Implement message selection for actions
    - _Requirements: 7.1, 7.5_

  - [x] 2.2 Implement markdown rendering

    - Create MarkdownRenderer for converting markdown to styled text
    - Support headers, lists, emphasis, bold, italic
    - Implement code block detection and formatting
    - Add link rendering with visual indicators
    - _Requirements: 7.4_

  - [ ] 2.3 Implement streaming display

    - Create StreamingMessage struct for partial content
    - Implement real-time token display with cursor animation
    - Add streaming state management to ChatWidget
    - Implement smooth partial message rendering
    - _Requirements: 7.3_

  - [ ] 2.4 Implement message actions

    - Add copy action for messages and code blocks
    - Implement edit action for user messages
    - Add regenerate action for AI messages
    - Create action menu UI with keyboard shortcuts
    - _Requirements: 7.6_

  - [ ] 2.5 Write unit tests for chat widget

    - Test message rendering
    - Test markdown parsing
    - Test streaming updates
    - _Requirements: 7.1, 7.2, 7.3, 7.4, 7.5, 7.6_

- [ ] 3. Free Chat Mode (Alpha)

  - Natural language interaction with intent detection and mode switching
  - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

  - [x] 3.1 Implement free chat input

    - Create ChatInputWidget for natural language input
    - Implement basic intent detection (code, help, execute, etc.)
    - Add command suggestion system based on intent
    - Implement input validation and formatting
    - _Requirements: 8.1, 8.2, 8.4_

  - [ ] 3.2 Implement mode switching

    - Add AppMode enum variants for Chat and Command modes
    - Implement mode switching logic with keyboard shortcuts
    - Create visual indicators for current mode
    - Add mode-specific keybindings
    - _Requirements: 8.5_

  - [ ] 3.3 Write unit tests for free chat mode

    - Test intent detection
    - Test mode switching
    - _Requirements: 8.1, 8.2, 8.3, 8.4, 8.5_

- [ ] 4. Beautiful Prompt (Alpha)

  - Styled command prompt with context indicators and multi-line input
  - _Requirements: 9.1, 9.2, 9.3, 9.4, 9.5_

  - [ ] 4.1 Create PromptWidget

    - Create PromptWidget struct with styled rendering
    - Implement multi-line input with text wrapping
    - Add input history navigation (up/down arrows)
    - Implement cursor positioning and text editing
    - _Requirements: 9.1_

  - [ ] 4.2 Implement context indicators

    - Create ContextIndicators struct for git/project info
    - Implement git branch detection and display
    - Add project name display from workspace context
    - Display current mode indicator (chat/command/diff)
    - Display active AI provider and model name
    - _Requirements: 9.2, 9.3, 9.4_

  - [ ] 4.3 Implement prompt customization

    - Create PromptConfig for customization options
    - Support custom prompt prefix/suffix
    - Add color customization for prompt elements
    - Implement configuration loading from config file
    - _Requirements: 9.5_

  - [ ] 4.4 Write unit tests for prompt widget

    - Test context indicator rendering
    - Test input handling
    - _Requirements: 9.1, 9.2, 9.3, 9.4, 9.5_

- [ ] 5. Code Diffing (Alpha)

  - Visual diff display with syntax highlighting and hunk-level approval
  - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_

  - [ ] 5.1 Create DiffWidget

    - Create DiffWidget struct with diff state management
    - Implement unified diff view rendering
    - Implement side-by-side diff view rendering
    - Add view toggle functionality (unified/side-by-side)
    - _Requirements: 3.1_

  - [x] 5.2 Implement syntax highlighting

    - Integrate syntect for language detection
    - Implement diff-aware syntax highlighting
    - Add color coding for added/removed/unchanged lines
    - Support common programming languages
    - _Requirements: 3.2_

  - [x] 5.3 Implement diff navigation

    - Add scroll support for large diffs
    - Implement hunk navigation (next/previous hunk)
    - Add line number display
    - Create hunk jump functionality
    - _Requirements: 3.3, 3.5_

  - [x] 5.4 Implement accept/reject

    - Create approval state management
    - Implement accept all changes action
    - Implement reject all changes action
    - Add hunk-level accept/reject decisions
    - _Requirements: 3.4, 3.6_

  - [ ] 5.5 Write unit tests for diff widget

    - Test diff rendering
    - Test hunk navigation
    - Test approval logic
    - _Requirements: 3.1, 3.2, 3.3, 3.4, 3.5, 3.6_

- [ ] 6. Theming (Alpha/Beta)

  - Theme support with built-in themes and runtime switching
  - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5, 2.6_

  - [ ] 6.1 Implement built-in themes

    - Create Theme struct with color definitions
    - Implement dark theme (default)
    - Implement light theme
    - Implement Monokai, Dracula, Nord themes
    - Add terminal capability detection
    - _Requirements: 2.1, 2.5, 2.6_

  - [ ] 6.2 Implement theme switching

    - Create ThemeManager for runtime theme management
    - Implement theme switching command
    - Add theme persistence to config file
    - Implement immediate theme application to UI
    - _Requirements: 2.2, 2.4_

  - [ ] 6.3 Implement custom themes (Beta)

    - Create YAML theme format specification
    - Implement theme loading from YAML files
    - Add theme validation and error handling
    - Support theme directory scanning
    - _Requirements: 2.3_

  - [ ] 6.4 Write unit tests for theming

    - Test theme loading
    - Test theme switching
    - _Requirements: 2.1, 2.2, 2.3, 2.4, 2.5, 2.6_

- [ ] 7. Interactive Components (Alpha)

  - UI widgets for navigation, selection, and dialogs
  - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5, 4.6_

  - [ ] 7.1 Implement menu navigation

    - Create Menu widget with keyboard navigation
    - Implement selection highlighting
    - Add menu item rendering with descriptions
    - Implement menu actions on selection
    - _Requirements: 4.1_

  - [ ] 7.2 Implement list/selection

    - Create List widget with item rendering
    - Implement filterable list functionality
    - Add multi-select support with checkboxes
    - Implement list scrolling and navigation
    - _Requirements: 4.2_

  - [ ] 7.3 Implement dialogs

    - Create Dialog widget base class
    - Implement InputDialog for text input with validation
    - Implement ConfirmDialog for yes/no confirmations
    - Add dialog result handling
    - _Requirements: 4.3, 4.4_

  - [ ] 7.4 Implement split views and tabs

    - Create SplitView widget for side-by-side layouts
    - Implement TabView for tabbed interfaces
    - Add tab switching with keyboard shortcuts
    - Implement split view resizing
    - _Requirements: 4.5_

  - [ ] 7.5 Implement vim keybindings (Beta)

    - Create optional vim mode configuration
    - Implement hjkl navigation
    - Add vim-style commands (w, b, gg, G, etc.)
    - _Requirements: 4.6_

  - [ ] 7.6 Write unit tests for interactive components

    - Test menu navigation
    - Test list filtering
    - Test dialog interactions
    - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5, 4.6_

- [ ] 8. Integration and Checkpoint (Alpha)

  - Wire all components together and validate core functionality
  - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 2.1, 2.2, 2.4, 2.5, 2.6, 3.1, 3.2, 3.3, 3.4, 3.5, 3.6, 4.1, 4.2, 4.3, 4.4, 4.5, 7.1, 7.2, 7.3, 7.4, 7.5, 7.6, 8.1, 8.2, 8.3, 8.4, 8.5, 9.1, 9.2, 9.3, 9.4, 9.5_

  - [ ] 8.1 Integrate all widgets into App

    - Wire ChatWidget, DiffWidget, PromptWidget into main App
    - Implement widget switching based on AppMode
    - Add layout coordination between widgets
    - Implement state synchronization across widgets
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6_

  - [x] 8.2 Implement keyboard shortcut system

    - Create KeybindingManager for shortcut handling
    - Map shortcuts to widget actions
    - Implement global shortcuts (mode switching, help, quit)
    - Add customizable keybindings support
    - _Requirements: 4.1, 4.2, 4.3, 4.4, 4.5_

  - [x] 8.3 Implement configuration system

    - Create TuiConfig struct for all settings
    - Implement config file loading (YAML/TOML)
    - Add config validation and defaults
    - Implement config persistence
    - _Requirements: 2.1, 2.2, 2.4, 2.5, 2.6, 9.5_

  - [ ] 8.4 Checkpoint - Ensure all tests pass

    - Run all unit tests for core framework
    - Run all widget unit tests
    - Verify no compilation warnings
    - Verify all requirements are covered
    - _Requirements: All_

- [ ] 9. Command Blocks (Beta)

  - Grouped command display with collapsing and navigation
  - _Requirements: 5.1, 5.2, 5.3, 5.4, 5.5_

  - [ ] 9.1 Create CommandBlockWidget

    - Create CommandBlock struct for command grouping
    - Implement block rendering with command/output/status
    - Add collapsing/expanding functionality
    - Implement block navigation
    - _Requirements: 5.1, 5.2, 5.3, 5.5_

  - [ ] 9.2 Implement copy functionality

    - Add copy action for block content
    - Implement clipboard integration
    - Add copy confirmation feedback
    - _Requirements: 5.4_

- [ ] 10. Session Display (Beta)

  - Multi-session UI with switching and management
  - _Requirements: 6.1, 6.2, 6.3, 6.4_

  - [ ] 10.1 Create SessionWidget

    - Create SessionWidget for session display
    - Implement session tabs or list view
    - Add session status indicators
    - Implement session switching
    - _Requirements: 6.1, 6.2, 6.3_

  - [ ] 10.2 Implement session management

    - Add session rename functionality
    - Implement session close action
    - Add session creation
    - _Requirements: 6.4_

- [ ] 11. Accessibility (MVP)

  - Accessibility features for screen readers and keyboard navigation
  - _Requirements: 10.1, 10.2, 10.3, 10.4, 10.5_

  - [ ] 11.1 Implement screen reader support

    - Add text alternatives for visual elements
    - Implement ARIA-like descriptions
    - Add semantic structure for screen readers
    - _Requirements: 10.1_

  - [ ] 11.2 Implement full keyboard navigation

    - Ensure all UI elements are keyboard accessible
    - Add focus indicators
    - Implement tab order
    - _Requirements: 10.2_

  - [ ] 11.3 Implement high contrast mode

    - Create high contrast theme
    - Add high contrast mode toggle
    - Ensure sufficient color contrast ratios
    - _Requirements: 10.3_

  - [ ] 11.4 Implement animation controls

    - Add disable animations configuration
    - Remove animations when disabled
    - Provide instant feedback alternatives
    - _Requirements: 10.4_

  - [ ] 11.5 Implement state announcements

    - Add announcements for important state changes
    - Implement focus management
    - Add status messages for operations
    - _Requirements: 10.5_
