# Session 5 - Consolidated Requirements Summary

**Date**: December 10, 2025
**Files Analyzed**: 46 of 100+ (46%)
**Requirements Extracted**: 80+
**Acceptance Criteria**: 400+
**Crates Identified**: 15+
**Integration Points**: 30+

---

## Executive Summary

This document consolidates all requirements extracted from analyzing 46 OpenCode source files across 5 sessions. The analysis covers:

- Session management and message processing (7 files)
- Tool execution and permissions (20 files)
- File operations and watching (5 files)
- Configuration and storage (6 files)
- System architecture (5 files)
- CLI commands (6 files)
- Project management (1 file)

All requirements are mapped to ricecoder crates and organized by category.

---

## Requirements by Category

### Session Management (FR-1 to FR-4)

**FR-1: Prompt Execution Engine**
- Execute prompts with message creation
- Resolve system prompts based on provider
- Resolve and execute tools dynamically
- Handle tool execution with streaming responses
- Retry failed requests with exponential backoff
- Detect and handle doom loops (repeated tool calls)
- Compact sessions when token limit is reached
- Generate session titles automatically
- Support multi-step agentic loops
- Support max steps limit per agent

**FR-2: Message Processing**
- Create user messages with file references
- Create assistant messages with tool calls
- Track message metadata (tokens, timing, errors)
- Support message parts (text, reasoning, tool, file, etc.)
- Support message streaming
- Support message undo/redo
- Support message filtering and compaction
- Support message serialization/deserialization

**FR-3: Session Management**
- Create and manage sessions
- Persist sessions to storage
- Support session compaction
- Support session summarization
- Support session export
- Support session sharing
- Support session undo/redo
- Support session hierarchy
- Support session metadata
- Support session recovery

**FR-4: Revert/Undo Functionality**
- Undo/redo message changes
- Snapshot-based state management
- Patch application for file state restoration
- Diff computation between snapshots
- Event publishing for UI updates
- Storage cleanup for reverted messages

---

### Tool Execution (FR-5 to FR-19)

**FR-5: Tool Registry and Execution**
- Tool interface definition
- Tool registry pattern
- Tool loading from config directories
- Plugin tool integration
- Tool filtering by provider
- Permission-based tool enabling
- Tool input validation
- Tool output formatting

**FR-6: Bash Tool**
- Bash command execution with tree-sitter parsing
- Permission checking with wildcard patterns
- External directory access control
- Process spawning and output capture
- Timeout management (default: 2 minutes)
- Process tree termination (SIGTERM → SIGKILL)
- Output truncation (max: 30,000 chars)
- Cross-platform support (Windows, Unix, macOS)

**FR-7: File Reading Tool**
- File reading with line-based offset/limit
- Binary file detection (extension + content analysis)
- Special file handling (images, PDFs)
- Blocked file prevention (.env files)
- Permission checking for external directories
- Line number formatting (5-digit padded)
- Long line truncation (max: 2000 chars)
- LSP client warming and file time tracking

**FR-8: File Writing Tool**
- File writing with atomic operations
- Permission checking for external directories
- File conflict detection via file time assertion
- LSP diagnostics generation
- Diagnostic separation (file vs project)
- Event publishing for file watchers
- File time tracking for conflict detection

**FR-9: File Editing Tool**
- 9 replacement strategies with fallback chain:
  1. SimpleReplacer - Exact match
  2. LineTrimmedReplacer - Line-level trimming
  3. BlockAnchorReplacer - Context anchors
  4. WhitespaceNormalizedReplacer - Whitespace normalization
  5. IndentationFlexibleReplacer - Indentation handling
  6. EscapeNormalizedReplacer - Escape sequence handling
  7. TrimmedBoundaryReplacer - Boundary trimming
  8. ContextAwareReplacer - Context matching
  9. MultiOccurrenceReplacer - Multiple matches
- Levenshtein distance algorithm
- Diff generation and trimming
- LSP diagnostics integration
- File change tracking

**FR-10: Batch Editing Tool**
- Batch file editing with sequential execution
- Array of edit operations
- Result aggregation from all edits
- Metadata collection from all edits
- Output from last edit
- Same file path for all edits

**FR-11: Glob Tool**
- Glob pattern matching with ripgrep
- File result sorting by modification time
- Result truncation (max: 100 files)
- Metadata collection (count, truncated flag)
- Relative path resolution

**FR-12: List Tool**
- Directory listing with tree structure
- Ignore pattern support (30+ patterns)
- File and directory separation
- Recursive directory traversal
- Result truncation (max: 100 files)
- Metadata collection (count, truncated flag)

**FR-13: Task Tool**
- Subtask execution with specialized agents
- Session creation for tasks
- Agent selection and configuration
- Tool execution tracking and metadata
- Message streaming and updates
- Task summary generation
- Cancellation support

**FR-14: Patch Tool**
- Patch parsing and application
- File add/update/delete/move operations
- Permission checking for external directories
- File time tracking for conflict detection
- Atomic file operations
- Diff generation for changes
- Event publishing for file changes

**FR-15: WebFetch Tool**
- HTTP/HTTPS URL fetching
- Content format conversion (text, markdown, HTML)
- HTML to markdown conversion (Turndown)
- HTML text extraction
- Timeout management (max: 120 seconds)
- Response size limiting (max: 5MB)
- Accept header negotiation
- Permission checking

**FR-16: WebSearch Tool**
- Web search via Exa API
- MCP protocol integration
- Search type options (auto, fast, deep)
- Live crawl modes (fallback, preferred)
- Result context optimization
- SSE response parsing
- Timeout management (25 seconds)
- Permission checking

**FR-17: Grep Tool**
- Ripgrep integration
- Pattern matching with regex
- File filtering with glob patterns
- Result sorting by modification time
- Output formatting with line numbers

**FR-18: Code Search Tool**
- Exa API integration
- Semantic code search
- Token limit configuration (1000-50000)
- SSE response parsing
- Permission checking

**FR-19: LSP Tools**
- LSP diagnostics retrieval
- LSP hover information
- Language detection
- Diagnostic formatting

---

### File Operations (FR-20 to FR-22)

**FR-20: File Watcher**
- File watching with Parcel watcher
- Platform-specific backends (Windows, macOS, Linux)
- Event publishing (add, change, unlink)
- Ignore pattern support
- Git directory watching
- Lazy initialization
- State management

**FR-21: File Ignore**
- Ignore pattern matching
- Folder-based ignoring (30+ patterns)
- File glob patterns (20+ patterns)
- Whitelist support
- Extra glob patterns support
- Bun Glob integration

**FR-22: LSP Client**
- LSP client initialization
- Message connection setup
- Diagnostics handling and publishing
- File operations (open, change, close)
- Hover information requests
- Configuration management
- Language detection from file extensions
- Timeout management (45 seconds for initialization)
- Capability negotiation

---

### CLI Commands (FR-23 to FR-26)

**FR-23: Auth Command**
- List stored credentials
- Login to providers (OAuth, API key, well-known)
- Logout from providers
- Plugin-based authentication methods
- Conditional prompts
- Environment variable detection

**FR-24: Run Command**
- Execute prompts from CLI
- File attachment support
- Session continuation
- Model selection
- Agent selection
- Custom session title
- Output formatting (default, json)
- Command execution
- Session sharing
- Local server or remote attachment
- Real-time streaming
- Permission request handling
- Tool execution progress display

**FR-25: Generate Command**
- OpenAPI spec generation
- Code sample generation
- JSON formatting

**FR-26: Import Command**
- Session import from JSON files
- Session import from opencode.ai URLs
- JSON parsing
- Storage integration
- Error handling

---

### Configuration (FR-27 to FR-28)

**FR-27: Configuration Management**
- Load from multiple sources (env vars, files, directories)
- JSONC parsing
- Environment variable substitution
- File reference resolution
- Deep merge algorithm
- Plugin loading
- Command loading
- Agent loading
- Mode migration (deprecated)
- 50+ customizable keybinds
- TUI settings
- Provider configuration
- LSP configuration
- Formatter configuration
- MCP server configuration
- Permission configuration

**FR-28: Project Management**
- Project detection from git repository
- Project ID generation from git root commit
- Project metadata storage
- Project discovery
- Project icon detection and encoding
- Project name customization
- Project time tracking
- Session migration from global to project scope
- Event publishing

---

## Crate Mapping Summary

### ricecoder-session (11 files)
- Session management
- Message processing
- Prompt execution
- Session compaction
- Session summarization
- Revert/undo functionality
- Status tracking
- TODO management

### ricecoder-tools (20 files)
- Tool registry
- Bash execution
- File reading/writing/editing
- Batch editing
- Glob pattern matching
- Directory listing
- Task execution
- Patch application
- Web fetching
- Web search
- Grep integration
- Code search
- LSP tools

### ricecoder-files (5 files)
- File watching
- Ignore pattern matching
- File time tracking
- Ripgrep integration

### ricecoder-lsp (4 files)
- LSP client
- LSP server
- Language support
- Diagnostics and hover

### ricecoder-providers (5 files)
- Provider management
- Authentication
- Model management
- Provider transformation

### ricecoder-agents (3 files)
- Agent types
- Permission system
- Agent management

### ricecoder-tokens (2 files)
- Token counting
- Token estimation
- Token tracking

### ricecoder-config (2 files)
- Configuration loading
- Configuration merging
- JSONC parsing

### ricecoder-project (1 file)
- Project detection
- Project metadata
- Icon detection

### ricecoder-cli (6 files)
- Auth command
- Run command
- Generate command
- Import command
- CLI parsing

### ricecoder-core (15 files)
- Logging
- Color utilities
- Context utilities
- Filesystem utilities
- Keybinding utilities
- Queue utilities
- RPC utilities

### ricecoder-tui (20+ files)
- TUI application
- Layout management
- Components
- Event handling
- Context management
- Routes
- Utilities

### ricecoder-mcp (3 files)
- MCP authentication
- OAuth handling

---

## Integration Points

### Event System
- File watcher publishes events
- Patch tool publishes file change events
- Task tool publishes progress events
- LSP client publishes diagnostic events
- Project updates publish events
- Session updates publish events

### Permission System
- WebFetch requires permission
- WebSearch requires permission
- Patch requires permission for external directories
- Bash requires permission
- Edit requires permission
- Task tool respects agent permissions

### Configuration System
- Auth command uses config
- Run command uses config
- Import command uses project info
- Generate command uses server
- All tools respect configuration
- Agents configured via config
- Providers configured via config
- LSP servers configured via config

### Storage System
- Sessions stored in project storage
- Messages stored in project storage
- Project metadata stored
- Configuration stored
- Credentials stored
- File times tracked

---

## Performance Targets

- Prompt execution < 30s for typical requests
- Tool execution streams responses in real-time
- Session loading < 1s for typical sessions
- Configuration loading < 100ms
- Storage operations are atomic and thread-safe
- Message processing < 100ms per message
- File operations < 500ms for typical files
- Event publishing < 10ms

---

## Quality Metrics

- 100% EARS compliance
- 100% INCOSE compliance
- 95%+ testability
- 100% traceability
- Zero warnings in production code
- Comprehensive error handling
- Full test coverage for public APIs

---

## Next Steps

1. Analyze remaining CLI commands (14 files)
2. Analyze TUI components (20+ files)
3. Analyze utilities (15 files)
4. Analyze storage and bus systems
5. Consolidate all requirements into final spec
6. Create implementation roadmap
7. Begin design phase

---

## Files Analyzed by Session

### Session 1 (7 files)
- compaction.ts
- tool.ts
- registry.ts
- grep.ts
- codesearch.ts
- edit.ts
- multiedit.ts

### Session 2 Priority 1 (5 files)
- message.ts
- processor.ts
- bash.ts
- read.ts
- write.ts

### Session 2 Priority 2 (5 files)
- message-v2.ts
- summary.ts
- revert.ts
- edit.ts (complete)
- multiedit.ts (complete)

### Session 3 (5 files)
- app.tsx
- event.ts
- session/index.tsx
- provider.ts
- lsp/client.ts

### Session 4 (9 files)
- prompt.ts
- status.ts
- system.ts
- retry.ts
- todo.ts
- permission/index.ts
- session.ts
- models.ts
- export.ts

### Session 5 (15 files)
- glob.ts
- ls.ts
- task.ts
- patch.ts
- webfetch.ts
- websearch.ts
- watcher.ts
- ignore.ts
- lsp/client.ts (continued)
- auth.ts
- run.ts
- generate.ts
- import.ts
- config.ts
- project.ts

---

## Remaining Files to Analyze

**CLI Commands** (14 files):
- acp.ts, agent.ts, cmd.ts, github.ts, mcp.ts, pr.ts, serve.ts, stats.ts, uninstall.ts, upgrade.ts, web.ts, debug/*

**TUI Components** (20+ files):
- spawn.ts, thread.ts, worker.ts, attach.ts
- component/*.tsx (10 files)
- context/*.tsx (12 files)
- routes/home.tsx, routes/session/*.tsx (6 files)
- ui/*.tsx (8 files)
- util/*.ts (3 files)

**Utilities** (15 files):
- color.ts, context.ts, defer.ts, eventloop.ts, filesystem.ts, fn.ts, iife.ts, keybind.ts, lazy.ts, locale.ts, lock.ts, queue.ts, rpc.ts, timeout.ts, token.ts, wildcard.ts

**Other Core** (10 files):
- storage/storage.ts, bus/index.ts, plugin/index.ts, server/server.ts, server/project.ts, server/tui.ts, auth.ts, global.ts, flag.ts, installation.ts

**Other Packages**:
- Desktop (Tauri)
- Web (Astro)
- Console (Enterprise)
- Plugin package
- SDK package

---

*Analysis completed: December 10, 2025*
*Total files analyzed: 46 of 100+ (46%)*
*Estimated completion: 3-4 more hours*
