# Design Document

## Overview

This design addresses the Single Responsibility Principle violations in the `ricecoder-tui` crate by implementing a clean layered architecture. The current monolithic TUI crate containing 70+ modules across 9 business domains will be refactored to separate concerns:

- **UI Layer**: Pure terminal user interface logic in `ricecoder-tui`
- **Business Layer**: Domain-specific logic distributed across dedicated crates
- **Data Layer**: Persistence and external integrations handled by appropriate crates

The refactoring involves moving 15+ modules from `ricecoder-tui` to existing or new business crates, creating the missing `ricecoder-themes` crate, and updating dependency relationships to enforce proper layering.

## Architecture

```mermaid
graph TD
    A[ricecoder-tui] --> B[ricecoder-themes]
    A --> C[ricecoder-config]
    A --> D[ricecoder-sessions]
    A --> E[ricecoder-providers]
    A --> F[ricecoder-lsp]
    A --> G[ricecoder-vcs]
    A --> H[ricecoder-commands]
    A --> I[ricecoder-help]
    A --> J[ricecoder-keybinds]

    B --> K[ricecoder-storage]
    C --> K
    D --> K
    E --> L[ricecoder-files]
    F --> L
    G --> M[git2]
    H --> N[ricecoder-execution]
    I --> O[ricecoder-specs]
    J --> P[ricecoder-modes]

    style A fill:#e1f5fe
    style B fill:#f3e5f5
    style C fill:#f3e5f5
    style D fill:#f3e5f5
    style E fill:#f3e5f5
    style F fill:#f3e5f5
    style G fill:#f3e5f5
    style H fill:#f3e5f5
    style I fill:#f3e5f5
    style J fill:#f3e5f5
```

**Layer Definitions**:
- **UI Layer** (ricecoder-tui): Terminal rendering, input handling, widget composition
- **Business Layer**: Domain logic crates (themes, config, sessions, etc.)
- **Data Layer**: Storage, files, external APIs

**Dependency Rules**:
- UI layer depends on business layer
- Business layer depends on data layer
- No reverse dependencies allowed

## Components and Interfaces

### RiceCoder TUI (UI Layer)

**Purpose**: Pure terminal user interface with minimal business logic.

**Modules Retained**:
- `app.rs` - Main application loop
- `banner.rs` - Branding display
- `clipboard.rs` - System clipboard integration
- `code_editor.rs` - Code editing widget
- `code_editor_widget.rs` - Code editor UI components
- `command_blocks.rs` - Command block display
- `command_palette.rs` - Command selection UI
- `components.rs` - UI component library
- `diff.rs` - Diff display widget
- `error.rs` - UI error display
- `event.rs` - UI event handling
- `file_picker.rs` - File selection UI
- `image_integration.rs` - Image display integration
- `image_widget.rs` - Image rendering widget
- `input.rs` - Input processing
- `layout.rs` - UI layout management
- `logger_widget.rs` - Logging display
- `markdown.rs` - Markdown rendering
- `model.rs` - UI state models
- `popup_widget.rs` - Popup UI components
- `prompt.rs` - User prompt UI
- `render.rs` - Rendering pipeline
- `render_pipeline.rs` - Advanced rendering
- `scrollview_widget.rs` - Scrollable views
- `status_bar.rs` - Status display
- `style.rs` - UI styling
- `terminal_state.rs` - Terminal state management
- `textarea_widget.rs` - Text area widget
- `tree_widget.rs` - Tree view widget
- `update.rs` - UI update logic
- `view.rs` - View rendering
- `widgets.rs` - Widget library

**Interfaces Required**:
```rust
pub trait ThemeProvider {
    fn get_current_theme(&self) -> &Theme;
    fn set_theme(&mut self, theme: Theme) -> Result<(), ThemeError>;
}

pub trait ConfigProvider {
    fn get_config(&self) -> &AppConfig;
    fn update_config(&mut self, config: AppConfig) -> Result<(), ConfigError>;
}

pub trait SessionProvider {
    fn get_active_sessions(&self) -> Vec<&Session>;
    fn create_session(&mut self, path: &Path) -> Result<SessionId, SessionError>;
}

pub trait CommandProvider {
    fn execute_command(&mut self, command: Command) -> Result<CommandResult, CommandError>;
}

pub trait HelpProvider {
    fn get_help_content(&self, topic: &str) -> Option<&HelpContent>;
    fn search_help(&self, query: &str) -> Vec<HelpTopic>;
}

pub trait KeybindProvider {
    fn get_keybinding(&self, action: Action) -> Option<&Keybind>;
    fn set_keybinding(&mut self, action: Action, keybind: Keybind) -> Result<(), KeybindError>;
}
```

### Business Layer Crates

#### RiceCoder Themes (New Crate)

**Purpose**: Theme management and application.

**Modules to Create/Move**:
- `theme.rs` - Theme data structures
- `theme_loader.rs` - Theme loading logic
- `theme_registry.rs` - Theme registry management
- `theme_reset.rs` - Theme reset functionality

**Key Interfaces**:
```rust
pub struct Theme {
    pub name: String,
    pub colors: ThemeColors,
    pub syntax: SyntaxTheme,
}

pub trait ThemeManager {
    fn load_theme(&mut self, name: &str) -> Result<(), ThemeError>;
    fn get_theme(&self, name: &str) -> Option<&Theme>;
    fn list_themes(&self) -> Vec<String>;
}
```

#### RiceCoder Config (New Crate)

**Purpose**: Configuration management and validation.

**Modules to Move**: `config.rs`

**Key Interfaces**:
```rust
pub struct AppConfig {
    pub editor: EditorConfig,
    pub ui: UiConfig,
    pub keybinds: KeybindConfig,
}

pub trait ConfigManager {
    fn load_config(&mut self) -> Result<AppConfig, ConfigError>;
    fn save_config(&self, config: &AppConfig) -> Result<(), ConfigError>;
    fn validate_config(&self, config: &AppConfig) -> Result<(), ConfigError>;
}
```

#### RiceCoder Sessions

**Purpose**: Session state management.

**Modules to Move**: `session_manager.rs`, `sessions.rs`, `session_integration.rs`

**Key Interfaces**:
```rust
pub struct Session {
    pub id: SessionId,
    pub path: PathBuf,
    pub state: SessionState,
}

pub trait SessionManager {
    fn create_session(&mut self, path: &Path) -> Result<SessionId, SessionError>;
    fn get_session(&self, id: SessionId) -> Option<&Session>;
    fn close_session(&mut self, id: SessionId) -> Result<(), SessionError>;
}
```

#### RiceCoder Commands

**Purpose**: Command execution and management.

**Modules to Move**: `executor.rs`

**Key Interfaces**:
```rust
pub enum Command {
    Save,
    Open(PathBuf),
    Search(String),
    Custom(String),
}

pub trait CommandExecutor {
    fn execute(&mut self, command: Command) -> Result<CommandResult, CommandError>;
    fn get_command_history(&self) -> Vec<&Command>;
}
```

#### RiceCoder Help

**Purpose**: Help system content and navigation.

**Modules to Move**: `help.rs`

**Key Interfaces**:
```rust
pub struct HelpContent {
    pub title: String,
    pub content: String,
    pub related_topics: Vec<String>,
}

pub trait HelpSystem {
    fn get_topic(&self, topic: &str) -> Option<&HelpContent>;
    fn search_topics(&self, query: &str) -> Vec<String>;
}
```

#### RiceCoder Keybinds

**Purpose**: Keybinding management and translation.

**Modules to Move**: `keybinds.rs`

**Key Interfaces**:
```rust
pub struct Keybind {
    pub key: Key,
    pub modifiers: Vec<Modifier>,
}

pub trait KeybindManager {
    fn bind(&mut self, action: Action, keybind: Keybind) -> Result<(), KeybindError>;
    fn get_binding(&self, action: Action) -> Option<&Keybind>;
    fn resolve_action(&self, key: Key, modifiers: &[Modifier]) -> Option<Action>;
}
```

## Data Models

### Core Data Structures

```rust
// UI State Models (ricecoder-tui)
pub struct UiState {
    pub current_view: View,
    pub active_component: ComponentId,
    pub layout: Layout,
    pub theme: ThemeHandle,
}

// Business Models (distributed)
pub struct SessionState {
    pub files: Vec<FileState>,
    pub cursor_position: Position,
    pub unsaved_changes: bool,
}

pub struct CommandResult {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
}
```

### Configuration Schema

```yaml
editor:
  tab_size: 4
  insert_spaces: true
  word_wrap: false

ui:
  theme: "default"
  font_size: 12
  show_line_numbers: true

keybinds:
  save: "Ctrl+S"
  open: "Ctrl+O"
  search: "Ctrl+F"
```

## Error Handling

### Error Types

```rust
#[derive(thiserror::Error, Debug)]
pub enum TuiError {
    #[error("UI rendering error: {0}")]
    RenderError(String),

    #[error("Input handling error: {0}")]
    InputError(String),

    #[error("Theme error: {0}")]
    ThemeError(#[from] ThemeError),

    #[error("Config error: {0}")]
    ConfigError(#[from] ConfigError),
}

// Domain-specific errors in respective crates
#[derive(thiserror::Error, Debug)]
pub enum ThemeError {
    #[error("Theme not found: {0}")]
    NotFound(String),

    #[error("Invalid theme format: {0}")]
    InvalidFormat(String),
}
```

### Error Propagation

- UI errors handled locally in TUI crate
- Business logic errors propagated through Result types
- Fatal errors logged and displayed to user
- Recovery mechanisms implemented where appropriate

## Testing Strategy

### Unit Testing
- UI components tested in isolation with mocked providers
- Business logic tested in respective domain crates
- Interface contracts verified with trait mocks

### Integration Testing
- End-to-end UI workflows with real providers
- Cross-crate integration tests in workspace root
- Property-based testing for complex interactions

### Testing Structure
```
tests/
├── unit/
│   ├── tui/
│   ├── themes/
│   ├── config/
│   └── ...
├── integration/
│   ├── ui_provider_integration.rs
│   └── cross_crate_tests.rs
└── property/
    ├── ui_state_properties.rs
    └── theme_consistency.rs
```

### Test Coverage Goals
- 80%+ line coverage for all crates
- 100% coverage for public interfaces
- Property tests for critical invariants
- Integration tests for user workflows