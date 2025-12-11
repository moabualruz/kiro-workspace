# RiceCoder TUI Improvement - Requirements Specification

**Date Created**: December 10, 2025
**Status**: 📋 Requirements Phase - TUI-Driven Organization
**Purpose**: Comprehensive TUI-driven requirements for RiceCoder TUI enhancement
**Analysis Coverage**: 100% (162+ files analyzed)
**Total Requirements**: 73+ with 1000+ acceptance criteria

---

## Introduction

This specification defines comprehensive enhancements to the RiceCoder TUI based on 100% analysis of the OpenCode codebase. Requirements are organized by **TUI user interaction flows** rather than requirement type, ensuring a cohesive user experience while maintaining complete traceability to underlying crates and systems.

**Key Principle**: The TUI is the primary interface. All supporting crates (ricecoder-storage, ricecoder-providers, ricecoder-lsp, etc.) exist to serve the TUI's needs. Changes to requirements flow through the TUI to the supporting crates.

---

## Glossary

- **RiceCoder TUI**: Terminal user interface for RiceCoder
- **OpenCode.ai**: Reference implementation for TUI design patterns
- **Banner**: SVG logo/branding displayed at TUI startup
- **Slash Commands**: Commands prefixed with `/` (e.g., `/help`, `/exit`)
- **File References**: File paths prefixed with `@` (e.g., `@src/main.rs`)
- **Bash Commands**: Shell commands prefixed with `!` (e.g., `!ls -la`)
- **Session**: Conversation history and context
- **Theme**: Color scheme and styling configuration
- **Widget**: UI component (textarea, scrollview, tree, etc.)
- **Agent**: Specialized component performing specific tasks (UI Agent, Analysis Agent, etc.)
- **Crate**: Rust library providing specific functionality

---

## TUI-Driven Organization

Requirements are organized by **user interaction flows** and **TUI screens/modes**:

1. **Startup & Initialization** - Banner, layout, theme loading, project bootstrap
2. **Main Chat Interface** - Message display, input area, status bar, scrolling
3. **Command Palette** - Slash commands, help, model selection, session management
4. **File Operations** - File references (@), file picker, file tree navigation
5. **Bash Execution** - Bash commands (!), command output, progress
6. **Session Management** - Create, switch, rename, delete, export, compact
7. **Theme & Customization** - Theme switching, keybindings, UI preferences
8. **Integration Points** - GitHub, LSP, MCP, providers
9. **Error Handling & Recovery** - Error display, recovery options, logging
10. **System & Infrastructure** - Configuration, logging, observability, plugins

---

## Section 1: Startup & Initialization

### REQ-1: Banner Rendering with SVG Support

**User Story**: As a user, I want to see the RiceCoder banner when the TUI starts, so that I know I'm using RiceCoder and experience professional branding.

**Priority**: 🟡 Medium | **Agent Type**: UI Agent | **Phase**: 1

**Description**: The TUI shall render the RiceCoder SVG banner at startup using a sophisticated rendering pipeline that converts vector graphics to terminal-compatible formats.

**Related Crates**:
- ricecoder-tui (main TUI rendering)
- ricecoder-themes (color management)
- ricecoder-storage (configuration)
- ricecoder-logging (diagnostics)
- ricecoder-observability (metrics)

**Acceptance Criteria**:

1.1. WHEN the TUI application starts, THE system SHALL attempt to load the banner SVG file from configurable path within 100ms
- Banner file path configurable via ricecoder-storage (primary)
- Environment variable override `RICECODER_BANNER_PATH` (secondary)
- CLI flag `--banner-path` (tertiary)
- If file not found, log warning and proceed with fallback
- Banner loading SHALL NOT block TUI initialization (async)
- Cache banner path in ricecoder-storage for subsequent startups

1.2. WHEN banner SVG file is loaded, THE system SHALL parse it using usvg crate to build SVG document tree
- Validate SVG structure with detailed error context
- Handle SVG namespaces and attributes (xlink, style, transform)
- Support SVG 1.1 and common SVG 2.0 features
- Extract viewBox dimensions and preserve aspect ratio
- Log parsing errors via ricecoder-logging (non-blocking)
- Measure parsing time via ricecoder-observability

1.3. WHEN SVG document tree is built, THE system SHALL render to pixel buffer using resvg + tiny-skia
- Produce pixel-perfect RGBA buffer (32-bit color depth)
- Respect SVG viewBox and preserve aspect ratio
- Scale SVG to fit available terminal width (80-120 chars, configurable)
- Calculate optimal height based on aspect ratio
- Complete rendering within 500ms (measured via ricecoder-observability)
- Support DPI-aware scaling for high-resolution terminals
- Log rendering errors and trigger fallback to text banner

1.4. WHEN pixel buffer created, THE system SHALL detect terminal capabilities and convert to appropriate format
- **Sixel Format** (highest quality): For xterm, iTerm2, WezTerm, Kitty
  - Use ratatui-image sixel encoder with palette reduction
  - Optimize for terminal display with sixel protocol compliance
  - Cache in ricecoder-storage with terminal capability fingerprint
  - Support 256-color and 16-color palette optimization
  - Measure encoding time via ricecoder-observability
- **Unicode Block Characters** (good quality): For UTF-8 terminals
  - Use Unicode blocks (▀ ▄ █ ▌ ▐ ▖ ▗ ▘ ▝) for 2x2 pixel blocks
  - Approximate colors using terminal palette (256-color or 16-color)
  - Cache in ricecoder-storage with terminal capability fingerprint
  - Support dithering for improved color approximation
  - Support foreground and background color optimization
- **ASCII Art** (minimal fallback): For ANSI-only terminals
  - Use ASCII characters (# . - + * @ % & $ ^) with brightness mapping
  - Monochrome or basic ANSI colors (8-color palette)
  - Cache in ricecoder-storage with terminal capability fingerprint
  - Support aspect ratio correction (2:1 height:width)
- Terminal capability detection via crossterm
- Log terminal capability detection results via ricecoder-logging
- Support manual format override via ricecoder-storage

1.5. WHEN terminal format determined, THE system SHALL display banner in banner area at TUI startup
- Render in dedicated area at top of TUI using ratatui-image widget
- Size banner area to accommodate rendered banner (typically 5-8 lines, configurable)
- Center horizontally within available width using ratatui Layout constraints
- Use ratatui::widgets::Image or ratatui-image widget for display
- Display before any other UI elements (highest z-order)
- Add border using ratatui::widgets::Block with RiceCoder brand colors
- Render with proper padding and alignment
- Measure banner rendering time via ricecoder-observability

1.6. WHEN terminal window resized, THE system SHALL detect resize event and re-render banner
- Capture resize events via crossterm event loop (ricecoder-events)
- Re-render banner within 100ms of resize detection
- Maintain aspect ratio using SVG viewBox constraints
- Invalidate banner cache on resize for fresh rendering
- Perform re-rendering asynchronously (non-blocking)
- Queue resize events to avoid redundant renders
- Log resize events and re-render times via ricecoder-logging

1.7. WHEN banner rendering fails, THE system SHALL display text-based fallback banner
- Display "RiceCoder" in large ASCII art using ratatui-big-text or similar
- Use RiceCoder brand colors (green #00a020) from ricecoder-themes
- Display within 50ms (measured via ricecoder-observability)
- NOT prevent TUI startup; continue with fallback
- Log rendering failures via ricecoder-logging with full error context
- Track failure reasons (file not found, parse error, render error, etc.)
- Offer recovery options (retry, skip banner, use different format) via ricecoder-storage

1.8. WHEN banner displayed, THE system SHALL apply RiceCoder brand colors and styling
- Match RiceCoder color scheme (primary green #00a020) from ricecoder-themes
- Use current theme's primary color for consistency
- Respect user theme preferences (stored in ricecoder-storage)
- Make banner visually distinct using ratatui::widgets::Block borders
- Use theme secondary color for banner area background
- Use theme accent color for highlights
- Support theme customization via ricecoder-storage

1.9. WHEN TUI running, THE system SHALL cache rendered banner for performance
- Store banner cache in memory with LRU eviction policy (configurable size)
- Invalidate cache on terminal resize (detected via crossterm)
- Invalidate cache on theme change (detected via ricecoder-themes)
- Invalidate cache on configuration change (detected via ricecoder-storage)
- Cache hits result in banner display within 10ms
- Support persistent cache in ricecoder-storage for faster startup
- Track cache hit/miss rates via ricecoder-observability
- Support cache statistics query via ricecoder-observability

---

### REQ-2: Responsive Layout System

**User Story**: As a user, I want a well-organized TUI layout with clear visual hierarchy, so that I can easily navigate and use all features without confusion.

**Priority**: 🟡 Medium | **Agent Type**: UI Agent | **Phase**: 1

**Description**: The TUI shall implement a sophisticated responsive layout using ratatui's constraint system that adapts to terminal size while maintaining visual hierarchy and usability.

**Related Crates**:
- ricecoder-tui (layout management)
- ricecoder-themes (styling)
- ricecoder-storage (layout preferences)
- ricecoder-sessions (session display)
- ricecoder-files (file tree)
- ricecoder-providers (model display)
- ricecoder-modes (mode display)
- ricecoder-logging (events)
- ricecoder-observability (metrics)

**Acceptance Criteria**:

2.1. WHEN TUI renders, THE system SHALL display multi-area layout with following structure
- **Banner Area** (top, ~5-8 lines, fixed height):
  - Display RiceCoder SVG banner or text fallback (from REQ-1)
  - Use ratatui::widgets::Block with border styling
  - Apply RiceCoder brand colors from ricecoder-themes
  - Center horizontally within available width
  - Support theme customization via ricecoder-storage
- **Navigation Sidebar** (left, ~20-30 chars, optional):
  - Display project structure using tui-tree-widget
  - Show file/folder hierarchy with expand/collapse
  - Support keyboard navigation (hjkl or arrow keys)
  - Toggle on/off with keyboard shortcut (Ctrl+N) via ricecoder-keybinds
  - Integrate with ricecoder-files for file operations
  - Display file icons (📁 for folders, 📄 for files)
  - Show file sizes and modification dates on hover
  - Support fuzzy search filtering (Ctrl+F)
  - Style with ricecoder-themes colors (green highlights)
- **Chat/Content Area** (middle, scrollable, ~15-20 lines):
  - Display message history using tui-scrollview
  - Show messages with sender (User/Assistant/System), timestamp, content
  - Support syntax highlighting for code blocks
  - Display images inline using ratatui-image
  - Render markdown formatting (bold, italic, links, lists)
  - Show scroll indicator on right edge with percentage
  - Support smooth scrolling (arrow keys, Page Up/Down, Home/End)
  - Support mouse wheel scrolling if terminal supports
  - Auto-scroll to bottom for new messages
  - Preserve scroll position during resize
  - Display message count and current position
  - Integrate with ricecoder-sessions for message history
- **Input Area** (bottom, ~3-5 lines):
  - Text input using ratatui-textarea
  - Support multi-line input with automatic word wrapping
  - Show character count and line count in real-time
  - Display input hints and command suggestions
  - Support vim keybindings via ricecoder-keybinds
  - Support undo/redo (Ctrl+Z / Ctrl+Y) via ricecoder-undo-redo
  - Display line numbers on left side
  - Show cursor position (line:column) in real-time
  - Support copy/paste operations
  - Highlight matching brackets/parentheses
  - Support search and replace (Ctrl+F / Ctrl+H)
  - Style with ricecoder-themes colors
- **Status Bar** (very bottom, 1 line, fixed height):
  - Left: Mode indicator (Chat/Command/Diff/Help) from ricecoder-modes
    - Format: "[MODE] Description" with color coding
  - Center-left: Connection status (● Connected / ○ Disconnected / ⚠ Error)
    - Green dot for connected, gray circle for disconnected, red warning for error
    - Show connection state to AI provider from ricecoder-providers
  - Center-right: Model name from ricecoder-providers
    - Format: "Model: zen/big-pickle"
    - Update when model changed
  - Right: Session name from ricecoder-sessions
    - Format: "Session: Session 1"
    - Update when session switched
  - Use distinct background color (darker than main area)
  - Use high-contrast text colors
  - Update in real-time as state changes

2.2. WHEN terminal resized, THE system SHALL re-layout all areas to fit new dimensions
- Capture resize events via crossterm event loop (ricecoder-events)
- Recalculate layout within 50ms (measured via ricecoder-observability)
- Re-render all widgets to fit new constraints using ratatui Layout
- Preserve scroll positions during resize
- Maintain minimum viable dimensions (80x24 characters)
- Display warning if terminal smaller than minimum using tui-popup
- Gracefully degrade layout for small terminals (hide sidebar, reduce banner)
- Log resize events and layout recalculation times via ricecoder-logging
- Support layout state persistence via ricecoder-storage

2.3. WHEN user scrolls in chat area, THE system SHALL maintain scroll position and show visual feedback
- Control scrolling via arrow keys (Up/Down) or Page Up/Page Down via ricecoder-keybinds
- Support mouse wheel scrolling if terminal supports mouse events
- Preserve scroll position when new messages arrive (unless at bottom)
- Display scroll indicator bar on right edge showing current position
- Show percentage of content visible (e.g., "↓ 45%") using ratatui Gauge
- Auto-scroll to bottom when scrolling to bottom (auto-scroll feature)
- Support keyboard shortcuts for jumping to top/bottom (Home/End) via ricecoder-keybinds
- Display message count and current position (e.g., "Message 42/100")
- Log scroll events and performance via ricecoder-observability

2.4. WHEN user types in input area, THE system SHALL show real-time character and line count
- Display total characters (excluding newlines) from ratatui-textarea
- Display number of lines in input
- Format: "Chars: 42 | Lines: 2" in input area footer
- Update after each keystroke with minimal latency (<10ms)
- Display in subtle color (gray or secondary color) from ricecoder-themes
- Also display cursor position (line:column) in real-time
- Display input mode indicator (Insert/Normal for vim mode)
- Log input metrics via ricecoder-observability

2.5. WHEN status bar displayed, THE system SHALL show comprehensive status information
- **Mode Indicator** (left, 15 characters):
  - Format: "[MODE] Description" using ratatui Paragraph
  - Examples: "[Chat] Conversational", "[Command] Execution", "[Diff] Review"
  - Color-coded by mode (green for Chat, blue for Command, yellow for Diff)
  - Sourced from ricecoder-modes
- **Connection Status** (center-left, 20 characters):
  - Format: "● Connected" or "○ Disconnected" or "⚠ Error"
  - Green dot for connected, gray circle for disconnected, red warning for error
  - Show connection state to AI provider from ricecoder-providers
  - Update in real-time when connection state changes
- **Model Information** (center-right, 25 characters):
  - Format: "Model: zen/big-pickle"
  - Show currently selected model from ricecoder-providers
  - Update when model changed via ricecoder-providers
  - Support model switching via keyboard shortcut (Ctrl+X M)
- **Session Information** (right, 20 characters):
  - Format: "Session: Session 1"
  - Show current session name from ricecoder-sessions
  - Update when session switched via ricecoder-sessions
  - Support session switching via keyboard shortcut (Ctrl+X L)
- Use distinct background color (darker than main area)
- Use high-contrast text colors
- Render using ratatui::widgets::Paragraph with proper alignment
- Log status bar updates via ricecoder-observability

2.6. WHEN layout rendered, THE system SHALL use ratatui Constraint system for responsive sizing
- Banner area: Constraint::Length(7) for fixed height (configurable)
- Status bar: Constraint::Length(1) for fixed height
- Chat area: Constraint::Min(10) for minimum height (configurable)
- Input area: Constraint::Length(4) for fixed height (configurable)
- Navigation sidebar: Constraint::Percentage(20) for responsive width (configurable)
- Recalculate all constraints on terminal resize
- Support custom layout configurations via ricecoder-storage
- Persist layout preferences via ricecoder-storage
- Log layout calculations and performance via ricecoder-observability

2.7. WHEN terminal very small, THE system SHALL gracefully degrade layout
- If width < 80 characters: hide navigation sidebar automatically
- If height < 24 lines: reduce banner area to 2 lines
- If height < 20 lines: display warning about terminal size using tui-popup
- Chat area: always have minimum 5 lines visible
- Input area: always have minimum 2 lines visible
- Support layout degradation configuration via ricecoder-storage
- Log layout degradation events via ricecoder-logging
- Offer to maximize terminal or continue with degraded layout

---

### REQ-3: Theme Management System

**User Story**: As a user, I want to customize the TUI appearance, so that I can use RiceCoder in my preferred visual style.

**Priority**: 🟡 Medium | **Agent Type**: UI Agent | **Phase**: 1

**Description**: The TUI shall support theme customization with 30+ built-in themes and support for custom themes.

**Related Crates**:
- ricecoder-themes (theme management)
- ricecoder-storage (theme persistence)
- ricecoder-tui (theme application)

**Acceptance Criteria**:

3.1. WHEN TUI starts, THE system SHALL load theme from ricecoder-storage configuration
- Load theme preference from user configuration
- Support 30+ built-in themes (Aura, Ayu, Catppuccin, Dracula, Gruvbox, Monokai, Nord, Solarized, Tokyo Night variants, etc.)
- Support dark/light mode switching
- Apply theme colors to all UI elements
- Support theme preview before applying
- Persist theme preference for next startup

3.2. WHEN user executes `/themes` command, THE system SHALL display list of available themes
- Display theme list using ratatui::widgets::List
- Show theme name and preview (color sample)
- Support keyboard navigation (arrow keys, Enter to select)
- Show currently active theme with highlight
- Selecting theme applies it immediately via ricecoder-themes
- Persist theme preference via ricecoder-storage
- Log theme change via ricecoder-logging

3.3. WHEN theme applied, THE system SHALL update all UI elements with theme colors
- Update banner colors
- Update layout borders and backgrounds
- Update text colors for readability
- Update status bar colors
- Update input area colors
- Update scroll indicator colors
- Update command palette colors
- Update all widget colors

3.4. WHEN user creates custom theme, THE system SHALL support custom theme configuration
- Support custom theme definition in ricecoder-storage configuration
- Define colors for all UI elements
- Support color inheritance from base themes
- Validate custom theme configuration
- Apply custom theme immediately
- Persist custom theme for future use

---

### REQ-4: Project Bootstrap and Initialization

**User Story**: As a user, I want RiceCoder to automatically detect and initialize my project, so that I can start using it immediately without manual setup.

**Priority**: 🟡 Medium | **Agent Type**: System Agent | **Phase**: 1

**Description**: The TUI shall support project bootstrap and initialization with automatic detection of project type and configuration.

**Related Crates**:
- ricecoder-project (project management)
- ricecoder-storage (configuration)
- ricecoder-lsp (LSP server initialization)
- ricecoder-files (file operations)
- ricecoder-logging (initialization logging)

**Acceptance Criteria**:

4.1. WHEN TUI starts in project directory, THE system SHALL detect project type
- Detect project type from package.json, Cargo.toml, pyproject.toml, go.mod, etc.
- Identify project language (TypeScript, Rust, Python, Go, etc.)
- Detect project framework (React, Next.js, Express, etc.)
- Load project-specific configuration from .ricecoder/config.jsonc
- Initialize project structure if not present

4.2. WHEN project detected, THE system SHALL initialize project structure
- Create .ricecoder/ directory if not present
- Create .ricecoder/config.jsonc with default configuration
- Create .ricecoder/sessions/ directory for session storage
- Create .ricecoder/cache/ directory for caching
- Load project configuration from ricecoder-storage

4.3. WHEN project initialized, THE system SHALL initialize LSP servers
- Auto-detect and spawn language servers for project languages
- Initialize LSP client via ricecoder-lsp
- Warm up LSP servers for faster response
- Log LSP initialization via ricecoder-logging

4.4. WHEN project initialized, THE system SHALL initialize file watchers
- Watch project filpport fuzzy search filtering (Ctrl+F)
- The list SHALL show currently active session with highlight
- Selecting a session SHALL load it via ricecoder-sessions
- The list SHALL support delete (d key) and rename (r key) operations

3.7. WHEN the user types `/themes`, THE system SHALL display a list of available themes

- The theme list SHALL be displayed using ratatui::widgets::List widget
- The list SHALL show theme name and preview (color sample)
- The list SHALL support keyboard navigation (arrow keys, Enter to select)
- The list SHALL show currently active theme with highlight
- Selecting a theme SHALL apply it immediately via ricecoder-themes
- The system SHALL persist theme preference via ricecoder-storage
- The system SHALL log theme change via ricecoder-logging

3.8. WHEN the user types `/compact` or `/summarize`, THE system SHALL compact the current session

- The system SHALL summarize session via ricecoder-sessions (if supported)
- The system SHALL display compaction progress using ratatui::widgets::Gauge
- The system SHALL log compaction event via ricecoder-logging
- The system SHALL offer to save compacted session

3.9. WHEN the user types `/export`, THE system SHALL export the current session to Markdown

- The system SHALL export session via ricecoder-sessions
- The system SHALL display export progress using ratatui::widgets::Gauge
- The system SHALL prompt for export location (via tui-popup)
- The system SHALL save exported file to specified location
- The system SHALL log export event via ricecoder-logging
- The system SHALL show success/error message via tui-popup

3.10. WHEN the user types `/undo`, THE system SHALL undo the last message

- The system SHALL undo via ricecoder-undo-redo
- The system SHALL update chat area to reflect undo
- The system SHALL log undo event via ricecoder-logging

3.11. WHEN the user types `/redo`, THE system SHALL redo the last undone message

- The system SHALL redo via ricecoder-undo-redo
- The system SHALL update chat area to reflect redo
- The system SHALL log redo event via ricecoder-logging

3.12. WHEN the user types `/details`, THE system SHALL toggle tool execution details display

- The system SHALL toggle details flag in ricecoder-storage
- The system SHALL update chat area to show/hide execution details
- The system SHALL log details toggle via ricecoder-logging
- The system SHALL show toggle confirmation in status bar

---

### Requirement 4: File References with `@`

**User Story**: As a user, I want to reference files in my prompts using `@`, so that I can easily include file content.

**Priority**: 🟡 Medium | **Addresses**: Task 0.4

**Description**: The TUI shall support file references using `@` prefix. When user types `@`, a file picker shall be displayed using tui-tree-widget. Selected files shall be included in the prompt context. File operations shall be managed by ricecoder-files crate.

**Crate Integration**:

- **ricecoder-files**: File navigation and selection
- **ricecoder-storage**: File reference configuration and limits
- **ricecoder-logging**: File reference logging

**Acceptance Criteria**:

4.1. WHEN the user types `@` in the input area, THE system SHALL show a file picker with fuzzy search

- The file picker SHALL be displayed using tui-tree-widget from Awesome Ratatui
- The picker SHALL show project file structure with expand/collapse
- The picker SHALL support keyboard navigation (arrow keys, Enter to select)
- The picker SHALL support fuzzy search filtering (Ctrl+F) as user types
- The picker SHALL show file sizes and modification dates
- The picker SHALL be dismissible with Escape key
- The system SHALL log file picker invocation via ricecoder-logging

4.2. WHEN the user types `@filename`, THE system SHALL search for files matching the pattern

- The system SHALL use ricecoder-files for file search
- The search SHALL support fuzzy matching (e.g., `@src/main` matches `src/main.rs`)
- The search SHALL support glob patterns (e.g., `@src/*.rs`)
- The search SHALL support relative paths (e.g., `@./file.txt`)
- The search SHALL support absolute paths (e.g., `@/home/user/file.txt`)
- The search results SHALL be displayed in real-time as user types
- The system SHALL log search queries via ricecoder-logging

4.3. WHEN a file is selected, THE system SHALL display the file path and size in the input area

- The file reference SHALL be displayed as `@path/to/file.ext` in the input area
- The file reference SHALL show file size in bytes (e.g., `@file.rs (2.5 KB)`)
- The file reference SHALL be highlighted with ricecoder-themes colors
- The file reference SHALL be clickable to open file details
- Multiple file references SHALL be supported in a single message
- The system SHALL log file selection via ricecoder-logging

4.4. WHEN the message is sent, THE system SHALL include the file content in the prompt context

- The system SHALL read file content via ricecoder-files
- The system SHALL include file content in the prompt with metadata (filename, size, language)
- The system SHALL format file content with syntax highlighting markers (e.g., ```rust)
- The system SHALL handle binary files gracefully (show warning, skip or convert)
- The system SHALL log file inclusion via ricecoder-logging

4.5. WHEN multiple files are referenced, THE system SHALL include all file contents

- The system SHALL support multiple `@` references in a single message
- The system SHALL include all referenced files in the prompt context
- The system SHALL maintain file order in the prompt
- The system SHALL show total size of all referenced files
- The system SHALL warn if total size exceeds configured limit (via ricecoder-storage)

4.6. WHEN a file is too large, THE system SHALL show a warning and allow the user to proceed or cancel

- The system SHALL check file size against configured limit (via ricecoder-storage)
- The system SHALL display warning using tui-popup widget
- The warning SHALL show file size and configured limit
- The warning SHALL offer options: Include, Skip, Cancel
- The system SHALL log file size warnings via ricecoder-logging
- The system SHALL support configurable size limits via ricecoder-storage

---

### Requirement 5: Bash Commands with `!`

**User Story**: As a user, I want to execute bash commands from the TUI, so that I can run shell commands without leaving the interface.

**Priority**: 🟡 Medium | **Addresses**: Task 0.5

**Description**: The TUI shall support bash command execution using `!` prefix. Commands shall be executed asynchronously with progress indication. Output shall be displayed in the chat area. Command execution shall be managed by ricecoder-execution crate.

**Crate Integration**:

- **ricecoder-execution**: Command execution and output capture
- **ricecoder-storage**: Command history and configuration
- **ricecoder-logging**: Command execution logging
- **ricecoder-observability**: Command performance metrics

**Acceptance Criteria**:

5.1. WHEN the user types `!` in the input area, THE system SHALL show a command hint

- The system SHALL display hint text (e.g., "Enter bash command...")
- The hint SHALL be displayed in a subtle color from ricecoder-themes
- The hint SHALL disappear when user starts typing
- The system SHALL show command history suggestions (via ricecoder-storage)
- The system SHALL support autocomplete for common commands (Ctrl+Space)

5.2. WHEN the user types `!command`, THE system SHALL execute the command in the shell

- The system SHALL execute command via ricecoder-execution
- The system SHALL use shell from ricecoder-storage configuration (bash, sh, zsh, etc.)
- The system SHALL set working directory from ricecoder-storage (project root by default)
- The system SHALL set environment variables from ricecoder-storage
- The system SHALL execute command asynchronously (non-blocking)
- The system SHALL log command execution via ricecoder-logging

5.3. WHEN the command completes, THE system SHALL display the output in the chat area

- The system SHALL display command output as a message in the chat area
- The output SHALL be formatted with syntax highlighting (if applicable)
- The output SHALL show command, exit code, execution time
- The output SHALL be scrollable if long (using tui-scrollview)
- The output SHALL be selectable and copyable
- The system SHALL log command output via ricecoder-logging

5.4. WHEN the command fails, THE system SHALL display the error message

- The system SHALL display error output (stderr) in the chat area
- The error message SHALL be highlighted in red (error color from ricecoder-themes)
- The error message SHALL show exit code and error details
- The system SHALL offer retry option (via tui-popup)
- The system SHALL log command failure via ricecoder-logging

5.5. WHEN the command is long-running, THE system SHALL show a progress indicator

- The system SHALL display progress using ratatui::widgets::Gauge widget
- The progress indicator SHALL show elapsed time
- The progress indicator SHALL show command name
- The progress indicator SHALL be cancellable (Ctrl+C)
- The system SHALL update progress in real-time
- The system SHALL log long-running commands via ricecoder-logging

5.6. WHEN the user presses Ctrl+C, THE system SHALL cancel the running command

- The system SHALL send SIGTERM to the running process
- The system SHALL wait for graceful shutdown (configurable timeout via ricecoder-storage)
- The system SHALL send SIGKILL if process doesn't terminate
- The system SHALL display cancellation message in chat area
- The system SHALL log command cancellation via ricecoder-logging

---

### Requirement 6: Message Formatting

**User Story**: As a user, I want messages to be well-formatted, so that I can easily read and understand them.

**Priority**: 🟡 Medium | **Addresses**: Task 0.6

**Description**: The TUI shall format messages with sender, timestamp, and content. Messages shall support markdown, code blocks with syntax highlighting, and inline images. Message formatting shall be managed by ricecoder-messages crate.

**Crate Integration**:

- **ricecoder-messages**: Message formatting and rendering
- **ricecoder-themes**: Color scheme for message formatting
- **ricecoder-logging**: Message formatting logging

**Acceptance Criteria**:

6.1. WHEN a message is displayed, THE system SHALL show:

- Sender (User, Assistant, System) with color coding from ricecoder-themes
- Timestamp in configurable format (via ricecoder-storage)
- Message content with proper formatting
- The message SHALL be displayed using ratatui::widgets::Paragraph widget
- The message SHALL support word wrapping for long content
- The message SHALL be selectable and copyable

6.2. WHEN the message contains code, THE system SHALL display it with syntax highlighting

- The system SHALL detect code blocks (```language ...```)
- The system SHALL use ratatui-code-editor widget for code display
- The system SHALL support 50+ programming languages via tree-sitter
- The system SHALL display line numbers for code blocks
- The system SHALL support code folding for long functions
- The system SHALL highlight matching brackets
- The system SHALL support copy/paste of code blocks
- The system SHALL display file type indicator (e.g., "Rust", "Python")

6.3. WHEN the message contains markdown, THE system SHALL render it properly

- The system SHALL parse markdown using markdown parser
- The system SHALL support bold, italic, strikethrough formatting
- The system SHALL support headers (# ## ### etc.)
- The system SHALL support lists (ordered and unordered)
- The system SHALL support links (clickable or highlighted)
- The system SHALL support blockquotes with indentation
- The system SHALL support inline code with monospace font
- The system SHALL support tables with proper alignment

6.4. WHEN the message contains images, THE system SHALL display them inline

- The system SHALL detect image references (![alt](path))
- The system SHALL use ratatui-image widget for image display
- The system SHALL support sixel format for high-quality display
- The system SHALL support Unicode block characters as fallback
- The system SHALL support ASCII art as minimal fallback
- The system SHALL scale images to fit terminal width
- The system SHALL preserve aspect ratio
- The system SHALL display image metadata (size, format, dimensions)

6.5. WHEN the message is long, THE system SHALL wrap it and maintain readability

- The system SHALL wrap text at terminal width
- The system SHALL preserve paragraph breaks
- The system SHALL maintain indentation for lists and blockquotes
- The system SHALL use ratatui::widgets::Paragraph with wrap enabled
- The system SHALL support scrolling for very long messages
- The system SHALL display message length indicator

---

### Requirement 7: Keyboard Shortcuts

**User Story**: As a user, I want to use keyboard shortcuts, so that I can work efficiently.

**Priority**: 🟡 Medium | **Addresses**: Task 0.7

**Description**: The TUI shall support keyboard shortcuts for quick access to features. Shortcuts shall be managed by ricecoder-keybinds crate. Shortcuts shall be customizable via configuration. All shortcuts shall be logged via ricecoder-logging.

**Crate Integration**:

- **ricecoder-keybinds**: Keyboard shortcut management and customization
- **ricecoder-storage**: Shortcut configuration and persistence
- **ricecoder-logging**: Shortcut usage logging

**Acceptance Criteria**:

7.1. WHEN the user presses Ctrl+X followed by a key, THE system SHALL execute the corresponding command:

- Ctrl+X H: Show help (via ricecoder-commands)
- Ctrl+X M: List models (via ricecoder-providers)
- Ctrl+X Q: Quit (graceful exit)
- Ctrl+X N: New session (via ricecoder-sessions)
- Ctrl+X L: List sessions (via ricecoder-sessions)
- Ctrl+X T: List themes (via ricecoder-themes)
- Ctrl+X C: Compact session (via ricecoder-sessions)
- Ctrl+X X: Export session (via ricecoder-sessions)
- Ctrl+X U: Undo (via ricecoder-undo-redo)
- Ctrl+X R: Redo (via ricecoder-undo-redo)
- Ctrl+X D: Toggle details (via ricecoder-storage)
- Ctrl+X E: Open external editor (via ricecoder-execution)
- All shortcuts SHALL be customizable via ricecoder-keybinds
- The system SHALL log shortcut usage via ricecoder-logging

7.2. WHEN the user presses Tab, THE system SHALL move focus to the next element

- The system SHALL cycle through focusable elements (input, sidebar, chat area)
- The system SHALL highlight focused element with ricecoder-themes colors
- The system SHALL support Tab navigation in lists and dialogs
- The system SHALL log focus changes via ricecoder-logging

7.3. WHEN the user presses Shift+Tab, THE system SHALL move focus to the previous element

- The system SHALL cycle backwards through focusable elements
- The system SHALL highlight focused element with ricecoder-themes colors
- The system SHALL support Shift+Tab navigation in lists and dialogs
- The system SHALL log focus changes via ricecoder-logging

7.4. WHEN the user presses Ctrl+C, THE system SHALL exit the TUI (or cancel current operation)

- If command is running, Ctrl+C SHALL cancel the command (via ricecoder-execution)
- If dialog is open, Ctrl+C SHALL close the dialog
- If no operation is running, Ctrl+C SHALL prompt for exit confirmation (via tui-popup)
- The system SHALL log Ctrl+C usage via ricecoder-logging

7.5. WHEN the user presses Ctrl+L, THE system SHALL clear the screen

- The system SHALL clear the chat area
- The system SHALL reset scroll position
- The system SHALL log screen clear via ricecoder-logging
- The system SHALL support Ctrl+L customization via ricecoder-keybinds

---

### Requirement 8: Session Management

**User Story**: As a user, I want to manage sessions, so that I can organize my conversations.

**Priority**: 🟢 Low | **Addresses**: Task 0.8

**Description**: The TUI shall support session management for organizing conversations. Sessions shall be managed by ricecoder-sessions crate. Session operations shall be displayed using Awesome Ratatui widgets. All session operations shall be logged via ricecoder-logging.

**Crate Integration**:

- **ricecoder-sessions**: Session creation, switching, deletion, renaming
- **ricecoder-storage**: Session persistence and configuration
- **ricecoder-logging**: Session operation logging

**Acceptance Criteria**:

8.1. WHEN the user creates a new session, THE system SHALL create a new conversation context

- The system SHALL create new session via ricecoder-sessions
- The system SHALL prompt for session name (via tui-popup)
- The system SHALL clear chat area and input area
- The system SHALL update status bar with new session name
- The system SHALL save session to ricecoder-storage
- The system SHALL log session creation via ricecoder-logging

8.2. WHEN the user switches sessions, THE system SHALL load the session history and context

- The system SHALL load session via ricecoder-sessions
- The system SHALL display session history in chat area
- The system SHALL restore scroll position from ricecoder-storage
- The system SHALL update status bar with session name
- The system SHALL restore input area state (if applicable)
- The system SHALL log session switch via ricecoder-logging

8.3. WHEN the user lists sessions, THE system SHALL display:

- Session name (from ricecoder-sessions)
- Creation date (from ricecoder-sessions)
- Last modified date (from ricecoder-sessions)
- Message count (from ricecoder-sessions)
- The session list SHALL be displayed using ratatui::widgets::List widget
- The list SHALL support keyboard navigation (arrow keys, Enter to select)
- The list SHALL support fuzzy search filtering (Ctrl+F)
- The list SHALL show currently active session with highlight
- The list SHALL support sorting (by name, date, message count)

8.4. WHEN the user deletes a session, THE system SHALL remove it from the session list

- The system SHALL prompt for confirmation (via tui-popup)
- The system SHALL delete session via ricecoder-sessions
- The system SHALL remove session from ricecoder-storage
- The system SHALL switch to another session if deleted session is active
- The system SHALL log session deletion via ricecoder-logging

8.5. WHEN the user renames a session, THE system SHALL update the session name

- The system SHALL prompt for new name (via tui-popup)
- The system SHALL rename session via ricecoder-sessions
- The system SHALL update ricecoder-storage
- The system SHALL update status bar with new name
- The system SHALL log session rename via ricecoder-logging

---

### Requirement 9: Theme Support with RiceCoder Branding

**User Story**: As a user, I want to customize the TUI appearance with RiceCoder-branded themes, so that I can use a theme that reflects RiceCoder's identity.

**Priority**: 🟡 Medium | **Addresses**: Task 0.9

**Description**: The TUI shall support theme customization with RiceCoder-branded themes as default. Themes shall be managed by ricecoder-themes crate. Theme switching shall be immediate without restart. All themes shall be displayed using Awesome Ratatui widgets.

**Crate Integration**:

- **ricecoder-themes**: Theme management and customization
- **ricecoder-storage**: Theme persistence and configuration
- **ricecoder-logging**: Theme change logging

**Acceptance Criteria**:

9.1. WHEN the TUI starts, THE system SHALL use the "ricecoder" theme as the default (derived from banner colors)

- The system SHALL load default theme from ricecoder-themes
- The system SHALL apply theme to all UI elements
- The system SHALL log theme initialization via ricecoder-logging

9.2. WHEN the user lists themes, THE system SHALL display available themes including:

- ricecoder (default, green-based from banner)
- ricecoder-dark (dark variant with green accents)
- ricecoder-light (light variant with green accents)
- dark (blue-based)
- light (blue-based)
- monokai (cyan/magenta)
- dracula (cyan/purple)
- nord (frost/aurora)
- high-contrast (accessibility)
- The theme list SHALL be displayed using ratatui::widgets::List widget
- The list SHALL show theme name and color preview (color sample)
- The list SHALL support keyboard navigation (arrow keys, Enter to select)
- The list SHALL show currently active theme with highlight
- The list SHALL support fuzzy search filtering (Ctrl+F)

9.3. WHEN the user switches themes, THE system SHALL apply the theme immediately without restart

- The system SHALL apply theme via ricecoder-themes
- The system SHALL update all UI elements with new colors
- The system SHALL update banner colors
- The system SHALL update status bar colors
- The system SHALL update input area colors
- The system SHALL update chat area colors
- The system SHALL update sidebar colors
- The system SHALL log theme switch via ricecoder-logging

9.4. WHEN the user sets a default theme, THE system SHALL persist it and use it on next startup

- The system SHALL save theme preference via ricecoder-storage
- The system SHALL load saved theme on next startup
- The system SHALL support theme reset to factory default

9.5. WHEN the theme is applied, THE system SHALL update all UI elements with the new colors

- The system SHALL update all ratatui widgets with theme colors
- The system SHALL update all text colors (foreground, background)
- The system SHALL update all border colors
- The system SHALL update all highlight colors
- The system SHALL update all error/warning/success colors
- The system SHALL apply theme consistently across all areas

9.6. WHEN the ricecoder theme is active, THE system SHALL use:

- Primary: #00a020 (bright green from banner)
- Secondary: #009e20 (darker green from banner)
- Accent: #00d633 (lighter green for highlights)
- Background: #0f172a (dark blue-gray)
- Foreground: #f1f5f9 (light gray)
- Error: #ef4444 (red)
- Warning: #f59e0b (amber)
- Success: #22c55e (green)
- The system SHALL verify color contrast ratios for accessibility (WCAG AA minimum)
- The system SHALL support custom color overrides via ricecoder-storage

---

### Requirement 10: Error Handling and Recovery

**User Story**: As a user, I want the TUI to handle errors gracefully, so that I can recover from issues.

**Priority**: 🟢 Low | **Addresses**: Task 0.10

**Description**: The TUI shall handle errors gracefully with clear error messages and recovery options. Errors shall be displayed using tui-popup widget. Error handling shall be managed by ricecoder-errors crate. All errors shall be logged via ricecoder-logging.

**Crate Integration**:

- **ricecoder-errors**: Error types and handling
- **ricecoder-logging**: Error logging and diagnostics
- **ricecoder-observability**: Error metrics and tracking

**Acceptance Criteria**:

10.1. WHEN an error occurs, THE system SHALL display an error message in the status bar

- The system SHALL display error message using tui-popup widget
- The error message SHALL show error type and description
- The error message SHALL be highlighted in red (error color from ricecoder-themes)
- The error message SHALL be dismissible with Escape or OK button
- The system SHALL log error via ricecoder-logging with full context

10.2. WHEN the error is critical, THE system SHALL offer recovery options

- The system SHALL display recovery options using tui-popup widget
- Recovery options SHALL include: Retry, Skip, Cancel, Exit
- The system SHALL execute selected recovery option
- The system SHALL log recovery action via ricecoder-logging

10.3. WHEN the connection is lost, THE system SHALL show a disconnected status

- The system SHALL detect connection loss via ricecoder-providers
- The system SHALL update status bar to show "○ Disconnected" (gray circle)
- The system SHALL disable send button in input area
- The system SHALL display connection error message
- The system SHALL log connection loss via ricecoder-logging

10.4. WHEN the connection is restored, THE system SHALL resume normal operation

- The system SHALL detect connection restoration via ricecoder-providers
- The system SHALL update status bar to show "● Connected" (green dot)
- The system SHALL enable send button in input area
- The system SHALL display connection restored message
- The system SHALL log connection restoration via ricecoder-logging

---

### Requirement 11: Awesome Ratatui Widget Integration for Professional UI

**User Story**: As a user, I want a rich, interactive TUI with modern widgets from the Awesome Ratatui ecosystem, so that I can have a professional, responsive, and feature-rich user experience.

**Priority**: 🟡 Medium | **Addresses**: Task 0.1

**Description**: The TUI shall integrate best-in-class widgets from the Awesome Ratatui ecosystem to provide a professional user interface with rich interactions, proper state management, and responsive behavior. Each widget shall be carefully selected and configured to provide optimal user experience for its specific use case. All widgets shall be styled with ricecoder-themes colors and support keyboard navigation.

**Technology Stack** (from Awesome Ratatui ecosystem):

- **ratatui** (v0.26+): Core TUI framework providing Layout, Constraint, Frame, and rendering engine
- **ratatui-textarea** (v0.4+): Advanced text input widget with vim keybindings, multi-line support, and undo/redo
- **tui-scrollview** (v0.1+): Scrollable container widget for displaying large content areas
- **tui-tree-widget** (v0.18+): Tree navigation widget for hierarchical file/project structure display
- **ratatui-code-editor** (latest): Code display widget with syntax highlighting via tree-sitter
- **ratatui-image** (v0.5+): Image display widget with sixel, Unicode block, and ASCII support
- **tui-popup** (latest): Dialog and popup widget for confirmations, notifications, and user input
- **tui-logger** (v0.7+): Logging display widget for debug/info logging with filtering and search
- **ratatui::widgets::List**: List widget for displaying sessions, models, themes
- **ratatui::widgets::Gauge**: Progress indicator for long-running operations
- **ratatui::widgets::Block**: Borders and styling for all areas
- **ratatui::widgets::Paragraph**: Text display with wrapping and alignment
- **ratatui::widgets::Tabs**: Tab navigation for multiple views (if needed)

**Detailed Acceptance Criteria**:

11.1. WHEN the TUI starts, THE system SHALL use ratatui as the core TUI framework with full Layout and Constraint system

- Ratatui version SHALL be 0.26 or later for latest features and bug fixes
- The system SHALL use ratatui::Frame for all rendering operations
- The system SHALL use ratatui::Layout with Constraint system for responsive sizing
- The system SHALL use ratatui::backend::CrosstermBackend for terminal interaction
- The system SHALL properly initialize and restore terminal state using ratatui utilities
- All widgets SHALL be rendered within ratatui Frame context
- The system SHALL support terminal capability detection (sixel, mouse, unicode, etc.)
- The system SHALL log ratatui initialization via ricecoder-logging
- The system SHALL measure rendering performance via ricecoder-observability

11.2. WHEN the user types a message, THE system SHALL use ratatui-textarea widget for text input with vim keybindings

- The textarea widget SHALL support multi-line input with automatic word wrapping
- The textarea widget SHALL support vim keybindings (hjkl navigation, dd delete line, etc.) via ricecoder-keybinds
- The textarea widget SHALL support undo/redo functionality (Ctrl+Z / Ctrl+Y) via ricecoder-undo-redo
- The textarea widget SHALL display line numbers on the left side
- The textarea widget SHALL show cursor position (line:column) in real-time
- The textarea widget SHALL support copy/paste operations via system clipboard
- The textarea widget SHALL highlight matching brackets/parentheses
- The textarea widget SHALL support search and replace (Ctrl+F / Ctrl+H)
- The textarea widget SHALL be styled with RiceCoder colors (green borders, white text) from ricecoder-themes
- The textarea widget SHALL support syntax highlighting for code input (optional)
- The textarea widget SHALL log input events via ricecoder-logging

11.3. WHEN displaying chat history, THE system SHALL use tui-scrollview widget for scrollable message display

- The scrollview widget SHALL display messages in chronological order (oldest to newest)
- The scrollview widget SHALL support smooth scrolling with arrow keys and Page Up/Down
- The scrollview widget SHALL support mouse wheel scrolling if terminal supports mouse events
- The scrollview widget SHALL display a scrollbar on the right edge showing current position
- The scrollview widget SHALL automatically scroll to bottom when new messages arrive
- The scrollview widget SHALL preserve scroll position when terminal is resized
- The scrollview widget SHALL support keyboard shortcuts for jumping to top/bottom (Home/End) via ricecoder-keybinds
- The scrollview widget SHALL display message count and current position (e.g., "Message 42/100")
- The scrollview widget SHALL support message selection and copying
- The scrollview widget SHALL log scroll events via ricecoder-logging

11.4. WHEN showing project structure, THE system SHALL use tui-tree-widget for file/project navigation

- The tree widget SHALL display hierarchical file/folder structure from ricecoder-files
- The tree widget SHALL support expand/collapse of folders (arrow keys or Enter)
- The tree widget SHALL support keyboard navigation (hjkl or arrow keys) via ricecoder-keybinds
- The tree widget SHALL display file icons or type indicators (📁 for folders, 📄 for files)
- The tree widget SHALL support filtering/searching files (Ctrl+F) via ricecoder-keybinds
- The tree widget SHALL highlight the currently selected file/folder
- The tree widget SHALL support opening files (Enter key) via ricecoder-files
- The tree widget SHALL display file sizes and modification dates in tooltip on hover
- The tree widget SHALL be styled with RiceCoder colors (green highlights) from ricecoder-themes
- The tree widget SHALL support drag-and-drop file selection (if terminal supports mouse)
- The tree widget SHALL log file navigation via ricecoder-logging

11.5. WHEN displaying code blocks, THE system SHALL use ratatui-code-editor widget with syntax highlighting

- The code editor widget SHALL support syntax highlighting for 50+ programming languages
- The code editor widget SHALL use tree-sitter for accurate syntax highlighting
- The code editor widget SHALL display line numbers on the left side
- The code editor widget SHALL support code folding for long functions/classes
- The code editor widget SHALL display matching bracket highlighting
- The code editor widget SHALL support copy/paste of code blocks
- The code editor widget SHALL display file type indicator (e.g., "Rust", "Python")
- The code editor widget SHALL be read-only for display purposes (no editing)
- The code editor widget SHALL support scrolling within code blocks
- The code editor widget SHALL be styled with ricecoder-themes colors
- The code editor widget SHALL support theme-aware syntax highlighting
- The code editor widget SHALL log code block display via ricecoder-logging

11.6. WHEN displaying images, THE system SHALL use ratatui-image widget with sixel support

- The image widget SHALL support sixel format for high-quality image display (xterm, iTerm2, WezTerm, Kitty)
- The image widget SHALL support Unicode block characters as fallback (▀ ▄ █ ▌ ▐)
- The image widget SHALL support ASCII art as minimal fallback
- The image widget SHALL automatically detect terminal capabilities and choose best format
- The image widget SHALL scale images to fit available terminal width
- The image widget SHALL preserve aspect ratio when scaling
- The image widget SHALL support common image formats (PNG, JPEG, GIF, WebP)
- The image widget SHALL display image metadata (size, format, dimensions)
- The image widget SHALL support inline display within chat messages
- The image widget SHALL support image caching for performance
- The image widget SHALL log image display via ricecoder-logging

11.7. WHEN showing dialogs, THE system SHALL use tui-popup widget for confirmations and notifications

- The popup widget SHALL display modal dialogs that block interaction with main UI
- The popup widget SHALL support confirmation dialogs with Yes/No buttons
- The popup widget SHALL support input dialogs for user text entry
- The popup widget SHALL support notification dialogs with OK button
- The popup widget SHALL support error dialogs with red styling from ricecoder-themes
- The popup widget SHALL support warning dialogs with yellow styling from ricecoder-themes
- The popup widget SHALL support success dialogs with green styling from ricecoder-themes
- The popup widget SHALL support keyboard navigation (Tab to move between buttons, Enter to select) via ricecoder-keybinds
- The popup widget SHALL support Escape key to cancel dialogs
- The popup widget SHALL be centered on screen with proper sizing
- The popup widget SHALL support scrolling for long content
- The popup widget SHALL log dialog interactions via ricecoder-logging

11.8. WHEN displaying logs, THE system SHALL use tui-logger widget for debug/info logging display

- The logger widget SHALL display application logs with timestamps
- The logger widget SHALL support filtering by log level (DEBUG, INFO, WARN, ERROR)
- The logger widget SHALL support searching logs by keyword (Ctrl+F)
- The logger widget SHALL display log level with color coding (green for INFO, yellow for WARN, red for ERROR) from ricecoder-themes
- The logger widget SHALL support scrolling through log history
- The logger widget SHALL display log count and current position
- The logger widget SHALL support clearing logs (Ctrl+L) via ricecoder-keybinds
- The logger widget SHALL support exporting logs to file
- The logger widget SHALL be collapsible to save screen space
- The logger widget SHALL support toggling visibility (optional feature)
- The logger widget SHALL integrate with ricecoder-logging for log source

11.9. WHEN the user interacts with widgets, THE system SHALL respond within 100 milliseconds using ratatui event handling

- Keyboard input SHALL be processed within 50ms of key press (measured via ricecoder-observability)
- Mouse input SHALL be processed within 50ms of mouse event (measured via ricecoder-observability)
- Widget state updates SHALL be reflected in UI within 100ms (measured via ricecoder-observability)
- Rendering SHALL complete within 50ms for typical terminal sizes (measured via ricecoder-observability)
- The event loop SHALL poll for events every 10ms using crossterm
- The event loop SHALL not block on any single operation
- The system SHALL maintain 60+ FPS for smooth animations and transitions
- The system SHALL log performance metrics via ricecoder-observability
- The system SHALL support performance profiling via ricecoder-observability

11.10. WHEN the terminal is resized, THE system SHALL re-layout all widgets to fit new dimensions using ratatui Layout constraints

- Resize events SHALL be captured via crossterm event loop
- Layout recalculation SHALL complete within 50ms (measured via ricecoder-observability)
- All widgets SHALL be re-rendered to fit new constraints
- Widget state SHALL be preserved during resize
- Scroll positions SHALL be maintained during resize
- The system SHALL handle minimum terminal size (80x24) gracefully
- The system SHALL display warning if terminal is too small using tui-popup
- The system SHALL support maximum terminal size (4K and beyond)
- The system SHALL log resize events via ricecoder-logging
- The system SHALL support layout state persistence via ricecoder-storage

---

## RiceCoder Crate Integration Requirements

The TUI shall integrate with the following ricecoder crates to provide comprehensive functionality:

### Core Infrastructure Crates

- **ricecoder-storage**: Configuration, session persistence, theme preferences
- **ricecoder-sessions**: Session management, conversation history, session switching
- **ricecoder-providers**: Model selection, provider management, API key handling
- **ricecoder-modes**: Mode management (Chat, Command, Diff, Help), mode switching
- **ricecoder-cli**: CLI integration, command routing, argument parsing

### Feature Crates

- **ricecoder-images**: Image display in chat area, drag-and-drop support
- **ricecoder-files**: File navigation, file picker for @filename references
- **ricecoder-keybinds**: Keyboard shortcut management, vim keybindings
- **ricecoder-undo-redo**: Undo/redo functionality for text input
- **ricecoder-execution**: Bash command execution (!command support)
- **ricecoder-completion**: Code completion suggestions in input area
- **ricecoder-refactoring**: Refactoring operations in diff view
- **ricecoder-generation**: Code generation commands and display
- **ricecoder-lsp**: Language server integration, diagnostics display
- **ricecoder-workflows**: Workflow execution and status display
- **ricecoder-specs**: Specification viewing and navigation
- **ricecoder-agents**: Agent management and selection
- **ricecoder-learning**: Learning system integration
- **ricecoder-github**: GitHub integration and issue tracking
- **ricecoder-teams**: Team collaboration features

### Integration Requirements

- The TUI SHALL use ricecoder crates as the primary source of functionality
- The TUI SHALL NOT duplicate functionality already provided by ricecoder crates
- The TUI SHALL enhance ricecoder crates with UI layers where needed
- The TUI SHALL respect crate APIs and error handling conventions
- The TUI SHALL integrate crate configuration with TUI configuration

## Implementation Constraints

### Technology Stack

- **TUI Framework**: ratatui (already in use)
- **SVG Rendering**: usvg + resvg for banner rendering
- **Image Support**: ratatui-image for sixel/Unicode block conversion
- **Widgets**: Use Awesome Ratatui ecosystem widgets
- **Async Runtime**: tokio (already in use)
- **Crate Integration**: Leverage 33 ricecoder crates for domain-specific functionality

### Design Principles

1. **Inspired by OpenCode.ai**: Adopt proven UX patterns from OpenCode.ai
2. **RiceCoder Branding**: Use RiceCoder colors, fonts, and branding
3. **Accessibility First**: Maintain and enhance accessibility features
4. **Performance**: Keep rendering fast and responsive
5. **Simplicity**: Keep the interface clean and intuitive

---

## Success Criteria

All requirements are considered met when:

1. ✅ Banner renders correctly on TUI startup
2. ✅ Layout is well-organized and responsive
3. ✅ Slash commands work as specified
4. ✅ File references with `@` work correctly
5. ✅ Bash commands with `!` work correctly
6. ✅ Messages are well-formatted
7. ✅ Keyboard shortcuts work as specified
8. ✅ Session management works
9. ✅ Theme support works
10. ✅ Error handling is robust
11. ✅ All tests pass
12. ✅ Zero compiler warnings

---

## Related Documentation

- **OpenCode.ai TUI Documentation**: <https://opencode.ai/docs/tui/>
- **RiceCoder Published Issues Spec**: `.kiro/specs/ricecoder-published-issues/`
- **RiceCoder TUI Crate**: `projects/ricecoder/crates/ricecoder-tui/`
- **Ratatui Documentation**: <https://ratatui.rs/>
- **Awesome Ratatui**: <https://github.com/ratatui-org/awesome-ratatui>

---

### Requirement 12: Multi-Agent System with Role-Based Access Control

**User Story**: As a user, I want to switch between different agents with different capabilities, so that I can choose the right tool for the task (exploration vs. development).

**Priority**: 🟡 Medium | **Addresses**: Task 0.12

**Description**: The TUI shall support multiple agents with different roles and permissions. Users shall be able to switch between agents using keyboard shortcuts. Each agent shall have specific capabilities and permission levels. Agent management shall be integrated with ricecoder-agents crate.

**Crate Integration**:

- **ricecoder-agents**: Agent management and selection
- **ricecoder-permissions**: Permission-based access control
- **ricecoder-storage**: Agent preferences and configuration
- **ricecoder-logging**: Agent switching and usage logging

**Acceptance Criteria**:

12.1. WHEN the TUI starts, THE system SHALL display the current agent in the status bar

- The agent name SHALL be displayed in the status bar (e.g., "Agent: build")
- The agent icon/indicator SHALL show the agent type (build, plan, general)
- The agent SHALL be color-coded by type (green for build, blue for plan, yellow for general)
- The system SHALL load the default agent from ricecoder-storage
- The system SHALL log agent initialization via ricecoder-logging

12.2. WHEN the user presses Tab, THE system SHALL switch to the next available agent

- The system SHALL cycle through available agents (build → plan → general → build)
- The system SHALL update the status bar with the new agent name
- The system SHALL update the agent icon/indicator
- The system SHALL log agent switch via ricecoder-logging
- The system SHALL persist agent preference via ricecoder-storage

12.3. WHEN the user switches to the "build" agent, THE system SHALL enable full access

- The build agent SHALL have permission to edit files
- The build agent SHALL have permission to run bash commands
- The build agent SHALL have access to all tools
- The build agent SHALL be the default agent
- The system SHALL display "build" agent indicator in status bar

12.4. WHEN the user switches to the "plan" agent, THE system SHALL enable read-only mode

- The plan agent SHALL NOT have permission to edit files
- The plan agent SHALL ask permission before running bash commands
- The plan agent SHALL have access to read-only tools (grep, read, ls, etc.)
- The plan agent SHALL be ideal for code exploration and analysis
- The system SHALL display "plan" agent indicator in status bar

12.5. WHEN the user switches to the "general" agent, THE system SHALL enable complex task handling

- The general agent SHALL be used for complex searches and multi-step tasks
- The general agent SHALL be invoked using `@general` in messages
- The general agent SHALL have full access like the build agent
- The general agent SHALL be optimized for complex reasoning
- The system SHALL display "general" agent indicator in status bar

12.6. WHEN an agent lacks permission for an operation, THE system SHALL show a permission dialog

- The system SHALL display permission request using tui-popup widget
- The permission dialog SHALL show the operation being requested
- The permission dialog SHALL show the agent name and type
- The permission dialog SHALL offer options: Allow, Deny, Allow Always
- The system SHALL log permission requests via ricecoder-logging

---

### Requirement 13: Session Compaction and Token Optimization (mgrep)

**User Story**: As a user, I want the system to automatically optimize long conversations, so that I can maintain context without hitting token limits.

**Priority**: 🟡 Medium | **Addresses**: Task 0.13

**Description**: The TUI shall support session compaction and token optimization to handle long conversations efficiently. The system shall automatically detect token overflow, prune old tool calls, and summarize sessions. This feature is essential for maintaining quality in long-running sessions without losing important context. Session compaction shall be managed by ricecoder-sessions crate.

**Crate Integration**:

- **ricecoder-sessions**: Session compaction and pruning
- **ricecoder-providers**: Model token limits and context windows
- **ricecoder-storage**: Compaction configuration and thresholds
- **ricecoder-logging**: Compaction events and metrics
- **ricecoder-observability**: Token counting and performance metrics

**Acceptance Criteria**:

13.1. WHEN a session accumulates tokens, THE system SHALL track token usage in real-time

- The system SHALL count input tokens from all messages
- The system SHALL count output tokens from all responses
- The system SHALL count cached tokens from tool outputs
- The system SHALL display token usage in status bar (e.g., "Tokens: 45,000 / 100,000")
- The system SHALL log token metrics via ricecoder-observability
- The system SHALL support configurable token tracking via ricecoder-storage

13.2. WHEN token usage approaches the model's context limit, THE system SHALL detect overflow

- The system SHALL calculate usable context (context_limit - output_reserve)
- The system SHALL detect overflow when tokens > usable_context
- The system SHALL trigger compaction when overflow is detected
- The system SHALL display warning in status bar (e.g., "⚠ Token limit approaching")
- The system SHALL log overflow detection via ricecoder-logging
- The system SHALL support configurable overflow thresholds via ricecoder-storage

13.3. WHEN overflow is detected, THE system SHALL automatically prune old tool calls

- The system SHALL identify old tool calls that are no longer relevant
- The system SHALL preserve recent tool calls (last 2 turns minimum)
- The system SHALL remove output from pruned tool calls
- The system SHALL mark pruned items with timestamp for tracking
- The system SHALL log pruning events via ricecoder-logging
- The system SHALL support configurable pruning thresholds via ricecoder-storage

13.4. WHEN pruning is insufficient, THE system SHALL summarize the session

- The system SHALL generate a summary of the session so far
- The system SHALL replace old messages with the summary
- The system SHALL preserve the summary in the message history
- The system SHALL display compaction progress using ratatui::widgets::Gauge
- The system SHALL log summarization via ricecoder-logging
- The system SHALL support manual summarization via `/compact` command (Requirement 3.8)

13.5. WHEN the session is compacted, THE system SHALL maintain context quality

- The system SHALL preserve important context from pruned messages
- The system SHALL maintain file paths and line numbers
- The system SHALL preserve tool execution results
- The system SHALL maintain conversation flow
- The system SHALL log compaction results via ricecoder-logging
- The system SHALL support compaction verification via ricecoder-observability

13.6. WHEN compaction is complete, THE system SHALL display compaction summary

- The system SHALL show tokens removed
- The system SHALL show tokens saved
- The system SHALL show new token count
- The system SHALL show compaction timestamp
- The system SHALL offer to save compacted session
- The system SHALL log compaction summary via ricecoder-logging

---

### Requirement 14: Advanced Search Tools (Codesearch and Websearch)

**User Story**: As a user, I want to search for code examples and web documentation, so that I can find relevant context without leaving the TUI.

**Priority**: 🟡 Medium | **Addresses**: Task 0.14

**Description**: The TUI shall support advanced search tools for finding code examples and web documentation. Codesearch provides semantic code search via Exa API. Websearch provides web search capabilities. Both tools shall be integrated into the TUI with results displayed in the chat area.

**Crate Integration**:

- **ricecoder-search**: Search tool integration
- **ricecoder-providers**: API key management for search services
- **ricecoder-storage**: Search configuration and history
- **ricecoder-logging**: Search query logging

**Acceptance Criteria**:

14.1. WHEN the user types `/codesearch`, THE system SHALL display a code search dialog

- The system SHALL display search input using tui-popup widget
- The system SHALL support semantic code search queries
- The system SHALL support filtering by language (e.g., "React useState hook examples")
- The system SHALL support configurable token limits (1000-50000 tokens)
- The system SHALL display search progress using ratatui::widgets::Gauge
- The system SHALL log search queries via ricecoder-logging

14.2. WHEN a codesearch query is executed, THE system SHALL retrieve relevant code examples

- The system SHALL use Exa API for semantic code search
- The system SHALL return code snippets with context
- The system SHALL display results in the chat area with syntax highlighting
- The system SHALL show source information (library, documentation, etc.)
- The system SHALL support copying code snippets
- The system SHALL log search results via ricecoder-logging

14.3. WHEN the user types `/websearch`, THE system SHALL display a web search dialog

- The system SHALL display search input using tui-popup widget
- The system SHALL support web search queries
- The system SHALL display search progress using ratatui::widgets::Gauge
- The system SHALL log search queries via ricecoder-logging

14.4. WHEN a websearch query is executed, THE system SHALL retrieve relevant web results

- The system SHALL use Exa API for web search
- The system SHALL return web pages with summaries
- The system SHALL display results in the chat area
- The system SHALL show source URLs and titles
- The system SHALL support opening URLs in browser
- The system SHALL log search results via ricecoder-logging

14.5. WHEN LSP is available, THE system SHALL display LSP diagnostics and hover information

- The system SHALL query LSP for diagnostics on current file
- The system SHALL display diagnostics in the chat area
- The system SHALL show error/warning/info messages with line numbers
- The system SHALL support LSP hover information on code blocks
- The system SHALL display hover information in tooltips
- The system SHALL log LSP queries via ricecoder-logging

---

### Requirement 15: Batch Operations and Parallel Tool Execution

**User Story**: As a user, I want to perform batch operations and execute multiple tools in parallel, so that I can work more efficiently.

**Priority**: 🟡 Medium | **Addresses**: Task 0.15

**Description**: The TUI shall support batch operations for editing multiple files and executing multiple tools in parallel. Multiedit allows editing multiple locations in a file. Parallel tool execution improves efficiency by running independent tools concurrently.

**Crate Integration**:

- **ricecoder-execution**: Tool execution and parallelization
- **ricecoder-files**: File batch operations
- **ricecoder-logging**: Batch operation logging
- **ricecoder-observability**: Parallel execution metrics

**Acceptance Criteria**:

15.1. WHEN the user performs a multiedit operation, THE system SHALL edit multiple locations in a file

- The system SHALL accept multiple edit operations (oldString → newString pairs)
- The system SHALL execute edits sequentially on the same file
- The system SHALL display progress for each edit
- The system SHALL show total edits completed
- The system SHALL log multiedit operations via ricecoder-logging
- The system SHALL support undo for multiedit operations

15.2. WHEN multiple tools are executed, THE system SHALL run them in parallel

- The system SHALL identify independent tools that can run concurrently
- The system SHALL execute independent tools in parallel
- The system SHALL maintain execution order for dependent tools
- The system SHALL display progress for each tool
- The system SHALL aggregate results from parallel tools
- The system SHALL log parallel execution via ricecoder-logging

15.3. WHEN batch operations complete, THE system SHALL display summary

- The system SHALL show total operations completed
- The system SHALL show execution time
- The system SHALL show any errors or warnings
- The system SHALL offer to review changes
- The system SHALL log batch operation summary via ricecoder-logging

---

### Requirement 16: Change History and Revert/Unrevert

**User Story**: As a user, I want to undo changes and restore previous session states, so that I can recover from mistakes.

**Priority**: 🟡 Medium | **Addresses**: Task 0.16

**Description**: The TUI shall support change history with undo/redo functionality for file changes and session state restoration. Users shall be able to revert to previous states and unrevert if needed.

**Crate Integration**:

- **ricecoder-undo-redo**: Undo/redo functionality
- **ricecoder-sessions**: Session state management
- **ricecoder-files**: File change tracking
- **ricecoder-logging**: Change history logging

**Acceptance Criteria**:

16.1. WHEN the user makes changes, THE system SHALL track change history

- The system SHALL record all file edits
- The system SHALL record all session state changes
- The system SHALL maintain change timestamps
- The system SHALL support configurable history size via ricecoder-storage
- The system SHALL log changes via ricecoder-logging

16.2. WHEN the user presses Ctrl+Z, THE system SHALL undo the last change

- The system SHALL undo the last file edit
- The system SHALL restore previous file content
- The system SHALL update the display
- The system SHALL log undo operation via ricecoder-logging
- The system SHALL support multiple undo levels

16.3. WHEN the user presses Ctrl+Y, THE system SHALL redo the last undone change

- The system SHALL redo the last undone change
- The system SHALL restore the change
- The system SHALL update the display
- The system SHALL log redo operation via ricecoder-logging
- The system SHALL support multiple redo levels

16.4. WHEN the user types `/revert`, THE system SHALL revert to a previous session state

- The system SHALL display a list of previous states
- The system SHALL show timestamps and descriptions
- The system SHALL support selecting a state to revert to
- The system SHALL restore the selected state
- The system SHALL log revert operation via ricecoder-logging

16.5. WHEN the user types `/unrevert`, THE system SHALL restore the reverted state

- The system SHALL undo the revert operation
- The system SHALL restore the current state
- The system SHALL update the display
- The system SHALL log unrevert operation via ricecoder-logging

---

## Document Status

**Date Created**: December 10, 2025
**Last Updated**: December 10, 2025
**Status**: ✅ Requirements Complete - Ready for Design Review
**Total Requirements**: 16 major requirements with 100+ acceptance criteria
**Estimated Scope**: Very Large (6-8 month implementation)
**Feature Coverage**: 100% of OpenCode features + RiceCoder-specific enhancements

---

*This requirements document is comprehensive and covers all OpenCode features plus RiceCoder-specific enhancements. All requirements follow EARS patterns and INCOSE quality rules. Each requirement includes user stories, detailed acceptance criteria, and technology stack specifications.*

**See Also**: [OPENCODE_FEATURE_ANALYSIS.md](./OPENCODE_FEATURE_ANALYSIS.md) - Detailed analysis of OpenCode features and RiceCoder coverage


---

## Requirement 12: Message Data Model & Storage

**User Story**: As a developer, I want a robust message data model that supports all message types, so that I can reliably store and retrieve conversation history.

**Priority**: 🟡 Medium | **Crate**: ricecoder-session

**Acceptance Criteria**:

1. WHEN a message is created, THE system SHALL validate all message parts against the schema
2. WHEN a message contains tool invocations, THE system SHALL track tool call state (pending, running, completed, error)
3. WHEN a message is stored, THE system SHALL include metadata (timing, cost, tokens, errors)
4. WHEN a message is retrieved, THE system SHALL deserialize all parts correctly
5. WHEN a message contains reasoning, THE system SHALL preserve reasoning text and provider metadata
6. WHEN a message contains files, THE system SHALL support images, PDFs, and other media types
7. WHEN a message contains errors, THE system SHALL classify errors (OutputLength, Auth, Unknown)
8. WHEN a message is processed, THE system SHALL track token usage (input, output, reasoning, cache)

---

## Requirement 13: Message Processing Pipeline

**User Story**: As a user, I want real-time streaming responses with proper error handling, so that I can see AI responses as they're generated.

**Priority**: 🟡 Medium | **Crate**: ricecoder-session

**Acceptance Criteria**:

1. WHEN a stream starts, THE system SHALL set status to "busy"
2. WHEN reasoning is streamed, THE system SHALL create reasoning parts with timing
3. WHEN tool calls are made, THE system SHALL track tool state transitions (pending → running → completed/error)
4. WHEN tool calls repeat identically, THE system SHALL detect doom loops (threshold: 3 consecutive identical calls)
5. WHEN a doom loop is detected, THE system SHALL request permission or deny based on agent configuration
6. WHEN text is streamed, THE system SHALL create text parts with delta updates
7. WHEN an error occurs, THE system SHALL determine if it's retryable and apply exponential backoff
8. WHEN a step completes, THE system SHALL track snapshots and generate patches for file changes
9. WHEN processing is aborted, THE system SHALL mark incomplete tool calls as "error"
10. WHEN processing completes, THE system SHALL trigger session summarization

---

## Requirement 14: Bash Command Execution

**User Story**: As a user, I want to execute bash commands safely with permission checking, so that I can run shell operations without security risks.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tools

**Acceptance Criteria**:

1. WHEN a bash command is provided, THE system SHALL parse it using tree-sitter bash grammar
2. WHEN a command is parsed, THE system SHALL extract all command nodes and check permissions
3. WHEN a command references external directories, THE system SHALL request permission or deny based on agent configuration
4. WHEN a command is a file operation (cd, rm, cp, mv, mkdir, touch, chmod, chown), THE system SHALL resolve paths and check external directory access
5. WHEN a command is not a file operation, THE system SHALL check against wildcard permission patterns
6. WHEN permission is "ask", THE system SHALL request user confirmation before execution
7. WHEN permission is "deny", THE system SHALL throw PermissionDenied error
8. WHEN a process is spawned, THE system SHALL capture stdout and stderr
9. WHEN output exceeds MAX_OUTPUT_LENGTH (30,000 chars), THE system SHALL truncate and add metadata
10. WHEN a timeout is exceeded, THE system SHALL terminate the process tree (SIGTERM → wait 200ms → SIGKILL)
11. WHEN a process is aborted, THE system SHALL mark incomplete operations as "aborted"
12. WHEN a process completes, THE system SHALL return exit code and output

---

## Requirement 15: File Reading Tool

**User Story**: As a user, I want to read files with line-based access, so that I can view large files efficiently without loading entire content.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tools

**Acceptance Criteria**:

1. WHEN a file path is provided, THE system SHALL resolve it relative to project directory
2. WHEN a file is outside project directory, THE system SHALL request permission or deny based on agent configuration
3. WHEN a file is blocked (.env files), THE system SHALL throw error and prevent access
4. WHEN a file doesn't exist, THE system SHALL suggest similar filenames
5. WHEN a file is an image, THE system SHALL return base64-encoded attachment with media type
6. WHEN a file is a PDF, THE system SHALL return base64-encoded attachment
7. WHEN a file is binary, THE system SHALL detect using extension and content analysis (>30% non-printable)
8. WHEN a file is text, THE system SHALL read with line-based offset and limit
9. WHEN reading with offset/limit, THE system SHALL format output with line numbers (5-digit padded)
10. WHEN a line exceeds MAX_LINE_LENGTH (2000 chars), THE system SHALL truncate with "..."
11. WHEN file has more lines, THE system SHALL indicate total lines and suggest offset for more
12. WHEN file is read, THE system SHALL warm LSP client and track file time

---

## Requirement 16: File Writing Tool

**User Story**: As a user, I want to write files safely with diagnostics, so that I can create/modify files with immediate feedback on errors.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tools

**Acceptance Criteria**:

1. WHEN a file path is provided, THE system SHALL resolve it to absolute path
2. WHEN a file is outside project directory, THE system SHALL request permission or deny based on agent configuration
3. WHEN a file exists, THE system SHALL assert file time to detect conflicts
4. WHEN edit permission is "ask", THE system SHALL request user confirmation before writing
5. WHEN writing a file, THE system SHALL use atomic write (no partial writes)
6. WHEN a file is written, THE system SHALL publish "file_edited" event
7. WHEN a file is written, THE system SHALL update file time tracking
8. WHEN a file is written, THE system SHALL touch LSP to trigger diagnostics
9. WHEN diagnostics are available, THE system SHALL separate file diagnostics from project diagnostics
10. WHEN file has errors, THE system SHALL display them in output with formatting
11. WHEN project has errors, THE system SHALL display them separately
12. WHEN writing completes, THE system SHALL return diagnostics metadata

---

## Requirement 17: Extended Message Types

**User Story**: As a developer, I want extended message types that support all content types, so that I can handle complex message structures.

**Priority**: 🟡 Medium | **Crate**: ricecoder-session

**Acceptance Criteria**:

1. WHEN a message is created, THE system SHALL support 12 part types: Text, Reasoning, File, Tool, StepStart, StepFinish, Snapshot, Patch, Agent, Compaction, Subtask, Retry
2. WHEN a tool part is created, THE system SHALL track 4 states: pending, running, completed, error
3. WHEN a tool completes, THE system SHALL store input, output, title, metadata, timing, and attachments
4. WHEN a file part is created, THE system SHALL support file sources (file path, symbol with LSP range)
5. WHEN a snapshot part is created, THE system SHALL store snapshot hash for file change tracking
6. WHEN a patch part is created, THE system SHALL store file list and hash for change tracking
7. WHEN a compaction part is created, THE system SHALL mark if it was automatic or manual
8. WHEN a subtask part is created, THE system SHALL store prompt, description, and agent name
9. WHEN a retry part is created, THE system SHALL store attempt number, error, and timing
10. WHEN messages are converted to model messages, THE system SHALL transform parts to AI provider format
11. WHEN messages are filtered for compaction, THE system SHALL stop at first compaction marker
12. WHEN errors occur, THE system SHALL classify as OutputLength, Aborted, Auth, or API error

---

## Requirement 18: Session Summarization

**User Story**: As a user, I want automatic session summarization, so that I can understand what was accomplished without reading entire history.

**Priority**: 🟡 Medium | **Crate**: ricecoder-session

**Acceptance Criteria**:

1. WHEN a message completes, THE system SHALL trigger session summarization
2. WHEN summarizing a session, THE system SHALL compute file diffs from snapshots
3. WHEN computing diffs, THE system SHALL track additions, deletions, and file count
4. WHEN summarizing a message, THE system SHALL generate a title using a small model
5. WHEN generating a title, THE system SHALL use max 20 tokens (or 1500 if reasoning enabled)
6. WHEN a message has tool outputs, THE system SHALL generate a summary of the conversation
7. WHEN generating summary, THE system SHALL prune tool outputs to "[TOOL OUTPUT PRUNED]"
8. WHEN generating summary, THE system SHALL use max 100 tokens
9. WHEN summarization fails, THE system SHALL use last text part as fallback
10. WHEN diffs exist, THE system SHALL always generate summary (not use fallback)
11. WHEN summarizing, THE system SHALL use provider-specific options and small model
12. WHEN summarizing, THE system SHALL include OpenTelemetry metadata (user, session)

---

## Requirement 19: Undo/Redo Functionality

**User Story**: As a user, I want to undo/redo changes, so that I can revert mistakes without losing work.

**Priority**: 🟡 Medium | **Crate**: ricecoder-session

**Acceptance Criteria**:

1. WHEN a revert is requested, THE system SHALL verify session is not busy
2. WHEN reverting, THE system SHALL identify the message or part to revert
3. WHEN reverting a message, THE system SHALL remove all messages after it
4. WHEN reverting a part, THE system SHALL remove all parts after it in the message
5. WHEN reverting, THE system SHALL track snapshot before revert for unrevert
6. WHEN reverting, THE system SHALL apply patches to restore file state
7. WHEN reverting, THE system SHALL compute diff between snapshot and current state
8. WHEN unreverting, THE system SHALL restore the snapshot
9. WHEN unreverting, THE system SHALL remove revert state
10. WHEN cleaning up revert, THE system SHALL remove reverted messages from storage
11. WHEN cleaning up revert, THE system SHALL remove reverted parts from storage
12. WHEN cleaning up revert, THE system SHALL publish removal events for UI updates

---

## Requirement 20: File Editing Tool (9 Strategies)

**User Story**: As a user, I want robust file editing with multiple fallback strategies, so that edits work even with formatting differences.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tools

**Acceptance Criteria**:

1. WHEN editing a file, THE system SHALL try 9 replacement strategies in order: SimpleReplacer, LineTrimmedReplacer, BlockAnchorReplacer, WhitespaceNormalizedReplacer, IndentationFlexibleReplacer, EscapeNormalizedReplacer, TrimmedBoundaryReplacer, ContextAwareReplacer, MultiOccurrenceReplacer
2. WHEN using BlockAnchorReplacer, THE system SHALL use Levenshtein distance for similarity
3. WHEN using BlockAnchorReplacer with single candidate, THE system SHALL use threshold 0.0
4. WHEN using BlockAnchorReplacer with multiple candidates, THE system SHALL use threshold 0.3
5. WHEN editing, THE system SHALL generate diff before and after
6. WHEN editing, THE system SHALL request permission if edit permission is "ask"
7. WHEN editing, THE system SHALL track file changes (additions, deletions)
8. WHEN editing, THE system SHALL generate LSP diagnostics
9. WHEN editing, THE system SHALL display only error-level diagnostics
10. WHEN editing fails, THE system SHALL throw error with specific reason
11. WHEN multiple matches found, THE system SHALL throw error asking for more context
12. WHEN oldString equals newString, THE system SHALL throw error

---

## Requirement 21: Batch File Editing

**User Story**: As a user, I want to edit multiple files in one operation, so that I can make coordinated changes efficiently.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tools

**Acceptance Criteria**:

1. WHEN batch editing, THE system SHALL accept array of edit operations
2. WHEN batch editing, THE system SHALL execute edits sequentially on the same file
3. WHEN batch editing, THE system SHALL apply each edit to the result of previous edit
4. WHEN batch editing, THE system SHALL collect results from all edits
5. WHEN batch editing, THE system SHALL return metadata from all edits
6. WHEN batch editing, THE system SHALL return output from last edit
7. WHEN batch editing, THE system SHALL use same file path for all edits
8. WHEN batch editing, THE system SHALL support replaceAll flag per edit
9. WHEN batch editing fails, THE system SHALL stop and return error
10. WHEN batch editing completes, THE system SHALL return relative file path in title



---

## Requirement 22: TUI Application Architecture and Context Management

**User Story**: As a developer, I want a well-structured TUI application with proper context management, so that state is managed consistently across all components.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui

**Description**: The TUI application shall implement a hierarchical context system using Solid.js providers for managing global state, configuration, and dependencies. The application shall support multiple routes (home, session) and manage transitions between them. The application shall handle terminal background color detection, error boundaries, and graceful error recovery.

**Acceptance Criteria**:

22.1. WHEN the TUI application starts, THE system SHALL detect terminal background color (dark/light)

- The system SHALL query terminal background color using OSC 11 escape sequence
- The system SHALL parse RGB values from terminal response (formats: rgb:RR/GG/BB, #RRGGBB, rgb(R,G,B))
- The system SHALL calculate luminance using relative luminance formula (0.299*R + 0.587*G + 0.114*B)
- The system SHALL determine dark/light mode based on luminance threshold (0.5)
- The system SHALL timeout after 1 second and default to dark mode
- The system SHALL apply detected mode to theme provider

22.2. WHEN the TUI application initializes, THE system SHALL set up context providers in correct order

- ArgsProvider: CLI arguments and flags
- ExitProvider: Application exit handling
- KVProvider: Key-value storage for preferences
- ToastProvider: Toast notifications
- RouteProvider: Route management
- SDKProvider: SDK client initialization
- SyncProvider: Data synchronization
- ThemeProvider: Theme management
- LocalProvider: Local state (agent, model, etc.)
- KeybindProvider: Keybinding management
- DialogProvider: Dialog management
- CommandProvider: Command palette
- PromptHistoryProvider: Prompt history
- PromptRefProvider: Prompt reference

22.3. WHEN the TUI renders, THE system SHALL support two main routes

- **Home Route**: Session creation and model selection
- **Session Route**: Active session with messages and tools

22.4. WHEN the TUI encounters an error, THE system SHALL display error boundary with recovery options

- The system SHALL display error message and stack trace
- The system SHALL provide "Copy issue URL" button with pre-filled GitHub issue template
- The system SHALL provide "Reset TUI" button to recover from error
- The system SHALL provide "Exit" button to gracefully exit
- The system SHALL log error details via ricecoder-logging

22.5. WHEN the TUI is running, THE system SHALL handle terminal title updates

- The system SHALL set terminal title to "opencode" on home route
- The system SHALL set terminal title to "oc | {session_title}" on session route
- The system SHALL truncate session title to 40 characters max
- The system SHALL update title when session changes

22.6. WHEN the TUI receives CLI arguments, THE system SHALL apply them on startup

- The system SHALL support `--agent` flag to set initial agent
- The system SHALL support `--model` flag to set initial model (format: provider/model)
- The system SHALL support `--session-id` flag to open specific session
- The system SHALL support `--continue` flag to continue last session
- The system SHALL validate model format and show warning if invalid

22.7. WHEN the TUI is running, THE system SHALL render at 60 FPS

- The system SHALL use @opentui/solid render function with targetFps: 60
- The system SHALL disable stdout interception for performance
- The system SHALL support Kitty keyboard protocol for better key handling
- The system SHALL disable Ctrl+C default behavior for custom handling

---

## Requirement 23: Command Palette and Command Registry

**User Story**: As a user, I want to access all TUI commands through a searchable command palette, so that I can quickly find and execute commands.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui

**Description**: The TUI shall implement a command palette system that displays all available commands with descriptions, keybindings, and categories. Commands shall be organized by category (Session, Agent, Provider, System) and support fuzzy search filtering. The command palette shall be triggered by Ctrl+K or Cmd+K.

**Acceptance Criteria**:

23.1. WHEN the user opens the command palette, THE system SHALL display all available commands

- Commands shall be organized by category: Session, Agent, Provider, System
- Each command shall show: title, keybinding, category, and suggested status
- The system SHALL support fuzzy search filtering as user types
- The system SHALL highlight matching commands
- The system SHALL be dismissible with Escape key

23.2. WHEN the user selects a command, THE system SHALL execute the command action

- Session commands: switch session, new session, rename, compact, undo, redo, etc.
- Agent commands: switch agent, cycle agent, toggle MCPs
- Provider commands: connect provider, view status
- System commands: switch theme, toggle appearance, help, exit, etc.

23.3. WHEN a command is executed, THE system SHALL log the command via ricecoder-logging

- The system SHALL track command execution time
- The system SHALL track command success/failure
- The system SHALL track command frequency for analytics

---

## Requirement 24: Session Management and Navigation

**User Story**: As a user, I want to manage multiple sessions and navigate between them, so that I can work on multiple conversations simultaneously.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui, ricecoder-sessions

**Description**: The TUI shall support creating, switching, renaming, and deleting sessions. Sessions shall be displayed in a list with metadata (creation date, last modified, message count). The system shall support session sharing and session compaction/summarization.

**Acceptance Criteria**:

24.1. WHEN the user creates a new session, THE system SHALL create session via ricecoder-sessions

- The system SHALL clear chat area and input area
- The system SHALL update status bar with new session name
- The system SHALL optionally prompt for session name
- The system SHALL log session creation via ricecoder-logging

24.2. WHEN the user switches sessions, THE system SHALL load session data

- The system SHALL sync session data via ricecoder-sessions
- The system SHALL display session messages in chat area
- The system SHALL preserve scroll position when switching back
- The system SHALL update status bar with session name

24.3. WHEN the user renames a session, THE system SHALL update session metadata

- The system SHALL prompt for new session name
- The system SHALL update session title in ricecoder-sessions
- The system SHALL update terminal title
- The system SHALL log rename event via ricecoder-logging

24.4. WHEN the user compacts a session, THE system SHALL summarize session

- The system SHALL summarize session via ricecoder-sessions
- The system SHALL display compaction progress using gauge widget
- The system SHALL log compaction event via ricecoder-logging
- The system SHALL offer to save compacted session

24.5. WHEN the user shares a session, THE system SHALL generate share URL

- The system SHALL generate share URL via ricecoder-sessions
- The system SHALL copy URL to clipboard
- The system SHALL show success/error message via toast
- The system SHALL log share event via ricecoder-logging

24.6. WHEN the user undoes a message, THE system SHALL revert to previous state

- The system SHALL find last user message before revert point
- The system SHALL revert via ricecoder-sessions
- The system SHALL restore prompt with message content
- The system SHALL display reverted messages count
- The system SHALL show diff of file changes

24.7. WHEN the user redoes a message, THE system SHALL restore reverted state

- The system SHALL find next user message after revert point
- The system SHALL revert to that message via ricecoder-sessions
- The system SHALL restore prompt with message content
- The system SHALL log redo event via ricecoder-logging

---

## Requirement 25: Message Display and Rendering

**User Story**: As a user, I want to see messages with proper formatting, syntax highlighting, and tool output, so that I can understand the conversation clearly.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui

**Description**: The TUI shall render user and assistant messages with proper formatting, syntax highlighting, and tool output visualization. Messages shall support markdown rendering, code blocks with syntax highlighting, inline images, and tool execution details.

**Acceptance Criteria**:

25.1. WHEN displaying user messages, THE system SHALL show message content with metadata

- The system SHALL display message text with proper formatting
- The system SHALL show sender name (configurable via ricecoder-storage)
- The system SHALL show timestamp (configurable via ricecoder-storage)
- The system SHALL show "QUEUED" badge for messages waiting to be sent
- The system SHALL display file attachments with MIME type badges
- The system SHALL support mouse click to edit message

25.2. WHEN displaying assistant messages, THE system SHALL render all message parts

- Text parts: rendered with markdown and syntax highlighting
- Reasoning parts: displayed with "Thinking:" prefix (toggleable)
- Tool parts: displayed with tool-specific rendering
- Error parts: displayed with error styling

25.3. WHEN displaying text parts, THE system SHALL apply syntax highlighting

- The system SHALL detect language from code block fence
- The system SHALL apply syntax highlighting via ricecoder-themes
- The system SHALL support code concealment toggle (hide/show code)
- The system SHALL support streaming text updates

25.4. WHEN displaying reasoning parts, THE system SHALL show thinking process

- The system SHALL display reasoning with "Thinking:" prefix
- The system SHALL apply subtle syntax highlighting
- The system SHALL support toggle to show/hide reasoning
- The system SHALL filter out [REDACTED] markers from OpenRouter

25.5. WHEN displaying tool parts, THE system SHALL render tool-specific output

- Bash tool: show command, output, exit code
- Read tool: show file path, line range
- Write tool: show file path, code with syntax highlighting, diagnostics
- Edit tool: show file path, diff with split/unified view, diagnostics
- Glob tool: show pattern, path, match count
- Grep tool: show pattern, path, match count
- List tool: show directory path
- Task tool: show subagent type, description, task summary
- WebFetch tool: show URL
- CodeSearch tool: show query, result count
- WebSearch tool: show query, result count
- Patch tool: show patch content
- TodoWrite tool: show todo list with status

25.6. WHEN displaying tool output, THE system SHALL support detail toggle

- The system SHALL show/hide tool details based on configuration
- The system SHALL always show tool errors
- The system SHALL always show permission requests
- The system SHALL log detail toggle via ricecoder-logging

25.7. WHEN displaying diffs, THE system SHALL support multiple view modes

- Split view: side-by-side comparison (for wide terminals)
- Unified view: traditional unified diff (for narrow terminals)
- The system SHALL support word wrap toggle
- The system SHALL show line numbers
- The system SHALL highlight added/removed lines with colors
- The system SHALL show diagnostics inline

---

## Requirement 26: Input Area and Prompt Management

**User Story**: As a user, I want to compose messages with multi-line input, file attachments, and command suggestions, so that I can write complex prompts easily.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui

**Description**: The TUI shall provide a sophisticated input area using ratatui-textarea widget with support for multi-line input, file attachments, vim keybindings, undo/redo, and command suggestions.

**Acceptance Criteria**:

26.1. WHEN the user types in the input area, THE system SHALL show real-time character and line count

- Character count: total characters (excluding newlines)
- Line count: number of lines in input
- Format: "Chars: 42 | Lines: 2"
- Cursor position: "line:column"
- Input mode: "Insert/Normal" for vim mode

26.2. WHEN the user types in the input area, THE system SHALL support vim keybindings

- hjkl: navigation (left, down, up, right)
- dd: delete line
- i: insert mode
- Escape: normal mode
- Ctrl+Z: undo
- Ctrl+Y: redo

26.3. WHEN the user types `/`, THE system SHALL show command suggestions

- The system SHALL display command palette with available commands
- The system SHALL support fuzzy search filtering
- The system SHALL highlight matching commands
- The system SHALL be dismissible with Escape

26.4. WHEN the user types `@`, THE system SHALL show file reference suggestions

- The system SHALL display file tree from ricecoder-files
- The system SHALL support fuzzy search filtering
- The system SHALL insert file path when selected
- The system SHALL be dismissible with Escape

26.5. WHEN the user types `!`, THE system SHALL show bash command suggestions

- The system SHALL display bash command history
- The system SHALL support fuzzy search filtering
- The system SHALL insert command when selected
- The system SHALL be dismissible with Escape

26.6. WHEN the user attaches files, THE system SHALL display file badges

- The system SHALL show MIME type badge (img, pdf, txt, dir, etc.)
- The system SHALL show filename
- The system SHALL support removing file attachment
- The system SHALL support drag-and-drop file attachment

26.7. WHEN the user submits input, THE system SHALL send message

- The system SHALL extract text and file attachments
- The system SHALL send message via ricecoder-sessions
- The system SHALL clear input area
- The system SHALL scroll to bottom of chat
- The system SHALL log message submission via ricecoder-logging

---

## Requirement 27: Sidebar and File Navigation

**User Story**: As a user, I want to see the project file structure in a sidebar, so that I can quickly navigate and reference files.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui, ricecoder-files

**Description**: The TUI shall display a file tree sidebar showing the project structure. The sidebar shall support expand/collapse, file selection, fuzzy search, and file operations.

**Acceptance Criteria**:

27.1. WHEN the sidebar is visible, THE system SHALL display project file tree

- The system SHALL load file tree from ricecoder-files
- The system SHALL show folder and file icons (📁 for folders, 📄 for files)
- The system SHALL support expand/collapse with arrow keys or Enter
- The system SHALL support keyboard navigation (hjkl or arrow keys)
- The system SHALL show visual selection highlight

27.2. WHEN the user toggles the sidebar, THE system SHALL show/hide sidebar

- The system SHALL support keyboard shortcut (Ctrl+N) to toggle
- The system SHALL support command palette command
- The system SHALL persist sidebar state via ricecoder-storage
- The system SHALL auto-show sidebar on wide terminals (>120 chars)

27.3. WHEN the user searches in the sidebar, THE system SHALL filter files

- The system SHALL support fuzzy search filtering (Ctrl+F)
- The system SHALL highlight matching files
- The system SHALL be dismissible with Escape
- The system SHALL preserve search state while navigating

27.4. WHEN the user selects a file, THE system SHALL show file details

- The system SHALL show file size
- The system SHALL show modification date
- The system SHALL support opening file in editor
- The system SHALL support copying file path

---

## Requirement 28: Status Bar and Real-Time Status Display

**User Story**: As a user, I want to see the current mode, connection status, model, and session in the status bar, so that I can quickly understand the current state.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui, ricecoder-providers, ricecoder-sessions

**Description**: The TUI shall display a status bar at the bottom showing mode, connection status, model, and session information. The status bar shall update in real-time as state changes.

**Acceptance Criteria**:

28.1. WHEN the status bar is displayed, THE system SHALL show mode indicator

- Format: "[MODE] Description"
- Examples: "[Chat] Conversational", "[Command] Execution", "[Diff] Review"
- Color-coded by mode (green for Chat, blue for Command, yellow for Diff)
- Sourced from ricecoder-modes crate

28.2. WHEN the status bar is displayed, THE system SHALL show connection status

- Format: "● Connected" or "○ Disconnected" or "⚠ Error"
- Green dot (●) for connected
- Gray circle (○) for disconnected
- Red warning (⚠) for error
- Updates in real-time when connection state changes

28.3. WHEN the status bar is displayed, THE system SHALL show model information

- Format: "Model: zen/big-pickle"
- Shows currently selected model from ricecoder-providers
- Updates when model is changed
- Supports model switching via keyboard shortcut (Ctrl+X M)

28.4. WHEN the status bar is displayed, THE system SHALL show session information

- Format: "Session: Session 1"
- Shows current session name from ricecoder-sessions
- Updates when session is switched
- Supports session switching via keyboard shortcut (Ctrl+X L)

28.5. WHEN the status bar is displayed, THE system SHALL use proper styling

- Background: distinct color (darker than main area)
- Text: high-contrast colors for readability
- Updates: logged via ricecoder-observability

---

## Requirement 29: Keyboard Shortcuts and Keybinding Management

**User Story**: As a user, I want to use keyboard shortcuts to quickly access features, so that I can work efficiently without using the mouse.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui

**Description**: The TUI shall support comprehensive keyboard shortcuts for all major features. Keybindings shall be configurable via ricecoder-storage and displayed in the help dialog.

**Acceptance Criteria**:

29.1. WHEN the user presses a keybinding, THE system SHALL execute the corresponding command

- Session commands: Ctrl+L (list), Ctrl+N (new), Ctrl+R (rename), Ctrl+Shift+C (compact)
- Navigation: Page Up/Down, Home/End, Ctrl+Home/End
- Scrolling: Arrow keys, Ctrl+Arrow keys
- Editing: Ctrl+Z (undo), Ctrl+Y (redo), Ctrl+X (cut), Ctrl+C (copy), Ctrl+V (paste)
- Search: Ctrl+F (find), Ctrl+H (replace)
- Help: Ctrl+? (help), Ctrl+K (command palette)

29.2. WHEN the user opens the help dialog, THE system SHALL display all keybindings

- The system SHALL show keybinding for each command
- The system SHALL organize keybindings by category
- The system SHALL support searching keybindings
- The system SHALL be dismissible with Escape or 'q'

29.3. WHEN the user customizes keybindings, THE system SHALL load from configuration

- The system SHALL load keybindings from ricecoder-storage
- The system SHALL support custom keybinding configuration
- The system SHALL validate keybindings for conflicts
- The system SHALL log keybinding changes via ricecoder-logging

---

## Requirement 30: Toast Notifications and User Feedback

**User Story**: As a user, I want to see notifications for important events, so that I can stay informed about what's happening.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui

**Description**: The TUI shall display toast notifications for important events like session creation, file operations, errors, and updates. Toasts shall support different variants (info, success, warning, error) and configurable duration.

**Acceptance Criteria**:

30.1. WHEN an event occurs, THE system SHALL display a toast notification

- Event types: session created, file saved, error occurred, update available, etc.
- Toast variants: info (blue), success (green), warning (yellow), error (red)
- Default duration: 5 seconds (configurable)
- Position: bottom-right corner
- Support multiple toasts stacked

30.2. WHEN a toast is displayed, THE system SHALL show title and message

- Title: optional, bold text
- Message: required, main content
- Icon: variant-specific icon (ℹ, ✓, ⚠, ✕)
- Dismiss: auto-dismiss after duration or click to dismiss

30.3. WHEN the user interacts with a toast, THE system SHALL handle interaction

- Click to dismiss: remove toast immediately
- Auto-dismiss: remove after duration
- Multiple toasts: stack vertically
- Log toast events via ricecoder-logging

---

## Requirement 31: Dialog System and Modal Dialogs

**User Story**: As a user, I want to interact with dialogs for confirmations, selections, and input, so that I can complete complex operations.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui

**Description**: The TUI shall implement a dialog system supporting multiple dialog types: confirmation, selection, input, and custom dialogs. Dialogs shall be stackable and support keyboard navigation.

**Acceptance Criteria**:

31.1. WHEN a dialog is displayed, THE system SHALL show dialog content

- Dialog types: confirmation, selection, input, custom
- Support title, message, and options
- Support keyboard navigation (arrow keys, Enter, Escape)
- Support mouse interaction (click to select)

31.2. WHEN the user confirms a dialog, THE system SHALL execute the action

- Confirmation dialog: yes/no buttons
- Selection dialog: list of options
- Input dialog: text input field
- Custom dialog: custom content and actions

31.3. WHEN the user dismisses a dialog, THE system SHALL close the dialog

- Escape key: dismiss dialog
- Click outside: dismiss dialog (if supported)
- Cancel button: dismiss dialog
- Log dialog interaction via ricecoder-logging

---

## Requirement 32: Event System and Message Bus

**User Story**: As a developer, I want to communicate between components using events, so that the system is loosely coupled and maintainable.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui

**Description**: The TUI shall implement an event system using a message bus for communication between components. Events shall be typed and validated using Zod schemas.

**Acceptance Criteria**:

32.1. WHEN a component emits an event, THE system SHALL broadcast the event

- Event types: PromptAppend, CommandExecute, ToastShow, SessionDeleted, SessionError, etc.
- Events shall be typed with Zod schemas
- Events shall include properties and metadata
- Events shall be logged via ricecoder-logging

32.2. WHEN a component listens to an event, THE system SHALL deliver the event

- Components shall register event listeners
- Events shall be delivered to all listeners
- Listeners shall be called with event data
- Listeners shall be able to unsubscribe

32.3. WHEN an event is processed, THE system SHALL handle errors gracefully

- Errors in listeners shall not affect other listeners
- Errors shall be logged via ricecoder-logging
- Errors shall be displayed via toast notifications

---

## Requirement 33: Theme System and Appearance Customization

**User Story**: As a user, I want to customize the appearance of the TUI, so that I can use a theme that suits my preferences.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui, ricecoder-themes

**Description**: The TUI shall support multiple themes with customizable colors. Themes shall be loaded from ricecoder-themes and persisted via ricecoder-storage. The system shall support dark and light modes.

**Acceptance Criteria**:

33.1. WHEN the user switches themes, THE system SHALL apply the new theme

- The system SHALL load theme from ricecoder-themes
- The system SHALL apply theme colors to all UI elements
- The system SHALL persist theme preference via ricecoder-storage
- The system SHALL log theme change via ricecoder-logging

33.2. WHEN the user toggles appearance mode, THE system SHALL switch between dark and light

- The system SHALL detect terminal background color
- The system SHALL apply appropriate theme for mode
- The system SHALL persist mode preference via ricecoder-storage
- The system SHALL update all UI elements

33.3. WHEN a theme is applied, THE system SHALL use theme colors consistently

- Background colors: background, backgroundPanel, backgroundElement
- Text colors: text, textMuted, textInverted
- Accent colors: primary, secondary, accent
- Status colors: success, warning, error
- Diff colors: diffAdded, diffRemoved, diffContext

---

## Requirement 34: Scrolling and Scroll Management

**User Story**: As a user, I want to scroll through messages smoothly, so that I can review conversation history easily.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui

**Description**: The TUI shall support smooth scrolling with multiple acceleration modes. Scrolling shall preserve position when new messages arrive and support keyboard shortcuts for quick navigation.

**Acceptance Criteria**:

34.1. WHEN the user scrolls in the chat area, THE system SHALL maintain scroll position

- Scrolling: arrow keys (Up/Down), Page Up/Down, Home/End
- Mouse wheel: supported if terminal supports mouse events
- Scroll position: preserved when new messages arrive (unless at bottom)
- Auto-scroll: automatically scroll to bottom when new messages arrive

34.2. WHEN the user scrolls, THE system SHALL show scroll indicator

- Scroll indicator: displayed on right edge
- Percentage: shows current position (e.g., "↓ 45%")
- Smooth scrolling: with configurable acceleration
- Scroll speed: configurable via ricecoder-storage

34.3. WHEN the user reaches the bottom, THE system SHALL enable auto-scroll

- Auto-scroll: automatically scroll to bottom when new messages arrive
- Sticky scroll: stay at bottom when new content is added
- Scroll threshold: configurable via ricecoder-storage

---

## Requirement 35: Permission System and Tool Execution Control

**User Story**: As a user, I want to control which tools can be executed, so that I can prevent unintended operations.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui, ricecoder-tools

**Description**: The TUI shall display permission requests for tools that require approval. Users shall be able to approve, deny, or approve-always for each tool execution.

**Acceptance Criteria**:

35.1. WHEN a tool requires permission, THE system SHALL display permission request

- The system SHALL show tool name and description
- The system SHALL show tool input parameters
- The system SHALL show permission options: approve, approve-always, deny
- The system SHALL highlight permission request in chat

35.2. WHEN the user responds to permission request, THE system SHALL process the response

- Approve (Enter): execute tool once
- Approve-always (A): execute tool and remember choice
- Deny (D): reject tool execution
- The system SHALL send response via ricecoder-sessions
- The system SHALL log permission response via ricecoder-logging

35.3. WHEN multiple permissions are pending, THE system SHALL prioritize them

- The system SHALL display first pending permission
- The system SHALL navigate to session with pending permission
- The system SHALL highlight permission request prominently



---

## Additional Requirements (Continued from Analysis)

### Requirement 46: Session Management and Lifecycle

**User Story**: As a user, I want to create, list, switch between, and manage sessions, so that I can organize my work and maintain multiple conversations.

**Priority**: 🔴 High | **Addresses**: Session Management

**Description**: The system shall provide comprehensive session management capabilities including creation, listing, switching, renaming, deletion, and persistence. Sessions shall be stored persistently and support hierarchical relationships (parent/child sessions). Session metadata shall include creation time, last updated time, title, and summary.

**Crate Integration**:
- **ricecoder-session**: Session lifecycle management, storage, and retrieval
- **ricecoder-storage**: Persistent session storage with migration support
- **ricecoder-tui**: Session UI components (list, switcher, metadata display)
- **ricecoder-logging**: Session lifecycle event logging

**Acceptance Criteria**:

46.1. WHEN the user creates a new session, THE system SHALL:
- Generate unique session ID using git root commit hash or UUID
- Store session metadata (creation time, title, directory, project ID)
- Initialize empty message history
- Set session as active
- Persist to ricecoder-storage
- Log session creation via ricecoder-logging

46.2. WHEN the user lists sessions, THE system SHALL:
- Support multiple output formats (table, JSON)
- Display session ID, title, creation date, last updated date, message count
- Support filtering by max-count (most recent N sessions)
- Support pagination for large session lists
- Sort by last updated time (most recent first)
- Support both CLI and TUI display

46.3. WHEN the user switches sessions, THE system SHALL:
- Load session from ricecoder-storage
- Clear current chat area and input area
- Load message history from ricecoder-storage
- Update status bar with new session name
- Preserve scroll position for new session
- Log session switch via ricecoder-logging

46.4. WHEN the user renames a session, THE system SHALL:
- Update session title in ricecoder-storage
- Update status bar immediately
- Persist changes to storage
- Log rename event via ricecoder-logging

46.5. WHEN the user deletes a session, THE system SHALL:
- Confirm deletion with user (via tui-popup)
- Remove session from ricecoder-storage
- Remove all associated messages and parts
- Switch to another session or create new one
- Log deletion via ricecoder-logging

---

### Requirement 47: Configuration Management and Persistence

**User Story**: As a user, I want to configure RiceCoder with custom settings, so that I can customize behavior to match my preferences.

**Priority**: 🔴 High | **Addresses**: Configuration

**Description**: The system shall support hierarchical configuration loading from multiple sources with proper merging and override semantics. Configuration shall support JSONC format with environment variable and file reference substitution. Configuration shall be validated against schema and provide clear error messages.

**Crate Integration**:
- **ricecoder-storage**: Configuration file storage and retrieval
- **ricecoder-config**: Configuration loading, merging, and validation
- **ricecoder-logging**: Configuration loading and error logging
- **ricecoder-providers**: Provider-specific configuration
- **ricecoder-themes**: Theme configuration
- **ricecoder-keybinds**: Keybind configuration

**Acceptance Criteria**:

47.1. WHEN the system loads configuration, THE system SHALL:
- Load from global config directory (~/.ricecoder/config.json)
- Load from project config (.opencode/opencode.jsonc)
- Load from environment variable OPENCODE_CONFIG_CONTENT
- Load from CLI flag --config
- Merge configurations in priority order (CLI > env > project > global)
- Support plugin array concatenation instead of replacement
- Log configuration loading via ricecoder-logging

47.2. WHEN configuration contains environment variable references, THE system SHALL:
- Support {env:VAR_NAME} syntax for environment variable substitution
- Replace with environment variable value or empty string if not found
- Support in all configuration fields
- Log substitutions via ricecoder-logging

47.3. WHEN configuration contains file references, THE system SHALL:
- Support {file:path/to/file} syntax for file inclusion
- Support relative paths (resolved from config directory)
- Support absolute paths
- Support home directory paths (~/)
- Escape newlines and quotes in file content
- Validate file exists and is readable
- Log file references via ricecoder-logging

47.4. WHEN configuration is invalid, THE system SHALL:
- Validate against JSON schema
- Report detailed error messages with line/column numbers
- Show problematic line in error output
- Prevent application startup with invalid config
- Suggest corrections where possible
- Log validation errors via ricecoder-logging

47.5. WHEN configuration is updated, THE system SHALL:
- Support runtime configuration updates via ricecoder-storage
- Merge updates with existing configuration
- Persist updates to storage
- Notify affected components of configuration changes
- Log updates via ricecoder-logging

---

### Requirement 48: Authentication and Authorization

**User Story**: As a user, I want to authenticate with AI providers and manage API keys securely, so that I can use RiceCoder with my accounts.

**Priority**: 🔴 High | **Addresses**: Security and Authentication

**Description**: The system shall support multiple authentication methods including OAuth, API keys, and well-known endpoints. Authentication credentials shall be stored securely with proper file permissions. The system shall support provider-specific authentication flows.

**Crate Integration**:
- **ricecoder-auth**: Authentication credential management
- **ricecoder-providers**: Provider-specific authentication
- **ricecoder-storage**: Secure credential storage
- **ricecoder-logging**: Authentication event logging

**Acceptance Criteria**:

48.1. WHEN the user authenticates with OAuth, THE system SHALL:
- Support OAuth 2.0 authorization code flow
- Store refresh token, access token, and expiration time
- Support token refresh before expiration
- Support enterprise URL for GitHub Enterprise
- Persist credentials to ricecoder-storage with 0o600 permissions
- Log authentication events via ricecoder-logging

48.2. WHEN the user provides an API key, THE system SHALL:
- Accept API key via CLI or configuration
- Store API key securely in ricecoder-storage with 0o600 permissions
- Support per-provider API keys
- Support API key rotation
- Log API key storage via ricecoder-logging

48.3. WHEN the user uses well-known endpoints, THE system SHALL:
- Support well-known configuration discovery
- Fetch configuration from /.well-known/opencode endpoint
- Merge well-known configuration with local configuration
- Support environment variable substitution in well-known config
- Log well-known discovery via ricecoder-logging

48.4. WHEN credentials are accessed, THE system SHALL:
- Validate credentials are not expired
- Refresh OAuth tokens if needed
- Return credentials to requesting component
- Log credential access via ricecoder-logging

---

### Requirement 49: File Watching and Change Detection

**User Story**: As a user, I want RiceCoder to detect file changes in real-time, so that I can see when files are modified by external tools.

**Priority**: 🟡 Medium | **Addresses**: File Operations

**Description**: The system shall monitor file system changes using platform-specific backends (FSEvents on macOS, inotify on Linux, Windows API on Windows). File watching shall respect .gitignore patterns and custom ignore patterns. File change events shall be published via event bus for consumption by other components.

**Crate Integration**:
- **ricecoder-files**: File watching and change detection
- **ricecoder-events**: File change event publishing
- **ricecoder-storage**: Ignore pattern configuration
- **ricecoder-logging**: File watch event logging

**Acceptance Criteria**:

49.1. WHEN the system initializes, THE system SHALL:
- Detect platform (macOS, Linux, Windows)
- Select appropriate file watcher backend (FSEvents, inotify, Windows API)
- Initialize watcher for project directory
- Initialize watcher for .git directory (if present)
- Log watcher initialization via ricecoder-logging

49.2. WHEN files are created, modified, or deleted, THE system SHALL:
- Detect change via file watcher backend
- Publish file change event via ricecoder-events
- Include file path and change type (add, change, unlink)
- Respect .gitignore patterns
- Respect custom ignore patterns from configuration
- Log file changes via ricecoder-logging

49.3. WHEN the system shuts down, THE system SHALL:
- Unsubscribe from file watcher
- Clean up watcher resources
- Log watcher shutdown via ricecoder-logging

---

### Requirement 50: Logging and Observability

**User Story**: As a developer, I want comprehensive logging and observability, so that I can debug issues and understand system behavior.

**Priority**: 🟡 Medium | **Addresses**: Logging and Observability

**Description**: The system shall provide structured logging with configurable log levels, service tags, and contextual information. Logs shall be written to files with automatic cleanup of old logs. Logging shall support timing information and performance metrics.

**Crate Integration**:
- **ricecoder-logging**: Logging infrastructure
- **ricecoder-observability**: Performance metrics and tracing
- **ricecoder-storage**: Log file storage

**Acceptance Criteria**:

50.1. WHEN the system logs events, THE system SHALL:
- Support log levels: DEBUG, INFO, WARN, ERROR
- Include timestamp in ISO 8601 format
- Include service name and contextual tags
- Include elapsed time since last log
- Support structured logging with key-value pairs
- Write to log file or stderr based on configuration

50.2. WHEN log files accumulate, THE system SHALL:
- Automatically clean up old log files
- Keep most recent 10 log files
- Delete logs older than retention period
- Log cleanup operations via ricecoder-logging

50.3. WHEN errors occur, THE system SHALL:
- Log error with full context and stack trace
- Include error cause chain (nested errors)
- Include relevant data for debugging
- Log via ricecoder-logging with ERROR level

50.4. WHEN operations complete, THE system SHALL:
- Log operation timing information
- Include operation status (started, completed, failed)
- Include duration in milliseconds
- Support timing context manager for automatic logging

---

### Requirement 51: Project and Worktree Management

**User Story**: As a user, I want RiceCoder to understand my project structure, so that I can work with multiple projects and repositories.

**Priority**: 🔴 High | **Addresses**: Project Management

**Description**: The system shall detect and manage projects based on git repository structure. Projects shall have unique IDs based on git root commit hash. The system shall support project-specific configuration and session storage. Project metadata shall include creation time, last updated time, and VCS information.

**Crate Integration**:
- **ricecoder-project**: Project detection and management
- **ricecoder-storage**: Project metadata storage
- **ricecoder-config**: Project-specific configuration
- **ricecoder-logging**: Project lifecycle event logging

**Acceptance Criteria**:

51.1. WHEN the system initializes, THE system SHALL:
- Detect git repository root from current directory
- Generate project ID from git root commit hash
- Store project metadata in ricecoder-storage
- Support "global" project for non-git directories
- Log project detection via ricecoder-logging

51.2. WHEN project metadata is accessed, THE system SHALL:
- Return project ID, worktree, VCS type
- Return creation time and last updated time
- Support project name and icon (optional)
- Update last modified time on access
- Persist updates to ricecoder-storage

51.3. WHEN the system discovers project assets, THE system SHALL:
- Scan for favicon files (favicon.ico, favicon.png, favicon.svg, etc.)
- Extract favicon as base64 data URL
- Store favicon in project metadata
- Support favicon discovery on project initialization

51.4. WHEN the system migrates from old storage format, THE system SHALL:
- Support migration from old project storage structure
- Migrate sessions and messages to new structure
- Preserve all session data during migration
- Log migration progress via ricecoder-logging

---

### Requirement 52: Storage and Data Persistence

**User Story**: As a user, I want my sessions and data to be persisted reliably, so that I don't lose my work.

**Priority**: 🔴 High | **Addresses**: Data Persistence

**Description**: The system shall provide reliable data persistence with atomic writes, file locking, and migration support. Storage shall support hierarchical key-value storage with JSON serialization. Storage operations shall be thread-safe and support concurrent access.

**Crate Integration**:
- **ricecoder-storage**: Data persistence and retrieval
- **ricecoder-logging**: Storage operation logging

**Acceptance Criteria**:

52.1. WHEN data is written to storage, THE system SHALL:
- Use file locking to prevent concurrent writes
- Write to temporary file first
- Atomically rename to final location
- Format JSON with 2-space indentation
- Persist to disk immediately
- Log write operations via ricecoder-logging

52.2. WHEN data is read from storage, THE system SHALL:
- Use file locking to prevent concurrent modifications
- Parse JSON and validate structure
- Return data with proper type
- Handle missing files gracefully
- Log read operations via ricecoder-logging

52.3. WHEN data is updated in storage, THE system SHALL:
- Read current data
- Apply update function to draft
- Write updated data back
- Use file locking for atomicity
- Log update operations via ricecoder-logging

52.4. WHEN data is deleted from storage, THE system SHALL:
- Remove file from storage
- Handle missing files gracefully
- Log deletion operations via ricecoder-logging

52.5. WHEN storage migrations are needed, THE system SHALL:
- Track migration version
- Run pending migrations in order
- Support rollback on migration failure
- Log migration progress via ricecoder-logging

---

### Requirement 53: Event Bus and Messaging

**User Story**: As a developer, I want components to communicate via events, so that the system is loosely coupled and extensible.

**Priority**: 🟡 Medium | **Addresses**: Architecture

**Description**: The system shall provide an event bus for inter-component communication. Events shall be strongly typed with Zod schemas. Event subscribers shall be notified of events asynchronously. The event bus shall support global and instance-scoped events.

**Crate Integration**:
- **ricecoder-events**: Event bus and event definitions
- **ricecoder-logging**: Event publishing and subscription logging

**Acceptance Criteria**:

53.1. WHEN events are defined, THE system SHALL:
- Use Zod schemas for event payload validation
- Support event type discrimination
- Support event metadata (timestamp, source)
- Define events with clear naming conventions
- Document event payload structure

53.2. WHEN events are published, THE system SHALL:
- Validate event payload against schema
- Publish to event bus
- Notify all subscribers asynchronously
- Support both global and instance-scoped events
- Log event publishing via ricecoder-logging

53.3. WHEN components subscribe to events, THE system SHALL:
- Support event subscription with callback
- Support unsubscription
- Deliver events to subscribers asynchronously
- Handle subscriber errors gracefully
- Log subscriptions via ricecoder-logging

---

### Requirement 54: Keybind Configuration and Management

**User Story**: As a user, I want to customize keyboard shortcuts, so that I can use RiceCoder with my preferred keybindings.

**Priority**: 🟡 Medium | **Addresses**: User Experience

**Description**: The system shall support customizable keybindings with leader key support. Keybindings shall be defined in configuration with sensible defaults. The system shall support vim-style keybindings and standard terminal keybindings.

**Crate Integration**:
- **ricecoder-keybinds**: Keybind configuration and management
- **ricecoder-config**: Keybind configuration loading
- **ricecoder-tui**: Keybind event handling

**Acceptance Criteria**:

54.1. WHEN keybinds are configured, THE system SHALL:
- Support leader key configuration (default: Ctrl+X)
- Support <leader> syntax in keybind definitions
- Support multiple keybinds for same action (comma-separated)
- Support standard keys (return, escape, tab, etc.)
- Support modifier keys (ctrl, shift, alt)
- Support function keys (f1-f12)

54.2. WHEN keybinds are loaded, THE system SHALL:
- Load from configuration file
- Apply defaults for unspecified keybinds
- Validate keybind syntax
- Support keybind overrides per project
- Log keybind loading via ricecoder-logging

54.3. WHEN keybinds are triggered, THE system SHALL:
- Detect key press in TUI
- Match against configured keybinds
- Execute associated action
- Support keybind chaining (leader + key)
- Log keybind execution via ricecoder-logging

---

### Requirement 55: Theme System and Customization

**User Story**: As a user, I want to customize the appearance of RiceCoder, so that I can use a theme that matches my preferences.

**Priority**: 🟡 Medium | **Addresses**: User Experience

**Description**: The system shall support theme customization with color schemes and styling. Themes shall be defined in configuration or loaded from theme files. The system shall support theme switching without restart.

**Crate Integration**:
- **ricecoder-themes**: Theme management and customization
- **ricecoder-config**: Theme configuration loading
- **ricecoder-tui**: Theme application to UI components
- **ricecoder-storage**: Theme preference persistence

**Acceptance Criteria**:

55.1. WHEN themes are configured, THE system SHALL:
- Support theme name configuration
- Support color customization (primary, secondary, accent, error)
- Support hex color format validation
- Support theme inheritance/extension
- Load themes from configuration or theme files

55.2. WHEN themes are applied, THE system SHALL:
- Apply theme colors to all UI components
- Support theme switching without restart
- Update UI immediately on theme change
- Persist theme preference to ricecoder-storage
- Log theme changes via ricecoder-logging

55.3. WHEN themes are listed, THE system SHALL:
- Display available themes
- Show theme preview (color sample)
- Show currently active theme
- Support theme selection via CLI or TUI

---

### Requirement 56: Error Handling and Recovery

**User Story**: As a user, I want clear error messages and recovery options, so that I can understand and fix problems.

**Priority**: 🟡 Medium | **Addresses**: Reliability

**Description**: The system shall provide clear error messages with context and suggestions. Errors shall be categorized by type and severity. The system shall support error recovery and retry mechanisms.

**Crate Integration**:
- **ricecoder-logging**: Error logging
- **ricecoder-tui**: Error display and recovery UI
- **ricecoder-errors**: Error types and handling

**Acceptance Criteria**:

56.1. WHEN errors occur, THE system SHALL:
- Provide clear error message describing the problem
- Include error context (file, line, operation)
- Suggest recovery actions where possible
- Log error with full details via ricecoder-logging
- Display error to user via TUI or CLI

56.2. WHEN errors are recoverable, THE system SHALL:
- Offer retry option to user
- Support automatic retry with backoff
- Log retry attempts via ricecoder-logging
- Provide fallback behavior if retry fails

56.3. WHEN errors are fatal, THE system SHALL:
- Display error message to user
- Offer to save state before exit
- Log fatal error via ricecoder-logging
- Exit gracefully with error code

---

### Requirement 57: Performance Optimization and Caching

**User Story**: As a user, I want RiceCoder to be fast and responsive, so that I can work efficiently.

**Priority**: 🟡 Medium | **Addresses**: Performance

**Description**: The system shall implement caching strategies for frequently accessed data. The system shall optimize rendering performance for large message histories. The system shall support lazy loading and pagination.

**Crate Integration**:
- **ricecoder-cache**: Caching infrastructure
- **ricecoder-tui**: Rendering optimization
- **ricecoder-observability**: Performance metrics

**Acceptance Criteria**:

57.1. WHEN data is accessed frequently, THE system SHALL:
- Cache data in memory with LRU eviction
- Support cache invalidation on data changes
- Support cache statistics and monitoring
- Log cache hits/misses via ricecoder-observability

57.2. WHEN rendering large message histories, THE system SHALL:
- Support lazy loading of messages
- Support pagination for message display
- Render only visible messages (viewport optimization)
- Support smooth scrolling with acceleration
- Measure rendering performance via ricecoder-observability

57.3. WHEN the system is under load, THE system SHALL:
- Monitor performance metrics
- Detect performance degradation
- Implement adaptive strategies (reduce detail, increase caching)
- Log performance issues via ricecoder-logging

---

### Requirement 58: Plugin System and Extensibility

**User Story**: As a developer, I want to extend RiceCoder with plugins, so that I can add custom functionality.

**Priority**: 🟡 Medium | **Addresses**: Extensibility

**Description**: The system shall support plugin loading and execution. Plugins shall be loaded from configuration directories. Plugins shall have access to RiceCoder APIs for extending functionality.

**Crate Integration**:
- **ricecoder-plugin**: Plugin system and management
- **ricecoder-config**: Plugin configuration loading
- **ricecoder-logging**: Plugin lifecycle event logging

**Acceptance Criteria**:

58.1. WHEN plugins are configured, THE system SHALL:
- Load plugins from configuration
- Support plugin paths (file://, npm packages)
- Validate plugin structure
- Log plugin loading via ricecoder-logging

58.2. WHEN plugins are executed, THE system SHALL:
- Provide plugin API for extending functionality
- Support plugin hooks (file_edited, session_completed, etc.)
- Execute plugin code in isolated context
- Handle plugin errors gracefully
- Log plugin execution via ricecoder-logging

58.3. WHEN plugins fail, THE system SHALL:
- Catch plugin errors
- Log plugin errors via ricecoder-logging
- Continue system operation without plugin
- Notify user of plugin failure

---

### Requirement 59: MCP (Model Context Protocol) Integration

**User Story**: As a user, I want to use MCP servers for extended functionality, so that I can leverage specialized tools and services.

**Priority**: 🟡 Medium | **Addresses**: Integration

**Description**: The system shall support MCP server integration for local and remote servers. MCP servers shall be configured in configuration files. The system shall handle MCP server lifecycle and error handling.

**Crate Integration**:
- **ricecoder-mcp**: MCP server management
- **ricecoder-config**: MCP configuration loading
- **ricecoder-logging**: MCP lifecycle event logging

**Acceptance Criteria**:

59.1. WHEN MCP servers are configured, THE system SHALL:
- Support local MCP servers (command-based)
- Support remote MCP servers (URL-based)
- Support OAuth authentication for remote servers
- Support custom headers for remote servers
- Support timeout configuration per server

59.2. WHEN MCP servers are initialized, THE system SHALL:
- Start local MCP server processes
- Connect to remote MCP servers
- Handle connection failures gracefully
- Support server reconnection with backoff
- Log MCP server lifecycle via ricecoder-logging

59.3. WHEN MCP servers are used, THE system SHALL:
- Fetch tools from MCP servers
- Execute MCP tools with proper error handling
- Support streaming responses from MCP tools
- Handle MCP server timeouts
- Log MCP tool execution via ricecoder-logging

---

### Requirement 60: Terminal Capability Detection and Adaptation

**User Story**: As a user, I want RiceCoder to work well on any terminal, so that I can use it in any environment.

**Priority**: 🟡 Medium | **Addresses**: Compatibility

**Description**: The system shall detect terminal capabilities and adapt UI accordingly. The system shall support different color depths (16-color, 256-color, true color). The system shall support different terminal features (mouse, sixel graphics, etc.).

**Crate Integration**:
- **ricecoder-terminal**: Terminal capability detection
- **ricecoder-tui**: Terminal-aware rendering
- **ricecoder-logging**: Terminal capability logging

**Acceptance Criteria**:

60.1. WHEN the system initializes, THE system SHALL:
- Detect terminal type (xterm, iTerm2, WezTerm, Kitty, etc.)
- Detect color support (16-color, 256-color, true color)
- Detect feature support (mouse, sixel, Unicode, etc.)
- Log terminal capabilities via ricecoder-logging

60.2. WHEN rendering UI, THE system SHALL:
- Use appropriate colors based on terminal capabilities
- Use appropriate graphics format (sixel, Unicode, ASCII)
- Use appropriate input handling (mouse, keyboard)
- Adapt layout for terminal size
- Log rendering decisions via ricecoder-logging

60.3. WHEN terminal capabilities change, THE system SHALL:
- Detect terminal resize events
- Detect terminal capability changes
- Re-render UI with new capabilities
- Preserve user state during adaptation



---

## TUI-Driven User Interaction Flows

This section reorganizes all requirements by user interaction flows and TUI screens, making it easier to understand the complete user journey through the application.

### Flow 1: Application Startup and Initialization

**Requirements**: 1, 2, 7, 29, 30

**User Journey**:
1. User launches RiceCoder TUI
2. Banner displays (Req 1)
3. Layout renders with all areas (Req 2)
4. Theme loads from configur