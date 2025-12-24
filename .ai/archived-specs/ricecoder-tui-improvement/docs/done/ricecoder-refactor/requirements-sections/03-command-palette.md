## Section 3: Command Palette & Slash Commands

This section covers requirements for the command system, slash commands, routing, and help system.

---

### Requirement 9: Slash Command System

**User Story**: As a user, I want to use slash commands to control the TUI, so that I can quickly access features without memorizing keyboard shortcuts.

**Priority**: 🔴 High | **Crate**: ricecoder-commands

**Acceptance Criteria**:

9.1. WHEN the user types `/`, THE system SHALL show command palette

- The system SHALL display overlay with command list
- The system SHALL show command name and description
- The system SHALL show command keyboard shortcut (if any)
- The system SHALL support fuzzy search filtering

9.2. WHEN the user types command name, THE system SHALL filter suggestions

- The system SHALL filter commands by prefix match
- The system SHALL filter commands by fuzzy match
- The system SHALL highlight matching characters
- The system SHALL show match score

9.3. WHEN the user selects a command, THE system SHALL execute it

- The system SHALL validate command parameters
- The system SHALL execute command handler
- The system SHALL display command result
- The system SHALL log command execution via ricecoder-logging

9.4. WHEN a command requires parameters, THE system SHALL prompt for input

- The system SHALL show parameter prompt
- The system SHALL validate parameter input
- The system SHALL support parameter autocomplete
- The system SHALL show parameter help

9.5. WHEN the command palette is open, THE system SHALL support navigation

- The system SHALL support arrow key navigation
- The system SHALL support Enter to select
- The system SHALL support Escape to close
- The system SHALL support Tab for autocomplete

---

### Requirement 10: Help System

**User Story**: As a user, I want to access help and documentation, so that I can learn how to use RiceCoder.

**Priority**: 🔴 High | **Crate**: ricecoder-help

**Acceptance Criteria**:

10.1. WHEN the user types `/help`, THE system SHALL show help dialog

- The system SHALL display help overlay
- The system SHALL show available commands
- The system SHALL show keyboard shortcuts
- The system SHALL show tips and tricks

10.2. WHEN the help dialog is open, THE system SHALL support navigation

- The system SHALL support scrolling through help content
- The system SHALL support search within help (Ctrl+F)
- The system SHALL support section navigation
- The system SHALL support Escape to close

10.3. WHEN the user searches help, THE system SHALL filter content

- The system SHALL search command names
- The system SHALL search command descriptions
- The system SHALL search keyboard shortcuts
- The system SHALL highlight search matches

10.4. WHEN help is displayed, THE system SHALL organize by category

- Getting Started section
- Commands section
- Keyboard Shortcuts section
- File Operations section
- Session Management section
- Customization section
- Troubleshooting section

---

### Requirement 45: Command System Architecture

**User Story**: As a developer, I want a well-architected command system, so that commands are easy to add and maintain.

**Priority**: 🟡 Medium | **Crate**: ricecoder-commands

**Acceptance Criteria**:

45.1. WHEN commands are registered, THE system SHALL use command registry

- The system SHALL support command registration at startup
- The system SHALL support dynamic command registration
- The system SHALL validate command uniqueness
- The system SHALL log command registration via ricecoder-logging

45.2. WHEN commands are defined, THE system SHALL support command metadata

- The system SHALL support command name
- The system SHALL support command description
- The system SHALL support command aliases
- The system SHALL support command category
- The system SHALL support command parameters schema

45.3. WHEN commands are executed, THE system SHALL use command handlers

- The system SHALL support async command handlers
- The system SHALL support command context (session, provider, etc.)
- The system SHALL support command result types
- The system SHALL support command error handling

45.4. WHEN commands are listed, THE system SHALL support filtering

- The system SHALL support filter by category
- The system SHALL support filter by availability
- The system SHALL support filter by permission
- The system SHALL support custom filters

---

### Requirement 52: Application Routing System

**User Story**: As a developer, I want a routing system for different views, so that navigation is consistent and maintainable.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui

**Acceptance Criteria**:

52.1. WHEN the application starts, THE system SHALL initialize router

- The system SHALL define available routes
- The system SHALL set initial route (Home)
- The system SHALL support route parameters
- The system SHALL log route initialization via ricecoder-logging

52.2. WHEN navigation occurs, THE system SHALL update route

- The system SHALL validate route exists
- The system SHALL update current route
- The system SHALL trigger view update
- The system SHALL support route history

52.3. WHEN route changes, THE system SHALL render appropriate view

- Home route: Main chat interface
- Sessions route: Session list view
- Settings route: Settings view
- Help route: Help view
- Models route: Model selection view
- Themes route: Theme selection view

52.4. WHEN route has parameters, THE system SHALL pass to view

- The system SHALL parse route parameters
- The system SHALL validate parameter types
- The system SHALL pass parameters to view component
- The system SHALL handle missing parameters

---

### Requirement 53: Home Route Implementation

**User Story**: As a user, I want the home route to show the main chat interface, so that I can start working immediately.

**Priority**: 🔴 High | **Crate**: ricecoder-tui

**Acceptance Criteria**:

53.1. WHEN home route is active, THE system SHALL display main layout

- The system SHALL display banner area
- The system SHALL display sidebar (if enabled)
- The system SHALL display chat area
- The system SHALL display input area
- The system SHALL display status bar

53.2. WHEN home route is active, THE system SHALL load current session

- The system SHALL load last active session
- The system SHALL display session messages
- The system SHALL restore scroll position
- The system SHALL focus input area

53.3. WHEN home route is active, THE system SHALL enable all features

- The system SHALL enable slash commands
- The system SHALL enable file references
- The system SHALL enable bash commands
- The system SHALL enable keyboard shortcuts

---

### FR-3: Slash Commands (Functional Requirement)

**Description**: The system shall support slash commands for quick access to features.

**Functional Behavior**:

- Detect `/` prefix in input
- Show command palette with available commands
- Support fuzzy search filtering
- Execute selected command
- Display command results
- Log command execution

**Supported Commands**:

| Command | Description | Shortcut |
|---------|-------------|----------|
| `/help` | Show help dialog | F1 |
| `/models` | List available models | Ctrl+M |
| `/exit` | Exit TUI | Ctrl+Q |
| `/quit` | Exit TUI (alias) | - |
| `/new` | Create new session | Ctrl+N |
| `/sessions` | List sessions | Ctrl+S |
| `/themes` | List themes | Ctrl+T |
| `/compact` | Compact session | - |
| `/export` | Export session to Markdown | Ctrl+E |
| `/undo` | Undo last message | Ctrl+Z |
| `/redo` | Redo last undone message | Ctrl+Y |
| `/details` | Toggle tool execution details | Ctrl+D |
| `/clear` | Clear current session | - |
| `/rename` | Rename current session | - |
| `/delete` | Delete current session | - |
| `/copy` | Copy last message | - |
| `/settings` | Open settings | - |
| `/debug` | Toggle debug mode | - |

**Related Crates**: ricecoder-commands, ricecoder-sessions, ricecoder-providers, ricecoder-themes

---

