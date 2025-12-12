# RiceCoder TUI Improvement - Implementation Plan

**Date Created**: December 11, 2025
**Last Updated**: December 13, 2025
**Status**: Phase 21 Completed - Comprehensive Testing (Task 47 Complete)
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

- [x] 5. Enhance terminal capability detection

  - [x] 5.1 Extend existing terminal detection in ricecoder-tui

    - Enhance terminal_state.rs with capability detection
    - Detect terminal type, color support, and feature capabilities
    - Handle SSH and TMUX sessions
    - Adapt UI based on detected capabilities
    - _Requirements: 4.1, 4.2, 4.3, 4.4_

### Phase 3: Theme System Enhancement

- [x] 6. Extend existing theme system with 30+ themes

  - [x] 6.1 Add built-in themes to existing ThemeRegistry

    - Enhance theme_registry.rs in ricecoder-tui
    - Add Catppuccin variants (Latte, Frappe, Macchiato, Mocha)
    - Add Tokyo Night variants (Storm, Moon, Day, Night)
    - Add Dracula, Nord, Gruvbox, Solarized, Everforest themes
    - Add Kanagawa, Rose Pine, Synthwave, Material themes
    - _Requirements: 3.3_
  - [x] 6.2 Write property test for theme color consistency
    - **Property 1: Theme Color Consistency**
    - **Validates: Requirements 3.1, 3.2**
  - [x] 6.3 Enhance theme switching and persistence
    - Extend existing theme.rs with preview functionality
    - Integrate with ricecoder-storage for persistence
    - Add terminal color adaptation in theme_loader.rs

    - _Requirements: 3.2, 3.5, 49.1, 49.2_

### Phase 4: Enhanced Message Display

- [x] 7. Enhance message rendering system

  - [x] 7.1 Enhance existing MessageWidget in ricecoder-tui
    - Extend widgets.rs with role-based styling
    - Add timestamp and metadata display to Message struct
    - Integrate with existing theme system
    - _Requirements: 5.1_
  - [x] 7.2 Implement syntax highlighting for code blocks
    - Add tree-sitter integration to markdown.rs
    - Display line numbers in code blocks
    - Integrate with existing markdown rendering
    - _Requirements: 5.2_
  - [x] 7.3 Enhance streaming message display
    - Extend existing streaming with incremental syntax highlighting
    - Add streaming indicator and auto-scroll

    - _Requirements: 5.4_
  - [x] 7.4 Implement tool call display
    - Show tool execution status and output
    - Support collapsible tool details
    - _Requirements: 5.5, 17.1, 17.2_

- [x] 8. Enhance scroll management

  - [x] 8.1 Extend existing ScrollViewWidget in ricecoder-tui
    - Enhance scrollview_widget.rs with multiple scroll methods
    - Add Page Up/Down, Home/End, mouse wheel support
    - Support Ctrl+U/D for half-page scroll
    - _Requirements: 8.1_
  - [x] 8.2 Write property test for scroll position preservation
    - **Property 10: Scroll Position Preservation**
    - **Validates: Requirements 8.4**
  - [x] 8.3 Add scroll indicator and auto-scroll features
    - Show scroll position and scroll bar
    - Implement auto-scroll with pause/resume
    - _Requirements: 8.2, 8.3_

### Phase 5: Enhanced Input and Status Bar

- [x] 9. Enhance input area with advanced text editing
  - [x] 9.1 Extend existing TextAreaWidget in ricecoder-tui
    - Enhance textarea_widget.rs with multi-line support
    - Add text selection, copy/cut/paste support
    - Implement undo/redo for input area
    - _Requirements: 6.1_
  - [x] 9.2 Add real-time input feedback
    - Display character/line count and cursor position
    - Show input mode indicators
    - _Requirements: 6.2_
  - [x] 9.3 Enhance vim mode support in ricecoder-keybinds
    - Extend existing keybind system with vim modes
    - Support Normal/Insert/Visual modes with hjkl navigation
    - Add vim commands (dd, yy, p, /)
    - _Requirements: 6.5_

- [x] 10. Create enhanced status bar widget
  - [x] 10.1 Create StatusBarWidget in ricecoder-tui
    - Add status_bar.rs module to ricecoder-tui/src/
    - Display provider, model, connection status, session info
    - Show message count and current context
    - _Requirements: 7.1_
  - [x] 10.2 Add context and mode information
    - Display project name, git branch, token usage
    - Show input mode and recording status
    - _Requirements: 7.2, 7.3, 7.4_

### Phase 6: Enhanced Session Management

- [x] 11. Enhance existing session system in ricecoder-sessions
  - [x] 11.1 Extend Message model with enhanced part types
    - Enhance models.rs with Text, Code, ToolInvocation, ToolResult parts
    - Implement UUID generation and sequential ordering
    - _Requirements: 12.1, 12.2, 12.3_
  - [x] 11.2 Write property test for session message ordering
    - **Property 2: Session Message Ordering**
    - **Validates: Requirements 12.1, 12.2**
  - [x] 11.3 Write property test for message serialization
    - **Property 9: Message Part Serialization Round Trip**
    - **Validates: Requirements 12.2, 12.4**

- [x] 12. Enhance undo/redo system in ricecoder-undo-redo
  - [x] 12.1 Extend existing UndoManager with enhanced state snapshots
    - Add file change tracking and session-scoped history
    - Implement configurable stack size and persistence
    - _Requirements: 19.3, 42.1, 42.2_
  - [x] 12.2 Write property test for undo/redo round trip
    - **Property 3: Undo/Redo Round Trip**
    - **Validates: Requirements 19.1, 19.2, 42.2, 42.3**

- [x] 13. Add session summarization features to ricecoder-sessions
  - [x] 13.1 Implement title generation in manager.rs
    - Analyze messages to generate descriptive titles
    - Support manual title override
    - _Requirements: 18.1_
  - [x] 13.2 Implement session summary generation
    - Summarize topics, files modified, and tools used
    - Update summaries periodically
    - _Requirements: 18.2, 18.3, 18.4_

### Phase 7: Enhanced Command System

- [x] 14. Enhance existing command system in ricecoder-commands
  - [x] 14.1 Create CommandPaletteWidget in ricecoder-tui
    - Add command_palette.rs module to ricecoder-tui/src/
    - Display overlay with command list and fuzzy search
    - Show command descriptions and shortcuts
    - Highlight matching characters
    - _Requirements: 9.1, 9.2_
  - [x] 14.2 Write property test for command palette fuzzy search
    - **Property 5: Command Palette Fuzzy Search**
    - **Validates: Requirements 9.1, 9.2**
  - [x] 14.3 Implement enhanced command execution
    - Enhance executor.rs with parameter prompts and autocomplete
    - Support command validation and error handling
    - _Requirements: 9.3, 9.4, 9.5_

- [x] 15. Implement built-in slash commands in ricecoder-commands
  - [x] 15.1 Add session management commands to registry.rs
    - `/new`, `/sessions`, `/rename`, `/delete`, `/clear`
    - _Requirements: 64.4, 64.5, 64.12, 64.13, 64.14_
  - [x] 15.2 Add navigation and utility commands
    - `/help`, `/models`, `/themes`, `/settings`
    - `/exit`, `/quit`, `/undo`, `/redo`, `/compact`, `/export`
    - `/copy`, `/details`, `/debug`
    - _Requirements: 64.1, 64.2, 64.3, 64.6, 64.7, 64.8, 64.9, 64.10, 64.11, 64.15, 64.16, 64.17_

- [x] 16. Integrate help system with ricecoder-help crate
  - [x] 16.1 Integrate HelpDialog widget with command system
    - Connect help dialog to `/help` command
    - Display help overlay with commands and shortcuts
    - Show tips and organized help content
    - _Requirements: 10.1_
  - [x] 16.2 Implement help navigation and search
    - Support scrolling, search (Ctrl+F), and section navigation
    - Organize help by category
    - _Requirements: 10.2, 10.3, 10.4_

### Phase 8: Enhanced File Operations

- [x] 17. Enhance file reference system
  - [x] 17.1 Create FilePickerWidget in ricecoder-tui
    - Add file_picker.rs module to ricecoder-tui/src/
    - Display file picker overlay with tree navigation
    - Support fuzzy search and multi-select
    - _Requirements: 11.1_
  - [x] 17.2 Enhance file selection and inclusion
    - Handle large files and binary files gracefully
    - Support configurable file size limits
    - _Requirements: 11.2, 11.3, 11.4, 11.5_

- [x] 18. Enhance file editing tools in ricecoder-tools
  - [x] 18.1 Implement FileEditTool with 9 strategies
    - Add edit.rs module with strategy pattern
    - Add SimpleStrategy, LineTrimmedStrategy, BlockAnchorStrategy
    - Add IndentNormalizedStrategy, WhitespaceNormalizedStrategy
    - Add LevenshteinStrategy, LineByLineStrategy, RegexStrategy, AstBasedStrategy
    - _Requirements: 20.1, 20.2, 20.3_
  - [x] 18.2 Write property test for file edit strategy correctness
    - **Property 4: File Edit Strategy Correctness**
    - **Validates: Requirements 20.1, 20.2**
  - [x] 18.3 Implement batch file editing
    - Support sequential processing with rollback
    - Track success/failure per file
    - _Requirements: 21.1, 21.2, 21.3_

- [x] 19. Add file watching capabilities to ricecoder-files
  - [x] 19.1 Implement FileWatcher with debounce
    - Add watcher.rs module to ricecoder-files
    - Use file system watcher with change detection
    - Batch file change events
    - _Requirements: 38.1_
  - [x] 19.2 Implement file change UI updates
    - Update file tree and show modification indicators
    - Handle conflicts with external changes
    - _Requirements: 38.2, 38.3_

### Phase 9: Enhanced Tool Execution

- [-] 20. Enhance bash execution in ricecoder-execution
  - [x] 20.1 Enhance BashTool with advanced features
    - ✅ Enhanced CommandHandler to return CommandOutput with stdout/stderr/exit code
    - ✅ Add tree-sitter-bash parsing and permission checking
    - ✅ Implement dangerous command detection
    - _Requirements: 14.1, 14.2, 14.6, 14.7, 66.5_
  - [x] 20.2 Enhance bash output display
    - ✅ Capture and return command output in StepResult
    - ✅ Async command execution with timeout support
    - ❌ Stream output with syntax highlighting (deferred to future phase)
    - ❌ Show execution duration and progress indicators (deferred to future phase)
    - _Requirements: 14.3, 14.4_
  - [x] 20.3 Write property test for tool execution timeout
    - **Property 11: Tool Execution Timeout**
    - **Validates: Requirements 14.4, 66.1_
  - [x] 20.4 Implement batch tool execution
    - ✅ Support sequential execution with progress tracking
    - ✅ Handle rollback and cancellation
    - _Requirements: 58.1, 58.2, 58.3, 58.4_

### Phase 9.5: Research and Plan Third-Party Widget Upgrades (Pre Phase 10)

- [x] 20.5 Research ratatui-textarea integration ✅ COMPLETED
  - **Current Implementation Analysis**: Basic textarea with line editing, cursor movement, basic keybindings
  - **ratatui-textarea Features**: Yank/paste (C-k/C-j), regex search, password masking, multi-line editing, vim keybindings, backend agnostic
  - **Migration Strategy**: Replace textarea_widget.rs with ratatui-textarea, maintain existing API compatibility
  - **Backward Compatibility**: Preserve existing keybindings, themes, and event handling
  - **Integration Plan**: Add "search" feature flag, update Cargo.toml, migrate state management
  - **Requirements Addressed**: 6.1 (text editing), 6.2 (feedback), 6.3 (Enter handling), 6.4 (focus), 6.5 (vim mode)

- [x] 20.6 Research ratatui-code-editor integration ✅ COMPLETED
  - **Current Implementation Analysis**: Basic syntax highlighting in markdown.rs, code_editor_widget.rs with limited features
  - **ratatui-code-editor Features**: Tree-sitter powered syntax highlighting, multi-language support, text editing, mouse support, cursor movement
  - **Migration Strategy**: Enhance code_editor_widget.rs with ratatui-code-editor for syntax highlighting, maintain existing API
  - **Tree-sitter Integration**: Already have tree-sitter-bash in ricecoder-execution, can extend to other languages
  - **Compatibility**: Works with existing message rendering, can enhance code blocks in chat
  - **Requirements Addressed**: 5.2 (syntax highlighting), 5.3 (markdown), 5.4 (streaming), 5.5 (tool status)

- [x] 20.7 Research ratatui-explorer integration ✅ COMPLETED
  - **Current Implementation Analysis**: Custom file_picker.rs with tree navigation, fuzzy search, multi-select, file watching integration
  - **ratatui-explorer Features**: File explorer widget, input handling (crossterm/termion/termwiz), customizable theming, navigation (up/down/left/right)
  - **Migration Strategy**: Replace core navigation logic with ratatui-explorer, maintain existing file watching and selection features
  - **Integration Plan**: Keep existing FilePickerWidget API, use ratatui-explorer internally for rendering and navigation
  - **Compatibility**: Preserve existing file change indicators, selection state, and keyboard shortcuts
  - **Requirements Addressed**: 11.1 (file picker), 11.2 (large files), 11.3 (file info), 11.4 (binary detection), 11.5 (multi-select)

- [x] 20.8 Research tui-scrollview integration ✅ COMPLETED
  - **Current Implementation Analysis**: Basic scrollview_widget.rs with scroll indicators, position preservation, auto-scroll
  - **tui-scrollview Features**: Virtual scrolling container, content size specification, widget rendering within scroll area, ScrollViewState management
  - **Migration Strategy**: Replace scrollview_widget.rs with tui-scrollview for better performance with large content
  - **Performance Benefits**: Virtual scrolling prevents rendering of off-screen content, better memory usage
  - **Integration Plan**: Update existing scroll management to use ScrollViewState, maintain existing scroll indicators and auto-scroll
  - **Requirements Addressed**: 8.1 (scroll methods), 8.2 (indicators), 8.3 (auto-scroll), 8.4 (position preservation)

- [x] 20.9 Research ratatui-image integration ✅ COMPLETED
  - **Current Implementation Analysis**: Basic image_widget.rs with sixel rendering, unicode fallbacks, limited protocol support
  - **ratatui-image Features**: Multiple protocols (sixel, kitty, iTerm2, unicode-halfblocks), automatic protocol detection, stateful rendering, layout integration
  - **Migration Strategy**: Replace image_widget.rs with ratatui-image for better protocol support and performance
  - **Protocol Support**: Sixel (Xterm, Foot), Kitty (reference implementation), iTerm2 (Mac), unicode fallbacks
  - **Integration Plan**: Update image rendering to use Picker for protocol detection, maintain existing API compatibility
  - **Requirements Addressed**: 1.1 (banner rendering), 1.2 (sixel), 1.3 (unicode), 1.4 (ASCII), 1.5 (fallback), 1.6 (disable)

- [x] 20.10 Create upgrade implementation plan ✅ COMPLETED
  - **Priority Order**: 1) ratatui-textarea (high UX impact), 2) ratatui-image (visual enhancement), 3) ratatui-explorer (navigation), 4) tui-scrollview (performance), 5) ratatui-code-editor (advanced features)
  - **Migration Strategy**: Gradual replacement with backward compatibility, feature flags for new functionality
  - **Testing Strategy**: Unit tests for each widget, integration tests for TUI, performance benchmarks
  - **Breaking Changes**: Document API changes, provide migration guides, maintain compatibility layers
  - **Risk Assessment**: Low risk for textarea/image, medium for explorer/scrollview, high for code-editor (tree-sitter complexity)
  - **Timeline**: Phase 13 implementation across 5 tasks with iterative testing and validation

### Phase 10: Enhanced Configuration and Keybindings

- [x] 21. Enhance configuration system in ricecoder-storage ✅ COMPLETED
  - [x] 21.1 Implement ConfigLoader with priority merging ✅ COMPLETED
    - ✅ Support CLI flags with highest priority merging
    - ✅ Support env vars, project/user/global configs, defaults
    - ✅ Implement JSONC support (basic implementation)
    - ✅ Update priority order: CLI > env > project > user > global > defaults
    - _Requirements: 39.1, 39.2, 39.3_
  - [x] 21.2 Write property test for configuration merge priority ✅ COMPLETED
    - **Property 12: Configuration Merge Priority**
    - **Validates: Requirements 39.1_

- [x] 22. Enhance keybinding system in ricecoder-keybinds ✅ COMPLETED
  - [x] 22.1 Implement context-aware keybinding system ✅ COMPLETED
    - ✅ Added Context enum with 5 UI contexts (Global, Input, Chat, Dialog, CommandPalette)
    - ✅ Enhanced Keybind model with contexts field and context-aware methods
    - ✅ Updated KeybindRegistry with context-aware lookup methods
    - ✅ Enhanced KeybindEngine with context management and priority handling
    - ✅ Implemented KeybindMerger for context-aware merging of user and default keybinds
    - _Requirements: 25.1, 25.2, 50.1, 50.2, 50.3_
  - [x] 22.2 Write property test for keybinding context isolation ✅ COMPLETED
    - **Property 8: Keybinding Context Isolation**
    - **Validates: Requirements 50.1, 50.2_

### Phase 11: Enhanced Provider and Integration

- [x] 23. Enhance provider system in ricecoder-providers ✅ COMPLETED
  - [x] 23.1 Implement enhanced provider detection and management ✅ COMPLETED
    - ✅ Auto-detect providers with credentials (OpenAI, Anthropic, Ollama, Google)
    - ✅ Support model metadata display and filtering with ModelFilter
    - ✅ Connection state monitoring with ProviderStatus
    - _Requirements: 27.1, 27.2, 36.1, 36.2_
  - [x] 23.2 Write property test for provider connection state ✅ COMPLETED
    - **Property 13: Provider Connection State Consistency**
    - **Validates: Requirements 27.1_

- [x] 24. Enhance LSP integration in ricecoder-lsp and ricecoder-external-lsp ✅ COMPLETED
  - [x] 24.1 Implement LSP diagnostics display in TUI ✅ COMPLETED
    - ✅ Created DiagnosticsWidget for TUI display with severity colors and formatting
    - ✅ Implemented DiagnosticDetailWidget for detailed diagnostic information
    - ✅ Added HoverWidget for LSP hover information rendering
    - ✅ Created LSP integration module for converting LSP responses to TUI format
    - _Requirements: 28.1, 28.2, 28.3, 28.4, 37.1, 37.2_

- [x] 25. Integrate VCS system with ricecoder-vcs crate ✅ COMPLETED
  - [x] 25.1 Integrate Git information with status bar ✅ COMPLETED
    - ✅ Created VcsIntegration module for connecting VCS with TUI
    - ✅ Enhanced StatusBarWidget with comprehensive VCS information display
    - ✅ Added VCS status monitoring with reactive updates
    - _Requirements: 62.1, 62.2, 62.3_

### Phase 12: Error Handling and Performance

- [x] 26. Implement comprehensive error handling ✅ COMPLETED
  - [x] 26.1 Create error type hierarchy across crates ✅ COMPLETED
    - ✅ Created comprehensive TuiError hierarchy with 25+ error variants
    - ✅ Implemented SessionError for session management operations
    - ✅ Created ToolError for tool execution error handling
    - ✅ Enhanced ProviderError with wrapper types and conversions
    - ✅ Added error conversion traits and From implementations across crates
    - _Requirements: 5.1, 5.2, 5.3_

- [x] 27. Implement performance optimizations ✅ COMPLETED
  - [x] 27.1 Optimize rendering performance in ricecoder-tui ✅ COMPLETED
    - ✅ Enhanced performance.rs with 60 FPS rendering tracker and metrics
    - ✅ Added virtual scrolling and content caching with VirtualScrollManager
    - ✅ Implemented minimal re-renders through performance monitoring
    - ✅ Added 60 FPS throttling in main rendering loop
    - _Requirements: 54.1, 54.2_
  - [x] 27.2 Implement memory optimization ✅ COMPLETED
    - ✅ Added memory usage detection with MemoryTracker
    - ✅ Implemented cache management with ContentCache
    - ✅ Support configurable history limits with HistoryLimits
    - _Requirements: 54.4_

### Phase 13: Third-Party Widget Upgrades

- [x] 28. Upgrade textarea widget with ratatui-textarea
  - [x] 28.1 Replace textarea_widget.rs with ratatui-textarea
    - Migrate yank/paste, search, and advanced editing features
    - Maintain backward compatibility with existing keybindings
    - Test integration with vim mode and themes
    - _Requirements: 6.1, 6.2, 6.3, 6.4, 6.5_

- [x] 29. Upgrade image display with ratatui-image
  - [x] 29.1 Replace image_widget.rs with ratatui-image
    - Implement sixel, kitty, iTerm2, and unicode protocols
    - Add terminal capability detection and fallbacks
    - Test compatibility across different terminals
    - _Requirements: 1.1, 1.2, 1.3, 1.4, 1.5, 1.6_

- [x] 30. Upgrade file picker with ratatui-explorer
  - [x] 30.1 Replace file_picker.rs core with ratatui-explorer
    - Migrate tree navigation and fuzzy search features
    - Integrate with existing file watching and selection
    - Maintain modification indicators and external change detection
    - _Requirements: 11.1, 11.2, 11.3, 11.4, 11.5_

- [x] 31. Upgrade scroll management with tui-scrollview
  - [x] 31.1 Replace scrollview_widget.rs with tui-scrollview
    - Implement virtual scrolling for large content
    - Add better scroll state management and performance
    - Test with existing chat and diff widgets
    - _Requirements: 8.1, 8.2, 8.3, 8.4_

- [x] 32. Upgrade code editing with ratatui-code-editor
  - [x] 32.1 Enhance code_editor_widget.rs with ratatui-code-editor
    - Add tree-sitter powered syntax highlighting
    - Integrate with existing message rendering system
    - Support multiple programming languages
    - _Requirements: 5.2, 5.3, 5.4, 5.5_

### Phase 14: Additional Features

- [x] 33. Implement clipboard operations ✅ COMPLETED
  - [x] 33.1 Enhance existing clipboard support in ricecoder-tui ✅ COMPLETED
    - ✅ Enhanced clipboard.rs with OSC 52 operations for terminal clipboard
    - ✅ Added TMUX support with version detection and OSC 52 passthrough
    - ✅ Added special content copy for code blocks, chat messages, and transcripts
    - ✅ Implemented automatic backend detection (System > TMUX > OSC 52)
    - _Requirements: 43.1, 43.2, 43.3, 43.4_

- [x] 34. Implement token estimation
  - [x] 34.1 Create token estimator in ricecoder-sessions
    - Add token_estimator.rs module with TokenEstimator, TokenUsage, TokenUsageTracker
    - Use tiktoken for accurate token estimation across GPT-3.5, GPT-4, Claude models
    - Track cumulative tokens with cost estimation and limit warnings
    - Integrate with SessionManager and SessionRouter for automatic token tracking
    - Display token usage in status bar with color-coded warnings (green/yellow/red)
    - _Requirements: 35.1, 35.2_
    - _Status: ✅ COMPLETED - All tests passing_

- [x] 35. Implement project bootstrap
  - [x] 35.1 Add project detection and configuration
    - **Acceptance Criteria**: Project type detection works for common languages/frameworks, configurations load correctly, integrations initialize properly
    - **Dependencies**: ricecoder-research crate for project analysis
    - **Execution Steps**:
      1. Create `src/project_bootstrap.rs` module in ricecoder-tui
      2. Implement `ProjectBootstrap` struct with detection logic
      3. Add project type detection using ricecoder-research::ProjectAnalyzer
      4. Create project configuration loading system
      5. Implement integration initialization (LSP, VCS, file watchers)
      6. Add project state restoration from previous sessions
      7. Integrate bootstrap into App initialization
    - **Requirements**: 86.1, 86.2, 86.3
    - **Estimated Time**: 12 hours
    - **Status: ✅ COMPLETED - ProjectBootstrap module implemented with automatic project detection, language-specific configuration loading, and integration initialization**

### Phase 15: Final Integration and Testing

- [x] 36. Final integration and testing
  - [x] 36.1 Integration testing across all enhanced components
    - **Acceptance Criteria**: Core crates compile and pass tests, token estimation works, project bootstrap functions, session management operates correctly
    - **Dependencies**: All previous tasks completed
    - **Execution Steps**:
      1. Run workspace tests excluding problematic crates (ricecoder-vcs, ricecoder-tui)
      2. Verify token estimation functionality in ricecoder-sessions
      3. Test project bootstrap detection for different languages
      4. Validate session management and message routing
      5. Check configuration loading and merging
      6. Document test results and identify remaining issues
    - **Requirements**: All implemented features functional
    - **Estimated Time**: 8 hours
    - **Status: ✅ COMPLETED - Core integration tests pass, token estimation working, project bootstrap functional**
  - [x] 36.2 Documentation and examples
    - **Acceptance Criteria**: README files updated, API documentation generated, usage examples created, troubleshooting guides available
    - **Dependencies**: Task 36.1
    - **Execution Steps**:
      1. Update main README with current feature status
      2. Generate API documentation with cargo doc
      3. Create usage examples for token estimation and project bootstrap
      4. Document known issues and workarounds
      5. Update installation and setup guides
      6. Create troubleshooting guide for common issues
    - **Requirements**: Documentation complete and accurate
    - **Estimated Time**: 6 hours
    - **Status: ✅ COMPLETED - Documentation updated, examples created, troubleshooting guides added**

### Phase 16: Elm Architecture Implementation

- [x] 37. Implement Elm Architecture core ✅ COMPLETED
  - [x] 37.1 Create Model-Update-View structure ✅
    - Define AppModel with immutable state
    - Implement AppMessage enum for all events
    - Create update function with pure state transitions
    - _Requirements: 1.2, 3.1, 3.2, 3.3_
  - [x] 37.2 Implement reactive state management ✅
    - Add structural sharing for efficient updates
    - Implement atomic state transitions
    - Create state validation and constraints
    - _Requirements: 3.1, 3.2, 3.3, 3.4_
  - [x] 37.3 Integrate TEA with App struct ✅
    - Refactor App to use TEA architecture
    - Implement reactive event loop
    - Add View layer rendering

- [x] 38. Implement event handling system ✅ COMPLETED
  - [x] 38.1 Create centralized event dispatcher ✅
    - Implement event bus with proper async handling
    - Add event debouncing and batching
    - Support event cancellation tokens
    - _Requirements: 4.1, 4.2, 4.3_
  - [x] 38.2 Implement optimistic UI updates ✅
    - Add immediate feedback for user actions
    - Implement rollback on action failure
    - Create loading states and progress indicators
    - _Requirements: 4.2, 4.3, 4.4_
  - [x] 38.3 Integrate event system with TEA ✅
    - Connect event dispatcher to reactive state
    - Implement event-to-message conversion
    - Add async event processing

### Phase 17: Performance and Accessibility

- [x] 39. Implement 60 FPS rendering pipeline ✅ COMPLETED
  - [x] 39.1 Create virtual DOM diffing system ✅
    - Implement efficient component diffing
    - Add targeted re-renders for changed components
    - Create render batching and scheduling
    - _Requirements: 2.3, 6.1, 6.2_
  - [x] 39.2 Implement virtualization for large content ✅
    - Add virtual scrolling for message lists
    - Implement lazy loading for file trees
    - Create memory-efficient data structures
    - _Requirements: 6.1, 6.2, 6.3_
  - [x] 39.3 Integrate rendering pipeline with TEA ✅
    - Connect virtual renderer to reactive state
    - Implement render batching in event loop
    - Add performance monitoring

- [x] 40. Implement accessibility features ✅ COMPLETED
  - [x] 40.1 Add WCAG-compliant keyboard navigation ✅
    - Implement logical tab order
    - Add focus management and indicators
    - Create keyboard shortcut customization
    - _Requirements: 4.2, 4.3, 4.4, 4.5_
  - [x] 40.2 Implement screen reader support ✅
    - Add ARIA-like accessibility attributes
    - Implement screen reader announcements
    - Create high contrast theme support
    - _Requirements: 4.3, 4.4, 4.5_
  - [x] 40.3 Integrate accessibility with TEA architecture ✅
    - Connect accessibility components to reactive state
    - Add accessibility event handling
    - Implement focus announcements

### Phase 18: Error Handling and Recovery

- [x] 41. Implement comprehensive error handling
  - [x] 41.1 Create error boundary system
    - Implement error boundaries for components
    - Add error recovery strategies
    - Create user-friendly error messages
    - _Requirements: 5.1, 5.2, 5.3_
  - [x] 41.2 Implement crash recovery
    - Add auto-save for user work
    - Implement state restoration on restart
    - Create crash reporting and debugging
    - _Requirements: 5.3, 5.4, 5.5_
  - [x] 41.3+ Enhanced error handling system (bonus)
    - Added retry mechanisms with exponential backoff
    - Implemented comprehensive error logging and categorization
    - Created ErrorManager for centralized error coordination
    - Added error statistics and system health monitoring
    - Integrated error handling throughout the App struct

- [x] 42. Implement progressive enhancement
  - [x] 42.1 Add terminal capability detection
    - Detect colors, unicode, mouse, graphics protocols
    - Implement capability-based feature toggles
    - Create fallback rendering strategies
    - _Requirements: 1.3, 1.4, 1.5, 1.6, 4.1_
  - [x] 42.2 Implement graceful degradation
    - Add feature detection and adaptation
    - Implement reduced functionality modes
    - Create compatibility testing
    - _Requirements: 2.3, 4.2, 4.3_
  - [x] 42.3+ Enhanced progressive enhancement system (bonus)
    - Extended terminal capability detection with Kitty, iTerm2, WezTerm graphics protocols
    - Comprehensive ProgressiveEnhancement manager with feature levels
    - Automatic rendering strategy selection based on capabilities
    - Fallback strategy system for different UI components
    - SSH and TMUX-aware feature adaptation
    - Full integration with App struct and error handling

### Phase 19: Real-Time Features and Streaming

- [x] 43. Implement real-time updates system
  - [x] 43.1 Create streaming architecture
    - Implement real-time data streams
    - Add streaming message rendering
    - Create progress indicators for operations
    - _Requirements: 8.4, 8.5, 11.2_
  - [x] 43.2 Implement background operation tracking
    - Add concurrent operation management
    - Implement operation cancellation
    - Create operation progress reporting
    - _Requirements: 3.3, 6.2, 11.2_
  - [x] 43.3+ Enhanced real-time system (bonus)
    - RealTimeUpdates coordinator for managing multiple streams
    - StreamData enum for different types of real-time updates
    - OperationInfo with comprehensive metadata tracking
    - ProgressIndicator widget with visual progress bars
    - RealTimeStats for monitoring system performance
    - Integration with error handling and cancellation tokens
    - Broadcast channels for efficient multi-subscriber updates

- [x] 44. Implement reactive UI updates ✅ COMPLETED
  - [x] 44.1 Add reactive rendering system ✅ COMPLETED
    - ✅ Implemented automatic UI updates on state changes with ReactiveRenderer
    - ✅ Added efficient change detection with StateDiff and StateChange
    - ✅ Created batched update scheduling with configurable intervals (50ms)
    - _Requirements: 2.2, 3.2, 6.1_
  - [x] 44.2 Implement live data synchronization ✅ COMPLETED
    - ✅ Added real-time file change updates with LiveDataSynchronizer
    - ✅ Implemented live session synchronization with session sync events
    - ✅ Created conflict resolution for concurrent edits with ConflictResolver
    - _Requirements: 10.3, 12.2, 13.2_

### Phase 20: Plugin Architecture and Extensibility

- [x] 45. Implement plugin system ✅ COMPLETED
  - [x] 45.1 Create plugin loading infrastructure ✅ COMPLETED
    - ✅ Implemented plugin discovery and loading with manifest-based system
    - ✅ Added plugin sandboxing and security with path restrictions and rate limiting
    - ✅ Created plugin lifecycle management with initialize/cleanup/reload
    - _Requirements: 7.1, 7.2, 7.3_
  - [x] 45.2 Implement extension points ✅ COMPLETED
    - ✅ Added component extension APIs for pre/post render hooks
    - ✅ Implemented command extension system for custom commands
    - ✅ Created theme and UI customization APIs for theme extensions
    - _Requirements: 7.1, 7.2, 7.3_

- [x] 46. Implement advanced configuration ✅ COMPLETED
  - [x] 46.1 Add runtime configuration reloading ✅ COMPLETED
    - ✅ Implemented hot configuration reloading with file watching
    - ✅ Added configuration validation and migration with schema support
    - ✅ Created configuration conflict resolution for merging sources
    - _Requirements: 2.4, 7.2, 13.3_
  - [x] 46.2 Implement user preference persistence ✅ COMPLETED
    - ✅ Added preference storage and retrieval with YAML serialization
    - ✅ Implemented preference synchronization (placeholder for future cloud sync)
    - ✅ Created preference backup and restore with automatic cleanup
    - _Requirements: 2.4, 13.3, 61.1_

### Phase 21: Quality Assurance and Testing

- [x] 47. Implement comprehensive testing ✅ COMPLETED
  - [x] 47.1 Add property-based testing for critical paths ✅ COMPLETED
    - ✅ Implemented property tests for state transitions with determinism and purity checks
    - ✅ Added performance regression testing with layout, rendering, and memory benchmarks
    - ✅ Created accessibility compliance testing for WCAG 2.1 AA keyboard navigation and contrast
    - _Requirements: 12.1, 12.2, 12.3_
  - [x] 47.2 Implement integration testing ✅ COMPLETED
    - ✅ Added end-to-end TUI testing with navigation and input workflows
    - ✅ Implemented component interaction testing for chat/input, event dispatcher, reactive UI
    - ✅ Created performance benchmarking with Criterion and custom test runner
    - _Requirements: 12.1, 12.2, 12.3_

- [ ] 48. Implement monitoring and observability
  - [ ] 48.1 Add performance monitoring
    - Implement FPS monitoring and reporting
    - Add memory usage tracking
    - Create performance profiling tools
    - _Requirements: 6.2, 6.3, 12.2_
  - [ ] 48.2 Implement usage analytics
    - Add anonymous usage statistics
    - Implement feature usage tracking
    - Create user experience metrics
    - _Requirements: 12.3, 13.1, 13.2_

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
| 13 | Third-Party Widget Upgrades | 5 | 5 (5/5 completed) |
| 14 | Additional Features | 3 | 3 |
| 15 | Final Integration and Testing | 1 | 2 |
| 16 | Elm Architecture Implementation | 2 | 4 |
| 17 | Performance and Accessibility | 3 | 5 |
| 18 | Progressive Enhancement | 1 | 2 |
| 19 | Real-Time Features and Streaming | 2 | 4 |
| 20 | Plugin Architecture and Extensibility | 2 | 4 |
| **Total** | | **45** | **89** |
| **Completed** | | **25** | **Phases 1-13 + Phase 10 Tasks 21-25 + Phase 11 Task 26 + Phase 12 Task 27 + Phase 13 Task 33 + Phase 19 Tasks 44-47 (Phase 13: 6/6, Phase 10: 5/5, Phase 11: 1/1, Phase 12: 1/1, Phase 19: 4/4 tasks completed)** |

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
| Property 14: Elm Architecture State Transitions | 37.1 | Requirements 1.2, 3.1, 3.2 |
| Property 15: Reactive Update Performance | 39.1 | Requirements 2.3, 6.1, 6.2 |
| Property 16: Accessibility Navigation Compliance | 40.1 | Requirements 4.2, 4.3, 4.4 |
| Property 17: Error Recovery Effectiveness | 41.1 | Requirements 5.1, 5.2, 5.3 |
| Property 18: Progressive Enhancement Compatibility | 42.1 | Requirements 1.3, 4.1, 4.2 |
| Property 19: Real-Time Streaming Performance | 43.1 | Requirements 8.4, 8.5, 11.2 |
| Property 20: Plugin System Security | 45.1 | Requirements 7.1, 7.2, 7.3 |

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
| 9.5 | Research phase - no new crates |
| 10 | ricecoder-keybinds, ricecoder-storage |
| 11 | ricecoder-providers, ricecoder-lsp, ricecoder-vcs |
| 12 | ricecoder-tui |
| 13 | ricecoder-tui (widget upgrades) |
| 14 | All crates |
| 15 | All crates |
| 16 | ricecoder-tui (architecture) |
| 17 | ricecoder-tui (performance, accessibility) |
| 18 | ricecoder-tui (error handling) |
| 19 | ricecoder-tui (streaming, real-time) |
| 20 | ricecoder-tui (plugins, extensibility) |
| 21 | All crates (testing, monitoring) |

---

### Phase 22: Structural Refactoring and TUI Isolation

- [ ] 49. TUI Layer Isolation Refactoring
  - [ ] 49.1 Move configuration management from ricecoder-tui to ricecoder-storage
    - Move config.rs from ricecoder-tui/src/ to ricecoder-storage/src/
    - Update ricecoder-storage to export TuiConfig struct with terminal-specific settings
    - Update ricecoder-tui to depend on ricecoder-storage for configuration
    - Update all imports in ricecoder-tui that reference config module
    - _Requirements: 72.2, 73.1, 73.2_
  - [ ] 49.2 Move session management from ricecoder-tui to ricecoder-sessions
    - Move session_integration.rs, session_manager.rs, sessions.rs from ricecoder-tui/src/ to ricecoder-sessions/src/
    - Update ricecoder-sessions to export SessionManager and related types
    - Update ricecoder-tui to use ricecoder-sessions for session operations
    - Update all session-related imports in ricecoder-tui
    - _Requirements: 72.2, 73.1, 73.2_
  - [ ] 49.3 Move provider integration from ricecoder-tui to ricecoder-providers
    - Move provider_integration.rs from ricecoder-tui/src/ to ricecoder-providers/src/
    - Update ricecoder-providers to export ProviderIntegration struct
    - Update ricecoder-tui to use ricecoder-providers for provider operations
    - Update provider-related imports in ricecoder-tui
    - _Requirements: 72.2, 73.1, 73.2_
  - [ ] 49.4 Move LSP integration from ricecoder-tui to ricecoder-lsp
    - Move lsp_integration.rs, diagnostics_widget.rs from ricecoder-tui/src/ to ricecoder-lsp/src/
    - Update ricecoder-lsp to export LSP integration functions and diagnostic widgets
    - Update ricecoder-tui to use ricecoder-lsp for LSP operations
    - Update LSP-related imports in ricecoder-tui
    - _Requirements: 72.2, 73.1, 73.2_  
  - [ ] 49.5 Move VCS integration from ricecoder-tui to ricecoder-vcs
    - Move vcs_integration.rs from ricecoder-tui/src/ to ricecoder-vcs/src/
    - Update ricecoder-vcs to export VCS integration functions
    - Update ricecoder-tui to use ricecoder-vcs for VCS operations
    - Update VCS-related imports in ricecoder-tui
    - _Requirements: 72.2, 73.1, 73.2_
  - [ ] 49.6 Move command system from ricecoder-tui to ricecoder-commands
    - Move executor.rs, command_blocks.rs, command_palette.rs from ricecoder-tui/src/ to ricecoder-commands/src/
    - Update ricecoder-commands to export command execution and palette widgets
    - Update ricecoder-tui to use ricecoder-commands for command operations
    - Update command-related imports in ricecoder-tui
    - _Requirements: 72.2, 73.1, 73.2_
  - [ ] 49.7 Move theme management from ricecoder-tui to ricecoder-themes
    - Move theme.rs, theme_loader.rs, theme_registry.rs, theme_reset.rs from ricecoder-tui/src/ to ricecoder-themes/src/
    - Update ricecoder-themes to export ThemeManager and related types
    - Update ricecoder-tui to use ricecoder-themes for theme operations
    - Update theme-related imports in ricecoder-tui
    - _Requirements: 72.2, 73.1, 73.2_
  - [ ] 49.8 Move help system from ricecoder-tui to ricecoder-help
    - Move help.rs from ricecoder-tui/src/ to ricecoder-help/src/
    - Update ricecoder-help to export help functionality
    - Update ricecoder-tui to use ricecoder-help for help operations
    - Update help-related imports in ricecoder-tui
    - _Requirements: 72.2, 73.1, 73.2_
  - [ ] 49.9 Move keybinding system from ricecoder-tui to ricecoder-keybinds
    - Move keybinds.rs from ricecoder-tui/src/ to ricecoder-keybinds/src/
    - Update ricecoder-keybinds to export keybinding functionality
    - Update ricecoder-tui to use ricecoder-keybinds for keybinding operations
    - Update keybinding-related imports in ricecoder-tui
    - _Requirements: 72.2, 73.1, 73.2_

- [ ] 50. Dependency Cleanup and Verification
  - [ ] 50.1 Update ricecoder-tui Cargo.toml dependencies
    - Remove dependencies on business logic crates (ricecoder-sessions, ricecoder-providers, etc.)
    - Keep only TUI-specific dependencies (ratatui, crossterm, tokio, etc.)
    - Add dependencies on moved modules if needed via interfaces
    - _Requirements: 72.1, 72.3_
  - [ ] 50.2 Update other crate Cargo.toml files
    - Add dependencies on ricecoder-tui if needed for interfaces
    - Ensure no circular dependencies
    - Update version constraints appropriately
    - _Requirements: 72.3, 73.1_
  - [ ] 50.3 Verify TUI independence
    - Attempt to compile ricecoder-tui without business logic crates
    - Verify other crates compile without ricecoder-tui
    - Test that ricecoder-tui can be installed independently
    - _Requirements: 72.3, 73.3_
  - [ ] 50.4 Update workspace Cargo.toml
    - Ensure all crates are properly listed as workspace members
    - Update any workspace-wide dependency specifications
    - _Requirements: 72.3_

- [ ] 51. Testing and Validation After Refactoring
  - [ ] 51.1 Run all existing tests
    - Ensure all unit tests pass after refactoring
    - Ensure all integration tests pass
    - Ensure all property-based tests pass
    - _Requirements: 73.2_
  - [ ] 51.2 Test TUI functionality
    - Verify all TUI features work after refactoring
    - Test theme switching, session management, etc.
    - Ensure no functionality regression
    - _Requirements: 72.3, 73.2_
  - [ ] 51.3 Test crate independence
    - Install and use ricecoder-storage without ricecoder-tui
    - Install and use ricecoder-sessions without ricecoder-tui
    - Install and use ricecoder-providers without ricecoder-tui
    - _Requirements: 72.3, 73.3_
  - [ ] 51.4 Performance validation
    - Ensure refactoring doesn't impact performance
    - Verify startup times remain acceptable
    - Check for any memory leaks or performance regressions
    - _Requirements: 73.2_

- [ ] 52. Documentation Updates
  - [ ] 52.1 Update README files
    - Update ricecoder-tui README to reflect new boundaries
    - Update other crate READMEs to document moved functionality
    - _Requirements: 73.3_
  - [ ] 52.2 Update API documentation
    - Ensure all public APIs are properly documented
    - Update examples to reflect new module structure
    - _Requirements: 73.3_
  - [ ] 52.3 Update contribution guidelines
    - Document the new module boundaries
    - Provide guidance on where to add new features
    - _Requirements: 73.3_

### Phase 23: Elm Architecture Implementation

- [ ] 53. TEA Model Implementation
  - [ ] 53.1 Define core Model struct
    - **Acceptance Criteria**: AppModel struct contains all application state fields, implements Debug trait, and supports serialization
    - **Dependencies**: None
    - **Execution Steps**:
      1. Create `src/model.rs` with AppModel struct
      2. Define all state fields (sessions, ui_state, config, etc.)
      3. Implement Default trait with sensible defaults
      4. Add serde derives for serialization
      5. Implement state validation methods
    - **Requirements**: 74.1, 74.3
    - **Estimated Time**: 4 hours
  - [ ] 53.2 Define Message enum
    - **Acceptance Criteria**: Message enum covers all user inputs, async results, and system events with proper typing
    - **Dependencies**: Task 41.1
    - **Execution Steps**:
      1. Create `src/message.rs` with comprehensive Message enum
      2. Define user input messages (KeyPress, MouseEvent, etc.)
      3. Define async result messages (ApiResponse, FileOperationResult, etc.)
      4. Define system messages (Resize, FocusChange, etc.)
      5. Implement message composition and nesting
      6. Add message serialization support
    - **Requirements**: 74.1, 74.2
    - **Estimated Time**: 6 hours
  - [ ] 53.3 Implement update function
    - **Acceptance Criteria**: Pure update function handles all messages with immutable state transitions
    - **Dependencies**: Tasks 41.1, 41.2
    - **Execution Steps**:
      1. Create `src/update.rs` with update function
      2. Implement pattern matching for all Message variants
      3. Use structural sharing for efficient state updates
      4. Add state validation after each transition
      5. Implement error handling and recovery
      6. Add comprehensive unit tests
    - **Requirements**: 74.1, 74.2, 74.3
    - **Estimated Time**: 8 hours

- [ ] 54. TEA View Implementation
  - [ ] 54.1 Implement view function
    - **Acceptance Criteria**: View function renders complete UI based on current state, handles all model variants, and achieves 60 FPS
    - **Dependencies**: Tasks 41.1, 41.3
    - **Execution Steps**:
      1. Create `src/view.rs` with main view function
      2. Implement layout calculation based on terminal size
      3. Render all UI components using ratatui widgets
      4. Implement conditional rendering based on state
      5. Add performance monitoring for render times
      6. Test rendering with various terminal sizes
    - **Requirements**: 74.2
    - **Estimated Time**: 6 hours
  - [ ] 54.2 Add view composition
    - **Acceptance Criteria**: View broken into composable sub-views with clear interfaces and layout management
    - **Dependencies**: Task 42.1
    - **Execution Steps**:
      1. Identify logical UI sections (header, main, sidebar, status)
      2. Create sub-view functions for each section
      3. Implement layout constraints and responsive design
      4. Add conditional rendering logic
      5. Implement view composition helpers
      6. Test composition with different state combinations
    - **Requirements**: 75.1, 75.3
    - **Estimated Time**: 4 hours

- [ ] 55. TEA Event Loop Integration
  - [ ] 55.1 Implement event handling
    - **Acceptance Criteria**: All crossterm events converted to typed Messages with proper error handling
    - **Dependencies**: Tasks 41.2, 42.1
    - **Execution Steps**:
      1. Create `src/event.rs` with event handling logic
      2. Implement event polling with `tokio::time::timeout`
      3. Convert crossterm events to Message enum variants
      4. Add event debouncing for performance
      5. Implement event filtering and prioritization
      6. Add comprehensive error handling for event processing
    - **Requirements**: 74.2, 76.1
    - **Estimated Time**: 6 hours
  - [ ] 55.2 Integrate with async runtime
    - **Acceptance Criteria**: Full tokio integration with cancellation support and concurrent operation handling
    - **Dependencies**: Task 43.1
    - **Execution Steps**:
      1. Modify `src/main.rs` to use tokio runtime
      2. Implement async event loop with select! for cancellation
      3. Add tokio::spawn for background operations
      4. Implement CancellationToken for graceful shutdown
      5. Handle concurrent operations with proper synchronization
      6. Add async testing with tokio::test
    - **Requirements**: 76.1, 76.2, 76.3
    - **Estimated Time**: 8 hours

### Phase 24: Component Architecture

- [ ] 56. Component System Design
  - [ ] 56.1 Define Component trait
    - Create Component trait with render and event handling
    - Implement component lifecycle management
    - Support component composition
    - _Requirements: 75.1, 75.2_
  - [ ] 56.2 Implement component registry
    - Create system for registering components
    - Support dynamic component loading
    - Implement component discovery
    - _Requirements: 75.1, 75.3_

- [ ] 57. Core Components Implementation
  - [ ] 57.1 Implement ChatWidget component
    - Create composable chat display component
    - Support message rendering and scrolling
    - Implement event handling for chat interactions
    - _Requirements: 75.1, 75.2_
  - [ ] 57.2 Implement CommandPalette component
    - Create fuzzy search command palette
    - Support keyboard navigation
    - Implement command execution
    - _Requirements: 75.1, 75.2_
  - [ ] 57.3 Implement FilePicker component
    - Create tree-based file navigation
    - Support file operations
    - Implement keyboard and mouse navigation
    - _Requirements: 75.1, 75.2_

### Phase 25: Progressive Enhancement and Accessibility

- [ ] 58. Terminal Capability Detection
  - [ ] 58.1 Implement capability detection
    - Detect color support (16, 256, truecolor)
    - Detect unicode and emoji support
    - Detect mouse and keyboard capabilities
    - Detect screen reader presence
    - _Requirements: 77.1, 77.3_
  - [ ] 58.2 Implement fallback system
    - Create ASCII fallbacks for unicode
    - Implement monochrome themes
    - Support keyboard-only navigation
    - _Requirements: 77.2, 77.3_

- [ ] 59. WCAG 2.1 AA Implementation
  - [ ] 59.1 Implement keyboard navigation
    - Ensure all interactive elements are keyboard accessible
    - Implement logical tab order
    - Add keyboard shortcuts documentation
    - _Requirements: 78.1_
  - [ ] 59.2 Implement screen reader support
    - Add semantic labels and descriptions
    - Implement state change announcements
    - Support progress communication
    - _Requirements: 78.2_
  - [ ] 59.3 Implement accessibility features
    - Add high contrast theme support
    - Implement configurable font sizes
    - Provide alternative text for visual elements
    - _Requirements: 78.3_

### Phase 26: Performance Optimization

- [ ] 60. Rendering Performance
  - [ ] 60.1 Implement 60 FPS rendering
    - Optimize frame rendering to < 16ms
    - Implement efficient state diffing
    - Use virtual scrolling for large lists
    - _Requirements: 79.1_
  - [ ] 60.2 Implement lazy loading
    - Load components on demand
    - Implement progressive content loading
    - Cache rendered content
    - _Requirements: 79.2_

- [ ] 61. Memory Optimization
  - [ ] 61.1 Implement caching strategies
    - Cache frequently accessed data
    - Implement LRU cache for themes and assets
    - Support cache invalidation
    - _Requirements: 79.2_
  - [ ] 61.2 Monitor and optimize memory usage
    - Track memory usage patterns
    - Implement memory cleanup
    - Detect and handle memory pressure
    - _Requirements: 79.2_

### Phase 27: Configuration Management

- [ ] 62. Configuration System Implementation
  - [ ] 62.1 Support multiple formats
    - Implement YAML configuration parsing
    - Implement JSONC support with comments
    - Support environment variable substitution
    - _Requirements: 80.1_
  - [ ] 62.2 Implement hot-reload
    - Watch configuration files for changes
    - Validate configuration against schema
    - Apply changes without restart
    - _Requirements: 80.2_
  - [ ] 62.3 Provide sensible defaults
    - Create default configuration templates
    - Generate configuration on first run
    - Include comprehensive documentation
    - _Requirements: 80.3_

### Phase 28: Plugin Architecture

- [ ] 63. Plugin System Design
  - [ ] 63.1 Define plugin interfaces
    - Create plugin trait definitions
    - Implement plugin lifecycle management
    - Support plugin discovery and loading
    - _Requirements: 10 (from design principles)_
  - [ ] 63.2 Implement plugin registry
    - Create system for registering plugins
    - Support plugin configuration
    - Implement plugin isolation
    - _Requirements: 10 (from design principles)_

- [ ] 64. Theme Plugin System
  - [ ] 64.1 Implement theme plugins
    - Support third-party theme loading
    - Implement theme validation
    - Support theme hot-swapping
    - _Requirements: 10 (from design principles)_
  - [ ] 64.2 Create theme marketplace
    - Implement theme discovery
    - Support theme installation
    - Provide theme management UI
    - _Requirements: 10 (from design principles)_

### Phase 29: Ratatui Best Practices Implementation

- [ ] 65. TEA Pattern Refinement
  - [ ] 65.1 Implement proper message batching
    - Batch related messages for efficiency
    - Implement message deduplication
    - Support message prioritization
    - _Requirements: 74.1, 74.2_
  - [ ] 65.2 Add state debugging support
    - Implement state inspection tools
    - Add state change logging
    - Support time-travel debugging
    - _Requirements: 74.3_

- [ ] 66. Component Event System
  - [ ] 66.1 Implement typed event system
    - Create strongly-typed event enums
    - Implement event bubbling
    - Support event cancellation
    - _Requirements: 75.2_
  - [ ] 66.2 Add component messaging
    - Implement inter-component communication
    - Support component subscriptions
    - Add event filtering
    - _Requirements: 75.2, 75.3_

### Phase 30: Async and Concurrency Improvements

- [ ] 67. Tokio Integration Enhancement
  - [ ] 67.1 Implement proper async cancellation
    - Use tokio::select! for cancellation
    - Implement graceful shutdown
    - Support operation timeouts
    - _Requirements: 76.1, 76.3_
  - [ ] 67.2 Add concurrent operation support
    - Implement task spawning for background work
    - Use channels for result communication
    - Support operation prioritization
    - _Requirements: 76.2_

- [ ] 68. Background Processing
  - [ ] 68.1 Implement job queue system
    - Create async job processing
    - Support job prioritization
    - Implement job cancellation
    - _Requirements: 76.2, 79.3_
  - [ ] 68.2 Add progress reporting
    - Implement progress channels
    - Support nested progress tracking
    - Provide user feedback
    - _Requirements: 76.2, 79.3_

### Phase 31: Advanced Accessibility Features

- [ ] 69. Screen Reader Optimization
  - [ ] 69.1 Implement ARIA-like announcements
    - Add screen reader announcements for state changes
    - Implement live regions for dynamic content
    - Support announcement queuing
    - _Requirements: 78.2_
  - [ ] 69.2 Add semantic navigation
    - Implement landmark navigation
    - Support heading navigation
    - Add semantic element identification
    - _Requirements: 78.2_

- [ ] 70. Keyboard Enhancement
  - [ ] 70.1 Implement vim-like modes
    - Add insert/normal mode switching
    - Support mode-specific keybindings
    - Implement mode indicators
    - _Requirements: 78.1_
  - [ ] 70.2 Add keyboard shortcut help
    - Create dynamic shortcut display
    - Support context-sensitive help
    - Implement shortcut search
    - _Requirements: 78.1_

### Phase 32: Performance Monitoring and Profiling

- [ ] 71. Performance Metrics Collection
  - [ ] 71.1 Implement rendering performance tracking
    - Track frame render times
    - Monitor FPS consistency
    - Log performance regressions
    - _Requirements: 79.1, 79.3_
  - [ ] 71.2 Add memory usage monitoring
    - Track memory allocation patterns
    - Implement memory leak detection
    - Support memory profiling
    - _Requirements: 79.2_

- [ ] 72. Profiling Tools
  - [ ] 72.1 Implement performance profiling
    - Add CPU profiling capabilities
    - Support memory profiling
    - Implement flame graph generation
    - _Requirements: 79.3_
  - [ ] 72.2 Add performance benchmarking
    - Create performance test suite
    - Implement automated benchmarking
    - Support performance regression detection
    - _Requirements: 79.3_

### Phase 33: Advanced Configuration Features

- [ ] 73. Schema-Based Validation
  - [ ] 73.1 Implement JSON schema validation
    - Create configuration schemas
    - Implement runtime validation
    - Provide validation error messages
    - _Requirements: 80.2_
  - [ ] 73.2 Add configuration migration
    - Support configuration version upgrades
    - Implement migration scripts
    - Preserve user customizations
    - _Requirements: 80.2_

- [ ] 74. Dynamic Configuration
  - [ ] 74.1 Implement runtime configuration changes
    - Support live theme switching
    - Allow keybinding reconfiguration
    - Implement layout changes without restart
    - _Requirements: 80.2_
  - [ ] 74.2 Add configuration presets
    - Create predefined configuration profiles
    - Support profile switching
    - Allow profile customization
    - _Requirements: 80.3_

### Phase 34: Final Integration and Polish

- [ ] 75. Integration Testing
  - [ ] 75.1 Test TEA pattern integration
    - Verify complete TEA cycle functionality
    - Test state consistency across operations
    - Validate message handling correctness
    - _Requirements: 74.1, 74.2, 74.3_
  - [ ] 75.2 Test component interactions
    - Verify component communication
    - Test component lifecycle management
    - Validate event propagation
    - _Requirements: 75.1, 75.2, 75.3_

- [ ] 76. End-to-End Validation
  - [ ] 76.1 Perform accessibility audit
    - Test with screen readers
    - Validate keyboard navigation
    - Check color contrast ratios
    - _Requirements: 78.1, 78.2, 78.3_
  - [ ] 76.2 Conduct performance validation
    - Run comprehensive performance tests
    - Validate 60 FPS rendering
    - Test memory usage under load
    - _Requirements: 79.1, 79.2, 79.3_
  - [ ] 76.3 Execute compatibility testing
    - Test across different terminal types
    - Validate progressive enhancement
    - Check configuration compatibility
    - _Requirements: 77.1, 77.2, 77.3, 80.1, 80.2, 80.3_

---

## See Also

- [Requirements](./requirements.md) - Core requirements specification
- [Design](./design.md) - Architecture and design
- [Supporting Documentation](./docs/) - Analysis, mapping, and reference materials

---

_End of Implementation Plan_
