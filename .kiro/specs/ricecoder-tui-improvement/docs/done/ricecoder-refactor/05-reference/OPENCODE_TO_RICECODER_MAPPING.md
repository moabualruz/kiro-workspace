# OpenCode to RiceCoder Crate Mapping

**Date**: December 10, 2025
**Purpose**: Map OpenCode components to RiceCoder crates for implementation

---

## Crate Relationship Matrix

### ricecoder-session

**OpenCode Source Files**:
- `src/session/compaction.ts` → Compaction module
- `src/session/message-v2.ts` → Message types
- `src/session/message.ts` → Message handling
- `src/session/processor.ts` → Message processing
- `src/session/prompt.ts` → Prompt management
- `src/session/status.ts` → Status tracking
- `src/session/system.ts` → System prompts
- `src/session/summary.ts` → Session summarization
- `src/session/retry.ts` → Retry logic
- `src/session/revert.ts` → Revert functionality
- `src/session/todo.ts` → TODO management

**RiceCoder Modules**:
```
ricecoder-session/
├── src/
│   ├── lib.rs
│   ├── compaction.rs          # Token optimization
│   ├── message.rs             # Message types & handling
│   ├── processor.rs           # Message processing
│   ├── prompt.rs              # Prompt management
│   ├── status.rs              # Status tracking
│   ├── summary.rs             # Session summarization
│   ├── revert.rs              # Undo/redo functionality
│   ├── storage.rs             # Session persistence
│   └── models.rs              # Data models
└── Cargo.toml
```

**Key Algorithms**:
- Session compaction (3-phase: detect, prune, summarize)
- Token counting and tracking
- Message processing pipeline
- Revert/unrevert state management

---

### ricecoder-tools

**OpenCode Source Files**:
- `src/tool/tool.ts` → Tool interface
- `src/tool/registry.ts` → Tool registry
- `src/tool/bash.ts` → Bash execution
- `src/tool/read.ts` → File reading
- `src/tool/write.ts` → File writing
- `src/tool/edit.ts` → File editing (9 strategies)
- `src/tool/multiedit.ts` → Batch editing
- `src/tool/glob.ts` → File globbing
- `src/tool/grep.ts` → Pattern search
- `src/tool/ls.ts` → Directory listing
- `src/tool/task.ts` → Task management
- `src/tool/todo.ts` → TODO tracking
- `src/tool/patch.ts` → Patch application
- `src/tool/webfetch.ts` → Web fetching
- `src/tool/websearch.ts` → Web search
- `src/tool/codesearch.ts` → Code search
- `src/tool/lsp-diagnostics.ts` → LSP diagnostics
- `src/tool/lsp-hover.ts` → LSP hover
- `src/tool/batch.ts` → Batch operations
- `src/tool/invalid.ts` → Error handling

**RiceCoder Modules**:
```
ricecoder-tools/
├── src/
│   ├── lib.rs
│   ├── registry.rs            # Tool registry
│   ├── executor.rs            # Tool execution
│   ├── bash.rs                # Bash tool
│   ├── read.rs                # Read tool
│   ├── write.rs               # Write tool
│   ├── edit.rs                # Edit tool (9 strategies)
│   ├── multiedit.rs           # Batch edit
│   ├── glob.rs                # Glob tool
│   ├── grep.rs                # Grep tool
│   ├── ls.rs                  # List tool
│   ├── task.rs                # Task tool
│   ├── todo.rs                # TODO tool
│   ├── patch.rs               # Patch tool
│   ├── webfetch.rs            # Web fetch
│   ├── websearch.rs           # Web search
│   ├── codesearch.rs          # Code search
│   ├── lsp.rs                 # LSP tools
│   ├── batch.rs               # Batch operations
│   ├── models.rs              # Tool types
│   └── error.rs               # Error handling
└── Cargo.toml
```

**Key Algorithms**:
- Tool registry pattern
- Parallel tool execution
- File editing with 9 fallback strategies
- Levenshtein distance matching
- Permission-based tool access

---

### ricecoder-agents

**OpenCode Source Files**:
- `src/agent/agent.ts` → Agent types
- `src/acp/agent.ts` → ACP agent
- `src/permission/index.ts` → Permission system

**RiceCoder Modules**:
```
ricecoder-agents/
├── src/
│   ├── lib.rs
│   ├── agent.rs               # Agent types (build, plan, general)
│   ├── permissions.rs         # Permission system
│   ├── manager.rs             # Agent management
│   └── models.rs              # Agent data models
└── Cargo.toml
```

**Key Algorithms**:
- Agent type definitions
- Permission-based access control
- Agent switching logic
- Capability management

---

### ricecoder-tokens

**OpenCode Source Files**:
- `src/util/token.ts` → Token utilities
- `src/session/compaction.ts` → Token counting (part of)

**RiceCoder Modules**:
```
ricecoder-tokens/
├── src/
│   ├── lib.rs
│   ├── counter.rs             # Token counting
│   ├── estimator.rs           # Token estimation
│   ├── tracker.rs             # Token tracking
│   └── models.rs              # Token types
└── Cargo.toml
```

**Key Algorithms**:
- Token estimation (4 chars per token)
- Token counting from text
- Token tracking across messages
- Overflow detection

---

### ricecoder-providers

**OpenCode Source Files**:
- `src/provider/provider.ts` → Provider management
- `src/provider/auth.ts` → Authentication
- `src/provider/models.ts` → Model management
- `src/provider/models-macro.ts` → Model macros
- `src/provider/transform.ts` → Provider transformation

**RiceCoder Modules**:
```
ricecoder-providers/
├── src/
│   ├── lib.rs
│   ├── provider.rs            # Provider types
│   ├── auth.rs                # Authentication
│   ├── models.rs              # Model management
│   ├── transform.rs           # Provider transformation
│   └── models.rs              # Provider data models
└── Cargo.toml
```

**Key Algorithms**:
- Multi-provider support
- Model capability detection
- Provider transformation
- Authentication handling

---

### ricecoder-lsp

**OpenCode Source Files**:
- `src/lsp/client.ts` → LSP client
- `src/lsp/server.ts` → LSP server
- `src/lsp/language.ts` → Language support
- `src/lsp/index.ts` → LSP integration
- `src/tool/lsp-diagnostics.ts` → Diagnostics tool
- `src/tool/lsp-hover.ts` → Hover tool

**RiceCoder Modules**:
```
ricecoder-lsp/
├── src/
│   ├── lib.rs
│   ├── client.rs              # LSP client
│   ├── server.rs              # LSP server
│   ├── language.rs            # Language support
│   ├── diagnostics.rs         # Diagnostics
│   ├── hover.rs               # Hover information
│   └── models.rs              # LSP types
└── Cargo.toml
```

**Key Algorithms**:
- LSP client/server communication
- Language detection
- Diagnostics retrieval
- Hover information

---

### ricecoder-files

**OpenCode Source Files**:
- `src/file/ignore.ts` → Ignore file handling
- `src/file/ripgrep.ts` → Ripgrep integration
- `src/file/time.ts` → File time tracking
- `src/file/watcher.ts` → File watching
- `src/file/index.ts` → File operations

**RiceCoder Modules**:
```
ricecoder-files/
├── src/
│   ├── lib.rs
│   ├── ignore.rs              # Ignore file handling
│   ├── ripgrep.rs             # Ripgrep integration
│   ├── watcher.rs             # File watching
│   ├── time.rs                # File time tracking
│   └── models.rs              # File types
└── Cargo.toml
```

**Key Algorithms**:
- Ignore file parsing
- Ripgrep integration
- File watching
- File time tracking

---

### ricecoder-tui

**OpenCode Source Files**:
- `src/cli/cmd/tui/app.tsx` → Main TUI app
- `src/cli/cmd/tui/event.ts` → Event handling
- `src/cli/cmd/tui/spawn.ts` → Process spawning
- `src/cli/cmd/tui/thread.ts` → Threading
- `src/cli/cmd/tui/worker.ts` → Worker threads
- `src/cli/cmd/tui/attach.ts` → Session attachment
- `src/cli/cmd/tui/component/*.tsx` → UI components
- `src/cli/cmd/tui/context/*.tsx` → Context management
- `src/cli/cmd/tui/routes/*.tsx` → Routes
- `src/cli/cmd/tui/ui/*.tsx` → UI dialogs
- `src/cli/cmd/tui/util/*.ts` → Utilities

**RiceCoder Modules**:
```
ricecoder-tui/
├── src/
│   ├── lib.rs
│   ├── app.rs                 # Main TUI app
│   ├── layout.rs              # Layout management
│   ├── components/
│   │   ├── banner.rs
│   │   ├── chat.rs
│   │   ├── input.rs
│   │   ├── sidebar.rs
│   │   ├── status_bar.rs
│   │   └── dialogs.rs
│   ├── events.rs              # Event handling
│   ├── context.rs             # Context management
│   ├── routes.rs              # Route management
│   ├── util.rs                # Utilities
│   └── models.rs              # TUI types
└── Cargo.toml
```

**Key Algorithms**:
- TUI layout management
- Event handling
- Component rendering
- Context management

---

### ricecoder-config

**OpenCode Source Files**:
- `src/config/config.ts` → Configuration
- `src/config/markdown.ts` → Markdown config

**RiceCoder Modules**:
```
ricecoder-config/
├── src/
│   ├── lib.rs
│   ├── config.rs              # Configuration management
│   ├── markdown.rs            # Markdown parsing
│   └── models.rs              # Config types
└── Cargo.toml
```

**Key Algorithms**:
- Configuration loading
- Configuration validation
- Markdown parsing

---

### ricecoder-core

**OpenCode Source Files**:
- `src/util/log.ts` → Logging
- `src/util/color.ts` → Color utilities
- `src/util/context.ts` → Context utilities
- `src/util/defer.ts` → Defer utilities
- `src/util/eventloop.ts` → Event loop
- `src/util/filesystem.ts` → Filesystem utilities
- `src/util/fn.ts` → Function utilities
- `src/util/iife.ts` → IIFE utilities
- `src/util/keybind.ts` → Keybinding utilities
- `src/util/lazy.ts` → Lazy loading
- `src/util/locale.ts` → Locale utilities
- `src/util/lock.ts` → Lock utilities
- `src/util/queue.ts` → Queue utilities
- `src/util/rpc.ts` → RPC utilities
- `src/util/timeout.ts` → Timeout utilities
- `src/util/token.ts` → Token utilities
- `src/util/wildcard.ts` → Wildcard utilities

**RiceCoder Modules**:
```
ricecoder-core/
├── src/
│   ├── lib.rs
│   ├── logging.rs             # Logging utilities
│   ├── color.rs               # Color utilities
│   ├── context.rs             # Context utilities
│   ├── filesystem.rs          # Filesystem utilities
│   ├── keybind.rs             # Keybinding utilities
│   ├── queue.rs               # Queue utilities
│   ├── rpc.rs                 # RPC utilities
│   └── models.rs              # Core types
└── Cargo.toml
```

**Key Algorithms**:
- Logging infrastructure
- Color management
- Context handling
- Filesystem operations

---

### ricecoder-cli

**OpenCode Source Files**:
- `src/cli/cmd/acp.ts` → ACP command
- `src/cli/cmd/agent.ts` → Agent command
- `src/cli/cmd/auth.ts` → Auth command
- `src/cli/cmd/cmd.ts` → Command execution
- `src/cli/cmd/export.ts` → Export command
- `src/cli/cmd/generate.ts` → Generate command
- `src/cli/cmd/github.ts` → GitHub command
- `src/cli/cmd/import.ts` → Import command
- `src/cli/cmd/mcp.ts` → MCP command
- `src/cli/cmd/models.ts` → Models command
- `src/cli/cmd/pr.ts` → PR command
- `src/cli/cmd/run.ts` → Run command
- `src/cli/cmd/serve.ts` → Serve command
- `src/cli/cmd/session.ts` → Session command
- `src/cli/cmd/stats.ts` → Stats command
- `src/cli/cmd/uninstall.ts` → Uninstall command
- `src/cli/cmd/upgrade.ts` → Upgrade command
- `src/cli/cmd/web.ts` → Web command

**RiceCoder Modules**:
```
ricecoder-cli/
├── src/
│   ├── lib.rs
│   ├── commands/
│   │   ├── agent.rs
│   │   ├── auth.rs
│   │   ├── export.rs
│   │   ├── generate.rs
│   │   ├── github.rs
│   │   ├── import.rs
│   │   ├── models.rs
│   │   ├── session.rs
│   │   ├── stats.rs
│   │   └── ...
│   ├── parser.rs              # CLI parsing
│   └── models.rs              # CLI types
└── Cargo.toml
```

**Key Algorithms**:
- CLI command parsing
- Command execution
- Argument handling

---

### ricecoder-mcp

**OpenCode Source Files**:
- `src/mcp/auth.ts` → MCP authentication
- `src/mcp/oauth-provider.ts` → OAuth provider
- `src/mcp/oauth-callback.ts` → OAuth callback

**RiceCoder Modules**:
```
ricecoder-mcp/
├── src/
│   ├── lib.rs
│   ├── auth.rs                # MCP authentication
│   ├── oauth.rs               # OAuth handling
│   └── models.rs              # MCP types
└── Cargo.toml
```

**Key Algorithms**:
- MCP authentication
- OAuth flow handling

---

### ricecoder-project

**OpenCode Source Files**:
- `src/project/project.ts` → Project management
- `src/project/bootstrap.ts` → Project bootstrap
- `src/project/instance.ts` → Project instance
- `src/project/state.ts` → Project state
- `src/project/vcs.ts` → Version control

**RiceCoder Modules**:
```
ricecoder-project/
├── src/
│   ├── lib.rs
│   ├── project.rs             # Project management
│   ├── bootstrap.rs           # Project bootstrap
│   ├── instance.rs            # Project instance
│   ├── state.rs               # Project state
│   ├── vcs.rs                 # Version control
│   └── models.rs              # Project types
└── Cargo.toml
```

**Key Algorithms**:
- Project initialization
- Project state management
- Version control integration

---

## Dependency Graph

```
ricecoder-tui
  ├── ricecoder-session
  │   ├── ricecoder-tokens
  │   ├── ricecoder-providers
  │   └── ricecoder-config
  ├── ricecoder-tools
  │   ├── ricecoder-files
  │   ├── ricecoder-lsp
  │   ├── ricecoder-providers
  │   └── ricecoder-agents
  ├── ricecoder-agents
  │   └── ricecoder-config
  ├── ricecoder-project
  │   ├── ricecoder-files
  │   └── ricecoder-config
  └── ricecoder-core

ricecoder-cli
  ├── ricecoder-tui
  ├── ricecoder-session
  ├── ricecoder-tools
  ├── ricecoder-agents
  ├── ricecoder-project
  └── ricecoder-core
```

---

## Implementation Priority

### Phase 1 (Months 1-3)
1. ricecoder-core (utilities)
2. ricecoder-config (configuration)
3. ricecoder-tokens (token management)
4. ricecoder-providers (model support)
5. ricecoder-session (session management)
6. ricecoder-tools (tool system)
7. ricecoder-agents (agent system)
8. ricecoder-files (file operations)
9. ricecoder-tui (TUI interface)

### Phase 2 (Months 4-6)
1. ricecoder-lsp (LSP integration)
2. ricecoder-project (project management)
3. ricecoder-cli (CLI commands)

### Phase 3 (Months 7+)
1. ricecoder-mcp (MCP support)
2. Desktop/Web clients

---

*Mapping created: December 10, 2025*
*Status: Ready for detailed file analysis*
