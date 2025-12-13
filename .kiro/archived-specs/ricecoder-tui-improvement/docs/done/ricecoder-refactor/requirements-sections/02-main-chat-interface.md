## Section 2: Main Chat Interface

This section covers requirements for message display, input area, status bar, and scroll management.

---

### Requirement 5: Message Display and Rendering

**User Story**: As a user, I want to see messages clearly formatted with syntax highlighting, so that I can easily read and understand conversations.

**Priority**: 🔴 High | **Crate**: ricecoder-tui, ricecoder-session

**Acceptance Criteria**:

5.1. WHEN a message is displayed, THE system SHALL render with appropriate styling

- The system SHALL distinguish user messages from assistant messages
- The system SHALL apply role-specific colors from theme
- The system SHALL display message timestamp
- The system SHALL display message metadata (tokens, model)

5.2. WHEN a message contains code, THE system SHALL apply syntax highlighting

- The system SHALL detect code blocks with language tags
- The system SHALL apply syntax highlighting using tree-sitter
- The system SHALL support 50+ programming languages
- The system SHALL display line numbers in code blocks

5.3. WHEN a message contains markdown, THE system SHALL render formatted

- The system SHALL render headers with appropriate sizing
- The system SHALL render bold, italic, strikethrough
- The system SHALL render lists (ordered and unordered)
- The system SHALL render links with underline
- The system SHALL render tables with borders

5.4. WHEN a message is streaming, THE system SHALL display incrementally

- The system SHALL display text as it arrives
- The system SHALL show streaming indicator
- The system SHALL update syntax highlighting incrementally
- The system SHALL auto-scroll to show new content

5.5. WHEN a message contains tool calls, THE system SHALL display tool status

- The system SHALL show tool name and parameters
- The system SHALL show tool execution status (pending, running, complete, error)
- The system SHALL show tool output when complete
- The system SHALL support collapsible tool details

---

### Requirement 6: Input Area and Text Editing

**User Story**: As a user, I want a powerful text input area with editing capabilities, so that I can compose messages efficiently.

**Priority**: 🔴 High | **Crate**: ricecoder-tui, ricecoder-textarea

**Acceptance Criteria**:

6.1. WHEN the user types in input area, THE system SHALL provide text editing

- The system SHALL support multi-line input
- The system SHALL support cursor movement (arrows, Home, End)
- The system SHALL support text selection
- The system SHALL support copy/cut/paste (Ctrl+C/X/V)
- The system SHALL support undo/redo (Ctrl+Z/Y)

6.2. WHEN the user types, THE system SHALL display real-time feedback

- The system SHALL display character count
- The system SHALL display line count
- The system SHALL display cursor position (line:column)
- The system SHALL display input mode (Insert/Normal for vim mode)

6.3. WHEN the user presses Enter, THE system SHALL handle appropriately

- The system SHALL send message on Enter (configurable)
- The system SHALL insert newline on Shift+Enter
- The system SHALL support Ctrl+Enter to send
- The system SHALL clear input after sending

6.4. WHEN the input area is focused, THE system SHALL show visual indicator

- The system SHALL highlight input area border
- The system SHALL show cursor blinking
- The system SHALL show placeholder text when empty
- The system SHALL show input hints

6.5. WHEN vim mode is enabled, THE system SHALL support vim keybindings

- The system SHALL support Normal/Insert/Visual modes
- The system SHALL support hjkl navigation
- The system SHALL support dd, yy, p commands
- The system SHALL support / for search
- The system SHALL display current mode in status bar

---

### Requirement 7: Status Bar Information

**User Story**: As a user, I want to see important status information at a glance, so that I know the current state of the system.

**Priority**: 🔴 High | **Crate**: ricecoder-tui

**Acceptance Criteria**:

7.1. WHEN the status bar renders, THE system SHALL display essential information

- The system SHALL display current provider and model
- The system SHALL display connection status (connected/disconnected/error)
- The system SHALL display current session name
- The system SHALL display message count

7.2. WHEN the status bar renders, THE system SHALL display context information

- The system SHALL display current project name
- The system SHALL display current working directory
- The system SHALL display git branch (if in git repo)
- The system SHALL display token usage

7.3. WHEN the status bar renders, THE system SHALL display mode information

- The system SHALL display input mode (Insert/Normal)
- The system SHALL display recording status (if recording macro)
- The system SHALL display search status (if searching)
- The system SHALL display selection status (if selecting)

7.4. WHEN status changes, THE system SHALL update immediately

- The system SHALL update connection status in real-time
- The system SHALL update token count after each message
- The system SHALL update mode on mode change
- The system SHALL flash status bar on important events

---

### Requirement 8: Scroll Management

**User Story**: As a user, I want to scroll through message history smoothly, so that I can review previous conversations.

**Priority**: 🔴 High | **Crate**: ricecoder-tui, ricecoder-scrollview

**Acceptance Criteria**:

8.1. WHEN the user scrolls, THE system SHALL support multiple scroll methods

- The system SHALL support arrow key scrolling (line by line)
- The system SHALL support Page Up/Down scrolling (page by page)
- The system SHALL support Home/End jumping (top/bottom)
- The system SHALL support mouse wheel scrolling
- The system SHALL support Ctrl+U/D for half-page scroll

8.2. WHEN scrolling, THE system SHALL display scroll indicator

- The system SHALL show scroll position percentage
- The system SHALL show scroll bar on right side
- The system SHALL show message count and current position
- The system SHALL highlight scroll bar when scrolling

8.3. WHEN new messages arrive, THE system SHALL handle auto-scroll

- The system SHALL auto-scroll to bottom for new messages
- The system SHALL pause auto-scroll when user scrolls up
- The system SHALL show "New messages" indicator when paused
- The system SHALL resume auto-scroll when user scrolls to bottom

8.4. WHEN the terminal resizes, THE system SHALL preserve scroll position

- The system SHALL maintain relative scroll position
- The system SHALL recalculate scroll bounds
- The system SHALL handle content reflow
- The system SHALL smooth scroll to adjusted position

---

### Requirement 12: Message Data Model & Storage

**User Story**: As a developer, I want a robust message data model, so that messages are stored and retrieved correctly.

**Priority**: 🔴 High | **Crate**: ricecoder-session

**Acceptance Criteria**:

12.1. WHEN a message is created, THE system SHALL assign unique identifier

- The system SHALL generate UUID for each message
- The system SHALL assign sequential order within session
- The system SHALL record creation timestamp
- The system SHALL record message role (user/assistant/system)

12.2. WHEN a message is stored, THE system SHALL support multiple part types

- Text parts (plain text content)
- Reasoning parts (thinking/reasoning content)
- Tool invocation parts (tool calls with parameters)
- Tool result parts (tool execution results)
- File reference parts (attached files)
- Image parts (attached images)
- Code parts (code blocks with language)
- Error parts (error messages)

12.3. WHEN a message is retrieved, THE system SHALL include metadata

- The system SHALL include token count
- The system SHALL include model used
- The system SHALL include provider used
- The system SHALL include processing duration

12.4. WHEN messages are persisted, THE system SHALL use efficient storage

- The system SHALL store messages in JSON format
- The system SHALL support incremental saves
- The system SHALL support message compression
- The system SHALL support message indexing

---

### Requirement 13: Message Processing Pipeline

**User Story**: As a developer, I want a robust message processing pipeline, so that messages are handled correctly through all stages.

**Priority**: 🔴 High | **Crate**: ricecoder-session

**Acceptance Criteria**:

13.1. WHEN a message is sent, THE system SHALL process through pipeline stages

- Input validation stage
- File reference resolution stage
- Provider submission stage
- Response streaming stage
- Tool execution stage
- Result aggregation stage

13.2. WHEN streaming response, THE system SHALL handle stream events

- Text delta events (incremental text)
- Tool call events (tool invocations)
- Tool result events (tool completions)
- Error events (processing errors)
- Complete events (stream end)

13.3. WHEN tool calls are received, THE system SHALL execute tools

- The system SHALL validate tool permissions
- The system SHALL execute tools in order
- The system SHALL handle tool errors gracefully
- The system SHALL aggregate tool results

13.4. WHEN doom loop is detected, THE system SHALL prevent infinite loops

- The system SHALL track consecutive tool calls
- The system SHALL detect repetitive patterns
- The system SHALL interrupt after threshold (default: 3)
- The system SHALL notify user of interruption

---

### Requirement 17: Extended Message Types

**User Story**: As a user, I want to see different types of content in messages, so that I can understand all aspects of the conversation.

**Priority**: 🟡 Medium | **Crate**: ricecoder-session

**Acceptance Criteria**:

17.1. WHEN displaying tool invocations, THE system SHALL show tool details

- The system SHALL show tool name
- The system SHALL show tool parameters (collapsible)
- The system SHALL show tool status icon
- The system SHALL show execution duration

17.2. WHEN displaying tool results, THE system SHALL format appropriately

- The system SHALL show success/error status
- The system SHALL show result content (truncated if large)
- The system SHALL support expanding full result
- The system SHALL syntax highlight code results

17.3. WHEN displaying file references, THE system SHALL show file info

- The system SHALL show file path
- The system SHALL show file size
- The system SHALL show file type icon
- The system SHALL support clicking to open file

17.4. WHEN displaying images, THE system SHALL render in terminal

- The system SHALL detect image attachments
- The system SHALL render using sixel if supported
- The system SHALL show placeholder if sixel unavailable
- The system SHALL support image zoom/pan

---

### Requirement 43: Clipboard and Copy/Paste

**User Story**: As a user, I want to copy and paste content, so that I can work with external tools.

**Priority**: 🟡 Medium | **Crate**: ricecoder-tui

**Acceptance Criteria**:

43.1. WHEN the user selects text, THE system SHALL enable copy

- The system SHALL detect text selection
- The system SHALL show copy indicator
- The system SHALL support copy via Ctrl+C or mouse
- The system SHALL copy to system clipboard

43.2. WHEN the user copies content, THE system SHALL use OSC 52 escape sequence

- The system SHALL encode content as base64
- The system SHALL send OSC 52 escape sequence
- The system SHALL support TMUX wrapping for TMUX sessions
- The system SHALL handle copy errors gracefully
- The system SHALL show success/error message

43.3. WHEN the user pastes content, THE system SHALL insert at cursor

- The system SHALL detect paste operation
- The system SHALL insert content at cursor position
- The system SHALL support multi-line paste
- The system SHALL preserve formatting

43.4. WHEN the user copies special content, THE system SHALL format appropriately

- The system SHALL copy code with syntax highlighting preserved
- The system SHALL copy messages with metadata
- The system SHALL copy session transcript as markdown
- The system SHALL support custom copy formats

---

### Requirement 49: Theme Context Management

**User Story**: As a developer, I want theme colors available throughout the application, so that UI components are consistently styled.

**Priority**: 🟡 Medium | **Crate**: ricecoder-themes

**Acceptance Criteria**:

49.1. WHEN theme is loaded, THE system SHALL provide theme context

- The system SHALL make theme colors available globally
- The system SHALL support theme color lookup by name
- The system SHALL support semantic color names (primary, secondary, error)
- The system SHALL cache theme colors for performance

49.2. WHEN theme changes, THE system SHALL update all components

- The system SHALL notify all components of theme change
- The system SHALL trigger re-render with new colors
- The system SHALL update cached colors
- The system SHALL log theme change via ricecoder-logging

---

### Requirement 51: Prompt Reference Management

**User Story**: As a user, I want to reference and reuse prompts, so that I can work more efficiently.

**Priority**: 🟡 Medium | **Crate**: ricecoder-session

**Acceptance Criteria**:

51.1. WHEN the user saves a prompt, THE system SHALL store for reuse

- The system SHALL save prompt with name
- The system SHALL save prompt with description
- The system SHALL save prompt with tags
- The system SHALL persist prompts via ricecoder-storage

51.2. WHEN the user references a prompt, THE system SHALL insert content

- The system SHALL support prompt reference syntax
- The system SHALL expand prompt content
- The system SHALL support prompt parameters
- The system SHALL log prompt usage via ricecoder-logging

---

