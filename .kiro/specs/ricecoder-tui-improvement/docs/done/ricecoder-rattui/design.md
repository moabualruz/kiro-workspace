# Design Document

## Overview

This design document describes the technical architecture and implementation approach for the RiceCoder TUI Improvement feature. The design builds upon the existing ricecoder crate structure, enhancing and extending existing crates rather than replacing them.

### Design Principles

1. **Elm Architecture Pattern (TEA)**: Model-Update-View cycle with immutable state updates and structural sharing
2. **Component Architecture**: Modular UI components with clear event interfaces and composition patterns
3. **Async-First with Tokio**: All I/O operations use async/await with proper cancellation and error handling
4. **Progressive Enhancement**: Feature detection for terminal capabilities (colors, unicode, mouse, screen readers)
5. **WCAG 2.1 AA Accessibility**: Keyboard navigation, focus management, screen reader announcements, semantic structure
6. **Performance Optimized**: 60 FPS rendering with virtual scrolling, lazy loading, and efficient state diffing
7. **Error Resilient**: Comprehensive error boundaries, recovery workflows, and graceful degradation
8. **TUI Layer Isolation**: Terminal-specific code only; business logic in separate domain crates
9. **Configuration-Driven**: YAML/JSONC configuration with schema validation and runtime hot-reload
10. **Plugin Architecture**: Extensible system for themes, components, and third-party integrations
11. **Type Safety First**: Leverage Rust's type system for compile-time correctness and API safety
12. **Workspace Organization**: Flat crate layout for large projects with minimal inter-crate dependencies

### Existing Crates to Enhance

The following existing crates will be enhanced with new features:

| Crate | Current Purpose | Enhancements |
|-------|-----------------|--------------|
| `ricecoder-tui` | Terminal UI with themes, widgets, chat, diff | Banner SVG rendering, responsive layout improvements, command palette widget, scroll management |
| `ricecoder-sessions` | Multi-session support with persistence | Compaction algorithm, export to markdown, auto-summarization, title generation |
| `ricecoder-storage` | Data persistence and configuration | Configuration priority merging, schema validation, hot-reload |
| `ricecoder-providers` | AI provider integration | Connection status monitoring, model metadata display, provider switching UI |
| `ricecoder-tools` | Webfetch, patch, todo, search tools | File editing with 9 strategies, batch execution, Levenshtein matching |
| `ricecoder-files` | File operations | File watching with debounce, ripgrep integration, glob patterns |
| `ricecoder-commands` | Command system | Slash command palette, fuzzy search, command history |
| `ricecoder-keybinds` | Keyboard shortcuts | Vim mode enhancements, leader key, context-aware bindings |
| `ricecoder-lsp` | Internal LSP rules and semantic analysis | Diagnostics display in TUI, hover info rendering |
| `ricecoder-external-lsp` | External LSP server integration | TUI integration for diagnostics, status display |
| `ricecoder-github` | GitHub integration | PR handling UI, workflow generation |
| `ricecoder-mcp` | MCP server integration | Server status display, tool fetching UI |
| `ricecoder-undo-redo` | Undo/redo system | File change tracking, state snapshots, session-scoped history |
| `ricecoder-agents` | Agent system | Permission management UI, agent mode selection |
| `ricecoder-execution` | Execution engine | Bash execution with progress, timeout handling |
| `ricecoder-images` | Image handling and display | Banner SVG rendering, sixel/unicode fallback |
| `ricecoder-orchestration` | Workflow orchestration | TUI integration for workflow status |
| `ricecoder-permissions` | Permission management | Permission prompts in TUI |

### New Crates (Minimal - Only When Necessary)

Only introduce new crates when functionality doesn't fit existing crates:

| Crate | Purpose | Justification |
|-------|---------|---------------|
| `ricecoder-help` | Help system and documentation | Dedicated help dialog, searchable documentation, keyboard shortcut reference |
| `ricecoder-vcs` | VCS integration | Git branch tracking, status display in status bar (git2 already in deps) |

### Accessibility and Progressive Enhancement

**WCAG 2.1 AA Compliance**:

- **Keyboard Navigation**: All interactive elements accessible via keyboard
- **Screen Reader Support**: Semantic structure with announcements for state changes
- **Focus Management**: Clear focus indicators and logical tab order
- **Color Independence**: Information conveyed without relying solely on color
- **High Contrast Support**: Themes with sufficient contrast ratios

**Progressive Enhancement**:

- **Capability Detection**: Automatic detection of terminal features (colors, unicode, mouse)
- **Graceful Degradation**: Fallbacks for limited terminal capabilities
- **Feature Toggling**: Runtime feature enable/disable based on capabilities
- **Configuration Overrides**: User preferences override automatic detection

### Async Architecture

**Tokio-Based Event Loop**:

- **Non-blocking Event Polling**: Uses `tokio::time::timeout` for responsive input
- **Cancellation Tokens**: All operations support graceful cancellation
- **Background Processing**: Async tasks for long-running operations
- **Channel Communication**: Typed channels for inter-task communication

**Error Handling**:

- **Result-Based**: All operations return `Result<T, E>` with specific error types
- **Error Recovery**: Automatic retry with exponential backoff
- **User Feedback**: Clear error messages with recovery suggestions
- **Logging Integration**: Structured logging with tracing

**Note**: Theme management will be moved from `ricecoder-tui` to `ricecoder-themes` during structural refactoring. Observability will be added to existing logging infrastructure.

### Workspace Organization

Following Rust workspace best practices for large projects:

**Flat Crate Structure**:

- All crates at workspace root level
- Clear naming conventions (ricecoder-{domain})
- Minimal inter-crate dependencies
- Shared build directory for efficiency

**Dependency Management**:

- Workspace-level dependency specifications
- Version inheritance for consistent builds
- Optional dependencies for feature gating
- Dev-dependencies shared across crates

**Build Optimization**:

- Parallel compilation across crates
- Incremental builds with proper caching
- Shared target directory reduces disk usage
- Profile-specific optimizations

---

## Architecture

### High-Level Architecture

Following Domain-Driven Design principles and layered architecture patterns:

```
┌─────────────────────────────────────────────────────────────────────┐
│                     Terminal User Interface Layer                     │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐   │
│  │     TEA      │ │ Components  │ │   Layout    │ │   Themes    │   │
│  │  Framework   │ │   System    │ │   Manager   │ │   Manager   │   │
│  └─────────────┘ └─────────────┘ └─────────────┘ └─────────────┘   │
├─────────────────────────────────────────────────────────────────────┤
│                        Application Logic Layer                       │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐   │
│  │  Commands   │ │  Sessions   │ │    Tools    │ │  Providers  │   │
│  │   System    │ │   Manager   │ │   Registry  │ │   Manager   │   │
│  └─────────────┘ └─────────────┘ └─────────────┘ └─────────────┘   │
├─────────────────────────────────────────────────────────────────────┤
│                        Integration Layer                             │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐   │
│  │     LSP     │ │     MCP     │ │   GitHub    │ │     VCS     │   │
│  │   Client    │ │   Client    │ │   Client    │ │   Client    │   │
│  └─────────────┘ └─────────────┘ └─────────────┘ └─────────────┘   │
├─────────────────────────────────────────────────────────────────────┤
│                        Infrastructure Layer                          │
│  ┌─────────────┐ ┌─────────────┐ ┌─────────────┐ ┌─────────────┐   │
│  │   Storage   │ │   Logging   │ │   Config    │ │   Events    │   │
│  │   Manager   │ │   System    │ │   Loader    │ │     Bus     │   │
│  └─────────────┘ └─────────────┘ └─────────────┘ └─────────────┘   │
└─────────────────────────────────────────────────────────────────────┘
```

**TEA Framework**: Implements the Elm Architecture pattern with Model-Update-View cycle, immutable state updates, and structural sharing
**Component System**: Modular UI components with typed event interfaces, clear lifecycle management, and separation of concerns
**Async Integration**: Tokio-based async event handling with proper cancellation tokens and non-blocking operations
**Domain Layers**: Clear separation between UI, application logic, integration, and infrastructure following DDD principles

### Component Interaction Flow

Following Ratatui best practices and TEA pattern with async enhancements:

```
User Input → Event Polling (Async, Non-blocking) → Message Creation → Update (Pure, Immutable) → View (Render)
      ↑                                           │                              │
      └───────────────────────────────────────────┼──────────────────────────────┘
                           Event Loop (Tokio) with Cancellation Support
```

**Key Architectural Patterns**:

- **Async Event Handling**: Uses `tokio::time::timeout` for non-blocking event polling with configurable timeouts
- **Typed Messages**: Strongly-typed Message enum for all state changes with composition support
- **Pure Updates**: State transitions are pure functions with structural sharing and atomic updates
- **Component Composition**: Widgets implement `Widget` trait with clear event interfaces and lifecycle management
- **Cancellation Support**: All async operations support cancellation tokens for graceful shutdown
- **Error Boundaries**: Comprehensive error handling with recovery workflows and user feedback

### Domain-Driven Design Application

**Bounded Contexts**:

- **TUI Context**: Terminal-specific rendering, input handling, and UI state management
- **Session Context**: Conversation management, message storage, and session lifecycle
- **Tool Context**: External tool execution, file operations, and command processing
- **Provider Context**: AI provider integration, model management, and API communication
- **Integration Context**: LSP, MCP, GitHub, and VCS integrations

**Aggregates and Entities**:

- **Session Aggregate**: Root entity managing messages, metadata, and session state
- **Tool Aggregate**: Root entity managing tool execution, parameters, and results
- **Provider Aggregate**: Root entity managing provider connections and model configurations
- **UI Component Aggregate**: Root entity managing component state and interactions

**Value Objects**:

- **Message**: Immutable message content with metadata
- **ToolResult**: Immutable execution results with status
- **Configuration**: Immutable configuration values with validation
- **Theme**: Immutable theme definitions with color schemes

### Component Architecture Details

**Component Traits**:

```rust
pub trait Component {
    type Message;
    type Model;

    fn update(&mut self, message: Self::Message) -> Option<Self::Message>;
    fn view(&self, frame: &mut Frame, area: Rect);
    fn init(&mut self) -> Result<(), Error>;
    fn shutdown(&mut self) -> Result<(), Error>;
}
```

**Event System**:

- **Typed Events**: Strongly-typed event enums for inter-component communication
- **Event Bubbling**: Hierarchical event propagation with cancellation support
- **Event Filtering**: Selective event handling based on component state
- **Async Event Handling**: Non-blocking event processing with backpressure

**State Management**:

- **Immutable Updates**: Structural sharing for efficient state transitions
- **State Validation**: Runtime validation of state invariants
- **State Serialization**: Debug support with state inspection and time-travel
- **State Synchronization**: Cross-component state consistency

### Crate Dependency Graph (Existing + Enhanced)

```
ricecoder-cli
├── ricecoder-tui (enhanced)
│   ├── ricecoder-keybinds (enhanced)
│   ├── ricecoder-images (enhanced - banner rendering)
│   └── ricecoder-help (new)
├── ricecoder-sessions (enhanced)
│   ├── ricecoder-undo-redo (enhanced)
│   └── ricecoder-storage (enhanced)
├── ricecoder-commands (enhanced)
├── ricecoder-tools (enhanced)
│   ├── ricecoder-files (enhanced)
│   └── ricecoder-execution (enhanced)
├── ricecoder-providers (enhanced)
├── ricecoder-lsp (enhanced - internal rules)
├── ricecoder-external-lsp (enhanced - external servers)
├── ricecoder-mcp (enhanced)
├── ricecoder-github (enhanced)
├── ricecoder-vcs (new - git integration)
├── ricecoder-agents (enhanced)
├── ricecoder-permissions (enhanced)
└── ricecoder-orchestration (enhanced)
```

### Elm Architecture Implementation

The TUI follows the Elm Architecture pattern for predictable state management:

```
┌─────────────┐    ┌─────────────┐    ┌─────────────┐
│   Model     │───▶│   Update    │───▶│    View     │
│  (State)    │    │ (Messages)  │    │  (Render)   │
└─────────────┘    └─────────────┘    └─────────────┘
       ▲                     │             │
       └─────────────────────┼─────────────┘
                             ▼
                    ┌─────────────┐
                    │  Commands   │
                    │  (Effects)  │
                    └─────────────┘
```

**Model**: Immutable application state with structural sharing
**Update**: Pure functions processing messages to produce new state
**View**: Pure rendering functions producing UI from state
**Commands**: Side effects (I/O, async operations) with proper cancellation

### Reactive State Management

**Core State Structure**:

```rust
#[derive(Clone)]
pub struct AppModel {
    // UI State
    pub mode: AppMode,
    pub theme: Theme,
    pub layout: LayoutState,

    // Domain State
    pub sessions: SessionState,
    pub commands: CommandState,
    pub tools: ToolState,

    // Async State
    pub pending_operations: HashMap<OperationId, PendingOperation>,
    pub subscriptions: Vec<Subscription>,
}

#[derive(Clone)]
pub enum AppMessage {
    // User Input
    KeyPress(KeyEvent),
    MouseEvent(MouseEvent),
    Resize(u16, u16),

    // Async Results
    CommandCompleted(CommandResult),
    FileChanged(FileChangeEvent),
    NetworkResponse(NetworkResult),

    // UI Updates
    ModeChanged(AppMode),
    ThemeChanged(Theme),
    LayoutChanged(LayoutState),
}
```

**State Update Pattern**:

```rust
impl AppModel {
    pub fn update(self, message: AppMessage) -> (Self, Vec<Command>) {
        match message {
            AppMessage::KeyPress(key) => self.handle_key_press(key),
            AppMessage::CommandCompleted(result) => self.handle_command_result(result),
            AppMessage::FileChanged(event) => self.handle_file_change(event),
            _ => (self, vec![]),
        }
    }
}
```

### Performance Optimization Architecture

**60 FPS Rendering Pipeline**:

```
Input Events → State Updates → Virtual DOM Diff → Targeted Re-renders → Frame Buffer
     ↓             ↓              ↓                    ↓                ↓
  Debounced    Batched       Minimal Updates     GPU Acceleration   Double Buffering
```

**Virtualization System**:

```rust
pub struct VirtualList<T> {
    items: Vec<T>,
    visible_range: Range<usize>,
    item_height: u16,
    scroll_offset: u16,
    cache: HashMap<usize, RenderedItem>,
}

impl<T> VirtualList<T> {
    pub fn render_visible(&self, area: Rect) -> Vec<Line> {
        let start_idx = (self.scroll_offset / self.item_height) as usize;
        let visible_count = (area.height / self.item_height) as usize;

        (start_idx..start_idx + visible_count)
            .filter_map(|idx| self.render_item_cached(idx))
            .collect()
    }
}
```

**Memory Management**:

- **Object Pooling**: Reuse frequently allocated objects
- **Lazy Loading**: Load components on demand
- **Garbage Collection**: Periodic cleanup of unused resources
- **Memory Monitoring**: Track and limit memory usage

### Accessibility Architecture

**WCAG 2.1 AA Compliance**:

```rust
pub struct AccessibilityManager {
    screen_reader_enabled: bool,
    high_contrast_mode: bool,
    keyboard_navigation: KeyboardNavigation,
    focus_manager: FocusManager,
    announcements: Vec<ScreenReaderAnnouncement>,
}

pub struct KeyboardNavigation {
    tab_order: Vec<ComponentId>,
    current_focus: ComponentId,
    shortcuts: HashMap<KeyEvent, Action>,
}

pub enum ScreenReaderAnnouncement {
    FocusChanged { component: String, description: String },
    ContentChanged { content: String, priority: Priority },
    Error { message: String, suggestion: Option<String> },
}
```

**Keyboard Navigation**:

- Logical tab order following reading direction
- Skip links for quick navigation
- Keyboard shortcuts with customizable keybindings
- Focus indicators with high contrast support

### Error Handling and Recovery

**Error Boundary Pattern**:

```rust
pub struct ErrorBoundary<T> {
    component: T,
    error_state: Option<ErrorState>,
    recovery_strategy: RecoveryStrategy,
}

pub enum RecoveryStrategy {
    Retry { attempts: u32, backoff: Duration },
    Fallback { component: Box<dyn Component> },
    UserChoice { options: Vec<RecoveryOption> },
}

impl<T: Component> ErrorBoundary<T> {
    pub fn render(&self, state: &AppState) -> Result<RenderResult, Error> {
        match self.error_state {
            Some(ref error) => self.render_error_fallback(error),
            None => self.component.render(state).map_err(|e| {
                self.error_state = Some(e.into());
                self.attempt_recovery()
            }),
        }
    }
}
```

**Comprehensive Error Types**:

```rust
#[derive(thiserror::Error, Debug)]
pub enum TuiError {
    #[error("Terminal capability not supported: {feature}")]
    CapabilityNotSupported { feature: String },

    #[error("Rendering failed: {source}")]
    RenderError { #[from] source: RenderError },

    #[error("State corruption detected: {details}")]
    StateCorruption { details: String },

    #[error("Async operation timeout: {operation} after {timeout:?}")]
    Timeout { operation: String, timeout: Duration },
}
```

### Progressive Enhancement System

**Capability Detection**:

```rust
#[derive(Debug, Clone)]
pub struct TerminalCapabilities {
    pub colors: ColorSupport,
    pub unicode: bool,
    pub mouse: bool,
    pub sixel: bool,
    pub kitty: bool,
    pub iterm2: bool,
    pub screen_reader: bool,
}

pub enum ColorSupport {
    None,
    Basic16,
    Extended256,
    TrueColor,
}

impl TerminalCapabilities {
    pub fn detect() -> Self {
        Self {
            colors: Self::detect_color_support(),
            unicode: Self::detect_unicode_support(),
            mouse: Self::detect_mouse_support(),
            sixel: Self::detect_sixel_support(),
            kitty: Self::detect_kitty_support(),
            iterm2: Self::detect_iterm2_support(),
            screen_reader: Self::detect_screen_reader(),
        }
    }
}
```

**Feature Adaptation**:

```rust
pub trait ProgressiveEnhancement {
    fn basic_render(&self, state: &AppState) -> RenderResult;
    fn enhanced_render(&self, state: &AppState, caps: &TerminalCapabilities) -> RenderResult;

    fn render(&self, state: &AppState, caps: &TerminalCapabilities) -> RenderResult {
        if caps.supports_enhancement() {
            self.enhanced_render(state, caps)
        } else {
            self.basic_render(state)
        }
    }
}
```

### Real-Time Updates and Streaming

**Streaming Architecture**:

```rust
pub struct StreamingManager {
    active_streams: HashMap<StreamId, StreamState>,
    event_bus: EventBus,
    cancellation_tokens: HashMap<StreamId, CancellationToken>,
}

pub struct StreamState {
    id: StreamId,
    source: StreamSource,
    buffer: CircularBuffer<String>,
    subscribers: Vec<StreamSubscriber>,
    last_update: Instant,
}

#[async_trait]
pub trait StreamSource {
    async fn connect(&mut self) -> Result<(), StreamError>;
    async fn read_chunk(&mut self) -> Result<Option<String>, StreamError>;
    async fn disconnect(&mut self) -> Result<(), StreamError>;
}
```

**Real-Time UI Updates**:

```rust
pub struct ReactiveRenderer {
    last_render: Instant,
    fps_counter: FpsCounter,
    dirty_regions: Vec<Rect>,
    update_scheduler: UpdateScheduler,
}

impl ReactiveRenderer {
    pub async fn render_reactive(&mut self, model: &AppModel) -> Result<(), RenderError> {
        let now = Instant::now();

        // Check for real-time updates
        if self.has_pending_updates() {
            self.schedule_immediate_render();
        }

        // Maintain 60 FPS target
        let target_frame_time = Duration::from_millis(16); // ~60 FPS
        if now.duration_since(self.last_render) >= target_frame_time {
            self.perform_render(model).await?;
            self.last_render = now;
        }

        Ok(())
    }
}
```

### Plugin Architecture

**Plugin System Design**:

```rust
pub trait Plugin: Send + Sync {
    fn id(&self) -> PluginId;
    fn name(&self) -> &str;
    fn version(&self) -> &str;

    fn initialize(&mut self, context: &PluginContext) -> Result<(), PluginError>;
    fn update(&mut self, message: &PluginMessage) -> Vec<PluginMessage>;
    fn render(&self, area: Rect, state: &AppState) -> Result<Vec<Line>, RenderError>;
    fn cleanup(&mut self) -> Result<(), PluginError>;
}

pub struct PluginManager {
    plugins: HashMap<PluginId, Box<dyn Plugin>>,
    registry: PluginRegistry,
    sandbox: PluginSandbox,
}

impl PluginManager {
    pub async fn load_plugin(&mut self, path: &Path) -> Result<PluginId, PluginError> {
        let plugin = self.sandbox.load_plugin(path).await?;
        let id = plugin.id();

        plugin.initialize(&self.create_context())?;
        self.plugins.insert(id, plugin);

        Ok(id)
    }
}
```

### Memory Management and Optimization

**Memory Pool System**:

```rust
pub struct MemoryPool<T> {
    available: Vec<T>,
    factory: Box<dyn Fn() -> T>,
    max_size: usize,
}

impl<T> MemoryPool<T> {
    pub fn acquire(&mut self) -> T {
        self.available.pop().unwrap_or_else(|| (self.factory)())
    }

    pub fn release(&mut self, item: T) {
        if self.available.len() < self.max_size {
            self.available.push(item);
        }
    }
}
```

**Lazy Loading System**:

```rust
pub struct LazyLoader<T> {
    factory: Box<dyn Fn() -> Result<T, LoadError>>,
    cache: Option<T>,
    loading: Arc<Mutex<bool>>,
}

impl<T> LazyLoader<T> {
    pub async fn get(&mut self) -> Result<&T, LoadError> {
        if let Some(ref item) = self.cache {
            return Ok(item);
        }

        let mut loading = self.loading.lock().await;
        if *loading {
            // Wait for other task to complete loading
            while self.cache.is_none() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            return Ok(self.cache.as_ref().unwrap());
        }

        *loading = true;
        drop(loading);

        let item = (self.factory)()?;
        self.cache = Some(item);

        Ok(self.cache.as_ref().unwrap())
    }
}
```

---

## Components and Interfaces

### 1. TUI Layer Components (ricecoder-tui)

#### 1.1 Banner Component

**Enhancement to**: `ricecoder-tui`

```rust
// src/tui/components/banner.rs

pub struct BannerComponent {
    renderer: BannerRenderer,
    cache: BannerCache,
    config: BannerConfig,
}

pub enum BannerRenderer {
    Sixel(SixelRenderer),
    Unicode(UnicodeRenderer),
    Ascii(AsciiRenderer),
    Text(TextRenderer),
}

pub struct BannerConfig {
    pub enabled: bool,
    pub height: u16,
    pub svg_path: PathBuf,
    pub fallback_text: String,
}

impl BannerComponent {
    pub fn new(config: BannerConfig, terminal_caps: &TerminalCapabilities) -> Self;
    pub fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme);
    pub fn detect_renderer(caps: &TerminalCapabilities) -> BannerRenderer;
}

pub trait BannerRendererTrait {
    fn render(&self, svg_data: &[u8], width: u16, height: u16) -> Result<Vec<u8>>;
    fn to_terminal_output(&self, rendered: &[u8], theme: &Theme) -> String;
}
```

#### 1.2 Layout Manager

**Enhancement to**: `ricecoder-tui`

```rust
// src/tui/layout/manager.rs

pub struct LayoutManager {
    config: LayoutConfig,
    areas: LayoutAreas,
    constraints: Vec<Constraint>,
}

pub struct LayoutAreas {
    pub banner: Option<Rect>,
    pub sidebar: Option<Rect>,
    pub chat: Rect,
    pub input: Rect,
    pub status: Rect,
}

pub struct LayoutConfig {
    pub banner_height: u16,
    pub sidebar_width: u16,
    pub sidebar_enabled: bool,
    pub input_height: u16,
    pub min_width: u16,
    pub min_height: u16,
}

impl LayoutManager {
    pub fn new(config: LayoutConfig) -> Self;
    pub fn calculate(&mut self, terminal_size: Rect) -> LayoutAreas;
    pub fn handle_resize(&mut self, new_size: Rect);
    pub fn toggle_sidebar(&mut self);
    pub fn is_degraded(&self) -> bool;
}
```

#### 1.3 Widget Library

**Enhancement to**: `ricecoder-tui`

```rust
// src/tui/widgets/mod.rs

pub mod chat;
pub mod input;
pub mod status_bar;
pub mod sidebar;
pub mod command_palette;
pub mod file_picker;
pub mod help_dialog;
pub mod message;
pub mod scroll_view;

// Chat widget with message rendering
pub struct ChatWidget {
    messages: Vec<MessageWidget>,
    scroll_state: ScrollState,
    theme: Theme,
}

// Input widget with vim mode support
pub struct InputWidget {
    textarea: TextArea,
    mode: InputMode,
    vim_state: Option<VimState>,
}

// Status bar with dynamic sections
pub struct StatusBarWidget {
    sections: Vec<StatusSection>,
    theme: Theme,
}

// Command palette with fuzzy search
pub struct CommandPaletteWidget {
    commands: Vec<Command>,
    filter: String,
    selected: usize,
    visible: bool,
}
```

### 2. Theme System (ricecoder-tui - ENHANCE EXISTING)

**Enhancement to**: `ricecoder-tui` (theme.rs, theme_loader.rs, theme_registry.rs already exist)

```rust
// crates/ricecoder-themes/src/lib.rs

pub struct ThemeManager {
    current: Theme,
    available: HashMap<String, Theme>,
    custom_dir: PathBuf,
}

pub struct Theme {
    pub name: String,
    pub dark_mode: bool,
    pub colors: ThemeColors,
    pub syntax: SyntaxColors,
    pub markdown: MarkdownColors,
    pub diff: DiffColors,
}

pub struct ThemeColors {
    pub background: Color,
    pub foreground: Color,
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
    pub info: Color,
    pub border: Color,
    pub border_focus: Color,
    pub selection: Color,
    pub cursor: Color,
    pub muted: Color,
}

pub struct SyntaxColors {
    pub comment: Color,
    pub keyword: Color,
    pub function: Color,
    pub variable: Color,
    pub string: Color,
    pub number: Color,
    pub type_name: Color,
    pub operator: Color,
    pub punctuation: Color,
}

impl ThemeManager {
    pub fn new(config_dir: PathBuf) -> Result<Self>;
    pub fn load_builtin_themes(&mut self);
    pub fn load_custom_themes(&mut self) -> Result<()>;
    pub fn set_theme(&mut self, name: &str) -> Result<()>;
    pub fn get_theme(&self) -> &Theme;
    pub fn list_themes(&self) -> Vec<&str>;
    pub fn adapt_to_terminal(&mut self, caps: &TerminalCapabilities);
}

// Built-in themes
pub const BUILTIN_THEMES: &[&str] = &[
    "aura", "ayu", "catppuccin-latte", "catppuccin-frappe",
    "catppuccin-macchiato", "catppuccin-mocha", "dracula",
    "gruvbox-dark", "gruvbox-light", "monokai", "nord",
    "one-dark", "one-light", "solarized-dark", "solarized-light",
    "tokyo-night", "tokyo-night-storm", "tokyo-night-moon",
    "tokyo-night-day", "everforest-dark", "everforest-light",
    "kanagawa", "rose-pine", "synthwave", "material-dark",
    "material-light", "palenight",
];
```

### 3. Session Management (ricecoder-sessions)

**Enhancement to**: `ricecoder-sessions`

```rust
// crates/ricecoder-sessions/src/lib.rs

// Add to existing SessionManager
impl SessionManager {
    // New methods for TUI improvement
    pub async fn compact(&mut self, session_id: &str) -> Result<CompactionResult>;
    pub async fn export_markdown(&self, session_id: &str) -> Result<String>;
    pub async fn generate_summary(&self, session_id: &str) -> Result<SessionSummary>;
    pub async fn generate_title(&self, session_id: &str) -> Result<String>;
}

pub struct CompactionResult {
    pub original_tokens: usize,
    pub compacted_tokens: usize,
    pub messages_compacted: usize,
    pub summary: String,
}

pub struct SessionSummary {
    pub title: String,
    pub topics: Vec<String>,
    pub files_modified: Vec<PathBuf>,
    pub tools_used: Vec<String>,
    pub message_count: usize,
    pub token_count: usize,
}

// Message types enhancement
pub enum MessagePart {
    Text(String),
    Reasoning(String),
    ToolInvocation(ToolInvocation),
    ToolResult(ToolResult),
    FileReference(FileReference),
    Image(ImageReference),
    Code { language: String, content: String },
    Error(String),
}

pub struct Message {
    pub id: String,
    pub role: MessageRole,
    pub parts: Vec<MessagePart>,
    pub timestamp: DateTime<Utc>,
    pub metadata: MessageMetadata,
}
```

### 4. Command System (ricecoder-commands)

**Enhancement to**: `ricecoder-commands`

```rust
// crates/ricecoder-commands/src/lib.rs

pub struct CommandRegistry {
    commands: HashMap<String, Box<dyn Command>>,
    aliases: HashMap<String, String>,
}

pub trait Command: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn aliases(&self) -> &[&str];
    fn category(&self) -> CommandCategory;
    fn parameters(&self) -> &[CommandParameter];
    async fn execute(&self, ctx: &CommandContext, args: &[String]) -> Result<CommandResult>;
}

pub enum CommandCategory {
    Session,
    Navigation,
    Tools,
    Settings,
    Help,
    Debug,
}

pub struct CommandContext {
    pub session: Arc<SessionManager>,
    pub provider: Arc<ProviderManager>,
    pub theme: Arc<ThemeManager>,
    pub storage: Arc<Storage>,
}

// Built-in commands
pub struct HelpCommand;
pub struct ModelsCommand;
pub struct ExitCommand;
pub struct NewSessionCommand;
pub struct SessionsCommand;
pub struct ThemesCommand;
pub struct CompactCommand;
pub struct ExportCommand;
pub struct UndoCommand;
pub struct RedoCommand;
pub struct DetailsCommand;
pub struct ClearCommand;
pub struct RenameCommand;
pub struct DeleteCommand;
pub struct CopyCommand;
pub struct SettingsCommand;
pub struct DebugCommand;
```

### 5. Tool System (ricecoder-tools)

**Enhancement to**: `ricecoder-tools`

```rust
// crates/ricecoder-tools/src/edit.rs

pub struct FileEditTool {
    strategies: Vec<Box<dyn EditStrategy>>,
}

pub trait EditStrategy: Send + Sync {
    fn name(&self) -> &str;
    fn try_apply(&self, content: &str, old: &str, new: &str) -> Option<String>;
}

// 9 Edit Strategies
pub struct SimpleStrategy;           // Exact match
pub struct LineTrimmedStrategy;      // Trim whitespace
pub struct BlockAnchorStrategy;      // First/last line anchors
pub struct IndentNormalizedStrategy; // Normalize indentation
pub struct WhitespaceNormalizedStrategy; // Normalize all whitespace
pub struct LevenshteinStrategy {     // Fuzzy match
    threshold: f64,
}
pub struct LineByLineStrategy;       // Line-by-line matching
pub struct RegexStrategy;            // Regex matching
pub struct AstBasedStrategy;         // AST-based (language-specific)

impl FileEditTool {
    pub fn new() -> Self {
        Self {
            strategies: vec![
                Box::new(SimpleStrategy),
                Box::new(LineTrimmedStrategy),
                Box::new(BlockAnchorStrategy),
                Box::new(IndentNormalizedStrategy),
                Box::new(WhitespaceNormalizedStrategy),
                Box::new(LevenshteinStrategy { threshold: 0.1 }),
                Box::new(LineByLineStrategy),
                Box::new(RegexStrategy),
                Box::new(AstBasedStrategy),
            ],
        }
    }

    pub fn apply(&self, content: &str, old: &str, new: &str) -> Result<EditResult> {
        for strategy in &self.strategies {
            if let Some(result) = strategy.try_apply(content, old, new) {
                return Ok(EditResult {
                    content: result,
                    strategy_used: strategy.name().to_string(),
                });
            }
        }
        Err(EditError::NoMatchingStrategy)
    }
}

// Batch editing
pub struct BatchEditTool;

impl BatchEditTool {
    pub async fn execute(&self, edits: Vec<FileEdit>) -> Result<BatchEditResult> {
        let mut results = Vec::new();
        for edit in edits {
            let result = self.apply_single(edit).await;
            results.push(result);
        }
        Ok(BatchEditResult { results })
    }
}
```

### 6. Keybinding System (ricecoder-keybinds)

**Enhancement to**: `ricecoder-keybinds`

```rust
// crates/ricecoder-keybinds/src/lib.rs

pub struct KeybindManager {
    bindings: HashMap<KeybindContext, Vec<Keybind>>,
    leader_key: Option<Key>,
    leader_timeout: Duration,
    leader_active: bool,
}

pub enum KeybindContext {
    Global,
    Input,
    Chat,
    Dialog,
    CommandPalette,
    FilePicker,
}

pub struct Keybind {
    pub keys: Vec<Key>,
    pub action: String,
    pub description: String,
}

pub struct Key {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl KeybindManager {
    pub fn new(config: KeybindConfig) -> Self;
    pub fn load_from_config(&mut self, path: &Path) -> Result<()>;
    pub fn match_key(&self, key: &Key, context: KeybindContext) -> Option<&str>;
    pub fn activate_leader(&mut self);
    pub fn deactivate_leader(&mut self);
    pub fn is_leader_active(&self) -> bool;
    pub fn get_bindings(&self, context: KeybindContext) -> &[Keybind];
}

// Vim mode support
pub struct VimState {
    pub mode: VimMode,
    pub register: Option<char>,
    pub count: Option<usize>,
    pub pending_operator: Option<VimOperator>,
}

pub enum VimMode {
    Normal,
    Insert,
    Visual,
    VisualLine,
    Command,
}

pub enum VimOperator {
    Delete,
    Yank,
    Change,
    Indent,
    Outdent,
}
```

---

## Data Models

### Core Data Structures

#### Message Model (ricecoder-sessions)

```rust
// crates/ricecoder-sessions/src/message.rs

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub role: MessageRole,
    pub parts: Vec<MessagePart>,
    pub timestamp: DateTime<Utc>,
    pub metadata: MessageMetadata,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum MessageRole {
    User,
    Assistant,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessagePart {
    Text(String),
    Reasoning(ReasoningPart),
    ToolInvocation(ToolInvocationPart),
    ToolResult(ToolResultPart),
    FileReference(FileReferencePart),
    Image(ImagePart),
    Code(CodePart),
    Error(ErrorPart),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningPart {
    pub content: String,
    pub collapsed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInvocationPart {
    pub tool_name: String,
    pub parameters: serde_json::Value,
    pub status: ToolStatus,
    pub started_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResultPart {
    pub tool_name: String,
    pub result: serde_json::Value,
    pub status: ToolStatus,
    pub duration_ms: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ToolStatus {
    Pending,
    Running,
    Complete,
    Error,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileReferencePart {
    pub path: PathBuf,
    pub size: u64,
    pub content: Option<String>,
    pub line_range: Option<(usize, usize)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImagePart {
    pub path: Option<PathBuf>,
    pub data: Option<Vec<u8>>,
    pub mime_type: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodePart {
    pub language: String,
    pub content: String,
    pub filename: Option<String>,
    pub line_numbers: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorPart {
    pub message: String,
    pub code: Option<String>,
    pub recoverable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageMetadata {
    pub token_count: Option<usize>,
    pub model: Option<String>,
    pub provider: Option<String>,
    pub duration_ms: Option<u64>,
    pub cost: Option<f64>,
}

impl Message {
    pub fn new(role: MessageRole) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            role,
            parts: Vec::new(),
            timestamp: Utc::now(),
            metadata: MessageMetadata::default(),
        }
    }

    pub fn add_text(&mut self, text: impl Into<String>) {
        self.parts.push(MessagePart::Text(text.into()));
    }

    pub fn add_code(&mut self, language: impl Into<String>, content: impl Into<String>) {
        self.parts.push(MessagePart::Code(CodePart {
            language: language.into(),
            content: content.into(),
            filename: None,
            line_numbers: true,
        }));
    }
}
```

#### Session Model (ricecoder-sessions)

```rust
// crates/ricecoder-sessions/src/session.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub title: String,
    pub messages: Vec<Message>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub metadata: SessionMetadata,
    pub state: SessionState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionMetadata {
    pub message_count: usize,
    pub token_count: usize,
    pub provider: String,
    pub model: String,
    pub tags: Vec<String>,
    pub project_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionState {
    pub scroll_position: usize,
    pub input_content: String,
    pub input_cursor: usize,
    pub collapsed_tools: HashSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: String,
    pub title: String,
    pub preview: String,
    pub message_count: usize,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
```

#### Theme Model (ricecoder-themes)

```rust
// crates/ricecoder-themes/src/theme.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub name: String,
    pub display_name: String,
    pub dark_mode: bool,
    pub colors: ThemeColors,
    pub syntax: SyntaxColors,
    pub markdown: MarkdownColors,
    pub diff: DiffColors,
    pub ui: UiColors,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeColors {
    pub background: Color,
    pub background_panel: Color,
    pub background_element: Color,
    pub background_menu: Color,
    pub foreground: Color,
    pub foreground_muted: Color,
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub error: Color,
    pub warning: Color,
    pub success: Color,
    pub info: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiColors {
    pub border: Color,
    pub border_focus: Color,
    pub border_subtle: Color,
    pub selection: Color,
    pub cursor: Color,
    pub scrollbar: Color,
    pub scrollbar_hover: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyntaxColors {
    pub comment: Color,
    pub keyword: Color,
    pub function: Color,
    pub variable: Color,
    pub string: Color,
    pub number: Color,
    pub type_name: Color,
    pub operator: Color,
    pub punctuation: Color,
    pub constant: Color,
    pub attribute: Color,
    pub tag: Color,
    pub class: Color,
    pub interface: Color,
    pub namespace: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkdownColors {
    pub heading: Color,
    pub link: Color,
    pub code: Color,
    pub code_background: Color,
    pub blockquote: Color,
    pub emphasis: Color,
    pub strong: Color,
    pub list_marker: Color,
    pub table_border: Color,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffColors {
    pub added: Color,
    pub added_background: Color,
    pub removed: Color,
    pub removed_background: Color,
    pub modified: Color,
    pub context: Color,
    pub hunk_header: Color,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(hex: &str) -> Result<Self, ColorError> {
        // Parse #RRGGBB or #RRGGBBAA
    }

    pub fn to_ratatui(&self) -> ratatui::style::Color {
        ratatui::style::Color::Rgb(self.r, self.g, self.b)
    }

    pub fn to_ansi(&self, caps: &TerminalCapabilities) -> String {
        // Convert to appropriate ANSI escape sequence
    }
}
```

#### Configuration Model (ricecoder-storage)

```rust
// crates/ricecoder-storage/src/config.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub provider: ProviderConfig,
    pub theme: ThemeConfig,
    pub keybinds: KeybindConfig,
    pub ui: UiConfig,
    pub session: SessionConfig,
    pub tools: ToolsConfig,
    pub lsp: LspConfig,
    pub mcp: McpConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub default_provider: String,
    pub default_model: String,
    pub providers: HashMap<String, ProviderSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub name: String,
    pub dark_mode: bool,
    pub custom_themes_dir: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    pub banner: BannerConfig,
    pub sidebar: SidebarConfig,
    pub input: InputConfig,
    pub scroll_speed: u16,
    pub vim_mode: bool,
    pub show_line_numbers: bool,
    pub word_wrap: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BannerConfig {
    pub enabled: bool,
    pub height: u16,
    pub svg_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SidebarConfig {
    pub enabled: bool,
    pub width: u16,
    pub show_sessions: bool,
    pub show_files: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputConfig {
    pub height: u16,
    pub placeholder: String,
    pub send_on_enter: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub auto_save: bool,
    pub auto_save_interval_ms: u64,
    pub max_undo_history: usize,
    pub compact_threshold: f64,
    pub max_messages: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsConfig {
    pub bash: BashToolConfig,
    pub edit: EditToolConfig,
    pub read: ReadToolConfig,
    pub write: WriteToolConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BashToolConfig {
    pub enabled: bool,
    pub timeout_ms: u64,
    pub max_output_bytes: usize,
    pub require_confirmation: bool,
    pub blocked_commands: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditToolConfig {
    pub enabled: bool,
    pub strategies: Vec<String>,
    pub levenshtein_threshold: f64,
}
```

#### Tool Models (ricecoder-tools)

```rust
// crates/ricecoder-tools/src/models.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub parameters: ToolParameters,
    pub permission: ToolPermission,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolParameters {
    pub required: Vec<ToolParameter>,
    pub optional: Vec<ToolParameter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolParameter {
    pub name: String,
    pub description: String,
    pub param_type: ParameterType,
    pub default: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ParameterType {
    String,
    Integer,
    Float,
    Boolean,
    Array,
    Object,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ToolPermission {
    AutoApproved,
    RequiresConfirmation,
    Blocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub success: bool,
    pub output: serde_json::Value,
    pub error: Option<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEdit {
    pub path: PathBuf,
    pub old_content: String,
    pub new_content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditResult {
    pub path: PathBuf,
    pub success: bool,
    pub strategy_used: String,
    pub diff: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchEditResult {
    pub results: Vec<EditResult>,
    pub success_count: usize,
    pub failure_count: usize,
    pub total_lines_changed: usize,
}
```

---

## Correctness Properties

*A property is a characteristic or behavior that should hold true across all valid executions of a system-essentially, a formal statement about what the system should do. Properties serve as the bridge between human-readable specifications and machine-verifiable correctness guarantees.*

### Property 1: Theme Color Consistency

*For any* theme and any UI component, applying the theme colors and then reading them back should produce the same color values.

**Validates: Requirements 3.1, 3.2**

```rust
#[test]
fn theme_color_round_trip() {
    proptest!(|(theme in arb_theme())| {
        let manager = ThemeManager::new();
        manager.set_theme(&theme.name)?;
        let loaded = manager.get_theme();
        prop_assert_eq!(theme.colors, loaded.colors);
    });
}
```

### Property 2: Session Message Ordering

*For any* session with messages, the messages should always be ordered by timestamp, and adding a new message should preserve this ordering.

**Validates: Requirements 12.1, 12.2**

```rust
#[test]
fn session_message_ordering() {
    proptest!(|(messages in vec(arb_message(), 1..100))| {
        let mut session = Session::new();
        for msg in messages {
            session.add_message(msg);
        }
        let timestamps: Vec<_> = session.messages.iter().map(|m| m.timestamp).collect();
        prop_assert!(timestamps.windows(2).all(|w| w[0] <= w[1]));
    });
}
```

### Property 3: Undo/Redo Round Trip

*For any* sequence of user actions, performing undo followed by redo should restore the original state.

**Validates: Requirements 19.1, 19.2, 42.2, 42.3**

```rust
#[test]
fn undo_redo_round_trip() {
    proptest!(|(actions in vec(arb_action(), 1..50))| {
        let mut state = AppState::new();
        let mut undo_manager = UndoManager::new();
        
        for action in &actions {
            let snapshot = state.snapshot();
            state.apply(action);
            undo_manager.push(snapshot);
        }
        
        let final_state = state.clone();
        
        // Undo all
        for _ in 0..actions.len() {
            if let Some(snapshot) = undo_manager.undo() {
                state.restore(snapshot);
            }
        }
        
        // Redo all
        for _ in 0..actions.len() {
            if let Some(snapshot) = undo_manager.redo() {
                state.restore(snapshot);
            }
        }
        
        prop_assert_eq!(state, final_state);
    });
}
```

### Property 4: File Edit Strategy Correctness

*For any* file content and valid edit (old_content exists in file), at least one edit strategy should successfully apply the edit.

**Validates: Requirements 20.1, 20.2**

```rust
#[test]
fn file_edit_strategy_success() {
    proptest!(|(content in ".*", old in ".*", new in ".*")| {
        prop_assume!(content.contains(&old));
        
        let edit_tool = FileEditTool::new();
        let result = edit_tool.apply(&content, &old, &new);
        
        prop_assert!(result.is_ok());
        prop_assert!(result.unwrap().content.contains(&new));
    });
}
```

### Property 5: Command Palette Fuzzy Search

*For any* command list and search query, the filtered results should always include exact matches first, followed by fuzzy matches in decreasing relevance order.

**Validates: Requirements 9.1, 9.2**

```rust
#[test]
fn command_palette_search_ordering() {
    proptest!(|(commands in vec(arb_command(), 1..50), query in "[a-z]{1,10}")| {
        let palette = CommandPalette::new(commands);
        let results = palette.filter(&query);
        
        // Exact matches should come first
        let exact_idx = results.iter().position(|c| c.name == query);
        let fuzzy_idx = results.iter().position(|c| c.name != query && c.name.contains(&query));
        
        if let (Some(e), Some(f)) = (exact_idx, fuzzy_idx) {
            prop_assert!(e < f);
        }
    });
}
```

### Property 6: Layout Constraint Satisfaction

*For any* terminal size above minimum, the layout manager should produce non-overlapping areas that fill the available space.

**Validates: Requirements 2.1, 2.2**

```rust
#[test]
fn layout_no_overlap() {
    proptest!(|(width in 80u16..300, height in 24u16..100)| {
        let config = LayoutConfig::default();
        let mut manager = LayoutManager::new(config);
        let areas = manager.calculate(Rect::new(0, 0, width, height));
        
        let all_areas = vec![
            areas.banner,
            areas.sidebar,
            Some(areas.chat),
            Some(areas.input),
            Some(areas.status),
        ].into_iter().flatten().collect::<Vec<_>>();
        
        // Check no overlap
        for (i, a) in all_areas.iter().enumerate() {
            for (j, b) in all_areas.iter().enumerate() {
                if i != j {
                    prop_assert!(!rects_overlap(a, b));
                }
            }
        }
    });
}
```

### Property 7: Session Compaction Token Reduction

*For any* session with messages, compaction should reduce the total token count while preserving the most recent messages.

**Validates: Requirements FR-10**

```rust
#[test]
fn session_compaction_reduces_tokens() {
    proptest!(|(messages in vec(arb_message(), 10..100))| {
        let mut session = Session::new();
        for msg in messages {
            session.add_message(msg);
        }
        
        let original_tokens = session.metadata.token_count;
        let result = session.compact().await?;
        
        prop_assert!(result.compacted_tokens < original_tokens);
        prop_assert!(session.messages.last() == messages.last());
    });
}
```

### Property 8: Keybinding Context Isolation

*For any* keybinding registered in a specific context, it should only trigger when that context is active.

**Validates: Requirements 50.1, 50.2**

```rust
#[test]
fn keybinding_context_isolation() {
    proptest!(|(
        binding in arb_keybind(),
        context in arb_context(),
        active_context in arb_context()
    )| {
        let mut manager = KeybindManager::new();
        manager.register(binding.clone(), context);
        
        let matched = manager.match_key(&binding.key, active_context);
        
        if context == active_context {
            prop_assert!(matched.is_some());
        } else if context != KeybindContext::Global {
            prop_assert!(matched.is_none());
        }
    });
}
```

### Property 9: Message Part Serialization Round Trip

*For any* message with any combination of parts, serializing to JSON and deserializing should produce an equivalent message.

**Validates: Requirements 12.2, 12.4**

```rust
#[test]
fn message_serialization_round_trip() {
    proptest!(|(message in arb_message())| {
        let json = serde_json::to_string(&message)?;
        let deserialized: Message = serde_json::from_str(&json)?;
        
        prop_assert_eq!(message.id, deserialized.id);
        prop_assert_eq!(message.role, deserialized.role);
        prop_assert_eq!(message.parts.len(), deserialized.parts.len());
    });
}
```

### Property 10: Scroll Position Preservation

*For any* scroll position and terminal resize, the relative scroll position should be preserved within a reasonable tolerance.

**Validates: Requirements 8.4**

```rust
#[test]
fn scroll_position_preservation() {
    proptest!(|(
        content_height in 100usize..1000,
        scroll_pos in 0usize..100,
        old_height in 20u16..50,
        new_height in 20u16..50
    )| {
        prop_assume!(scroll_pos < content_height);
        
        let mut scroll = ScrollState::new(content_height, old_height as usize);
        scroll.set_position(scroll_pos);
        
        let relative_pos = scroll_pos as f64 / content_height as f64;
        
        scroll.handle_resize(new_height as usize);
        
        let new_relative = scroll.position() as f64 / content_height as f64;
        
        prop_assert!((relative_pos - new_relative).abs() < 0.1);
    });
}
```

### Property 11: Tool Execution Timeout

*For any* tool execution, if a timeout is configured, the execution should complete or be cancelled within the timeout period plus a small tolerance.

**Validates: Requirements 14.4, FR-5**

```rust
#[test]
fn tool_execution_timeout() {
    proptest!(|(timeout_ms in 100u64..5000)| {
        let config = BashToolConfig {
            timeout_ms,
            ..Default::default()
        };
        
        let tool = BashTool::new(config);
        let start = Instant::now();
        
        // Execute a command that would run forever
        let result = tool.execute("sleep 3600").await;
        
        let elapsed = start.elapsed();
        
        // Should complete within timeout + 100ms tolerance
        prop_assert!(elapsed.as_millis() <= timeout_ms as u128 + 100);
        prop_assert!(result.is_err() || result.unwrap().status == ToolStatus::Cancelled);
    });
}
```

### Property 12: Configuration Merge Priority

*For any* configuration values at different levels (CLI, env, project, user, default), the merge should respect priority order with CLI having highest priority.

**Validates: Requirements 39.1, FR-23**

```rust
#[test]
fn config_merge_priority() {
    proptest!(|(
        cli_value in option::of("[a-z]+"),
        env_value in option::of("[a-z]+"),
        project_value in option::of("[a-z]+"),
        user_value in option::of("[a-z]+"),
        default_value in "[a-z]+"
    )| {
        let config = ConfigLoader::new()
            .with_cli(cli_value.clone())
            .with_env(env_value.clone())
            .with_project(project_value.clone())
            .with_user(user_value.clone())
            .with_default(default_value.clone())
            .load()?;
        
        let expected = cli_value
            .or(env_value)
            .or(project_value)
            .or(user_value)
            .unwrap_or(default_value);
        
        prop_assert_eq!(config.value, expected);
    });
}
```

### Property 13: Provider Connection State Consistency

*For any* sequence of connect/disconnect operations, the connection state should accurately reflect the actual connection status.

**Validates: Requirements 27.1, FR-13**

```rust
#[test]
fn provider_connection_state() {
    proptest!(|(operations in vec(arb_connection_op(), 1..20))| {
        let mut provider = ProviderManager::new();
        let mut expected_connected = false;
        
        for op in operations {
            match op {
                ConnectionOp::Connect => {
                    provider.connect().await?;
                    expected_connected = true;
                }
                ConnectionOp::Disconnect => {
                    provider.disconnect().await?;
                    expected_connected = false;
                }
            }
            
            prop_assert_eq!(provider.is_connected(), expected_connected);
        }
    });
}
```

---

## Error Handling

### Error Type Hierarchy

```rust
// crates/ricecoder-tui/src/error.rs

use thiserror::Error;

#[derive(Debug, Error)]
pub enum TuiError {
    #[error("Render error: {0}")]
    Render(#[from] RenderError),
    
    #[error("Layout error: {0}")]
    Layout(#[from] LayoutError),
    
    #[error("Theme error: {0}")]
    Theme(#[from] ThemeError),
    
    #[error("Input error: {0}")]
    Input(#[from] InputError),
    
    #[error("Terminal error: {0}")]
    Terminal(#[from] crossterm::ErrorKind),
}

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("Banner rendering failed: {0}")]
    BannerRender(String),
    
    #[error("Widget rendering failed: {0}")]
    WidgetRender(String),
    
    #[error("Buffer overflow")]
    BufferOverflow,
}

#[derive(Debug, Error)]
pub enum LayoutError {
    #[error("Terminal too small: minimum {min_width}x{min_height}, got {actual_width}x{actual_height}")]
    TerminalTooSmall {
        min_width: u16,
        min_height: u16,
        actual_width: u16,
        actual_height: u16,
    },
    
    #[error("Invalid constraint: {0}")]
    InvalidConstraint(String),
}

#[derive(Debug, Error)]
pub enum ThemeError {
    #[error("Theme not found: {0}")]
    NotFound(String),
    
    #[error("Invalid theme format: {0}")]
    InvalidFormat(String),
    
    #[error("Color parse error: {0}")]
    ColorParse(String),
}
```

```rust
// crates/ricecoder-sessions/src/error.rs

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("Session not found: {0}")]
    NotFound(String),
    
    #[error("Session load error: {0}")]
    Load(String),
    
    #[error("Session save error: {0}")]
    Save(String),
    
    #[error("Session corrupted: {0}")]
    Corrupted(String),
    
    #[error("Compaction failed: {0}")]
    CompactionFailed(String),
    
    #[error("Export failed: {0}")]
    ExportFailed(String),
}

#[derive(Debug, Error)]
pub enum MessageError {
    #[error("Invalid message format: {0}")]
    InvalidFormat(String),
    
    #[error("Message part error: {0}")]
    PartError(String),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}
```

```rust
// crates/ricecoder-tools/src/error.rs

#[derive(Debug, Error)]
pub enum ToolError {
    #[error("Tool not found: {0}")]
    NotFound(String),
    
    #[error("Tool execution failed: {0}")]
    ExecutionFailed(String),
    
    #[error("Tool timeout after {0}ms")]
    Timeout(u64),
    
    #[error("Tool permission denied: {0}")]
    PermissionDenied(String),
    
    #[error("Invalid parameters: {0}")]
    InvalidParameters(String),
    
    #[error("Tool cancelled")]
    Cancelled,
}

#[derive(Debug, Error)]
pub enum FileEditError {
    #[error("File not found: {0}")]
    FileNotFound(PathBuf),
    
    #[error("Permission denied: {0}")]
    PermissionDenied(PathBuf),
    
    #[error("No matching strategy found")]
    NoMatchingStrategy,
    
    #[error("Edit conflict: {0}")]
    Conflict(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Error)]
pub enum BashError {
    #[error("Command blocked: {0}")]
    CommandBlocked(String),
    
    #[error("Execution failed: exit code {0}")]
    ExecutionFailed(i32),
    
    #[error("Timeout after {0}ms")]
    Timeout(u64),
    
    #[error("Process spawn failed: {0}")]
    SpawnFailed(String),
    
    #[error("Output too large: {0} bytes")]
    OutputTooLarge(usize),
}
```

```rust
// crates/ricecoder-providers/src/error.rs

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("Provider not found: {0}")]
    NotFound(String),
    
    #[error("Authentication failed: {0}")]
    AuthFailed(String),
    
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    
    #[error("Rate limited: retry after {0}s")]
    RateLimited(u64),
    
    #[error("Model not available: {0}")]
    ModelNotAvailable(String),
    
    #[error("Quota exceeded")]
    QuotaExceeded,
    
    #[error("API error: {0}")]
    ApiError(String),
    
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
}
```

### Error Recovery Strategies

```rust
// crates/ricecoder-tui/src/recovery.rs

pub struct ErrorRecovery {
    retry_config: RetryConfig,
    fallback_handlers: HashMap<TypeId, Box<dyn FallbackHandler>>,
}

pub struct RetryConfig {
    pub max_attempts: usize,
    pub initial_delay_ms: u64,
    pub max_delay_ms: u64,
    pub backoff_multiplier: f64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_attempts: 5,
            initial_delay_ms: 1000,
            max_delay_ms: 30000,
            backoff_multiplier: 2.0,
        }
    }
}

pub trait FallbackHandler: Send + Sync {
    fn handle(&self, error: &dyn std::error::Error) -> FallbackAction;
}

pub enum FallbackAction {
    Retry,
    RetryWithDelay(Duration),
    UseCached,
    UseDefault,
    ShowError(String),
    Abort,
}

impl ErrorRecovery {
    pub async fn with_retry<T, F, Fut>(&self, operation: F) -> Result<T, Box<dyn std::error::Error>>
    where
        F: Fn() -> Fut,
        Fut: Future<Output = Result<T, Box<dyn std::error::Error>>>,
    {
        let mut attempts = 0;
        let mut delay = self.retry_config.initial_delay_ms;
        
        loop {
            match operation().await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    attempts += 1;
                    if attempts >= self.retry_config.max_attempts {
                        return Err(e);
                    }
                    
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    delay = (delay as f64 * self.retry_config.backoff_multiplier) as u64;
                    delay = delay.min(self.retry_config.max_delay_ms);
                }
            }
        }
    }
}
```

### User-Facing Error Display

```rust
// crates/ricecoder-tui/src/widgets/error_dialog.rs

pub struct ErrorDialog {
    error: Box<dyn std::error::Error>,
    suggestions: Vec<String>,
    actions: Vec<ErrorAction>,
    show_details: bool,
}

pub enum ErrorAction {
    Retry,
    Dismiss,
    OpenSettings,
    CopyDetails,
    ReportBug,
}

impl ErrorDialog {
    pub fn from_error(error: impl std::error::Error + 'static) -> Self {
        let suggestions = Self::generate_suggestions(&error);
        let actions = Self::determine_actions(&error);
        
        Self {
            error: Box::new(error),
            suggestions,
            actions,
            show_details: false,
        }
    }
    
    fn generate_suggestions(error: &dyn std::error::Error) -> Vec<String> {
        // Generate context-aware suggestions based on error type
        match error.downcast_ref::<ProviderError>() {
            Some(ProviderError::AuthFailed(_)) => vec![
                "Check your API key in settings".to_string(),
                "Verify your API key is valid".to_string(),
            ],
            Some(ProviderError::RateLimited(seconds)) => vec![
                format!("Wait {} seconds and try again", seconds),
                "Consider upgrading your API plan".to_string(),
            ],
            Some(ProviderError::ConnectionFailed(_)) => vec![
                "Check your internet connection".to_string(),
                "Verify the provider service is available".to_string(),
            ],
            _ => vec!["Try again or contact support".to_string()],
        }
    }
    
    fn determine_actions(error: &dyn std::error::Error) -> Vec<ErrorAction> {
        // Determine available actions based on error type
        let mut actions = vec![ErrorAction::Dismiss];
        
        if error.downcast_ref::<ProviderError>().is_some() {
            actions.insert(0, ErrorAction::Retry);
            actions.push(ErrorAction::OpenSettings);
        }
        
        actions.push(ErrorAction::CopyDetails);
        actions
    }
}

impl Widget for ErrorDialog {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // Render error dialog with:
        // - Error icon and title
        // - Error message
        // - Suggestions list
        // - Action buttons
        // - Expandable technical details
    }
}
```

### Logging Integration

```rust
// crates/ricecoder-observability/src/error_logging.rs

use tracing::{error, warn, info, debug, instrument};

#[instrument(skip(error), fields(error_type = %std::any::type_name_of_val(&error)))]
pub fn log_error(error: &dyn std::error::Error, context: &ErrorContext) {
    error!(
        error = %error,
        context = ?context,
        "Error occurred"
    );
    
    // Log error chain
    let mut source = error.source();
    while let Some(cause) = source {
        debug!(cause = %cause, "Caused by");
        source = cause.source();
    }
}

pub struct ErrorContext {
    pub operation: String,
    pub component: String,
    pub session_id: Option<String>,
    pub user_action: Option<String>,
}
```

---

## Testing Strategy

### Dual Testing Approach

The testing strategy combines unit tests for specific examples and edge cases with property-based tests for universal properties.

### Unit Testing

Unit tests verify specific examples, edge cases, and error conditions.

```rust
// crates/ricecoder-themes/src/tests.rs

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_from_hex_valid() {
        let color = Color::from_hex("#FF5733").unwrap();
        assert_eq!(color.r, 255);
        assert_eq!(color.g, 87);
        assert_eq!(color.b, 51);
    }

    #[test]
    fn test_color_from_hex_invalid() {
        assert!(Color::from_hex("invalid").is_err());
        assert!(Color::from_hex("#GGG").is_err());
        assert!(Color::from_hex("#12345").is_err());
    }

    #[test]
    fn test_theme_manager_load_builtin() {
        let manager = ThemeManager::new(PathBuf::from("/tmp"));
        manager.load_builtin_themes();
        
        assert!(manager.list_themes().contains(&"tokyo-night"));
        assert!(manager.list_themes().contains(&"dracula"));
        assert!(manager.list_themes().len() >= 30);
    }

    #[test]
    fn test_theme_switch() {
        let mut manager = ThemeManager::new(PathBuf::from("/tmp"));
        manager.load_builtin_themes();
        
        manager.set_theme("dracula").unwrap();
        assert_eq!(manager.get_theme().name, "dracula");
        
        manager.set_theme("nord").unwrap();
        assert_eq!(manager.get_theme().name, "nord");
    }

    #[test]
    fn test_theme_not_found() {
        let manager = ThemeManager::new(PathBuf::from("/tmp"));
        let result = manager.set_theme("nonexistent");
        assert!(matches!(result, Err(ThemeError::NotFound(_))));
    }
}
```

```rust
// crates/ricecoder-tools/src/edit/tests.rs

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_strategy_exact_match() {
        let strategy = SimpleStrategy;
        let content = "hello world";
        let result = strategy.try_apply(content, "world", "rust");
        assert_eq!(result, Some("hello rust".to_string()));
    }

    #[test]
    fn test_simple_strategy_no_match() {
        let strategy = SimpleStrategy;
        let content = "hello world";
        let result = strategy.try_apply(content, "foo", "bar");
        assert_eq!(result, None);
    }

    #[test]
    fn test_levenshtein_strategy_fuzzy_match() {
        let strategy = LevenshteinStrategy { threshold: 0.2 };
        let content = "function hello() {}";
        // "helo" is close to "hello" (1 edit distance)
        let result = strategy.try_apply(content, "helo", "world");
        assert!(result.is_some());
    }

    #[test]
    fn test_edit_tool_tries_all_strategies() {
        let tool = FileEditTool::new();
        let content = "  hello world  "; // with whitespace
        let result = tool.apply(content, "hello world", "hello rust");
        
        assert!(result.is_ok());
        let edit_result = result.unwrap();
        // Should use line-trimmed or whitespace-normalized strategy
        assert!(edit_result.content.contains("hello rust"));
    }
}
```

### Property-Based Testing

Property-based tests verify universal properties using the `proptest` crate.

```rust
// crates/ricecoder-themes/src/property_tests.rs

use proptest::prelude::*;

/// **Feature: ricecoder-tui-improvement, Property 1: Theme Color Consistency**
/// **Validates: Requirements 3.1, 3.2**
#[test]
fn prop_theme_color_round_trip() {
    proptest!(ProptestConfig::with_cases(100), |(
        r in 0u8..=255,
        g in 0u8..=255,
        b in 0u8..=255
    )| {
        let color = Color::rgb(r, g, b);
        let hex = color.to_hex();
        let parsed = Color::from_hex(&hex).unwrap();
        
        prop_assert_eq!(color.r, parsed.r);
        prop_assert_eq!(color.g, parsed.g);
        prop_assert_eq!(color.b, parsed.b);
    });
}

/// **Feature: ricecoder-tui-improvement, Property 9: Message Part Serialization Round Trip**
/// **Validates: Requirements 12.2, 12.4**
#[test]
fn prop_message_serialization_round_trip() {
    fn arb_message_part() -> impl Strategy<Value = MessagePart> {
        prop_oneof![
            any::<String>().prop_map(MessagePart::Text),
            any::<String>().prop_map(|s| MessagePart::Code(CodePart {
                language: "rust".to_string(),
                content: s,
                filename: None,
                line_numbers: true,
            })),
        ]
    }

    proptest!(ProptestConfig::with_cases(100), |(
        parts in prop::collection::vec(arb_message_part(), 1..10)
    )| {
        let message = Message {
            id: "test".to_string(),
            role: MessageRole::User,
            parts,
            timestamp: Utc::now(),
            metadata: MessageMetadata::default(),
        };
        
        let json = serde_json::to_string(&message).unwrap();
        let deserialized: Message = serde_json::from_str(&json).unwrap();
        
        prop_assert_eq!(message.parts.len(), deserialized.parts.len());
    });
}
```

```rust
// crates/ricecoder-sessions/src/property_tests.rs

/// **Feature: ricecoder-tui-improvement, Property 2: Session Message Ordering**
/// **Validates: Requirements 12.1, 12.2**
#[test]
fn prop_session_message_ordering() {
    fn arb_message() -> impl Strategy<Value = Message> {
        (any::<String>(), prop_oneof![Just(MessageRole::User), Just(MessageRole::Assistant)])
            .prop_map(|(content, role)| {
                let mut msg = Message::new(role);
                msg.add_text(content);
                msg
            })
    }

    proptest!(ProptestConfig::with_cases(100), |(
        messages in prop::collection::vec(arb_message(), 1..50)
    )| {
        let mut session = Session::new();
        for msg in messages {
            session.add_message(msg);
        }
        
        let timestamps: Vec<_> = session.messages.iter()
            .map(|m| m.timestamp)
            .collect();
        
        prop_assert!(timestamps.windows(2).all(|w| w[0] <= w[1]));
    });
}

/// **Feature: ricecoder-tui-improvement, Property 3: Undo/Redo Round Trip**
/// **Validates: Requirements 19.1, 19.2, 42.2, 42.3**
#[test]
fn prop_undo_redo_round_trip() {
    proptest!(ProptestConfig::with_cases(100), |(
        action_count in 1usize..20
    )| {
        let mut session = Session::new();
        let mut undo_manager = UndoManager::new(50);
        
        // Add messages
        for i in 0..action_count {
            let snapshot = session.snapshot();
            let mut msg = Message::new(MessageRole::User);
            msg.add_text(format!("Message {}", i));
            session.add_message(msg);
            undo_manager.push(snapshot);
        }
        
        let final_count = session.messages.len();
        
        // Undo all
        for _ in 0..action_count {
            if let Some(snapshot) = undo_manager.undo() {
                session.restore(&snapshot);
            }
        }
        
        prop_assert_eq!(session.messages.len(), 0);
        
        // Redo all
        for _ in 0..action_count {
            if let Some(snapshot) = undo_manager.redo() {
                session.restore(&snapshot);
            }
        }
        
        prop_assert_eq!(session.messages.len(), final_count);
    });
}
```

```rust
// crates/ricecoder-tui/src/property_tests.rs

/// **Feature: ricecoder-tui-improvement, Property 6: Layout Constraint Satisfaction**
/// **Validates: Requirements 2.1, 2.2**
#[test]
fn prop_layout_no_overlap() {
    fn rects_overlap(a: &Rect, b: &Rect) -> bool {
        a.x < b.x + b.width && a.x + a.width > b.x &&
        a.y < b.y + b.height && a.y + a.height > b.y
    }

    proptest!(ProptestConfig::with_cases(100), |(
        width in 80u16..300,
        height in 24u16..100
    )| {
        let config = LayoutConfig::default();
        let mut manager = LayoutManager::new(config);
        let areas = manager.calculate(Rect::new(0, 0, width, height));
        
        let all_areas: Vec<Rect> = vec![
            areas.banner,
            areas.sidebar,
            Some(areas.chat),
            Some(areas.input),
            Some(areas.status),
        ].into_iter().flatten().collect();
        
        for (i, a) in all_areas.iter().enumerate() {
            for (j, b) in all_areas.iter().enumerate() {
                if i != j {
                    prop_assert!(!rects_overlap(a, b), 
                        "Areas {} and {} overlap", i, j);
                }
            }
        }
    });
}

/// **Feature: ricecoder-tui-improvement, Property 10: Scroll Position Preservation**
/// **Validates: Requirements 8.4**
#[test]
fn prop_scroll_position_preservation() {
    proptest!(ProptestConfig::with_cases(100), |(
        content_height in 100usize..1000,
        scroll_pos in 0usize..100,
        old_height in 20u16..50,
        new_height in 20u16..50
    )| {
        prop_assume!(scroll_pos < content_height);
        
        let mut scroll = ScrollState::new(content_height, old_height as usize);
        scroll.set_position(scroll_pos);
        
        let relative_pos = scroll_pos as f64 / content_height as f64;
        
        scroll.handle_resize(new_height as usize);
        
        let new_relative = scroll.position() as f64 / content_height as f64;
        
        prop_assert!((relative_pos - new_relative).abs() < 0.15,
            "Scroll position changed too much: {} -> {}", relative_pos, new_relative);
    });
}
```

### Integration Tests

Integration tests verify component interactions and end-to-end workflows.

```rust
// tests/integration/session_workflow.rs

#[tokio::test]
async fn test_session_create_edit_export() {
    let storage = Storage::new_temp().await.unwrap();
    let mut session_manager = SessionManager::new(storage);
    
    // Create session
    let session_id = session_manager.create_session().await.unwrap();
    
    // Add messages
    let mut user_msg = Message::new(MessageRole::User);
    user_msg.add_text("Hello, world!");
    session_manager.add_message(&session_id, user_msg).await.unwrap();
    
    let mut assistant_msg = Message::new(MessageRole::Assistant);
    assistant_msg.add_text("Hello! How can I help you?");
    session_manager.add_message(&session_id, assistant_msg).await.unwrap();
    
    // Export to markdown
    let markdown = session_manager.export_markdown(&session_id).await.unwrap();
    
    assert!(markdown.contains("Hello, world!"));
    assert!(markdown.contains("Hello! How can I help you?"));
}

#[tokio::test]
async fn test_theme_persistence() {
    let storage = Storage::new_temp().await.unwrap();
    let mut theme_manager = ThemeManager::new_with_storage(storage.clone());
    theme_manager.load_builtin_themes();
    
    // Set theme
    theme_manager.set_theme("dracula").unwrap();
    theme_manager.persist().await.unwrap();
    
    // Create new manager and load
    let mut new_manager = ThemeManager::new_with_storage(storage);
    new_manager.load_builtin_themes();
    new_manager.load_persisted().await.unwrap();
    
    assert_eq!(new_manager.get_theme().name, "dracula");
}
```

### Test Coverage Targets

| Component | Unit Tests | Property Tests | Integration Tests |
|-----------|------------|----------------|-------------------|
| ricecoder-tui | 80% | 20% | 10% |
| ricecoder-themes | 85% | 30% | 5% |
| ricecoder-sessions | 80% | 25% | 15% |
| ricecoder-tools | 85% | 20% | 10% |
| ricecoder-commands | 80% | 15% | 10% |
| ricecoder-keybinds | 80% | 20% | 5% |
| ricecoder-storage | 85% | 15% | 10% |

### Property-Based Testing Framework

The project uses `proptest` for property-based testing:

```toml
# Cargo.toml
[dev-dependencies]
proptest = "1.4"
```

Configuration for property tests:

```rust
// tests/proptest_config.rs

use proptest::test_runner::Config;

pub fn default_config() -> Config {
    Config {
        cases: 100,
        max_shrink_iters: 1000,
        ..Config::default()
    }
}
```

---

## Implementation Summary

### Crate Enhancement Summary

| Crate | Enhancements | New Files | Estimated LOC |
|-------|--------------|-----------|---------------|
| `ricecoder-tui` | Banner, layout, widgets, scroll | 15+ | 3000+ |
| `ricecoder-sessions` | Compaction, export, summarization | 5+ | 1500+ |
| `ricecoder-storage` | Config management, caching | 3+ | 800+ |
| `ricecoder-providers` | Model selection, connection monitoring | 3+ | 600+ |
| `ricecoder-tools` | Edit strategies, batch execution | 5+ | 1200+ |
| `ricecoder-files` | File watching, ripgrep integration | 3+ | 600+ |
| `ricecoder-commands` | Slash commands, command palette | 5+ | 1000+ |
| `ricecoder-keybinds` | Vim mode, leader key, contexts | 4+ | 800+ |
| `ricecoder-lsp` | Diagnostics display, hover info | 2+ | 400+ |
| `ricecoder-undo-redo` | File change tracking, snapshots | 3+ | 600+ |

### New Crate Summary (Minimal)

| Crate | Purpose | Files | Estimated LOC |
|-------|---------|-------|---------------|
| `ricecoder-help` | Help system and documentation | 4+ | 600+ |
| `ricecoder-vcs` | Git integration (uses existing git2 dep) | 3+ | 400+ |

**Note**: Theme management already exists in `ricecoder-tui`. Observability can be added to existing crates.

### Total Estimated Effort

| Category | Files | LOC | Effort |
|----------|-------|-----|--------|
| Crate Enhancements | 50+ | 10,500+ | 8-10 weeks |
| New Crates | 19+ | 3,800+ | 3-4 weeks |
| Tests | 30+ | 4,000+ | 2-3 weeks |
| Documentation | 10+ | 2,000+ | 1 week |
| **Total** | **109+** | **20,300+** | **14-18 weeks** |

### Dependency Graph (Existing + Enhanced)

```
ricecoder-cli
├── ricecoder-tui (enhanced - theme already exists)
│   ├── ricecoder-keybinds (enhanced)
│   ├── ricecoder-images (enhanced - banner)
│   ├── ricecoder-help (new)
│   └── ratatui, crossterm
├── ricecoder-sessions (enhanced)
│   ├── ricecoder-undo-redo (enhanced)
│   └── ricecoder-storage (enhanced)
├── ricecoder-commands (enhanced)
├── ricecoder-tools (enhanced)
│   ├── ricecoder-files (enhanced)
│   └── ricecoder-execution (enhanced)
├── ricecoder-providers (enhanced)
├── ricecoder-lsp (enhanced - internal rules)
├── ricecoder-external-lsp (enhanced - external servers)
├── ricecoder-mcp (enhanced)
├── ricecoder-github (enhanced)
├── ricecoder-vcs (new - uses git2)
├── ricecoder-agents (enhanced)
├── ricecoder-permissions (enhanced)
└── ricecoder-orchestration (enhanced)
```

### Key Design Decisions

1. **Enhance over Replace**: All existing crates are enhanced rather than replaced
2. **Minimal New Crates**: Only 4 new crates introduced for truly new functionality
3. **Async-First**: All I/O uses tokio async runtime
4. **Type Safety**: Comprehensive error types with thiserror
5. **Configuration-Driven**: YAML/JSONC configuration with schema validation
6. **Property-Based Testing**: Universal properties verified with proptest

### Risk Mitigation

| Risk | Mitigation |
|------|------------|
| Breaking existing functionality | Comprehensive test coverage before changes |
| Performance regression | Benchmark critical paths, profile regularly |
| Theme compatibility | Test on 10+ terminals with different capabilities |
| Configuration migration | Provide migration scripts and backward compatibility |

### Success Criteria

1. All 72 requirements implemented with acceptance criteria met
2. 80%+ unit test coverage across all crates
3. All 13 correctness properties verified with property-based tests
4. TUI startup < 1 second
5. Message rendering < 100ms
6. 30+ themes available and working
7. Vim mode fully functional
8. Session compaction reduces tokens by 50%+

---

*End of Design Document*
