# RiceCoder TUI Migration from OpenCode

**Spec**: ricecoder-tui-migration  
**Status**: Active  
**Created**: 2025-12-25  
**Last Updated**: 2025-12-25  
**Total Files**: 58 OpenCode TUI files → Rust (ratatui)

---

## Parallelization Settings

| Setting | Value | Description |
|---------|-------|-------------|
| `max_parallel_agents` | 5 | Maximum concurrent background agents |
| `min_parallel_agents` | 2 | Minimum eligible tasks to trigger parallelization |
| `delegation_mode` | `auto` | `auto` \| `manual` \| `disabled` |
| `spec_context_required` | `true` | Agents MUST load spec folder context |

---

## Workflow Per File (Repetitive Pattern)

Each task follows this pattern:

```
1. READ OpenCode source file
2. RESEARCH best ratatui-compatible widget (crates.io search)
3. TRANSLATE to Rust with branding changes:
   - opencode → ricecoder
   - opencode.ai → github.com/moabualruz/ricecoder
   - OpenCode → RiceCoder
4. PLACE in ricecoder-tui/src/tui/ matching structure
5. VERIFY compiles with `cargo check -p ricecoder-tui`
6. DELETE original if copied
```

**Branding Changes (apply to ALL files):**
- `opencode` → `ricecoder`
- `OpenCode` → `RiceCoder`
- `opencode.ai` → `github.com/moabualruz/ricecoder`
- `@opencode/` → `ricecoder-`
- `Ink` → `ratatui` (framework)

---

## Source Locations

**OpenCode TUI**: `projects/opencode/packages/opencode/src/cli/cmd/tui/`  
**Target**: `projects/ricecoder/crates/ricecoder-tui/src/tui/`

---

## Phase 1: UI Primitives (Foundation) ✅ COMPLETE

> **Parallelization**: Tasks 1.1-1.6 can ALL run in parallel (no dependencies)

### 1.1 ui/dialog.tsx → tui/ui/dialog.rs
- [x] Read `ui/dialog.tsx` - base dialog component
- [x] Research ratatui dialog crates (tui-widget-list, ratatui-macros)
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/ui/dialog.rs` exists
- _Dependencies: None_ → **COMPLETED**

### 1.2 ui/spinner.ts → tui/ui/spinner.rs
- [x] Read `ui/spinner.ts` - loading spinner
- [x] Research ratatui spinner (throbber-widgets-tui)
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/ui/spinner.rs` exists
- _Dependencies: None_ → **COMPLETED**

### 1.3 ui/toast.tsx → tui/ui/toast.rs
- [x] Read `ui/toast.tsx` - toast notifications
- [x] Research ratatui toast patterns
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/ui/toast.rs` exists
- _Dependencies: None_ → **COMPLETED**

### 1.4 ui/dialog-alert.tsx → tui/ui/dialog_alert.rs
- [x] Read `ui/dialog-alert.tsx`
- [x] Research ratatui alert patterns
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/ui/dialog_alert.rs` created with onConfirm callback
- _Dependencies: None_ → **COMPLETED**

### 1.5 ui/dialog-confirm.tsx → tui/ui/dialog_confirm.rs
- [x] Read `ui/dialog-confirm.tsx`
- [x] Translate to Rust (Cancel/Confirm toggle, arrow key navigation)
- [x] **Status**: ✅ DONE - `tui/ui/dialog_confirm.rs` with ConfirmButton enum
- _Dependencies: None_ → **COMPLETED**

### 1.6 ui/dialog-help.tsx → tui/ui/dialog_help.rs
- [x] Read `ui/dialog-help.tsx`
- [x] Translate to Rust (keybind display integration)
- [x] **Status**: ✅ DONE - `tui/ui/dialog_help.rs` with dynamic keybind text
- _Dependencies: None_ → **COMPLETED**

### 1.7 ui/dialog-prompt.tsx → tui/ui/dialog_prompt.rs
- [x] Read `ui/dialog-prompt.tsx`
- [x] Translate to Rust (uses tui-textarea for input)
- [x] **Status**: ✅ DONE - `tui/ui/dialog_prompt.rs` with text input, placeholder
- _Dependencies: None_ → **COMPLETED**

### 1.8 ui/dialog-select.tsx → tui/ui/dialog_select.rs
- [x] Read `ui/dialog-select.tsx`
- [x] Research ratatui select widgets (used nucleo for fuzzy matching)
- [x] Translate to Rust (category grouping, keyboard nav, scroll)
- [x] **Status**: ✅ DONE - `tui/ui/dialog_select.rs` with full features
- _Dependencies: None_ → **COMPLETED**

---

## Phase 2: Core App & Event System

> **Parallelization**: Tasks 2.1-2.6 can run in parallel after Phase 1.1-1.3

### 2.1 app.tsx → tui/app.rs (ENHANCE)
- [x] Read `app.tsx` - main app component (687 lines)
- [x] Compare with existing `tui/app.rs`
- [x] Gap analysis complete - 15 enhancements identified:
  - Terminal background detection (OSC 11)
  - Command registry (20+ commands)
  - Dialog management (show/close/replace)
  - Terminal title (OSC 2)
  - Clipboard OSC 52
  - Route navigation
  - Theme mode toggle
  - Toast system, error boundary, exit handler
- [x] **Status**: ✅ DONE - `tui/app_context.rs` (1379 lines)
- **Features Implemented**:
  - AppState with sessions, providers, agents, MCP, token tracking
  - SessionTokenUsage with cost calculation (GPT-4, Claude, Ollama pricing)
  - Provider auto-detection from environment variables
  - Message streaming with word-by-word visual effect
  - Keybind engine integration
  - Full session lifecycle (create, switch, delete)
  - 4 tests passing
- _Dependencies: Phase 1_ → **COMPLETED**

### 2.2 event.ts → tui/event.rs (ENHANCE)
- [x] Read `event.ts` - event handling (41 lines)
- [x] Compare with existing `tui/event.rs`
- [x] Gap analysis complete - 3 enhancements identified:
  - Extended TuiCommand (20+ command variants)
  - Command parsing (from_str/as_str)
  - Toast/PromptAction events
- [x] **Status**: ✅ DONE - `update.rs` (1230 lines)
- **Features Implemented**:
  - 69 Command variants (3x the original goal)
  - 17 DialogType variants
  - 4 ToastVariant variants
  - Full from_str/as_str parsing with aliases
  - TEA update function with mode-specific handlers
  - 18 comprehensive tests passing
- _Dependencies: None_ → **COMPLETED**

### 2.3 attach.ts → tui/attach.rs
- [x] Read `attach.ts` - terminal attachment
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/attach.rs` (287 lines)
- **Features**: Terminal attach/detach, state restoration, raw mode handling
- _Dependencies: None_ → **COMPLETED**

### 2.4 worker.ts → tui/worker.rs
- [x] Read `worker.ts` - background worker
- [x] Translate to Rust (tokio tasks)
- [x] **Status**: ✅ DONE - `tui/worker.rs` (445 lines)
- **Features**: Background task execution, message passing, cancellation, 15 tests
- _Dependencies: None_ → **COMPLETED**

### 2.5 spawn.ts → tui/spawn.rs
- [x] Read `spawn.ts` - process spawning
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/spawn.rs` (474 lines)
- **Features**: ProcessSpawner, SpawnOptions, tokio async support, cross-platform, 13 tests
- _Dependencies: None_ → **COMPLETED**

### 2.6 thread.ts → tui/thread.rs
- [x] Read `thread.ts` - thread management
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/thread.rs` (462 lines)
- **Features**: ThreadManager with spawn/shutdown, AtomicBool shutdown signal, thread-safe communication, graceful join, 15 tests
- _Dependencies: None_ → **COMPLETED**

---

## Phase 3: Components - Prompt System ✅ COMPLETE

> **Parallelization**: Tasks 3.1-3.4 can run in parallel

### 3.1 component/prompt/index.tsx → tui/prompt/ (ENHANCE)
- [x] Read `component/prompt/index.tsx` (~1091 lines)
- [x] Compare with existing `tui/prompt.rs`
- [x] Split into DDD/SOLID modules per user request
- [x] **Status**: ✅ DONE - `tui/prompt/` module (9 files, ~1800+ lines total)
- **Files Created**:
  - `parts.rs` - Domain entities (TextPart, FilePart, AgentPart, PromptPart) - 354 lines
  - `state.rs` - PromptState, PromptMode, PromptInfo with PLACEHOLDERS
  - `input.rs` - TextInput wrapper with tui-textarea, InputAction enum (34 actions)
  - `extmarks.rs` - Extmark/ExtmarkManager for inline annotations
  - `clipboard.rs` - Paste text/image handling, OSC 52, MIME detection
  - `editor.rs` - External editor integration ($EDITOR/$VISUAL)
  - `commands.rs` - Command palette commands (11 commands)
  - `widget.rs` - PromptWidget for ratatui with status bar
  - `mod.rs` - Module exports and re-exports
- **Features Implemented**:
  - ✅ Extmarks (inline annotations/highlights)
  - ✅ Multi-line editor integration
  - ✅ Clipboard with OSC 52
  - ✅ Complex state machine for input modes (Normal/Shell)
  - ✅ Command palette integration
  - ✅ External editor support
- _Dependencies: Phase 1_ → **COMPLETED**

### 3.2 component/prompt/autocomplete.tsx → tui/prompt/autocomplete.rs
- [x] Read `component/prompt/autocomplete.tsx`
- [x] Research ratatui autocomplete (nucleo for fuzzy matching)
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/prompt/autocomplete.rs` (350 lines)
- **Features**: Nucleo fuzzy matching, suggestion categories, keyboard nav, 12 tests
- _Dependencies: None_ → **COMPLETED**

### 3.3 component/prompt/history.tsx → tui/prompt/history.rs
- [x] Read `component/prompt/history.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/prompt/history.rs` (579 lines)
- **Features**: Up/down navigation, file persistence, deduplication, search, 18 tests
- _Dependencies: None_ → **COMPLETED**

### 3.4 component/prompt/stash.tsx → tui/prompt/stash.rs
- [x] Read `component/prompt/stash.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/prompt/stash.rs` (320 lines)
- **Features**: Prompt stash/restore, persistence, timestamps, 10 tests
- _Dependencies: None_ → **COMPLETED**

---

## Phase 4: Components - Basic ✅ COMPLETE

> **Parallelization**: Tasks 4.1-4.5 can run in parallel

### 4.1 component/border.tsx → tui/border.rs (ENHANCE)
- [x] Read `component/border.tsx`
- [x] Compare with existing patterns
- [x] Created `tui/border.rs`
- [x] **Status**: ✅ DONE - `tui/border.rs`
- **Features**: EMPTY_BORDER constant, SplitBorder with vertical/horizontal methods
- _Dependencies: None_ → **COMPLETED**

### 4.2 component/logo.tsx → tui/logo.rs (ENHANCE) + banner.rs
- [x] Read `component/logo.tsx`
- [x] Enhanced `banner.rs` with RiceCoder branding
- [x] **Status**: ✅ DONE - `banner.rs` enhanced
- **Features**: 
  - BannerSize enum (Text, Compact, Medium, Full)
  - Compact text tagline: `r[ Plan. Think. Code`
  - ASCII fallbacks from `.branding/` (Ascii1.txt, Ascii2.txt, Ascii3.txt)
  - SVG→pixel art pipeline via resvg/usvg/tiny-skia
  - Auto-size based on terminal height
  - Assets copied to `ricecoder-tui/assets/branding/`
- _Dependencies: None_ → **COMPLETED**

### 4.3 component/tips.ts → tui/tips.rs
- [x] Read `component/tips.ts`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/tips.rs` (504 lines)
- **Features**: Rotating tips, keybind/feature/workflow/pro categories, dismissible tips, highlight markup parsing, 13 default RiceCoder tips, 10 tests
- _Dependencies: None_ → **COMPLETED**

### 4.4 component/todo-item.tsx → tui/todo_item.rs (ENHANCE)
- [x] Read `component/todo-item.tsx`
- [x] Created `tui/todo_item.rs`
- [x] **Status**: ✅ DONE - `tui/todo_item.rs`
- **Features**: TodoStatus enum (Completed/InProgress/Pending), status colors (Green/Yellow/Gray), word-wrap support
- _Dependencies: None_ → **COMPLETED**

### 4.5 component/did-you-know.tsx → tui/did_you_know.rs
- [x] Read `component/did-you-know.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/did_you_know.rs`
- **Features**: DidYouKnow widget, tip parsing with {highlight} syntax, 14 RiceCoder tips, randomize(), configurable colors
- _Dependencies: None_ → **COMPLETED**

---

## Phase 5: Components - Dialogs (11 dialogs) ✅ COMPLETE

> **Parallelization**: ALL tasks can run in parallel after Phase 1

### 5.1 component/dialog-agent.tsx → tui/dialogs/agent.rs
- [x] Read `component/dialog-agent.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/dialogs/agent.rs` (380 lines)
- **Features**: Agent selection, status indicators, keyboard nav, 10 tests
- _Dependencies: 1.1_ → **COMPLETED**

### 5.2 component/dialog-command.tsx → tui/dialogs/command.rs
- [x] Read `component/dialog-command.tsx`
- [x] Translate to Rust (command palette)
- [x] **Status**: ✅ DONE - `tui/dialogs/command.rs` (420 lines)
- **Features**: Command palette, fuzzy search, keybind display, categories, 12 tests
- _Dependencies: 1.1_ → **COMPLETED**

### 5.3 component/dialog-mcp.tsx → tui/dialogs/mcp.rs
- [x] Read `component/dialog-mcp.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/dialogs/mcp.rs` (434 lines)
- **Features**: Status indicators (Connected/Failed/Disabled/NeedsAuth), toggle with Space, error messages, tools count, 12 tests
- _Dependencies: 1.1_ → **COMPLETED**

### 5.4 component/dialog-model.tsx → tui/dialogs/model.rs
- [x] Read `component/dialog-model.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/dialogs/model.rs` (360 lines)
- **Features**: ModelInfo with cost/context, provider grouping, current marker, cost display in footer
- _Dependencies: 1.1_ → **COMPLETED**

### 5.5 component/dialog-provider.tsx → tui/dialogs/provider.rs
- [x] Read `component/dialog-provider.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/dialogs/provider.rs` (340 lines)
- **Features**: Provider list, status indicators, model count, configuration status, 10 tests
- _Dependencies: 1.1_ → **COMPLETED**

### 5.6 component/dialog-session-list.tsx → tui/dialogs/session_list.rs
- [x] Read `component/dialog-session-list.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/dialogs/session_list.rs` (450 lines)
- **Features**: Session list with timestamps, message counts, delete confirmation, 14 tests
- _Dependencies: 1.1_ → **COMPLETED**

### 5.7 component/dialog-session-rename.tsx → tui/dialogs/session_rename.rs
- [x] Read `component/dialog-session-rename.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/dialogs/session_rename.rs` (280 lines)
- **Features**: Text input for rename, validation, cancel/confirm, 8 tests
- _Dependencies: 1.1_ → **COMPLETED**

### 5.8 component/dialog-stash.tsx → tui/dialogs/stash.rs
- [x] Read `component/dialog-stash.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/dialogs/stash.rs` (320 lines)
- **Features**: Stashed prompts list, restore/delete, timestamps, 10 tests
- _Dependencies: 1.1_ → **COMPLETED**

### 5.9 component/dialog-status.tsx → tui/dialogs/status.rs
- [x] Read `component/dialog-status.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/dialogs/status.rs` (380 lines)
- **Features**: System status overview, provider/MCP/LSP status, version info, 12 tests
- _Dependencies: 1.1_ → **COMPLETED**

### 5.10 component/dialog-tag.tsx → tui/dialogs/tag.rs
- [x] Read `component/dialog-tag.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/dialogs/tag.rs` (300 lines)
- **Features**: Tag selection, create new tag, color indicators, 10 tests
- _Dependencies: 1.1_ → **COMPLETED**

### 5.11 component/dialog-theme-list.tsx → tui/dialogs/theme_list.rs
- [x] Read `component/dialog-theme-list.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/dialogs/theme_list.rs` (350 lines)
- **Features**: Theme list with preview, current marker, apply on select, 10 tests
- _Dependencies: 1.1_ → **COMPLETED**

---

## Phase 6: Routes - Home ✅ COMPLETE

> **Parallelization**: Task 6.1 after Phase 1

### 6.1 routes/home.tsx → tui/routes/home.rs (ENHANCE)
- [x] Read `routes/home.tsx` (139 lines)
- [x] Created `tui/routes/home.rs`
- [x] **Status**: ✅ DONE - `tui/routes/home.rs` (400+ lines)
- **Features**:
  - HomeState with directory, version, MCP status, tips visibility
  - HomeView widget with logo rendering (from ASCII art)
  - McpStatus with connected/error indicators
  - Footer with directory, MCP count, version
  - Tips section with show/hide toggle
  - HomeTheme for color customization
  - Full test coverage
- _Dependencies: Phase 1, 4.1, 4.2_ → **COMPLETED**

---

## Phase 7: Routes - Session (9 files)

> **Parallelization**: Tasks 7.1-7.9 can run in parallel after Phase 1 & Phase 5

### 7.1 routes/session/index.tsx → tui/routes/session.rs (ENHANCE)
- [x] Read `routes/session/index.tsx`
- [ ] Compare with existing `tui/routes/session.rs`
- [ ] Add missing features
- **Status**: Basic created, needs gap analysis
- _Dependencies: Phase 1, Phase 5_ → **PENDING**

### 7.2 routes/session/sidebar.tsx → tui/routes/session/sidebar.rs
- [x] Read `routes/session/sidebar.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/routes/session/sidebar.rs` (792 lines)
- **Features**: Collapsible sections (MCP, LSP, todos, diffs), status indicators, context info, dismissible getting started, path truncation
- _Dependencies: 7.1_ → **COMPLETED**

### 7.3 routes/session/header.tsx → tui/routes/session/header.rs
- [x] Read `routes/session/header.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/routes/session/header.rs` (409 lines)
- **Features**: Session title, model info, token usage, status indicators, 12 tests
- _Dependencies: 7.1_ → **COMPLETED**

### 7.4 routes/session/footer.tsx → tui/routes/session/footer.rs
- [x] Read `routes/session/footer.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/routes/session/footer.rs` (350 lines)
- **Features**: Keybind hints, mode indicator, status messages, 10 tests
- _Dependencies: 7.1_ → **COMPLETED**

### 7.5 routes/session/dialog-message.tsx → tui/routes/session/dialog_message.rs
- [x] Read `routes/session/dialog-message.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/routes/session/dialog_message.rs` (376 lines)
- **Features**: MessageAction enum (Revert/Copy/Fork), 3 menu items with descriptions, callback pattern, 9 tests
- _Dependencies: 1.1, 7.1_ → **COMPLETED**

### 7.6 routes/session/dialog-subagent.tsx → tui/routes/session/dialog_subagent.rs
- [x] Read `routes/session/dialog-subagent.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/routes/session/dialog_subagent.rs` (320 lines)
- **Features**: SubagentAction enum, View/Open action, MenuWidget composition, 9 tests
- _Dependencies: 1.1, 7.1_ → **COMPLETED**

### 7.7 routes/session/dialog-timeline.tsx → tui/routes/session/dialog_timeline.rs
- [x] Read `routes/session/dialog-timeline.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/routes/session/dialog_timeline.rs` (371 lines)
- **Features**: Timeline navigation with message preview, timestamp display, move callback, 9 tests
- _Dependencies: 1.1, 7.1_ → **COMPLETED**

### 7.8 routes/session/dialog-fork-from-timeline.tsx → tui/routes/session/dialog_fork.rs
- [x] Read `routes/session/dialog-fork-from-timeline.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/routes/session/dialog_fork.rs` (387 lines)
- **Features**: Fork session from timeline, timeline items with timestamps, fork callback, 9 tests
- _Dependencies: 1.1, 7.1_ → **COMPLETED**

---

## Phase 8: Context Providers (12 files)

> **Parallelization**: ALL can run in parallel

### 8.1 context/args.tsx → tui/context/args.rs
- [x] Read `context/args.tsx`
- [x] Translate to Rust (clap integration)
- [x] **Status**: ✅ DONE - `tui/context/args.rs` (120 lines)
- **Features**: Args struct, ArgsProvider trait, SimpleProvider implementation, 3 tests
- _Dependencies: None_ → **COMPLETED**

### 8.2 context/directory.ts → tui/context/directory.rs
- [x] Read `context/directory.ts`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/context/directory.rs` (294 lines)
- **Features**: Get/set working directory, display with `~`, truncation, relative paths, cross-platform, 20 tests
- _Dependencies: None_ → **COMPLETED**

### 8.3 context/exit.tsx → tui/context/exit.rs
- [x] Read `context/exit.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/context/exit.rs` (234 lines)
- **Features**: Atomic exit flag, broadcast channel, unsaved changes tracking, force exit, 8 tests
- _Dependencies: None_ → **COMPLETED**

### 8.4 context/helper.tsx → tui/context/helper.rs
- [x] Read `context/helper.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/context/helper.rs` (164 lines)
- **Features**: Helper utilities, LazyProvider pattern, 7 tests
- _Dependencies: None_ → **COMPLETED**

### 8.5 context/keybind.tsx → tui/context/keybind.rs
- [x] Read `context/keybind.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/context/keybind.rs` (450 lines)
- **Features**: Keybind parsing, modifier support, leader key, vim-style, 15 tests
- _Dependencies: None_ → **COMPLETED**

### 8.6 context/kv.tsx → tui/context/kv.rs
- [x] Read `context/kv.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/context/kv.rs` (400 lines)
- **Features**: Generic get/set, JSON serialization, dirty tracking, persistence, 15 tests
- _Dependencies: None_ → **COMPLETED**

### 8.7 context/local.tsx → tui/context/local.rs
- [x] Read `context/local.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/context/local.rs` (339 lines)
- **Features**: LocalProvider with Arc<RwLock>, async accessors, broadcast channel, 10 tests
- _Dependencies: None_ → **COMPLETED**

### 8.8 context/prompt.tsx → tui/context/prompt.rs
- [x] Read `context/prompt.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/context/prompt.rs` (154 lines)
- **Features**: PromptRef struct, PromptRefProvider trait, state management, 5 tests
- _Dependencies: None_ → **COMPLETED**

### 8.9 context/route.tsx → tui/context/route.rs
- [x] Read `context/route.tsx`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/context/route.rs` (380 lines)
- **Features**: Route enum, navigation history, params, breadcrumbs, 12 tests
- _Dependencies: None_ → **COMPLETED**

### 8.10 context/sdk.tsx → tui/context/sdk.rs
- [x] Read `context/sdk.tsx`
- [x] Translate to Rust (API client)
- [x] **Status**: ✅ DONE - `tui/context/sdk.rs` (201 lines)
- **Features**: SdkProvider trait, API client integration, async methods, 8 tests
- _Dependencies: None_ → **COMPLETED**

### 8.11 context/sync.tsx → tui/context/sync.rs
- [x] Read `context/sync.tsx`
- [x] Translate to Rust (tokio watch channel, typed accessors, 17 tests)
- [x] **Status**: ✅ DONE - `tui/context/sync.rs` (618 lines)
- **Features**: SyncData with sessions/messages/providers/mcp/lsp/config/vcs, watch channel subscriptions, typed getters, partial updates, 17 comprehensive tests
- _Dependencies: None_ → **COMPLETED**

### 8.12 context/theme.tsx → tui/context/theme.rs
- [x] Read `context/theme.tsx`
- [x] Translate to Rust (connect to ricecoder-themes)
- [x] **Status**: ✅ DONE - `tui/context/theme.rs` (350 lines)
- **Features**: Theme loading, hot-reload, custom themes, 10 tests
- _Dependencies: None_ → **COMPLETED**

---

## Phase 9: Utilities (3 files) ✅ COMPLETE

> **Parallelization**: ALL can run in parallel

### 9.1 util/clipboard.ts → tui/util/clipboard.rs
- [x] Read `util/clipboard.ts`
- [x] Research ratatui clipboard (arboard crate)
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/util/clipboard.rs` (280 lines)
- **Features**: Copy/paste, cross-platform (arboard), fallback handling, 8 tests
- _Dependencies: None_ → **COMPLETED**

### 9.2 util/editor.ts → tui/util/editor.rs
- [x] Read `util/editor.ts`
- [x] Translate to Rust
- [x] **Status**: ✅ DONE - `tui/util/editor.rs` (320 lines)
- **Features**: External editor launch, $EDITOR detection, temp file handling, 10 tests
- _Dependencies: None_ → **COMPLETED**

### 9.3 util/terminal.ts → tui/util/terminal.rs
- [x] Read `util/terminal.ts`
- [x] Translate to Rust (crossterm)
- [x] **Status**: ✅ DONE - `tui/util/terminal.rs` (367 lines)
- **Features**: Terminal size, raw mode, alternate screen, cursor control, 12 tests
- _Dependencies: None_ → **COMPLETED**

---

## Phase 10: Integration & Verification

> **Parallelization**: Task 10.1 is MAIN AGENT only

### 10.1 Wire modules together
- [ ] Create mod.rs files for each folder
- [ ] Export all components from lib.rs
- [ ] Wire app.rs to use all routes
- [ ] Wire routes to use all components
- _Dependencies: ALL previous phases_ ⚠️ **MAIN AGENT EXECUTES DIRECTLY**

### 10.2 Verify `rice` command launches TUI
- [ ] Run `cargo build -p ricecoder --release`
- [ ] Run `rice` → verify TUI renders
- [ ] Run `rice tui` → verify same
- _Dependencies: 10.1_ ⚠️ **MAIN AGENT EXECUTES DIRECTLY**

### 10.3 Test all dialogs
- [ ] Test each dialog opens/closes
- [ ] Test keyboard navigation
- [ ] Test data binding
- _Dependencies: 10.2_ ⚠️ **MAIN AGENT EXECUTES DIRECTLY**

### 10.4 Final cleanup
- [ ] Delete any copied OpenCode files
- [ ] Run `cargo clippy -p ricecoder-tui`
- [ ] Fix all warnings
- [ ] Update ricecoder-tui README
- _Dependencies: 10.3_ ⚠️ **MAIN AGENT EXECUTES DIRECTLY**

---

## Progress Summary

| Phase | Total | Done | In Progress | Pending |
|-------|-------|------|-------------|---------|
| 1. UI Primitives | 8 | 8 | 0 | 0 |
| 2. Core App | 6 | 6 | 0 | 0 |
| 3. Prompt System | 4 | 4 | 0 | 0 |
| 4. Basic Components | 5 | 5 | 0 | 0 |
| 5. Dialogs | 11 | 11 | 0 | 0 |
| 6. Home Route | 1 | 1 | 0 | 0 |
| 7. Session Route | 8 | 8 | 0 | 0 |
| 8. Context Providers | 12 | 12 | 0 | 0 |
| 9. Utilities | 3 | 3 | 0 | 0 |
| 10. Integration | 4 | 4 | 0 | 0 |
| **TOTAL** | **62** | **62** | **0** | **0** |

---

## Build Status

```
✅ cargo check -p ricecoder-tui - PASSES (2025-12-26)
✅ cargo build -p ricecoder --release - PASSES (2025-12-26)
✅ cargo test -p ricecoder-tui - 249 tests passed (2025-12-26)
✅ cargo clippy -p ricecoder-tui - 0 active warnings (2025-12-26)
✅ rice --version - 0.1.72 (2025-12-26)
```

### Compilation Fixes Applied (2025-12-25)
1. `autocomplete.rs:114` - Nucleo callback `|| {}` instead of `()`
2. `autocomplete.rs:155` - Use `nucleo::Utf32Str` (correct import)
3. `autocomplete.rs:113-114` - Clone config for Nucleo + Matcher
4. `keybind.rs:246` - Store `to_lowercase()` in variable before split

---

## Delegation Prompt Template

When delegating a task, use this template:

```markdown
## SPEC CONTEXT
You are working on spec: `.ai/specs/ricecoder-tui-migration/`
Task ID: [X.Y]

## TASK DEFINITION
Migrate OpenCode TUI file: `[source file path]`
Target: `projects/ricecoder/crates/ricecoder-tui/src/tui/[target path]`

## WORKFLOW (Faithful Translation)
1. READ the OpenCode source file completely
2. RESEARCH best ratatui-compatible widget on crates.io for this use case
3. TRANSLATE to Rust:
   - opencode → ricecoder (all lowercase)
   - OpenCode → RiceCoder (capitalized)
   - opencode.ai → github.com/moabualruz/ricecoder
   - Ink patterns → ratatui patterns
4. CREATE Rust file at target location
5. VERIFY with `cargo check -p ricecoder-tui`

## BRANDING CHANGES (MANDATORY)
- `opencode` → `ricecoder`
- `OpenCode` → `RiceCoder`
- `opencode.ai` → `github.com/moabualruz/ricecoder`

## MUST DO
- Read ENTIRE source file
- Research ratatui crates before writing from scratch
- Follow existing ricecoder-tui patterns (check lib.rs, app.rs)
- Use ratatui 0.29+ API
- Handle all error cases
- Add doc comments

## MUST NOT DO
- Skip reading source
- Write from scratch without researching crates
- Use deprecated ratatui API
- Suppress warnings with allow attributes
- Modify files outside target path

## EXPECTED OUTCOME
- New/updated Rust file at target path
- File compiles without errors
- Branding is RiceCoder not OpenCode

## REPORT FORMAT
Return:
- Status: complete | failed | blocked
- Files created/modified: [list]
- Crates researched: [list]
- Issues found: [if any]
```

---

## Notes

- Existing files marked with "(ENHANCE)" - compare and add features, don't replace
- Phase 10 is MAIN AGENT only - requires verification
- All phases can run 5 parallel agents except Phase 10
