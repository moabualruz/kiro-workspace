# Session 4: Comprehensive Requirements Analysis

**Date**: December 10, 2025
**Status**: In Progress - Analyzing OpenCode Codebase
**Files Analyzed This Session**: 9 additional files (23-31)
**Total Files Analyzed**: 31 of 100+ (31%)

---

## New Files Analyzed (Session 4)

### Session Management & Prompt Execution

**23. session/prompt.ts (1536 lines)**
- Prompt execution engine with message creation
- System prompt resolution with provider-specific templates
- Tool resolution and dynamic execution
- Model selection and configuration management
- Message processing loop with retry logic and error handling
- File reference resolution (@file syntax support)
- Agent-based prompt routing and execution
- Subtask execution with task tool integration
- Session compaction on token overflow detection
- Automatic title generation for sessions
- Command execution with template substitution
- Shell command execution with environment setup
- Plugin hooks for chat params and tool execution
- Streaming response handling
- Error handling and recovery mechanisms

**24. session/status.ts (Complete)**
- Session status management (idle, busy, retry states)
- Status event publishing via event bus
- Retry state tracking with attempt count and backoff
- Status state persistence per session

**25. session/system.ts (Complete)**
- System prompt management with provider-specific templates
- Environment information injection (working directory, git status, platform, date)
- File tree generation using ripgrep
- Custom instruction loading from local and global config files
- Compaction and summarization prompts
- Title generation prompts
- Support for multiple AI providers (Anthropic, OpenAI, Gemini, Polaris, etc.)

**26. session/retry.ts (Complete)**
- Retry logic with exponential backoff
- Retry-After header parsing (milliseconds and seconds)
- HTTP date format parsing for retry timing
- Retryable error detection
- Abort signal support for cancellation
- Provider-specific retry handling

**27. session/todo.ts (Complete)**
- Todo item management with status tracking
- Todo storage and retrieval
- Event publishing for todo updates
- Todo schema with content, status, priority, and ID

### Permission & Access Control

**28. permission/index.ts (Complete)**
- Permission request and approval system
- Wildcard pattern matching for permissions
- Session-scoped permission tracking
- Permission response handling (once, always, reject)
- Plugin hooks for permission decisions
- Rejected error handling with context

### CLI Commands

**29. cli/cmd/session.ts (Complete)**
- Session listing with table and JSON output formatting
- Session sorting by update time
- Pagination support for large session lists
- Session metadata display (ID, title, update time)

**30. cli/cmd/models.ts (Complete)**
- Model listing across all providers
- Provider filtering
- Model cache refresh functionality
- Verbose output with model metadata
- Provider sorting (opencode providers first)

**31. cli/cmd/export.ts (Complete)**
- Session export to JSON format
- Interactive session selection with autocomplete
- Session metadata and message export
- Error handling for missing sessions

### Agent & Plugin System

**32. agent/agent.ts (Complete)**
- Agent configuration and management
- Built-in agents (general, explore, build, plan)
- Agent permission configuration
- Tool enablement per agent
- Model selection per agent
- Temperature and top_p configuration
- Agent generation from descriptions
- Permission merging and inheritance

**33. plugin/index.ts (Complete)**
- Plugin loading and initialization
- Plugin hook system
- Plugin configuration management
- Default plugin loading
- Plugin execution context

### Project & Configuration

**34. project/project.ts (Complete)**
- Project discovery from git repositories
- Project metadata management
- Project icon discovery
- Session migration from global to project scope
- Project initialization tracking

**35. config/config.ts (887 lines - Partial)**
- Configuration loading from multiple sources
- Configuration merging with plugin support
- Command, agent, and mode loading from markdown files
- MCP server configuration
- Provider configuration
- Keybind configuration
- Permission configuration
- LSP configuration
- Formatter configuration
- Theme configuration
- Layout configuration
- Experimental features configuration

**36. storage/storage.ts (Complete)**
- Storage abstraction with file-based backend
- Read, write, update, and remove operations
- Storage migrations
- Lock-based concurrency control
- Error handling for missing resources

**37. bus/index.ts (Complete)**
- Event bus for inter-component communication
- Event subscription and publishing
- Wildcard event subscriptions
- Global bus integration
- Instance disposal events

---

## Extracted Requirements by Category

### User Requirements

**UR-1: Session Management**
- Users need to create, list, switch, and manage multiple sessions
- Users need to export sessions to JSON format
- Users need to view session metadata (title, creation time, update time)
- Users need to search and filter sessions
- Users need to share sessions with others

**UR-2: Model Selection**
- Users need to view available models across all providers
- Users need to switch models during a session
- Users need to configure default models
- Users need to filter models by provider
- Users need to see model metadata (cost, capabilities, etc.)

**UR-3: Agent Management**
- Users need to select different agents for different tasks
- Users need to configure agent behavior (temperature, top_p, tools)
- Users need to create custom agents
- Users need to see agent descriptions and capabilities

**UR-4: Command Execution**
- Users need to execute commands with template substitution
- Users need to see command history
- Users need to create custom commands
- Users need to execute shell commands within prompts

**UR-5: File Operations**
- Users need to reference files in prompts using @file syntax
- Users need to read file contents
- Users need to edit files
- Users need to list directory contents
- Users need to search files with grep

**UR-6: Permission Management**
- Users need to approve/deny tool execution requests
- Users need to set permissions for specific tools
- Users need to remember permission decisions
- Users need to see what permissions are being requested

**UR-7: Configuration**
- Users need to configure keybinds
- Users need to configure themes
- Users need to configure providers and models
- Users need to configure agents and commands
- Users need to configure permissions

### Functional Requirements

**FR-1: Prompt Execution Engine**
- System SHALL execute prompts with message creation
- System SHALL resolve system prompts based on provider
- System SHALL resolve and execute tools dynamically
- System SHALL handle tool execution with streaming responses
- System SHALL retry failed requests with exponential backoff
- System SHALL detect and handle doom loops (repeated tool calls)
- System SHALL compact sessions when token limit is reached
- System SHALL generate session titles automatically

**FR-2: Message Processing**
- System SHALL create user messages with file references
- System SHALL create assistant messages with tool calls
- System SHALL track message metadata (tokens, timing, errors)
- System SHALL support message parts (text, reasoning, tool, file, etc.)
- System SHALL support message streaming
- System SHALL support message undo/redo

**FR-3: Tool Execution**
- System SHALL execute tools with proper context
- System SHALL handle tool permissions
- System SHALL track tool execution state
- System SHALL support tool streaming
- System SHALL handle tool errors gracefully
- System SHALL support MCP tools
- System SHALL support LSP tools

**FR-4: Session Management**
- System SHALL create and manage sessions
- System SHALL persist sessions to storage
- System SHALL support session compaction
- System SHALL support session summarization
- System SHALL support session export
- System SHALL support session sharing
- System SHALL support session undo/redo

**FR-5: Configuration Management**
- System SHALL load configuration from multiple sources
- System SHALL merge configurations with proper precedence
- System SHALL support environment variable substitution
- System SHALL support file references in configuration
- System SHALL validate configuration
- System SHALL support configuration hot-reload

**FR-6: Plugin System**
- System SHALL load and initialize plugins
- System SHALL execute plugin hooks
- System SHALL support plugin configuration
- System SHALL handle plugin errors gracefully

**FR-7: Event System**
- System SHALL publish events for state changes
- System SHALL allow subscription to events
- System SHALL support wildcard event subscriptions
- System SHALL integrate with global event bus

**FR-8: Permission System**
- System SHALL request permissions for sensitive operations
- System SHALL track permission decisions
- System SHALL support permission patterns (wildcards)
- System SHALL support permission inheritance

### Technical Requirements

**TR-1: Performance**
- Prompt execution SHALL complete within reasonable time (< 30s for typical requests)
- Tool execution SHALL stream responses in real-time
- Session loading SHALL be fast (< 1s for typical sessions)
- Configuration loading SHALL be fast (< 100ms)
- Storage operations SHALL be atomic and thread-safe

**TR-2: Reliability**
- System SHALL handle network failures gracefully
- System SHALL retry failed requests with exponential backoff
- System SHALL detect and prevent doom loops
- System SHALL handle token overflow gracefully
- System SHALL support session recovery

**TR-3: Scalability**
- System SHALL support large sessions (1000+ messages)
- System SHALL support many concurrent sessions
- System SHALL support large files (100MB+)
- System SHALL support many tools and agents

**TR-4: Security**
- System SHALL validate all user input
- System SHALL enforce permissions for tool execution
- System SHALL prevent unauthorized file access
- System SHALL sanitize tool output
- System SHALL support external directory access control

**TR-5: Extensibility**
- System SHALL support custom agents
- System SHALL support custom commands
- System SHALL support custom tools
- System SHALL support custom providers
- System SHALL support plugins

**TR-6: Integration**
- System SHALL integrate with LSP servers
- System SHALL integrate with MCP servers
- System SHALL integrate with external formatters
- System SHALL integrate with git repositories
- System SHALL integrate with file watchers

---

## Crate Mapping

### ricecoder-session
- Session creation, management, and persistence
- Message creation and processing
- Session compaction and summarization
- Session undo/redo
- Session export and sharing
- Todo management
- Status tracking

### ricecoder-tools
- Tool execution engine
- Tool registry and resolution
- Tool permissions
- Tool streaming
- MCP tool integration
- LSP tool integration

### ricecoder-providers
- Provider management
- Model selection and configuration
- Provider-specific options
- Provider authentication
- Model caching

### ricecoder-lsp
- LSP client integration
- LSP server management
- Diagnostics handling
- Hover information
- Symbol search

### ricecoder-config
- Configuration loading and merging
- Configuration validation
- Configuration hot-reload
- Environment variable substitution
- File reference resolution

### ricecoder-storage
- Session persistence
- Configuration persistence
- Todo persistence
- Storage migrations
- Atomic operations

### ricecoder-events
- Event publishing
- Event subscription
- Event filtering
- Global event bus integration

### ricecoder-permissions
- Permission requests
- Permission tracking
- Permission patterns
- Permission inheritance

### ricecoder-plugins
- Plugin loading
- Plugin initialization
- Plugin hooks
- Plugin configuration

### ricecoder-agents
- Agent configuration
- Agent management
- Agent execution
- Agent permissions

### ricecoder-commands
- Command configuration
- Command execution
- Command template substitution
- Command history

### ricecoder-tui
- TUI rendering
- User input handling
- Message display
- Session navigation
- Command palette
- Dialog system
- Toast notifications

---

## Key Algorithms & Patterns

### 1. Prompt Execution Loop
```
1. Load session messages
2. Resolve system prompt based on provider
3. Resolve available tools
4. Call AI model with messages and tools
5. Process response (text, tool calls, etc.)
6. Execute tools if needed
7. Add assistant message to session
8. Check for doom loop (repeated tool calls)
9. Check for token overflow
10. Repeat until completion or max steps
```

### 2. Tool Execution Pipeline
```
1. Check tool permissions
2. Validate tool input
3. Execute tool
4. Stream output
5. Handle errors
6. Track execution state
7. Update message with results
```

### 3. Configuration Loading
```
1. Load global configuration
2. Load project configuration
3. Load workspace configuration
4. Load environment overrides
5. Merge with proper precedence
6. Validate configuration
7. Cache for performance
```

### 4. Session Compaction
```
1. Detect token overflow
2. Identify messages to compact
3. Summarize compacted messages
4. Create compaction part
5. Remove original messages
6. Update session
```

### 5. Permission System
```
1. Check if permission already granted
2. If not, request permission from user
3. Wait for user response
4. Cache permission decision
5. Apply permission to similar requests
```

---

## Integration Points

### ricecoder-session ↔ ricecoder-tools
- Session passes context to tools
- Tools update session with results
- Tools request permissions from session

### ricecoder-session ↔ ricecoder-providers
- Session selects model from provider
- Session uses provider for AI calls
- Session tracks provider-specific options

### ricecoder-session ↔ ricecoder-config
- Session loads configuration
- Session respects configured permissions
- Session uses configured agents

### ricecoder-session ↔ ricecoder-storage
- Session persists to storage
- Session loads from storage
- Session tracks storage changes

### ricecoder-session ↔ ricecoder-events
- Session publishes events
- Session subscribes to events
- Session handles event-driven updates

### ricecoder-tui ↔ ricecoder-session
- TUI displays session messages
- TUI sends user input to session
- TUI handles session events

### ricecoder-tui ↔ ricecoder-providers
- TUI displays available models
- TUI allows model selection
- TUI shows provider status

### ricecoder-tui ↔ ricecoder-permissions
- TUI displays permission requests
- TUI handles permission responses
- TUI shows permission status

---

## Next Steps

1. Continue analyzing remaining OpenCode files
2. Extract additional requirements from:
   - CLI commands (acp, agent, auth, cmd, generate, github, import, mcp, pr, run, serve, stats, uninstall, upgrade, web)
   - TUI components (spawn, thread, worker, attach, dialogs, contexts, routes, ui, utils)
   - Tools (glob, ls, task, todo, patch, webfetch, websearch, lsp-diagnostics, lsp-hover, batch, invalid)
   - File operations (ignore, ripgrep, time, watcher)
   - Utilities (color, context, defer, eventloop, filesystem, fn, iife, keybind, lazy, locale, lock, log, queue, rpc, signal, timeout, token, wildcard)
   - Other packages (desktop, web, console, plugin, sdk)

3. Create comprehensive requirements document with all extracted requirements

4. Map all requirements to ricecoder crates

5. Create design document with architecture and correctness properties

6. Create implementation task list

---

## Statistics

- **Files Analyzed**: 31 of 100+ (31%)
- **Lines of Code Analyzed**: ~12,000+
- **Requirements Extracted**: 50+ (from 31 files)
- **Crates Identified**: 12+
- **Integration Points**: 20+
- **Key Algorithms**: 5+

---

*Analysis in progress - Session 4 of ongoing OpenCode analysis*
*Last updated: December 10, 2025*
