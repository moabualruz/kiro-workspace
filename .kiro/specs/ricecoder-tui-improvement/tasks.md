# RiceCoder TUI Improvement - Implementation Plan

**Date Created**: December 11, 2025
**Status**: ✅ Ready for Implementation
**Purpose**: Actionable coding tasks for TUI enhancements based on current codebase analysis

---

## Current State Analysis

Based on exploration of the existing ricecoder codebase, the following components are **already implemented**:

- ✅ Basic TUI framework with ratatui (ricecoder-tui crate exists with comprehensive widgets)
- ✅ Theme system with ThemeManager, ThemeRegistry, and theme loading (theme.rs, theme_loader.rs, theme_registry.rs)
- ✅ Session management with models, storage, and persistence (ricecoder-sessions crate)
- ✅ Command system with registry and execution (ricecoder-commands crate)
- ✅ Image handling with multiple formats and display modes (ricecoder-images crate)
- ✅ File operations and tools (ricecoder-files, ricecoder-tools crates)
- ✅ Provider integration (ricecoder-providers crate)
- ✅ Basic layout management (layout.rs in ricecoder-tui)
- ✅ App modes and widgets (app.rs, widgets.rs in ricecoder-tui)
- ✅ Keybinding system (ricecoder-keybinds crate)
- ✅ Undo/redo system (ricecoder-undo-redo crate)
- ✅ LSP integration (ricecoder-lsp, ricecoder-external-lsp crates)
- ✅ MCP integration (ricecoder-mcp crate)
- ✅ GitHub integration (ricecoder-github crate)
- ✅ Storage and configuration (ricecoder-storage crate)
- ✅ Execution engine (ricecoder-execution crate)
- ✅ Comprehensive crate structure (29 crates already exist)

## Missing Components

The following components need to be **created or enhanced**:

- ❌ ricecoder-help crate (new - for help system)
- ❌ ricecoder-vcs crate (new - for Git integration)
- ❌ Banner SVG rendering with sixel/unicode fallback
- ❌ 30+ built-in themes
- ❌ Command palette widget with fuzzy search
- ❌ File picker widget with tree navigation
- ❌ Enhanced message rendering with syntax highlighting
- ❌ Vim mode support in keybindings
- ❌ Session compaction and export features
- ❌ File editing with 9 strategies
- ❌ Bash execution with tree-sitter parsing
- ❌ Property-based tests for correctness properties

## Implementation Tasks

### Phase 1: New Crates and Core Infrastructure

- [x] 1. Create ricecoder-help crate

  - [x] 1.1 Create new crate structure

    - Create crates/ricecoder-help directory
    - Add Cargo.toml with dependencies (ratatui, crossterm)
    - Add to workspace members in root Cargo.toml
    - Create lib.rs with basic module structure
    - _Requirements: 10.1, 10.2, 10.3, 10.4_
  - [x] 1.2 Implement help dialog widget

    - Create HelpDialog widget with scrollable content
    - Support search functionality (Ctrl+F)
    - Organize help by categories (Getting Started, Commands, etc.)
    - Support keyboard navigation and escape to close
    - _Requirements: 10.1, 10.2, 10.3, 10.4_

- [x] 2. Create ricecoder-vcs crate

  - [x] 2.1 Create new crate structure

    - Create crates/ricecoder-vcs directory
    - Add Cargo.toml with git2 dependency
    - Add to workspace members in root Cargo.toml
    - Create lib.rs with Git integration modules
    - _Requirements: 62.1, 62.2, 62.3_
  - [x] 2.2 Implement Git integration

    - Detect .git directory and read repository status
    - Read current branch and uncommitted changes count
    - Track modified files with modification indicators
    - Support diff viewing and staging changes
    - _Requirements: 62.1, 62.2, 62.3_

### Phase 2: Enhanced Banner and Layout System

- [x] 3. Enhance banner rendering with SVG support

  - [x] 3.1 Extend ricecoder-images crate for banner rendering

    - Add usvg and resvg dependencies to Cargo.toml
    - Implement SVG parsing and rendering to pixel buffer
    - Extend existing sixel support for banner display
    - Add Unicode art and ASCII fallback rendering
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6_
  - [x] 3.2 Create BannerComponent widget in ricecoder-tui

    - Add banner.rs module to ricecoder-tui/src/
    - Integrate with existing image widget system
    - Add banner area to existing layout system
    - Support configurable banner height and enable/disable
    - _Requirements: 1.1, 47.1, 47.2, 47.3_

- [x] 4. Enhance layout system for responsive design



  - [x] 4.1 Extend existing Layout struct in ricecoder-tui



    - Modify layout.rs to add LayoutAreas struct
    - Implement dynamic resizing and minimum size handling
    - Add graceful degradation for small terminals
    - Update existing layout calculations
    - _Requirements: 2.1, 2.2, 2.3_
  - [x] 4.2 Write property test for layout constraints


    - **Property 6: Layout Constraint Satisfaction**
    - **Validates: Requirements 2.1, 2.2**


- [-] 5. Enhance terminal capability detection



  - [ ] 5.1 Extend existing terminal detection in ricecoder-tui
    - Enhance terminal_state.rs with capability detection
    - Detect terminal type, color support, and feature capabilities
    - Handle SSH and TMUX sessions
    - Adapt UI based on detected capabilities
    - _Requirements: 4.1, 4.2, 4.3, 4.4_

### Phase 3: Theme System Enhancement

- [ ] 6. Extend existing theme system with 30+ themes

  - [ ] 6.1 Add built-in themes to existing ThemeRegistry
    - Enhance theme_registry.rs in ricecoder-tui
    - Add Catppuccin variants (Latte, Frappe, Macchiato, Mocha)
    - Add Tokyo Night variants (Storm, Moon, Day, Night)
    - Add Dracula, Nord, Gruvbox, Solarized, Everforest themes
    - Add Kanagawa, Rose Pine, Synthwave, Material themes
    - _Requirements: 3.3_
  - [ ] 6.2 Write property test for theme color consistency
    - **Property 1: Theme Color Consistency**
    - **Validates: Requirements 3.1, 3.2**
  - [ ] 6.3 Enhance theme switching and persistence
    - Extend existing theme.rs with preview functionality
    - Integrate with ricecoder-storage for persistence
    - Add terminal color adaptation in theme_loader.rs

    - _Requirements: 3.2, 3.5, 49.1, 49.2_

### Phase 4: Enhanced Message Display

- [ ] 7. Enhance message rendering system

  - [ ] 7.1 Enhance existing MessageWidget in ricecoder-tui
    - Extend widgets.rs with role-based styling
    - Add timestamp and metadata display to Message struct
    - Integrate with existing theme system
    - _Requirements: 5.1_
  - [ ] 7.2 Implement syntax highlighting for code blocks
    - Add tree-sitter integration to markdown.rs
    - Display line numbers in code blocks
    - Integrate with existing markdown rendering
    - _Requirements: 5.2_
  - [ ] 7.3 Enhance streaming message display
    - Extend existing streaming with incremental syntax highlighting
    - Add streaming indicator and auto-scroll

    - _Requirements: 5.4_
  - [ ] 7.4 Implement tool call display
    - Show tool execution status and output
    - Support collapsible tool details
    - _Requirements: 5.5, 17.1, 17.2_

- [ ] 8. Enhance scroll management

  - [ ] 8.1 Extend existing ScrollViewWidget in ricecoder-tui
    - Enhance scrollview_widget.rs with multiple scroll methods
    - Add Page Up/Down, Home/End, mouse wheel support
    - Support Ctrl+U/D for half-page scroll
    - _Requirements: 8.1_
  - [ ] 8.2 Write property test for scroll position preservation
    - **Property 10: Scroll Position Preservation**
    - **Validates: Requirements 8.4**
  - [ ] 8.3 Add scroll indicator and auto-scroll features
    - Show scroll position and scroll bar
    - Implement auto-scroll with pause/resume
    - _Requirements: 8.2, 8.3_

### Phase 5: Enhanced Input and Status Bar

- [ ] 9. Enhance input area with advanced text editing
  - [ ] 9.1 Extend existing TextAreaWidget in ricecoder-tui
    - Enhance textarea_widget.rs with multi-line support
    - Add text selection, copy/cut/paste support
    - Implement undo/redo for input area
    - _Requirements: 6.1_
  - [ ] 9.2 Add real-time input feedback
    - Display character/line count and cursor position
    - Show input mode indicators
    - _Requirements: 6.2_
  - [ ] 9.3 Enhance vim mode support in ricecoder-keybinds
    - Extend existing keybind system with vim modes
    - Support Normal/Insert/Visual modes with hjkl navigation
    - Add vim commands (dd, yy, p, /)
    - _Requirements: 6.5_

- [ ] 10. Create enhanced status bar widget
  - [ ] 10.1 Create StatusBarWidget in ricecoder-tui
    - Add status_bar.rs module to ricecoder-tui/src/
    - Display provider, model, connection status, session info
    - Show message count and current context
    - _Requirements: 7.1_
  - [ ] 10.2 Add context and mode information
    - Display project name, git branch, token usage
    - Show input mode and recording status
    - _Requirements: 7.2, 7.3, 7.4_

### Phase 6: Enhanced Session Management

- [ ] 11. Enhance existing session system in ricecoder-sessions
  - [ ] 11.1 Extend Message model with enhanced part types
    - Enhance models.rs with Text, Code, ToolInvocation, ToolResult parts
    - Implement UUID generation and sequential ordering
    - _Requirements: 12.1, 12.2, 12.3_
  - [ ] 11.2 Write property test for session message ordering
    - **Property 2: Session Message Ordering**
    - **Validates: Requirements 12.1, 12.2**
  - [ ] 11.3 Write property test for message serialization
    - **Property 9: Message Part Serialization Round Trip**
    - **Validates: Requirements 12.2, 12.4**

- [ ] 12. Enhance undo/redo system in ricecoder-undo-redo
  - [ ] 12.1 Extend existing UndoManager with enhanced state snapshots
    - Add file change tracking and session-scoped history
    - Implement configurable stack size and persistence
    - _Requirements: 19.3, 42.1, 42.2_
  - [ ] 12.2 Write property test for undo/redo round trip
    - **Property 3: Undo/Redo Round Trip**
    - **Validates: Requirements 19.1, 19.2, 42.2, 42.3**

- [ ] 13. Add session summarization features to ricecoder-sessions
  - [ ] 13.1 Implement title generation in manager.rs
    - Analyze messages to generate descriptive titles
    - Support manual title override
    - _Requirements: 18.1_
  - [ ] 13.2 Implement session summary generation
    - Summarize topics, files modified, and tools used
    - Update summaries periodically
    - _Requirements: 18.2, 18.3, 18.4_

### Phase 7: Enhanced Command System

- [ ] 14. Enhance existing command system in ricecoder-commands
  - [ ] 14.1 Create CommandPaletteWidget in ricecoder-tui
    - Add command_palette.rs module to ricecoder-tui/src/
    - Display overlay with command list and fuzzy search
    - Show command descriptions and shortcuts
    - Highlight matching characters
    - _Requirements: 9.1, 9.2_
  - [ ] 14.2 Write property test for command palette fuzzy search
    - **Property 5: Command Palette Fuzzy Search**
    - **Validates: Requirements 9.1, 9.2**
  - [ ] 14.3 Implement enhanced command execution
    - Enhance executor.rs with parameter prompts and autocomplete
    - Support command validation and error handling
    - _Requirements: 9.3, 9.4, 9.5_

- [ ] 15. Implement built-in slash commands in ricecoder-commands
  - [ ] 15.1 Add session management commands to registry.rs
    - `/new`, `/sessions`, `/rename`, `/delete`, `/clear`
    - _Requirements: 64.4, 64.5, 64.12, 64.13, 64.14_
  - [ ] 15.2 Add navigation and utility commands
    - `/help`, `/models`, `/themes`, `/settings`
    - `/exit`, `/quit`, `/undo`, `/redo`, `/compact`, `/export`
    - `/copy`, `/details`, `/debug`
    - _Requirements: 64.1, 64.2, 64.3, 64.6, 64.7, 64.8, 64.9, 64.10, 64.11, 64.15, 64.16, 64.17_

- [ ] 16. Integrate help system with ricecoder-help crate
  - [ ] 16.1 Integrate HelpDialog widget with command system
    - Connect help dialog to `/help` command
    - Display help overlay with commands and shortcuts
    - Show tips and organized help content
    - _Requirements: 10.1_
  - [ ] 16.2 Implement help navigation and search
    - Support scrolling, search (Ctrl+F), and section navigation
    - Organize help by category
    - _Requirements: 10.2, 10.3, 10.4_

### Phase 8: Enhanced File Operations

- [ ] 17. Enhance file reference system
  - [ ] 17.1 Create FilePickerWidget in ricecoder-tui
    - Add file_picker.rs module to ricecoder-tui/src/
    - Display file picker overlay with tree navigation
    - Support fuzzy search and multi-select
    - _Requirements: 11.1_
  - [ ] 17.2 Enhance file selection and inclusion
    - Handle large files and binary files gracefully
    - Support configurable file size limits
    - _Requirements: 11.2, 11.3, 11.4, 11.5_

- [ ] 18. Enhance file editing tools in ricecoder-tools
  - [ ] 18.1 Implement FileEditTool with 9 strategies
    - Add edit.rs module with strategy pattern
    - Add SimpleStrategy, LineTrimmedStrategy, BlockAnchorStrategy
    - Add IndentNormalizedStrategy, WhitespaceNormalizedStrategy
    - Add LevenshteinStrategy, LineByLineStrategy, RegexStrategy, AstBasedStrategy
    - _Requirements: 20.1, 20.2, 20.3_
  - [ ] 18.2 Write property test for file edit strategy correctness
    - **Property 4: File Edit Strategy Correctness**
    - **Validates: Requirements 20.1, 20.2**
  - [ ] 18.3 Implement batch file editing
    - Support sequential processing with rollback
    - Track success/failure per file
    - _Requirements: 21.1, 21.2, 21.3_

- [ ] 19. Add file watching capabilities to ricecoder-files
  - [ ] 19.1 Implement FileWatcher with debounce
    - Add watcher.rs module to ricecoder-files
    - Use file system watcher with change detection
    - Batch file change events
    - _Requirements: 38.1_
  - [ ] 19.2 Implement file change UI updates
    - Update file tree and show modification indicators
    - Handle conflicts with external changes
    - _Requirements: 38.2, 38.3_

### Phase 9: Enhanced Tool Execution

- [ ] 20. Enhance bash execution in ricecoder-execution
  - [ ] 20.1 Enhance BashTool with advanced features
    - Add tree-sitter-bash parsing and permission checking
    - Implement dangerous command detection
    - _Requirements: 14.1, 14.2, 14.6, 14.7, 66.5_
  - [ ] 20.2 Enhance bash output display
    - Stream output with syntax highlighting
    - Show execution duration and progress indicators
    - _Requirements: 14.3, 14.4_
  - [ ] 20.3 Write property test for tool execution timeout
    - **Property 11: Tool Execution Timeout**
    - **Validates: Requirements 14.4, 66.1**
  - [ ] 20.4 Implement batch tool execution
    - Support sequential execution with progress tracking
    - Handle rollback and cancellation
    - _Requirements: 58.1, 58.2, 58.3, 58.4_

### Phase 10: Enhanced Configuration and Keybindings

- [ ] 21. Enhance configuration system in ricecoder-storage
  - [ ] 21.1 Implement ConfigLoader with priority merging
    - Support CLI flags, env vars, project/user configs, defaults
    - Implement JSONC and YAML support with schema validation
    - _Requirements: 39.1, 39.2, 39.3_
  - [ ] 21.2 Write property test for configuration merge priority
    - **Property 12: Configuration Merge Priority**
    - **Validates: Requirements 39.1**

- [ ] 22. Enhance keybinding system in ricecoder-keybinds
  - [ ] 22.1 Implement context-aware keybinding system
    - Enhance existing engine.rs with context support
    - Support global, input, chat, dialog, command palette contexts
    - Load and merge user keybindings with defaults
    - _Requirements: 25.1, 25.2, 50.1, 50.2, 50.3_
  - [ ] 22.2 Write property test for keybinding context isolation
    - **Property 8: Keybinding Context Isolation**
    - **Validates: Requirements 50.1, 50.2**

### Phase 11: Enhanced Provider and Integration

- [ ] 23. Enhance provider system in ricecoder-providers
  - [ ] 23.1 Implement enhanced provider detection and management
    - Auto-detect providers with credentials
    - Support model metadata display and filtering
    - _Requirements: 27.1, 27.2, 36.1, 36.2_
  - [ ] 23.2 Write property test for provider connection state
    - **Property 13: Provider Connection State Consistency**
    - **Validates: Requirements 27.1**

- [ ] 24. Enhance LSP integration in ricecoder-lsp and ricecoder-external-lsp
  - [ ] 24.1 Implement LSP diagnostics display in TUI
    - Show diagnostics by severity with UI integration
    - Support hover information and code actions
    - _Requirements: 28.1, 28.2, 28.3, 28.4, 37.1, 37.2_

- [ ] 25. Integrate VCS system with ricecoder-vcs crate
  - [ ] 25.1 Integrate Git information with status bar
    - Connect ricecoder-vcs with status bar widget
    - Display VCS information in status bar
    - _Requirements: 62.1, 62.2, 62.3_

### Phase 12: Error Handling and Performance

- [ ] 26. Implement comprehensive error handling
  - [ ] 26.1 Create error type hierarchy across crates
    - Define TuiError, SessionError, ToolError, ProviderError
    - Implement error recovery strategies
    - _Requirements: 41.1, 41.2_
  - [ ] 26.2 Create ErrorDialog widget in ricecoder-tui
    - Add error_dialog.rs module to ricecoder-tui/src/
    - Display user-friendly error messages with recovery suggestions
    - Support expandable technical details
    - _Requirements: 41.1, 59.1, 59.2_

- [ ] 27. Implement performance optimizations
  - [ ] 27.1 Optimize rendering performance in ricecoder-tui
    - Enhance performance.rs with 60 FPS rendering
    - Add virtual scrolling and content caching
    - Implement minimal re-renders
    - _Requirements: 54.1, 54.2_
  - [ ] 27.2 Implement memory optimization
    - Add memory usage detection and cache management
    - Support configurable history limits
    - _Requirements: 54.4_

### Phase 13: Additional Features

- [ ] 28. Implement clipboard operations
  - [ ] 28.1 Enhance existing clipboard support in ricecoder-tui
    - Enhance clipboard.rs with OSC 52 operations and TMUX support
    - Add special content copy (code, messages, transcripts)
    - _Requirements: 43.1, 43.2, 43.3, 43.4_

- [ ] 29. Implement token estimation
  - [ ] 29.1 Create token estimator in ricecoder-sessions
    - Add token_estimator.rs module
    - Use tiktoken for token estimation and tracking
    - Display token usage in status bar with warnings
    - _Requirements: 35.1, 35.2_

- [ ] 30. Implement project bootstrap
  - [ ] 30.1 Add project detection and configuration
    - Detect project types and load project-specific configs
    - Initialize integrations and restore project state
    - _Requirements: 60.1, 60.2, 60.3, 60.4, 61.1, 61.2, 61.3_

### Phase 14: Final Integration and Testing

- [ ] 31. Final integration and testing
  - [ ] 31.1 Integration testing across all enhanced components
    - Test TUI with all new features enabled
    - Verify all property-based tests pass
    - Test performance targets are met
  - [ ] 31.2 Documentation and examples
    - Update documentation for all new features
    - Create usage examples and troubleshooting guides

---

## Task Summary

### Total Tasks by Phase

| Phase | Description | Tasks | Sub-tasks |
|-------|-------------|-------|-----------|
| 1 | New Crates and Core Infrastructure | 2 | 4 |
| 2 | Enhanced Banner and Layout | 3 | 6 |
| 3 | Theme System Enhancement | 1 | 3 |
| 4 | Enhanced Message Display | 2 | 7 |
| 5 | Enhanced Input and Status Bar | 2 | 5 |
| 6 | Enhanced Session Management | 3 | 6 |
| 7 | Enhanced Command System | 3 | 6 |
| 8 | Enhanced File Operations | 3 | 6 |
| 9 | Enhanced Tool Execution | 1 | 4 |
| 10 | Enhanced Configuration and Keybindings | 2 | 4 |
| 11 | Enhanced Provider and Integration | 3 | 4 |
| 12 | Error Handling and Performance | 2 | 4 |
| 13 | Additional Features | 3 | 3 |
| 14 | Final Integration and Testing | 1 | 2 |
| **Total** | | **31** | **64** |

### Property-Based Tests (Required)

| Property | Task | Validates |
|----------|------|-----------|
| Property 1: Theme Color Consistency | 4.2 | Requirements 3.1, 3.2 |
| Property 2: Session Message Ordering | 9.2 | Requirements 12.1, 12.2 |
| Property 3: Undo/Redo Round Trip | 10.2 | Requirements 19.1, 19.2, 42.2, 42.3 |
| Property 4: File Edit Strategy Correctness | 16.2 | Requirements 20.1, 20.2 |
| Property 5: Command Palette Fuzzy Search | 12.2 | Requirements 9.1, 9.2 |
| Property 6: Layout Constraint Satisfaction | 2.2 | Requirements 2.1, 2.2 |
| Property 8: Keybinding Context Isolation | 20.2 | Requirements 50.1, 50.2 |
| Property 9: Message Part Serialization Round Trip | 9.3 | Requirements 12.2, 12.4 |
| Property 10: Scroll Position Preservation | 6.2 | Requirements 8.4 |
| Property 11: Tool Execution Timeout | 18.3 | Requirements 14.4, 66.1 |
| Property 12: Configuration Merge Priority | 19.2 | Requirements 39.1 |
| Property 13: Provider Connection State Consistency | 21.2 | Requirements 27.1 |

### Crate Mapping

| Phase | Primary Crates |
|-------|----------------|
| 1 | ricecoder-help (new), ricecoder-vcs (new) |
| 2-3 | ricecoder-tui, ricecoder-images |
| 4 | ricecoder-tui, ricecoder-sessions |
| 5 | ricecoder-tui |
| 6 | ricecoder-sessions, ricecoder-undo-redo |
| 7 | ricecoder-commands, ricecoder-help |
| 8 | ricecoder-files, ricecoder-tools |
| 9 | ricecoder-tools, ricecoder-execution |
| 10 | ricecoder-keybinds, ricecoder-storage |
| 11 | ricecoder-providers, ricecoder-lsp, ricecoder-vcs |
| 12-14 | All crates |

---

## See Also

- [Requirements](./requirements.md) - Core requirements specification
- [Design](./design.md) - Architecture and design
- [Supporting Documentation](./docs/) - Analysis, mapping, and reference materials

---

_End of Implementation Plan_
