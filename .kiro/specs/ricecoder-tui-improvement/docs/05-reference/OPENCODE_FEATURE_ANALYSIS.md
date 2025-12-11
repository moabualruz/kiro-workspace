# OpenCode Feature Analysis for RiceCoder TUI Improvement

**Date**: December 10, 2025
**Purpose**: Comprehensive analysis of OpenCode features to ensure RiceCoder covers all capabilities

---

## Executive Summary

OpenCode is a terminal-first AI coding agent with a sophisticated architecture. This analysis identifies all features and ensures RiceCoder's TUI improvement spec covers them comprehensively.

**Key Finding**: RiceCoder requirements are comprehensive but missing several advanced features from OpenCode:
- Multi-agent system with role-based agents (build, plan, general)
- Session compaction and pruning for token optimization
- Advanced search capabilities (codesearch, websearch)
- Parallel tool execution
- Permission-based access control
- LSP integration with diagnostics and hover
- MCP (Model Context Protocol) support
- Plugin system for custom tools
- Snapshot/sharing capabilities
- Revert/unrevert functionality
- Multi-project support

---

## OpenCode Architecture Overview

### Core Packages

1. **opencode** (Main CLI)
   - CLI commands and TUI interface
   - Session management
   - Tool registry and execution
   - Provider management
   - Agent system

2. **desktop** (Tauri Desktop App)
   - Desktop client for OpenCode
   - Solid.js UI framework
   - Native desktop integration

3. **web** (Web Interface)
   - Astro-based web frontend
   - Browser-based OpenCode client

4. **console** (Enterprise Console)
   - Multi-project management
   - Team collaboration
   - Resource management

5. **plugin** (Plugin System)
   - Custom tool development
   - Plugin loading and management

6. **sdk** (JavaScript SDK)
   - Programmatic access to OpenCode
   - Integration library

---

## Feature Inventory

### 1. CLI Commands

OpenCode supports the following CLI commands (from `src/cli/cmd/`):

- **acp** - ACP (Agent Communication Protocol) support
- **agent** - Agent management and selection
- **auth** - Authentication and authorization
- **cmd** - Command execution
- **export** - Export sessions and data
- **generate** - Code generation
- **github** - GitHub integration
- **import** - Import sessions and data
- **mcp** - Model Context Protocol support
- **models** - List and manage models
- **pr** - Pull request operations
- **run** - Run commands/scripts
- **serve** - Start server
- **session** - Session management
- **stats** - Statistics and metrics
- **uninstall** - Uninstall OpenCode
- **upgrade** - Upgrade OpenCode
- **web** - Web interface
- **tui** - Terminal UI (main interface)
- **debug** - Debug utilities

**RiceCoder Status**: ✅ Partially covered (slash commands cover some, but not all CLI features)

---

### 2. TUI Components

OpenCode TUI structure (from `src/cli/cmd/tui/`):

#### Main Components
- **app.tsx** - Main TUI application
- **event.ts** - Event handling
- **spawn.ts** - Process spawning
- **thread.ts** - Threading support
- **worker.ts** - Worker threads
- **attach.ts** - Attach to existing sessions

#### UI Components
- **border.tsx** - Border rendering
- **logo.tsx** - Logo display
- **dialog-agent.tsx** - Agent selection dialog
- **dialog-command.tsx** - Command dialog
- **dialog-mcp.tsx** - MCP configuration dialog
- **dialog-model.tsx** - Model selection dialog
- **dialog-provider.tsx** - Provider selection dialog
- **dialog-session-list.tsx** - Session list dialog
- **dialog-session-rename.tsx** - Session rename dialog
- **dialog-status.tsx** - Status display dialog
- **dialog-tag.tsx** - Tag management dialog
- **dialog-theme-list.tsx** - Theme selection dialog

#### UI Dialogs
- **dialog-alert.tsx** - Alert dialogs
- **dialog-confirm.tsx** - Confirmation dialogs
- **dialog-help.tsx** - Help dialogs
- **dialog-prompt.tsx** - Input prompts
- **dialog-select.tsx** - Selection dialogs
- **dialog.tsx** - Base dialog component
- **spinner.ts** - Loading spinners
- **toast.tsx** - Toast notifications

#### Context Management
- **args.tsx** - Argument handling
- **directory.ts** - Directory context
- **exit.tsx** - Exit handling
- **helper.tsx** - Helper functions
- **keybind.tsx** - Keyboard bindings
- **kv.tsx** - Key-value storage
- **local.tsx** - Local storage
- **prompt.tsx** - Prompt context
- **route.tsx** - Routing
- **sdk.tsx** - SDK context
- **sync.tsx** - Synchronization
- **theme.tsx** - Theme management
- **theme/** - Theme definitions

#### Routes
- **home.tsx** - Home page
- **session/** - Session routes
  - **index.tsx** - Session main view
  - **header.tsx** - Session header
  - **footer.tsx** - Session footer
  - **sidebar.tsx** - Session sidebar
  - **dialog-message.tsx** - Message dialog
  - **dialog-timeline.tsx** - Timeline dialog

#### Utilities
- **clipboard.ts** - Clipboard operations
- **editor.ts** - External editor integration
- **terminal.ts** - Terminal utilities

**RiceCoder Status**: ✅ Mostly covered (layout, dialogs, themes), but missing some advanced components

---

### 3. Tools System

OpenCode tools (from `src/tool/`):

#### Core Tools
- **bash** - Execute bash commands
- **read** - Read files
- **write** - Write files
- **edit** - Edit files with oldString/newString
- **multiedit** - Batch edit multiple locations in a file
- **glob** - File globbing/pattern matching
- **grep** - Search files with regex (ripgrep-based)
- **ls** - List directory contents
- **task** - Task management
- **todo** - TODO tracking (read/write)
- **patch** - Apply patches
- **batch** - Batch operations (experimental)

#### Search & Discovery
- **codesearch** - Advanced code search (Exa API integration)
- **websearch** - Web search (Exa API integration)

#### Web Tools
- **webfetch** - Fetch web content

#### LSP Tools
- **lsp-diagnostics** - Get LSP diagnostics
- **lsp-hover** - Get LSP hover information

#### Special
- **invalid** - Invalid tool handler

**RiceCoder Status**: ⚠️ Partially covered
- ✅ Bash commands (Requirement 5)
- ✅ File operations (Requirement 4)
- ❌ **MISSING**: codesearch (advanced code search)
- ❌ **MISSING**: websearch (web search)
- ❌ **MISSING**: LSP diagnostics and hover
- ❌ **MISSING**: multiedit (batch editing)
- ❌ **MISSING**: patch tool
- ❌ **MISSING**: task management
- ❌ **MISSING**: todo tracking

---

### 4. Session Management

OpenCode session features (from `src/session/`):

#### Core Features
- **message.ts** - Message handling
- **message-v2.ts** - Message v2 format
- **processor.ts** - Message processing
- **prompt.ts** - Prompt management
- **status.ts** - Session status tracking
- **system.ts** - System prompts

#### Advanced Features
- **compaction.ts** - Session compaction (token optimization)
  - Automatic overflow detection
  - Pruning of old tool calls
  - Token counting and management
  - Configurable thresholds
- **summary.ts** - Session summarization
- **retry.ts** - Retry logic
- **revert.ts** - Revert changes
- **todo.ts** - TODO management

#### Prompt Templates
- Multiple provider-specific prompts (Anthropic, OpenAI, Gemini, Qwen, etc.)
- Specialized prompts for:
  - Planning
  - Summarization
  - Compaction
  - Build switching
  - Max steps

**RiceCoder Status**: ⚠️ Partially covered
- ✅ Session management (Requirement 8)
- ✅ Message formatting (Requirement 6)
- ❌ **MISSING**: Session compaction (token optimization)
- ❌ **MISSING**: Session summarization
- ❌ **MISSING**: Revert/unrevert functionality
- ❌ **MISSING**: TODO management
- ❌ **MISSING**: Provider-specific prompt optimization

---

### 5. Agent System

OpenCode agents (from `src/agent/` and `src/acp/`):

#### Built-in Agents
1. **build** - Full access agent for development
   - Can edit files
   - Can run bash commands
   - Can use all tools
   
2. **plan** - Read-only analysis agent
   - Cannot edit files
   - Asks permission for bash commands
   - Good for exploration
   
3. **general** - General purpose subagent
   - Used for complex searches
   - Multi-step task handling

#### Agent Features
- Role-based access control
- Permission management
- Agent switching (Tab key)
- Custom agent support

**RiceCoder Status**: ❌ **NOT COVERED**
- Missing: Multi-agent system
- Missing: Role-based agents (build, plan, general)
- Missing: Agent switching UI
- Missing: Permission-based access control

---

### 6. Provider System

OpenCode provider features (from `src/provider/`):

#### Capabilities
- Multiple provider support (OpenAI, Anthropic, Google, local models)
- Model management and selection
- Provider authentication
- OpenAI-compatible SDK support
- Provider transformation and adaptation

**RiceCoder Status**: ✅ Covered (Requirement 2.5 - Model selection)

---

### 7. LSP Integration

OpenCode LSP features (from `src/lsp/`):

#### Capabilities
- LSP client implementation
- LSP server management
- Language support detection
- Diagnostics retrieval
- Hover information
- Code completion (via LSP)

**RiceCoder Status**: ⚠️ Partially covered
- ✅ LSP integration mentioned in requirements
- ❌ **MISSING**: LSP diagnostics display
- ❌ **MISSING**: LSP hover information
- ❌ **MISSING**: LSP code completion in TUI

---

### 8. MCP Support

OpenCode MCP features (from `src/mcp/`):

#### Capabilities
- Model Context Protocol support
- OAuth provider integration
- OAuth callback handling
- MCP authentication

**RiceCoder Status**: ❌ **NOT COVERED**
- Missing: MCP server support
- Missing: MCP tool integration
- Missing: MCP configuration UI

---

### 9. Plugin System

OpenCode plugin features (from `src/plugin/`):

#### Capabilities
- Custom tool development
- Plugin loading from configuration directories
- Plugin registration
- Tool registry integration

**RiceCoder Status**: ❌ **NOT COVERED**
- Missing: Plugin system UI
- Missing: Plugin management
- Missing: Custom tool registration

---

### 10. File Operations

OpenCode file features (from `src/file/`):

#### Capabilities
- File watching (watcher.ts)
- Ignore file handling (.gitignore, etc.)
- Ripgrep integration for fast search
- File time tracking
- File system operations

**RiceCoder Status**: ✅ Covered (Requirement 4 - File references)

---

### 11. Sharing & Collaboration

OpenCode sharing features (from `src/share/`):

#### Capabilities
- Session sharing
- Share link generation
- Share management

**RiceCoder Status**: ❌ **NOT COVERED**
- Missing: Session sharing UI
- Missing: Share link generation
- Missing: Collaboration features

---

### 12. Snapshot System

OpenCode snapshot features (from `src/snapshot/`):

#### Capabilities
- Session snapshots
- Snapshot management
- Snapshot restoration

**RiceCoder Status**: ❌ **NOT COVERED**
- Missing: Snapshot creation UI
- Missing: Snapshot management
- Missing: Snapshot restoration

---

### 13. Permission System

OpenCode permission features (from `src/permission/`):

#### Capabilities
- Permission-based access control
- Tool permission management
- File edit permissions
- Bash command permissions
- Web fetch permissions

**RiceCoder Status**: ❌ **NOT COVERED**
- Missing: Permission UI
- Missing: Permission prompts
- Missing: Permission management

---

### 14. Configuration System

OpenCode configuration features (from `src/config/`):

#### Capabilities
- Configuration file management
- Markdown configuration support
- Provider configuration
- Tool configuration
- Agent configuration
- Experimental features

**RiceCoder Status**: ✅ Partially covered (via ricecoder-storage)

---

### 15. Advanced Features

#### Parallel Tool Execution
- Support for executing multiple tools in parallel
- Improves efficiency and reduces latency

**RiceCoder Status**: ❌ **NOT COVERED**

#### Session Compaction (mgrep equivalent)
- Automatic token counting
- Overflow detection
- Pruning of old tool calls
- Token optimization
- Configurable thresholds

**RiceCoder Status**: ❌ **NOT COVERED** (This is the "mgrep" feature you mentioned!)

#### Revert/Unrevert
- Undo changes to files
- Restore previous session state

**RiceCoder Status**: ❌ **NOT COVERED**

#### IDE Integration
- IDE detection
- IDE-specific features

**RiceCoder Status**: ⚠️ Partially covered (LSP integration)

---

## Feature Gap Analysis

### Critical Missing Features (High Priority)

1. **Multi-Agent System** ⭐⭐⭐
   - Build agent (full access)
   - Plan agent (read-only)
   - General agent (complex tasks)
   - Agent switching UI
   - Permission-based access control

2. **Session Compaction/Pruning** ⭐⭐⭐ (The "mgrep" feature)
   - Token counting and optimization
   - Automatic overflow detection
   - Pruning of old tool calls
   - Configurable thresholds
   - Session summarization

3. **Advanced Search Tools** ⭐⭐
   - Codesearch (Exa API integration)
   - Websearch (Exa API integration)
   - LSP diagnostics and hover

4. **Batch Operations** ⭐⭐
   - Multiedit (batch file editing)
   - Parallel tool execution
   - Batch command execution

5. **Revert/Unrevert** ⭐⭐
   - Undo file changes
   - Restore session state
   - Change history

### Important Missing Features (Medium Priority)

6. **Sharing & Collaboration** ⭐
   - Session sharing
   - Share link generation
   - Collaborative editing

7. **Snapshot System** ⭐
   - Create snapshots
   - Restore from snapshots
   - Snapshot management

8. **Permission System** ⭐
   - Permission-based access control
   - Permission prompts
   - Tool permission management

9. **Plugin System** ⭐
   - Custom tool development
   - Plugin loading
   - Plugin management UI

10. **MCP Support** ⭐
    - MCP server integration
    - MCP tool support
    - MCP configuration

### Nice-to-Have Features (Low Priority)

11. **TODO Management**
    - TODO tracking
    - TODO display in TUI

12. **Task Management**
    - Task creation and tracking
    - Task status display

13. **Patch Tool**
    - Apply patches
    - Generate patches

---

## Recommendations for RiceCoder TUI Improvement Spec

### Phase 1: Core Features (Current Spec)
✅ Already covered:
- Banner rendering
- Enhanced layout
- Slash commands
- File references
- Bash commands
- Message formatting
- Keyboard shortcuts
- Session management
- Theme support
- Error handling
- Awesome Ratatui widgets

### Phase 2: Advanced Features (Add to Spec)
❌ Should be added:

1. **Multi-Agent System**
   - Add Requirement 12: Multi-Agent Support
   - Include build, plan, and general agents
   - Add agent switching UI
   - Add permission-based access control

2. **Session Compaction** (mgrep equivalent)
   - Add Requirement 13: Session Compaction and Token Optimization
   - Include token counting
   - Include overflow detection
   - Include pruning logic
   - Include session summarization

3. **Advanced Search**
   - Add Requirement 14: Advanced Search Tools
   - Include codesearch integration
   - Include websearch integration
   - Include LSP diagnostics display

4. **Batch Operations**
   - Add Requirement 15: Batch Operations
   - Include multiedit support
   - Include parallel tool execution
   - Include batch command execution

5. **Revert/Unrevert**
   - Add Requirement 16: Change History and Revert
   - Include undo/redo for file changes
   - Include session state restoration

### Phase 3: Enterprise Features (Future)
- Sharing & Collaboration
- Snapshot System
- Permission System
- Plugin System
- MCP Support

---

## Implementation Priority

### Must Have (Phase 1 - Current)
- ✅ TUI Layout and Components
- ✅ Slash Commands
- ✅ File References
- ✅ Bash Commands
- ✅ Message Formatting
- ✅ Session Management
- ✅ Theme Support

### Should Have (Phase 2 - Recommended)
- ❌ Multi-Agent System
- ❌ Session Compaction (mgrep)
- ❌ Advanced Search Tools
- ❌ Batch Operations
- ❌ Revert/Unrevert

### Nice to Have (Phase 3 - Future)
- ❌ Sharing & Collaboration
- ❌ Snapshot System
- ❌ Permission System
- ❌ Plugin System
- ❌ MCP Support

---

## Conclusion

The current RiceCoder TUI improvement spec covers the core features well, but is missing several important advanced features from OpenCode:

1. **Session Compaction (mgrep)** - This is the token optimization feature you mentioned. It's critical for handling long conversations efficiently.

2. **Multi-Agent System** - OpenCode's agent system provides role-based access control and specialized agents for different tasks.

3. **Advanced Search** - Codesearch and websearch provide powerful code discovery capabilities.

4. **Batch Operations** - Multiedit and parallel tool execution improve efficiency.

5. **Revert/Unrevert** - Change history and undo functionality are important for user confidence.

**Recommendation**: Add these features to Phase 2 of the RiceCoder TUI improvement spec to achieve feature parity with OpenCode.

---

## References

- OpenCode Repository: `projects/opencode/`
- OpenCode Main Package: `projects/opencode/packages/opencode/`
- OpenCode TUI: `projects/opencode/packages/opencode/src/cli/cmd/tui/`
- OpenCode Tools: `projects/opencode/packages/opencode/src/tool/`
- OpenCode Session: `projects/opencode/packages/opencode/src/session/`
- OpenCode Agents: `projects/opencode/packages/opencode/src/agent/`

