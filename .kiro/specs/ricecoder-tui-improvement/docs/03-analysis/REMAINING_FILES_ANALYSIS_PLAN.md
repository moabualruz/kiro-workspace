# Remaining Files Analysis Plan

**Date**: December 10, 2025
**Status**: Ready to analyze all remaining files
**Total Remaining**: 83 files

---

## Priority 2 Continued (9 files)

### LSP Integration (4 files)
1. **lsp/client.ts** - LSP client implementation
   - Message connection creation
   - Diagnostics retrieval
   - File notification handling
   - Hover information
   - Symbol searching

2. **lsp/server.ts** - LSP server management
   - Server spawning
   - Root detection
   - Language-specific servers (Deno, TypeScript, etc.)
   - Process management

3. **lsp/language.ts** - Language detection
   - File extension to language mapping
   - 60+ language support
   - Language ID resolution

4. **lsp/index.ts** - LSP integration entry point
   - Client initialization
   - Diagnostics aggregation
   - Hover requests
   - Symbol searching
   - Workspace symbols

### File Operations (5 files)
1. **file/ignore.ts** - Ignore file handling
   - .gitignore parsing
   - Pattern matching
   - File filtering

2. **file/ripgrep.ts** - Ripgrep integration
   - Pattern search
   - File filtering
   - Result formatting

3. **file/time.ts** - File time tracking
   - Modification time tracking
   - Conflict detection
   - File state management

4. **file/watcher.ts** - File watching
   - File change detection
   - Event publishing
   - Directory watching

5. **file/index.ts** - File operations entry point
   - File listing
   - File operations coordination
   - Event management

---

## Priority 3 (54+ files)

### CLI Commands (19 files)
- acp.ts, agent.ts, auth.ts, cmd.ts, export.ts
- generate.ts, github.ts, import.ts, mcp.ts, models.ts
- pr.ts, run.ts, serve.ts, session.ts, stats.ts
- uninstall.ts, upgrade.ts, web.ts, debug/*

### TUI Components (20+ files)
- app.tsx, event.ts, spawn.ts, thread.ts, worker.ts, attach.ts
- component/*.tsx (10 files)
- context/*.tsx (12 files)
- routes/*.tsx (6 files)
- ui/*.tsx (8 files)
- util/*.ts (3 files)

### Tools (10 files)
- patch.ts, webfetch.ts, websearch.ts
- lsp-diagnostics.ts, lsp-hover.ts
- batch.ts, invalid.ts
- status.ts, system.ts, todo.ts

### Session Management (5 files)
- prompt.ts, retry.ts, status.ts, system.ts, todo.ts

### Provider System (5 files)
- provider/provider.ts, auth.ts, models.ts
- models-macro.ts, transform.ts

### Agent System (2 files)
- agent/agent.ts, acp/agent.ts

### Utilities (15 files)
- color.ts, context.ts, defer.ts, eventloop.ts, filesystem.ts
- fn.ts, iife.ts, keybind.ts, lazy.ts, locale.ts
- lock.ts, log.ts, queue.ts, rpc.ts, token.ts

### Other Core (10 files)
- config/config.ts, config/markdown.ts
- project/project.ts, project/bootstrap.ts, project/instance.ts
- project/state.ts, project/vcs.ts
- server/server.ts, server/project.ts, server/tui.ts

### Other Packages (5+)
- Desktop package (Tauri)
- Web package (Astro)
- Console package (Enterprise)
- Plugin package
- SDK package

---

## Analysis Strategy

### For Each File:
1. Read and understand purpose
2. Identify key algorithms
3. Document data structures
4. Map to RiceCoder crates
5. Derive requirements (user, functional, technical)
6. Identify affected areas

### Requirement Types:
- **User Requirements**: What users want to accomplish
- **Functional Requirements**: What the system must do
- **Technical Requirements**: How the system implements it

### Crate Mapping:
- ricecoder-session
- ricecoder-tools
- ricecoder-tui
- ricecoder-lsp
- ricecoder-files
- ricecoder-agents
- ricecoder-providers
- ricecoder-config
- ricecoder-core
- ricecoder-cli
- ricecoder-project
- ricecoder-mcp

---

## Estimated Requirements

**Priority 2 Continued** (9 files):
- LSP Integration: 3-4 requirements
- File Operations: 3-4 requirements
- **Total**: 6-8 requirements

**Priority 3** (54+ files):
- CLI Commands: 8-10 requirements
- TUI Components: 6-8 requirements
- Tools: 4-6 requirements
- Session Management: 3-4 requirements
- Provider System: 2-3 requirements
- Agent System: 2-3 requirements
- Utilities: 2-3 requirements
- Other Core: 3-4 requirements
- Other Packages: 2-3 requirements
- **Total**: 32-44 requirements

**Grand Total**: 38-52 new requirements

---

## Timeline

**Priority 2 Continued**: 2-3 hours
**Priority 3**: 15-20 hours
**Total**: 17-23 hours

---

*Analysis Plan Ready*
*Ready to analyze all remaining files*

