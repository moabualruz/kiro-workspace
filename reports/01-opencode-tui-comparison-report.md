# OpenCode vs RiceCoder TUI Comparison Report (Enhanced)

**Generated:** 2025-12-26  
**Analysis Mode:** Comprehensive TUI/CLI responsibility separation + feature comparison  
**Methodology:** Parallel agent exploration + direct file analysis + architecture steering compliance

---

## Comprehensive Context Reference

### Grains (Steering Rules) - `.ai/control-sack/grains/`

**Architecture:**
- `architecture-standards.md` - Core architecture rules
- `architecture-di-factory-pattern.md` - DI patterns
- `architecture-interface-segregation.md` - ISP guidance ⭐ KEY
- `architecture-module-consolidation.md` - Module organization ⭐ KEY
- `architecture-domain-model-enrichment.md` - Domain modeling
- `architecture-god-object-refactoring.md` - Large file decomposition
- `architecture-global-state-elimination.md` - Replacing statics with DI
- `architecture-registry-pattern.md` - Extensibility via OCP
- `rust-di-factory-pattern.md` - Rust DI specifics
- `rust-module-organization.md` - Rust module structure
- `rust-cli-patterns.md` - CLI patterns for Rust ⭐ KEY

**Quality:**
- `governance-code-quality.md` - Code quality standards
- `quality-standards.md` - Quality requirements
- `rust-code-quality.md` - Rust quality rules

**Development:**
- `ricecoder-steering.md` - RiceCoder specific rules
- `ricecoder-reuse.md` - Reuse patterns
- `faithful-translation-steering.md` - Migration patterns

### Learning - Best Practices

**SRP (Single Responsibility):**
- `learning/best-practices/srp-universal-guide.md` ⭐ KEY
- `learning/best-practices/rust/srp-implementation.md`

**Architecture:**
- `learning/best-practices/architecture/comprehensive-guide.md`
- `learning/best-practices/architecture/dependency-injection.md`
- `learning/best-practices/architecture/interface-segregation-principle.md` ⭐ KEY
- `learning/best-practices/architecture/hexagonal-architecture.md`
- `learning/best-practices/architecture/domain-driven-design.md`
- `learning/best-practices/architecture/ddd-tactical-patterns.md`
- `learning/best-practices/architecture/layered-architecture.md`
- `learning/best-practices/architecture/modular-monolith.md`
- `learning/best-practices/architecture/package-consolidation-patterns.md`

**Rust CLI:**
- `learning/best-practices/rust/cli-design.md` ⭐ KEY
- `learning/best-practices/rust/cli-argument-parsing.md`
- `learning/best-practices/rust/cli-configuration.md`
- `learning/best-practices/rust/cli-error-messages.md`
- `learning/best-practices/rust/cli-interactive.md`
- `learning/best-practices/rust/cli-output-formatting.md`
- `learning/best-practices/rust/modular-design.md`
- `learning/best-practices/rust/trait-based-design.md` ⭐ KEY
- `learning/best-practices/rust/error-handling.md`

**Rust Project Structure:**
- `learning/best-practices/project-structures/rust/cli-project-layout.md`
- `learning/best-practices/project-structures/rust/monorepo-layout.md`
- `learning/best-practices/project-structures/rust/large-project-layout.md`

### Learning - Knowledge Base

**Architecture:**
- `learning/knowledge-base/architecture/ddd-implementation-guide.md`
- `learning/knowledge-base/architecture/hexagonal-implementation-guide.md`
- `learning/knowledge-base/architecture/rust/cli-architecture-patterns.md`
- `learning/knowledge-base/architecture/rust/dependency-inversion.md`
- `learning/knowledge-base/architecture/rust/domain-driven-design.md`
- `learning/knowledge-base/architecture/rust/modular-composition.md`

---

## Executive Summary

### Key Findings

1. **RiceCoder TUI Violates SRP/ISP**
   - TUI crate mixes business logic (sessions, providers) with UI rendering
   - `AppModel` couples domain state with presentation state
   - `Component` trait has 20+ methods (ISP violation - should be ≤7 per `interface-segregation-principle.md`)

2. **Missing TUI/CLI Boundaries**
   - Duplicate DI systems in both crates
   - Duplicate lifecycle management
   - No clear data transfer interface between CLI and TUI

3. **OpenCode Feature Gaps (24 Major Features)**
   - **Input System:** Slash commands, file attachments, history navigation, shell mode
   - **Command System:** Command palette (Cmd+Shift+P), keybind registry
   - **Navigation:** Message rail, message navigation, undo/redo to message
   - **Layout:** Review panel, file tabs, resizable panels, terminal tabs
   - **State:** Persisted state wrapper, real-time sync
   - **Multi-Project:** Project list sidebar, drag-to-reorder

4. **Recommended Architecture**
   - Extract business logic to new `ricecoder-app` crate
   - TUI becomes pure presentation layer
   - CLI orchestrates and injects dependencies
   - Apply ISP: split Component trait into focused interfaces (Renderable, Interactive, Focusable, Visible, Hierarchical)

---

## Part 1: Missing Features Analysis

### OpenCode TUI Architecture Overview

**Framework Stack:**
- **UI Framework:** SolidJS (React-like reactivity)
- **State Management:** solid-js/store with localStorage persistence
- **Styling:** TailwindCSS 4.x + CSS variables
- **Terminal:** ghostty-web (WebAssembly-based terminal emulator)
- **UI Primitives:** @kobalte/core (accessible components)
- **Drag & Drop:** @thisbeyond/solid-dnd

**Source File Statistics:**
- Total: ~4,000 lines across 12 TypeScript files
- Largest: `prompt-input.tsx` (1154 lines), `session.tsx` (927 lines), `layout.tsx` (864 lines)
- Context providers: 11 files
- Components: 12 files

---

### Feature Category 1: Rich Input System

#### Feature 1.1: Command Palette System
**OpenCode Location:** `context/command.tsx` (244 lines)  
**Description:** Cmd+Shift+P universal command launcher with fuzzy search  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** Medium  
**Relevant Context Files:**
- `cli-interactive.md` - Interactive patterns
- `trait-based-design.md` - Command trait design

**OpenCode Features:**
```typescript
// Registration API
command.register(() => [
  {
    id: "select-model",
    title: "Choose model",
    keybind: "mod+'"
  }
])

// Features:
- Fuzzy search with categories
- Keybind parsing ("mod+shift+p" → platform-specific)
- Suspend mode for dialogs
- 38 built-in commands
```

**RiceCoder Gap:**
- No command palette infrastructure
- No fuzzy search system
- No keybind registry

**Recommended Implementation:**
```rust
// ricecoder-app/src/commands/palette.rs
pub trait Command: Send + Sync {
    fn id(&self) -> &str;
    fn title(&self) -> &str;
    fn keybind(&self) -> Option<&str>;
    fn execute(&self, ctx: &CommandContext) -> Result<()>;
}

pub struct CommandPalette {
    registry: Vec<Box<dyn Command>>,
    fuzzy_matcher: SkimMatcherV2,
}
```

---

#### Feature 1.2: Slash Command System
**OpenCode Location:** `components/prompt-input.tsx` (lines 300-450)  
**Description:** `/` trigger for autocomplete commands (builtin + custom)  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** Medium  
**Relevant Context Files:**
- `cli-argument-parsing.md` - Parsing patterns
- `cli-interactive.md` - Autocomplete UX

**OpenCode Features:**
```typescript
interface SlashCommand {
  id: string
  trigger: string  // "/" prefix
  title: string
  description?: string
  keybind?: string
  type: "builtin" | "custom"
}

// Autocomplete on "/" key
// Custom commands loaded from ~/.opencode/commands/
```

**RiceCoder Gap:**
- No slash command trigger detection
- No autocomplete framework
- No custom command loading

---

#### Feature 1.3: File Attachment System
**OpenCode Location:** `components/prompt-input.tsx` (lines 500-700)  
**Description:** `@` autocomplete for files, drag-and-drop, image/PDF preview  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** High  
**Relevant Context Files:**
- `cli-interactive.md` - File selection patterns
- `trait-based-design.md` - Attachment traits

**OpenCode Features:**
```typescript
- `@` trigger: file path autocomplete
- Drag-and-drop: image/PDF attachment
- Paste: clipboard image detection
- Image pills: preview thumbnails in input
- File types: PNG, JPEG, GIF, WebP, PDF
- Content part model: text | image | file
```

**RiceCoder Gap:**
- No file autocomplete
- No attachment display (TUI limitation for images)
- No multi-part prompt model

**Note:** Image preview not feasible in terminal. Adapt to text-based "Attached: file.png [Preview unavailable]"

---

#### Feature 1.4: Prompt History Navigation
**OpenCode Location:** `components/prompt-input.tsx` (lines 120-150)  
**Description:** ↑/↓ arrows cycle through last 100 prompts, separate normal/shell history  
**RiceCoder Status:** ⚠️ Partial (basic history in `input_area.rs`)  
**Implementation Complexity:** Low  
**Relevant Context Files:**
- `cli-interactive.md` - History patterns
- `srp-implementation.md` - History service separation

**OpenCode Features:**
```typescript
const [history, setHistory] = persisted(
  "prompt-history.v1",
  createStore<{ entries: Prompt[] }>({ entries: [] }),
)
const [shellHistory, setShellHistory] = persisted(
  "prompt-history-shell.v1",
  createStore<{ entries: Prompt[] }>({ entries: [] }),
)

// Features:
- Max 100 entries
- Separate normal + shell history
- Prevents duplicates
- Persisted to localStorage
```

**RiceCoder Current State:**
```rust
// input_area.rs - basic Vec<String>
history: Vec<String>,
history_index: usize,
```

**Gap:**
- No persistence
- No max limit
- No shell mode separation
- No duplicate prevention

---

#### Feature 1.5: Shell Mode
**OpenCode Location:** `components/prompt-input.tsx` (lines 104, 451-460)  
**Description:** `!` prefix toggles shell mode (monospace, separate history)  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** Low  
**Relevant Context Files:**
- `cli-interactive.md` - Mode switching patterns

**OpenCode Features:**
```typescript
mode: "normal" | "shell"  // stored in state
// `!` prefix detection
// Monospace rendering in shell mode
// Separate history stack
```

---

### Feature Category 2: Navigation & Layout

#### Feature 2.1: Message Rail Sidebar
**OpenCode Location:** `pages/session.tsx` (lines 200-350)  
**Description:** Left sidebar showing user messages, click to navigate/undo  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** Medium  
**Relevant Context Files:**
- `cli-design.md` - Sidebar patterns
- `trait-based-design.md` - Rail component trait

**OpenCode Features:**
```typescript
// Features:
- Lists all user messages in session
- Click to jump to message
- Undo/redo to specific message
- Auto-scroll to current
- Keyboard nav: Cmd+↑/↓
```

**Recommended RiceCoder Implementation:**
```rust
// ricecoder-tui/src/components/message_rail.rs
pub struct MessageRail {
    messages: Vec<UserMessage>,
    selected_index: Option<usize>,
    scroll_offset: usize,
}

impl Renderable for MessageRail {
    fn render(&self, area: Rect, buf: &mut Buffer) {
        // Render vertical list with selection highlight
    }
}
```

---

#### Feature 2.2: Review Panel (File Diffs)
**OpenCode Location:** `pages/session.tsx` (lines 400-600)  
**Description:** Right panel showing file diffs (split/unified view)  
**RiceCoder Status:** ⚠️ Partial (`diff.rs` exists)  
**Implementation Complexity:** Medium  
**Relevant Context Files:**
- `cli-output-formatting.md` - Diff formatting

**OpenCode Features:**
```typescript
- Split view (before | after)
- Unified view (+ - lines)
- Syntax highlighting (Shiki)
- File tabs (drag-to-reorder)
- Auto-expand on changes
```

**RiceCoder Current State:**
```rust
// diff.rs - basic diff rendering
pub struct DiffWidget {
    hunks: Vec<DiffHunk>,
}
```

**Gap:**
- No split view mode
- No file tabs integration
- No syntax highlighting
- No drag-to-reorder tabs

---

#### Feature 2.3: Resizable Panels
**OpenCode Location:** `pages/layout.tsx` (lines 50-100)  
**Description:** Drag handles to resize sidebar, terminal, review panel  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** High (TUI limitation)  
**Relevant Context Files:**
- `cli-design.md` - Layout patterns

**OpenCode Features:**
```typescript
// Widths:
- Sidebar: 280px (resizable)
- Terminal: 280px height (resizable)
- Review: right-fill (resizable)
```

**RiceCoder Adaptation:**
```rust
// Mouse events required for drag
// Fallback: keyboard shortcuts to cycle preset sizes
// Example: Ctrl+W </>  to grow/shrink panel
```

---

#### Feature 2.4: Terminal Tabs
**OpenCode Location:** `pages/session.tsx` (lines 700-800)  
**Description:** Bottom panel with multiple terminal instances  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** Medium  
**Relevant Context Files:**
- `cli-design.md` - Tab patterns

**OpenCode Features:**
```typescript
- Multiple PTY instances
- Tab bar (click or Ctrl+1-9)
- Close tab
- Rename tab
- Drag-to-reorder
```

**RiceCoder Note:**
RiceCoder TUI *is* the terminal (no embedded PTY). Feature N/A.

---

### Feature Category 3: State Management

#### Feature 3.1: Persisted State Wrapper
**OpenCode Location:** `utils/persist.ts`  
**Description:** Automatic localStorage sync for createStore  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** Low  
**Relevant Context Files:**
- `rust-cli-patterns.md` - State persistence

**OpenCode Pattern:**
```typescript
const [state, setState] = persisted(
  "key.v1",  // localStorage key
  createStore({ ... })
)
// Auto-syncs changes to localStorage
```

**RiceCoder Implementation:**
```rust
// ricecoder-infrastructure/src/state/persisted.rs
pub struct PersistedState<T> {
    key: String,
    value: T,
    storage: Box<dyn Storage>, // Trait for localStorage/file
}

impl<T: Serialize + DeserializeOwned> PersistedState<T> {
    pub fn load(key: &str, default: T) -> Self {
        // Load from storage or use default
    }
    
    pub fn save(&self) -> Result<()> {
        // Serialize to storage
    }
}
```

---

#### Feature 3.2: Real-Time Sync (WebSocket)
**OpenCode Location:** `context/global-sync.tsx`  
**Description:** WebSocket connection for live session updates  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** High  
**Relevant Context Files:**
- `architecture-domain-model-enrichment.md` - Event sourcing

**OpenCode Features:**
```typescript
- WebSocket connection to SDK server
- Real-time session status updates
- Collaborative editing (future)
- Reconnection logic
```

**RiceCoder Adaptation:**
- RiceCoder is single-user (no collaboration)
- Adapt to event bus for reactive updates within app

---

### Feature Category 4: Multi-Project Support

#### Feature 4.1: Project List Sidebar
**OpenCode Location:** `pages/layout.tsx` (lines 150-300)  
**Description:** Collapsible sidebar listing all projects  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** Medium  
**Relevant Context Files:**
- `cli-design.md` - Sidebar patterns

**OpenCode Features:**
```typescript
- Project list (drag-to-reorder)
- Avatar color coding (6 colors)
- Unread notification dots
- Error indicators
- Keybind: Cmd+B toggle
```

---

#### Feature 4.2: Session List Per Project
**OpenCode Location:** `pages/layout.tsx` (lines 350-500)  
**Description:** Nested session list under each project  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** Low  
**Relevant Context Files:**
- `trait-based-design.md` - Tree view traits

**OpenCode Features:**
```typescript
- Nested under project
- Last message preview
- Timestamp
- Unread indicator
- Click to switch session
```

---

### Feature Category 5: Advanced UX

#### Feature 5.1: Auto-Focus Input (Type Anywhere)
**OpenCode Location:** `pages/session.tsx` (lines 50-80)  
**Description:** Typing anywhere on page focuses input field  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** Low  
**Relevant Context Files:**
- `cli-interactive.md` - Focus management

**OpenCode Implementation:**
```typescript
window.addEventListener("keypress", (e) => {
  if (!isDialogOpen && !isInputFocused) {
    inputRef.focus()
  }
})
```

**RiceCoder Adaptation:**
```rust
// event.rs - global key handler
match event {
    Event::Key(key) if !dialog_open && key.code.is_char() => {
        focus_input();
        forward_key_to_input(key);
    }
}
```

---

#### Feature 5.2: Cycling Placeholder Text
**OpenCode Location:** `components/prompt-input.tsx` (lines 35-61)  
**Description:** 25 example prompts rotate every 6.5 seconds  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** Low  
**Relevant Context Files:**
- `cli-output-formatting.md` - Formatting patterns

**OpenCode Placeholders (25 total):**
```typescript
[
  "Fix a TODO in the codebase",
  "What is the tech stack of this project?",
  "Fix broken tests",
  // ... 22 more
]
// setInterval(6500ms) to rotate
```

---

#### Feature 5.3: Icon Animations (3-State)
**OpenCode Location:** `components/header.tsx` (lines 100-150)  
**Description:** Icons have default/hover/active states with transitions  
**RiceCoder Status:** ❌ Missing (TUI limitation)  
**Implementation Complexity:** N/A (not applicable to terminal)  
**Relevant Context Files:** N/A

**Note:** Terminal UIs don't have hover states. Skip this feature.

---

#### Feature 5.4: Notifications/Toasts
**OpenCode Location:** `context/notification.tsx`  
**Description:** Toast notifications for errors, success messages  
**RiceCoder Status:** ❌ Missing  
**Implementation Complexity:** Medium  
**Relevant Context Files:**
- `cli-output-formatting.md` - Notification patterns

**OpenCode Features:**
```typescript
- Toast queue (auto-dismiss after 5s)
- Error type (red), Success (green), Info (blue)
- Click to dismiss
- Stack vertically
```

**RiceCoder Implementation:**
```rust
// ricecoder-tui/src/components/notification.rs
pub struct NotificationStack {
    toasts: VecDeque<Toast>,
}

pub struct Toast {
    message: String,
    level: Level,  // Error, Success, Info
    created_at: Instant,
    duration: Duration,
}
```

---

### Feature Category 6: Keyboard Shortcuts

**OpenCode Keybinds (38 total):**

| Keybind | Action | RiceCoder Status |
|---------|--------|------------------|
| Cmd+Shift+P | Command palette | ❌ Missing |
| Cmd+B | Toggle sidebar | ❌ Missing |
| Cmd+P | Open file | ⚠️ Partial (file picker exists) |
| Cmd+' | Choose model | ❌ Missing |
| Cmd+. | Cycle agent | ❌ Missing |
| Ctrl+` | Toggle terminal | ❌ N/A (TUI is terminal) |
| Alt+↑/↓ | Session navigation | ❌ Missing |
| Cmd+↑/↓ | Message navigation | ❌ Missing |
| ↑/↓ (in input) | History navigation | ⚠️ Partial |
| Enter | Submit prompt | ✅ Exists |
| Shift+Enter | Newline | ⚠️ Needs verification |
| ESC | Abort/close | ⚠️ Partial |

**Recommendation:**
Implement keybind registry in `ricecoder-app` crate, not TUI. TUI should receive keybind events via trait.

---

## Part 2: TUI vs CLI Responsibility Matrix

### What Belongs in ricecoder-tui

| Responsibility | Current State | Recommendation | Reasoning |
|----------------|---------------|----------------|-----------|
| **Terminal Rendering** | ✅ Correct | Keep | Core TUI concern - ratatui widgets |
| **Widget System** | ✅ Correct | Keep | UI primitives (Text, List, Block, etc.) |
| **Event Handling** | ✅ Correct | Keep | Keyboard/mouse input processing |
| **Layout Management** | ✅ Correct | Keep | Screen positioning, sizing |
| **Theme Application** | ✅ Correct | Keep | Visual styling, colors |
| **Animation** | ✅ Correct | Keep | Visual effects, transitions |
| **Accessibility** | ✅ Correct | Keep | Screen reader, focus indicators |
| **Component Traits** | ⚠️ Needs Refactor | Split per ISP | Currently 20+ methods (too large) |
| **State Management** | ❌ WRONG | Move to app crate | Business logic should not be in TUI |
| **Session Management** | ❌ WRONG | Move to app crate | AppModel.sessions belongs in app layer |
| **Provider Logic** | ❌ WRONG | Move to app crate | AppModel.providers belongs in app layer |
| **MCP Integration** | ❌ WRONG | Move to app crate | Business orchestration |
| **DI Container** | ❌ WRONG | Move to shared infra | Duplicate in CLI |
| **Lifecycle** | ❌ WRONG | Move to shared infra | Duplicate in CLI |

**ISP Violation - Component Trait:**
```rust
// ❌ CURRENT: Fat trait (20+ methods) - VIOLATES ISP
#[deprecated]
pub trait Component: Send + Sync {
    fn render(&self, area: Rect, buf: &mut Buffer);
    fn handle_event(&mut self, event: Event) -> EventResult;
    fn focus(&mut self);
    fn blur(&mut self);
    fn set_visible(&mut self, visible: bool);
    fn is_visible(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);
    fn is_enabled(&self) -> bool;
    fn get_id(&self) -> ComponentId;
    fn get_parent(&self) -> Option<ComponentId>;
    fn add_child(&mut self, child: Box<dyn Component>);
    fn remove_child(&mut self, id: ComponentId);
    // ... 10+ more methods
}
```

**✅ RECOMMENDED: Segregated Traits (ISP Compliant)**

Per `architecture-interface-segregation.md`: interfaces should have 1-7 methods (ideal: 3-5).

```rust
// Core rendering (3 methods) ✅
pub trait Renderable {
    fn render(&self, area: Rect, buf: &mut Buffer);
    fn get_bounds(&self) -> Rect;
    fn needs_redraw(&self) -> bool;
}

// Interaction (2 methods) ✅
pub trait Interactive {
    fn handle_event(&mut self, event: &Event) -> EventResult;
    fn is_enabled(&self) -> bool;
}

// Focus management (5 methods) ✅
pub trait Focusable {
    fn focus(&mut self);
    fn blur(&mut self);
    fn is_focused(&self) -> bool;
    fn next_focusable(&self) -> Option<ComponentId>;
    fn prev_focusable(&self) -> Option<ComponentId>;
}

// Visibility (4 methods) ✅
pub trait Visible {
    fn set_visible(&mut self, visible: bool);
    fn is_visible(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);
    fn is_enabled(&self) -> bool;
}

// Hierarchy (optional, 4 methods) ✅
pub trait Hierarchical {
    fn get_id(&self) -> ComponentId;
    fn get_parent(&self) -> Option<ComponentId>;
    fn add_child(&mut self, child: Box<dyn Component>);
    fn remove_child(&mut self, id: ComponentId);
}

// Compose as needed
pub trait Component: Renderable + Interactive + Focusable + Visible {}
pub trait ContainerComponent: Component + Hierarchical {}
```

**Compliance Check:**
- ✅ Renderable: 3 methods (ideal range)
- ✅ Interactive: 2 methods (ideal range)
- ✅ Focusable: 5 methods (acceptable)
- ✅ Visible: 4 methods (ideal range)
- ✅ Hierarchical: 4 methods (ideal range)
- ✅ All traits single responsibility
- ✅ No client forced to implement unused methods

---

### What Belongs in ricecoder-cli

| Responsibility | Current State | Recommendation | Reasoning |
|----------------|---------------|----------------|-----------|
| **Argument Parsing** | ✅ Correct | Keep | CLI entry point concern |
| **Subcommand Dispatch** | ✅ Correct | Keep | Routing logic |
| **Config Loading** | ✅ Correct | Keep | YAML/TOML parsing |
| **Environment Variables** | ✅ Correct | Keep | Env handling |
| **Shell Integration** | ✅ Correct | Keep | Completion, aliases |
| **Exit Codes** | ✅ Correct | Keep | Error code mapping |
| **Non-Interactive Output** | ✅ Correct | Keep | JSON, plain text |
| **Command Execution** | ✅ Correct | Keep | Orchestrating app layer |
| **TUI Launch** | ✅ Correct | Keep | `commands/tui.rs` |
| **DI Container** | ⚠️ Duplicate | Consolidate | Shared with TUI |
| **Lifecycle** | ⚠️ Duplicate | Consolidate | Shared with TUI |
| **Provider Setup** | ⚠️ Mixed | Move to app | Business logic |

**Correct Pattern (from `cli-design.md`):**
```rust
// ✅ CLI orchestrates, delegates to app layer
async fn execute_chat_command(args: ChatArgs) -> Result<()> {
    let config = load_config(&args.config_path)?;
    let app_state = AppState::new(config)?;
    
    match args.mode {
        Mode::Interactive => launch_tui(app_state).await?,
        Mode::NonInteractive => execute_chat_non_interactive(app_state, args).await?,
    }
    
    Ok(())
}
```

---

### Shared Abstractions (both use)

| Interface/Trait | Purpose | Defined In | Used By |
|-----------------|---------|------------|---------|
| `StateProvider` | App state interface | `ricecoder-app` | TUI reads, CLI writes |
| `EventSink` | Command dispatch | `ricecoder-app` | TUI emits, CLI handles |
| `ConfigProvider` | Configuration access | `ricecoder-config` | Both read |
| `ErrorType` | Unified errors | `ricecoder-common` | Both use |
| `LogSink` | Logging interface | `ricecoder-common` | Both write |

**Dependency Direction (DIP compliance):**
```
ricecoder-cli ──depends on──> ricecoder-app (abstractions)
                                     ▲
ricecoder-tui ──depends on──────────┘

ricecoder-app defines traits:
  - StateProvider
  - EventSink
  - CommandExecutor

ricecoder-cli implements:
  - StateProvider (via AppState)
  - EventSink (via CommandRouter)

ricecoder-tui implements:
  - EventSink (emits to app)
  - Receives StateProvider (DI)
```

---

## Part 3: Misplaced Code Analysis

### Code to Move: TUI → CLI

| File | Lines | Reason | Target Location |
|------|-------|--------|-----------------|
| N/A | N/A | N/A | CLI responsibilities correctly placed |

**Assessment:** CLI crate is clean. No TUI concerns found in CLI.

---

### Code to Move: CLI → TUI

| File | Lines | Reason | Target Location |
|------|-------|--------|-----------------|
| N/A | N/A | N/A | TUI receives state, doesn't need CLI code |

**Assessment:** CLI doesn't have TUI rendering code (correct).

---

### Code to Move: TUI/CLI → Domain/Application Layer

**CRITICAL: These all violate SRP by mixing business logic with presentation/routing**

| File | Lines | Reason | Target Crate |
|------|-------|--------|--------------|
| `ricecoder-tui/src/model.rs` | ~200 | Business state in TUI | `ricecoder-app` (NEW) |
| `ricecoder-tui/src/providers.rs` | ~150 | Provider management | `ricecoder-app` |
| `ricecoder-tui/src/di.rs` | ~100 | DI container duplicate | `ricecoder-infrastructure` (NEW) |
| `ricecoder-tui/src/lifecycle.rs` | ~50 | Lifecycle duplicate | `ricecoder-infrastructure` |
| `ricecoder-cli/src/di.rs` | ~100 | DI container duplicate | `ricecoder-infrastructure` |
| `ricecoder-cli/src/lifecycle.rs` | ~50 | Lifecycle duplicate | `ricecoder-infrastructure` |

**Violations:**
- **SRP**: AppModel in TUI handles both UI and business state
- **DIP**: TUI depends on concrete provider types
- **DRY**: Duplicate DI + lifecycle in two crates

**Recommended New Crates:**

```
ricecoder-app/  (NEW - business orchestration)
  ├─ src/
  │   ├─ state/
  │   │   ├─ session_manager.rs
  │   │   ├─ provider_manager.rs
  │   │   └─ mcp_manager.rs
  │   ├─ ports/
  │   │   ├─ state_provider.rs (trait)
  │   │   ├─ event_sink.rs (trait)
  │   │   └─ command_executor.rs (trait)
  │   ├─ services/
  │   │   ├─ chat_service.rs
  │   │   ├─ refactor_service.rs
  │   │   └─ review_service.rs
  │   └─ lib.rs
  └─ Cargo.toml

ricecoder-infrastructure/ (NEW - shared plumbing)
  ├─ src/
  │   ├─ di/
  │   │   ├─ container.rs
  │   │   └─ providers.rs
  │   ├─ lifecycle/
  │   │   ├─ manager.rs
  │   │   └─ hooks.rs
  │   ├─ logging/
  │   │   └─ logger.rs
  │   └─ lib.rs
  └─ Cargo.toml
```

**Migration Steps (from `architecture-module-consolidation.md`):**

**Phase 1: Create ricecoder-app**
- Extract session/provider/mcp logic from TUI
- Define `StateProvider`, `EventSink` traits
- Implement business services

**Phase 2: Create ricecoder-infrastructure**
- Merge TUI + CLI DI containers
- Merge lifecycle managers
- Centralize logging

**Phase 3: Refactor TUI**
```rust
// Before (VIOLATES SRP)
pub struct AppModel {
    pub sessions: SessionState,   // ❌ Business logic in TUI
    pub providers: ProviderState,  // ❌ Business logic in TUI
    pub ui: UiState,               // ✅ UI state (correct)
}

// After (SRP COMPLIANT)
pub struct TuiState {
    pub mode: Mode,
    pub theme: Theme,
    pub ui: UiState,
    // ✅ Business state accessed via StateProvider trait (injected)
}

impl TuiApp {
    pub fn new(state_provider: Arc<dyn StateProvider>) -> Self {
        // ✅ Injected, not owned
    }
}
```

**Phase 4: Update CLI**
```rust
async fn launch_tui(config: Config) -> Result<()> {
    let app_state = AppState::new(config)?;
    let state_provider: Arc<dyn StateProvider> = Arc::new(app_state);
    
    let tui_app = TuiApp::new(state_provider);
    tui_app.run().await?;
    
    Ok(())
}
```

**Compliance After Migration:**
- ✅ **SRP**: Each crate has one responsibility (TUI: Rendering, CLI: Routing, App: Business, Infra: Plumbing)
- ✅ **DIP**: TUI/CLI depend on abstractions (StateProvider), not concrete AppState
- ✅ **ISP**: StateProvider segregated by client needs
- ✅ **OCP**: Extend via new providers, not modifying existing
- ✅ **DRY**: Single DI container, single lifecycle manager

---

## Part 4: Implementation Roadmap

### Phase 1: Foundation (Week 1-2) - CRITICAL

**Goal:** Establish clean architecture boundaries

**Tasks:**
1. **Create `ricecoder-app` crate**
   - Define trait boundaries (`StateProvider`, `EventSink`)
   - Extract session management from TUI
   - Extract provider management from TUI
   - **Context:** `architecture-interface-segregation.md`, `dependency-injection.md`
   - **Deliverable:** `ricecoder-app/` compiles, all tests pass

2. **Create `ricecoder-infrastructure` crate**
   - Merge DI containers from TUI + CLI
   - Merge lifecycle managers
   - **Context:** `architecture-di-factory-pattern.md`, `rust-di-factory-pattern.md`
   - **Deliverable:** Single DI container used by both TUI + CLI

3. **Refactor `ricecoder-tui` - Apply ISP**
   - Split `Component` trait into 5 focused traits (see Part 2)
   - Remove business logic from `AppModel`
   - Inject `StateProvider` via DI
   - **Context:** `architecture-interface-segregation.md`, `srp-implementation.md`
   - **Deliverable:** TUI has zero business logic, 100% presentation

**Verification:**
- [ ] Dependency graph is acyclic (CLI/TUI → App → Domain)
- [ ] No trait has >7 methods
- [ ] TUI `model.rs` has zero business state
- [ ] All existing tests passing

---

### Phase 2: Missing UI Components (Week 3-4)

**Goal:** Implement OpenCode parity features

**Tasks:**

**2.1 Command Palette System**
- Implement fuzzy search (skim or nucleo crate)
- Create command registry
- Add Cmd+Shift+P keybind
- **Context:** `cli-interactive.md`, `trait-based-design.md`
- **Deliverable:** Command palette renders and executes commands

**2.2 Prompt History Enhancement**
- Add persistence to file (JSON)
- Implement 100-entry limit
- Separate normal/shell history
- Add duplicate prevention
- **Context:** `cli-interactive.md`
- **Deliverable:** History persists across restarts

**2.3 Slash Command System**
- Detect `/` prefix
- Implement autocomplete (builtin + custom)
- Load commands from `~/.ricecoder/commands/`
- **Context:** `cli-argument-parsing.md`
- **Deliverable:** `/help` shows all commands, autocomplete works

**2.4 File Attachment (Text-Based)**
- `@` trigger for file autocomplete
- Display "Attached: file.txt [1.2 KB]" in input
- Multi-part prompt model (text | file)
- **Context:** `cli-interactive.md`
- **Deliverable:** Files attachable via `@` autocomplete

**2.5 Message Rail**
- Left sidebar component
- List user messages
- Click to jump/undo to message
- Keyboard nav: Ctrl+↑/↓
- **Context:** `cli-design.md`, `trait-based-design.md`
- **Deliverable:** Message rail renders, navigation works

**Deliverables:**
- [ ] Command palette functional
- [ ] Prompt history persisted (100 max, separate normal/shell)
- [ ] Slash commands work
- [ ] File attachments display
- [ ] Message rail navigable

---

### Phase 3: State Management Cleanup (Week 5)

**Goal:** Clean reactive state flow

**Tasks:**

**3.1 Persisted State Wrapper**
- Implement `PersistedState<T>` trait
- Auto-save on mutation
- Load on init
- **Context:** `rust-cli-patterns.md`
- **Deliverable:** State survives app restart

**3.2 Event Bus**
- Create event bus for state changes
- TUI subscribes to app state events
- Remove direct state mutation in TUI
- **Context:** `domain-model-enrichment.md`
- **Deliverable:** TUI updates reactively

**3.3 Token Usage Tracking**
- Implement session context usage component
- Color coding (green/yellow/red based on %)
- Budget indicator
- **Context:** `cli-output-formatting.md`
- **Deliverable:** Token usage displayed in status bar

**Deliverables:**
- [ ] State persists to `~/.ricecoder/state.json`
- [ ] TUI updates reactively to app events
- [ ] Token usage visible

---

### Phase 4: Layout & Navigation (Week 6)

**Goal:** Multi-panel layout

**Tasks:**

**4.1 Review Panel**
- Right panel for file diffs
- Split view (before | after columns)
- Unified view (+ - lines)
- File tabs with close button
- **Context:** `cli-output-formatting.md`
- **Deliverable:** Review panel renders diffs

**4.2 Resizable Panels (Keyboard)**
- Ctrl+W </> to grow/shrink panels
- Preset sizes: 20%, 30%, 50%
- Persist panel sizes
- **Context:** `cli-design.md`
- **Deliverable:** Panels resizable via keyboard

**4.3 Notification System**
- Toast queue (bottom-right)
- Auto-dismiss after 5s
- Error/Success/Info levels
- **Context:** `cli-output-formatting.md`
- **Deliverable:** Notifications render

**Deliverables:**
- [ ] Review panel shows file diffs
- [ ] Panels resizable via Ctrl+W
- [ ] Notifications display

---

### Phase 5: Testing & Verification (Week 7)

**Goal:** Ensure architectural compliance

**Tasks:**

**5.1 Architecture Verification**
- Run `cargo tree` → verify no circular deps
- Check trait method counts (all ≤7)
- Verify TUI has zero business logic
- **Context:** `governance-code-quality.md`, `architecture-standards.md`

**5.2 Integration Testing**
- Test CLI → TUI state injection
- Test TUI → App event emission
- Test DI container lifecycle
- **Context:** `rust-code-quality.md`

**5.3 Metrics Collection**
- ISP compliance: all traits ≤7 methods
- SRP compliance: all modules <300 LOC
- DIP compliance: TUI/CLI depend on traits
- **Context:** `quality-standards.md`

**Deliverables:**
- [ ] Dependency graph verified (acyclic, layered)
- [ ] ISP metrics: all traits ≤7 methods ✅
- [ ] SRP metrics: all modules <300 LOC ✅
- [ ] 100% tests passing ✅
- [ ] Zero clippy warnings ✅

---

## Appendix: Full Context File List

### Grains (19 files)
1. architecture-standards.md
2. architecture-di-factory-pattern.md
3. architecture-interface-segregation.md ⭐
4. architecture-module-consolidation.md ⭐
5. architecture-domain-model-enrichment.md
6. architecture-god-object-refactoring.md
7. architecture-global-state-elimination.md
8. architecture-registry-pattern.md
9. rust-di-factory-pattern.md
10. rust-module-organization.md
11. rust-cli-patterns.md ⭐
12. governance-code-quality.md
13. quality-standards.md
14. rust-code-quality.md
15. ricecoder-steering.md
16. ricecoder-reuse.md
17. faithful-translation-steering.md
18. development-process-steering.md
19. quality-steering.md

### Learning - Best Practices (21 files)
20. srp-universal-guide.md ⭐
21. rust/srp-implementation.md
22. architecture/comprehensive-guide.md
23. architecture/dependency-injection.md
24. architecture/interface-segregation-principle.md ⭐
25. architecture/hexagonal-architecture.md
26. architecture/domain-driven-design.md
27. architecture/ddd-tactical-patterns.md
28. architecture/layered-architecture.md
29. architecture/modular-monolith.md
30. architecture/package-consolidation-patterns.md
31. rust/cli-design.md ⭐
32. rust/cli-argument-parsing.md
33. rust/cli-configuration.md
34. rust/cli-error-messages.md
35. rust/cli-interactive.md ⭐
36. rust/cli-output-formatting.md
37. rust/modular-design.md
38. rust/trait-based-design.md ⭐
39. rust/error-handling.md
40. project-structures/rust/cli-project-layout.md

### Learning - Knowledge Base (6 files)
41. architecture/ddd-implementation-guide.md
42. architecture/hexagonal-implementation-guide.md
43. architecture/rust/cli-architecture-patterns.md
44. architecture/rust/dependency-inversion.md
45. architecture/rust/domain-driven-design.md
46. architecture/rust/modular-composition.md

**Total Context Files:** 46

---

## Summary

### Key Violations (CRITICAL)

1. **SRP**: `AppModel` in TUI mixes business + UI state
2. **ISP**: `Component` trait with 20+ methods (should be ≤7 per trait)
3. **DIP**: TUI depends on concrete types (should depend on traits)
4. **DRY**: Duplicate DI + lifecycle in TUI and CLI

### Fix Strategy (Priority Order)

1. **Extract business logic** → `ricecoder-app` (NEW crate)
2. **Consolidate infrastructure** → `ricecoder-infrastructure` (NEW crate)
3. **Apply ISP to Component trait** → Split into 5 focused traits
4. **Inject dependencies via traits** → StateProvider, EventSink

### OpenCode Feature Gaps (Top 10 by Priority)

| # | Feature | Complexity | Priority |
|---|---------|------------|----------|
| 1 | Prompt history (persistent, 100 max, shell mode) | Low | P0 (critical UX) |
| 2 | Command palette (Cmd+Shift+P) | Medium | P0 (core workflow) |
| 3 | Slash commands | Medium | P0 (extensibility) |
| 4 | Message rail (navigation, undo) | Medium | P1 (navigation) |
| 5 | File attachments (`@` autocomplete) | High | P1 (functionality) |
| 6 | Persisted state wrapper | Low | P1 (reliability) |
| 7 | Notification system | Medium | P2 (UX polish) |
| 8 | Review panel (file diffs) | Medium | P2 (code review) |
| 9 | Token usage display | Low | P2 (awareness) |
| 10 | Auto-focus input | Low | P2 (convenience) |

### Estimated Effort

- **Phase 1 (Architecture):** 2 weeks, 2-3 engineers
- **Phase 2 (UI Components):** 2 weeks, 2 engineers
- **Phase 3 (State):** 1 week, 1 engineer
- **Phase 4 (Layout):** 1 week, 1-2 engineers
- **Phase 5 (Testing):** 1 week, 1 engineer

**Total:** 7 weeks, 2-3 engineers average

---

**END OF REPORT**
